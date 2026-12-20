# Записи 985001–986000

[По модулям](README.md) · [Предыдущий том](symbols-0985.md) · [Следующий том](symbols-0987.md)

<a id="sym-985001"></a>

## UE::Insights::FTraceFilterByBuildTarget::FTraceFilterByBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 145 · function

```
UE::Insights::FTraceFilterByBuildTarget::FTraceFilterByBuildTarget()
```

AST · строки 145–148

```
147 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByBuildTarget_ToggleAll_Tooltip", "Shows or hides traces for all build targets.")
```

<a id="sym-985002"></a>

## UE::Insights::FTraceFilterByBuildVersion::FTraceFilterByBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 152 · function

```
UE::Insights::FTraceFilterByBuildVersion::FTraceFilterByBuildVersion()
```

AST · строки 152–155

```
154 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByBuildVersion_ToggleAll_Tooltip", "Shows or hides all build versions.")
```

<a id="sym-985003"></a>

## UE::Insights::FTraceFilterByBranch::FTraceFilterByBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 159 · function

```
UE::Insights::FTraceFilterByBranch::FTraceFilterByBranch()
```

AST · строки 159–162

```
161 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByBranch_ToggleAll_Tooltip", "Shows or hides traces for all branches.")
```

<a id="sym-985004"></a>

## UE::Insights::FTraceFilterByChangelist::FTraceFilterByChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 166 · function

```
UE::Insights::FTraceFilterByChangelist::FTraceFilterByChangelist()
```

AST · строки 166–169

```
168 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByChangelist_ToggleAll_Tooltip", "Shows or hides traces of all changelists.")
```

<a id="sym-985005"></a>

## UE::Insights::FTraceFilterByChangelist::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 173 · function

```
void UE::Insights::FTraceFilterByChangelist::AddDefaultValues(TArray<uint8> & InOutDefaultValues) const
```

AST · строки 173–179

```
175 Цикл — for (uint8 ChangelistCategory = 0; ChangelistCategory < (uint8)EChangelistCategory::InvalidOrMax; ++ChangelistCategory)
177   Вызывает InOutDefaultValues.Add(ChangelistCategory)
```

<a id="sym-985006"></a>

## UE::Insights::FTraceFilterByChangelist::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 183 · function

```
FText UE::Insights::FTraceFilterByChangelist::ValueToText(const uint8 InValue) const
```

AST · строки 183–191

```
185 Выбор ветви — switch ((EChangelistCategory)InValue)
187   Ветка EChangelistCategory::Zero
187     Возвращает LOCTEXT("FilterByChangelist_Zero", "0")
188   Ветка EChangelistCategory::NotZero
188     Возвращает LOCTEXT("FilterByChangelist_NotZero", "!= 0")
189   Ветка default
189     Возвращает UndefinedValueLabel
```

<a id="sym-985007"></a>

## UE::Insights::FTraceFilterByEngineVersion::FTraceFilterByEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 195 · function

```
UE::Insights::FTraceFilterByEngineVersion::FTraceFilterByEngineVersion()
```

AST · строки 195–198

```
197 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByEngineVersion_ToggleAll_Tooltip", "Shows or hides all engine versions.")
```

<a id="sym-985008"></a>

## UE::Insights::FTraceFilterBySize::FTraceFilterBySize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 202 · function

```
UE::Insights::FTraceFilterBySize::FTraceFilterBySize()
```

AST · строки 202–205

```
204 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterBySize_ToggleAll_Tooltip", "Shows or hides traces of all sizes.")
```

<a id="sym-985009"></a>

## UE::Insights::FTraceFilterBySize::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 209 · function

```
void UE::Insights::FTraceFilterBySize::AddDefaultValues(TArray<uint8> & InOutDefaultValues) const
```

AST · строки 209–215

```
211 Цикл — for (uint8 SizeCategory = 0; SizeCategory < (uint8)ESizeCategory::InvalidOrMax; ++SizeCategory)
213   Вызывает InOutDefaultValues.Add(SizeCategory)
```

<a id="sym-985010"></a>

## UE::Insights::FTraceFilterBySize::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 219 · function

```
FText UE::Insights::FTraceFilterBySize::ValueToText(const uint8 InValue) const
```

AST · строки 219–229

```
221 Выбор ветви — switch ((ESizeCategory)InValue)
223   Ветка ESizeCategory::Empty
223     Возвращает LOCTEXT("FilterBySize_Empty", "Empty (0 bytes)")
224   Ветка ESizeCategory::Small
224     Возвращает LOCTEXT("FilterBySize_Small", "Small (< 1 MiB)")
225   Ветка ESizeCategory::Medium
225     Возвращает LOCTEXT("FilterBySize_Medium", "Medium (< 1 GiB)")
226   Ветка ESizeCategory::Large
226     Возвращает LOCTEXT("FilterBySize_Large", "Large (\u2265 1 GiB)")
227   Ветка default
227     Возвращает UndefinedValueLabel
```

<a id="sym-985011"></a>

## UE::Insights::FTraceFilterByStatus::FTraceFilterByStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 233 · function

```
UE::Insights::FTraceFilterByStatus::FTraceFilterByStatus()
```

AST · строки 233–236

```
235 Записывает в ToggleAllActionTooltip значение LOCTEXT("FilterByStatus_ToggleAll_Tooltip", "Shows or hides all traces.")
```

<a id="sym-985012"></a>

## UE::Insights::FTraceFilterByStatus::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 240 · function

```
void UE::Insights::FTraceFilterByStatus::AddDefaultValues(TArray<bool> & InOutDefaultValues) const
```

AST · строки 240–244

```
242 Вызывает InOutDefaultValues.Add(false)
243 Вызывает InOutDefaultValues.Add(true)
```

<a id="sym-985013"></a>

## UE::Insights::FTraceFilterByStatus::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.cpp, строка 248 · function

```
FText UE::Insights::FTraceFilterByStatus::ValueToText(const bool InValue) const
```

AST · строки 248–258

```
250 Если (InValue)
252   Возвращает LOCTEXT("FilterByStatus_Live", "LIVE")
254 Иначе
256   Возвращает LOCTEXT("FilterByStatus_Offline", "Offline")
```

<a id="sym-985014"></a>

## UE::Insights::TTraceSetFilter::TTraceSetFilter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 27 · prototype

```
UE::Insights::TTraceSetFilter::TTraceSetFilter()
```

[Разбор связанной реализации](symbols-0985.md#sym-984997)

<a id="sym-985015"></a>

## UE::Insights::TTraceSetFilter::~TTraceSetFilter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 28 · prototype

```
UE::Insights::TTraceSetFilter::~TTraceSetFilter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-985016"></a>

## UE::Insights::TTraceSetFilter::DECLARE_DERIVED_EVENT

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 33 · prototype

```
UE::Insights::TTraceSetFilter::DECLARE_DERIVED_EVENT(TTraceSetFilter,IFilter<ItemType>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Broadcasts anytime the restrictions of the Filter changes.
```

<a id="sym-985017"></a>

## UE::Insights::TTraceSetFilter::OnChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 34 · function

```
FChangedEvent & UE::Insights::TTraceSetFilter::OnChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает ChangedEvent
```

<a id="sym-985018"></a>

## UE::Insights::TTraceSetFilter::PassesFilter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 37 · function

```
bool UE::Insights::TTraceSetFilter::PassesFilter(const FTraceViewModel & InTrace) const
```

AST · строки 37–40

```
39 Возвращает FilterSet.IsEmpty() || !FilterSet.Contains(GetFilterValueForTrace(InTrace))
```

<a id="sym-985019"></a>

## UE::Insights::TTraceSetFilter::IsEmpty

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 42 · function

```
bool UE::Insights::TTraceSetFilter::IsEmpty() const
```

Возвращает результат FilterSet.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FilterSet.IsEmpty()
```

<a id="sym-985020"></a>

## UE::Insights::TTraceSetFilter::Reset

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 44 · function

```
void UE::Insights::TTraceSetFilter::Reset()
```

Передаёт управление FilterSet.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–44

```
44 Вызывает FilterSet.Reset()
```

<a id="sym-985021"></a>

## UE::Insights::TTraceSetFilter::BuildMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 46 · prototype

```
void UE::Insights::TTraceSetFilter::BuildMenu(FMenuBuilder & InMenuBuilder,class STraceStoreWindow & InWindow)
```

[Разбор связанной реализации](symbols-0985.md#sym-984991)

<a id="sym-985022"></a>

## UE::Insights::TTraceSetFilter::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 49 · function

```
void UE::Insights::TTraceSetFilter::AddDefaultValues(TArray<TSetType> & InOutDefaultValues) const
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-985023"></a>

## UE::Insights::TTraceSetFilter::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 50 · prototype

```
TSetType UE::Insights::TTraceSetFilter::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985024"></a>

## UE::Insights::TTraceSetFilter::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 51 · prototype

```
FText UE::Insights::TTraceSetFilter::ValueToText(const TSetType Value) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985025"></a>

## UE::Insights::FTraceFilterByStringSet::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 70 · function

```
FText UE::Insights::FTraceFilterByStringSet::ValueToText(const FString InValue) const
```

AST · строки 70–73

```
72 Возвращает InValue.IsEmpty() ? UndefinedValueLabel : FText::FromString(InValue)
```

<a id="sym-985026"></a>

## UE::Insights::FTraceFilterByPlatform::FTraceFilterByPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 81 · prototype

```
UE::Insights::FTraceFilterByPlatform::FTraceFilterByPlatform()
```

[Разбор связанной реализации](symbols-0985.md#sym-984998)

<a id="sym-985027"></a>

## UE::Insights::FTraceFilterByPlatform::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 84 · function

```
FString UE::Insights::FTraceFilterByPlatform::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.GetPlatform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает InTrace.GetPlatform()
```

<a id="sym-985028"></a>

## UE::Insights::FTraceFilterByAppName::FTraceFilterByAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 95 · prototype

```
UE::Insights::FTraceFilterByAppName::FTraceFilterByAppName()
```

[Разбор связанной реализации](symbols-0985.md#sym-984999)

<a id="sym-985029"></a>

## UE::Insights::FTraceFilterByAppName::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 98 · function

```
FString UE::Insights::FTraceFilterByAppName::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.GetAppName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает InTrace.GetAppName()
```

<a id="sym-985030"></a>

## UE::Insights::FTraceFilterByBuildConfig::FTraceFilterByBuildConfig

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 109 · prototype

```
UE::Insights::FTraceFilterByBuildConfig::FTraceFilterByBuildConfig()
```

[Разбор связанной реализации](symbols-0985.md#sym-985000)

<a id="sym-985031"></a>

## UE::Insights::FTraceFilterByBuildConfig::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 112 · function

```
uint8 UE::Insights::FTraceFilterByBuildConfig::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

AST · строки 112–115

```
114 Возвращает (uint8)InTrace.GetBuildConfiguration()
```

<a id="sym-985032"></a>

## UE::Insights::FTraceFilterByBuildConfig::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 117 · function

```
FText UE::Insights::FTraceFilterByBuildConfig::ValueToText(const uint8 InValue) const
```

AST · строки 117–121

```
119 Объявляет — const TCHAR* Str = LexToString((EBuildConfiguration)InValue);
120 Возвращает Str ? FText::FromString(Str) : UndefinedValueLabel
```

<a id="sym-985033"></a>

## UE::Insights::FTraceFilterByBuildTarget::FTraceFilterByBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 129 · prototype

```
UE::Insights::FTraceFilterByBuildTarget::FTraceFilterByBuildTarget()
```

[Разбор связанной реализации](symbols-0986.md#sym-985001)

<a id="sym-985034"></a>

## UE::Insights::FTraceFilterByBuildTarget::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 132 · function

```
uint8 UE::Insights::FTraceFilterByBuildTarget::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

AST · строки 132–135

```
134 Возвращает (uint8)InTrace.GetBuildTarget()
```

<a id="sym-985035"></a>

## UE::Insights::FTraceFilterByBuildTarget::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 137 · function

```
FText UE::Insights::FTraceFilterByBuildTarget::ValueToText(const uint8 InValue) const
```

AST · строки 137–141

```
139 Объявляет — const TCHAR* Str = LexToString((EBuildTargetType)InValue);
140 Возвращает Str ? FText::FromString(Str) : UndefinedValueLabel
```

<a id="sym-985036"></a>

## UE::Insights::FTraceFilterByBuildVersion::FTraceFilterByBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 149 · prototype

```
UE::Insights::FTraceFilterByBuildVersion::FTraceFilterByBuildVersion()
```

[Разбор связанной реализации](symbols-0986.md#sym-985002)

<a id="sym-985037"></a>

## UE::Insights::FTraceFilterByBuildVersion::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 152 · function

```
FString UE::Insights::FTraceFilterByBuildVersion::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.GetBuildVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает InTrace.GetBuildVersion()
```

<a id="sym-985038"></a>

## UE::Insights::FTraceFilterByBranch::FTraceFilterByBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 163 · prototype

```
UE::Insights::FTraceFilterByBranch::FTraceFilterByBranch()
```

[Разбор связанной реализации](symbols-0986.md#sym-985003)

<a id="sym-985039"></a>

## UE::Insights::FTraceFilterByBranch::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 166 · function

```
FString UE::Insights::FTraceFilterByBranch::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.GetBuildBranch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает InTrace.GetBuildBranch()
```

<a id="sym-985040"></a>

## UE::Insights::FTraceFilterByChangelist::FTraceFilterByChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 186 · prototype

```
UE::Insights::FTraceFilterByChangelist::FTraceFilterByChangelist()
```

[Разбор связанной реализации](symbols-0986.md#sym-985004)

<a id="sym-985041"></a>

## UE::Insights::FTraceFilterByChangelist::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 189 · prototype

```
void UE::Insights::FTraceFilterByChangelist::AddDefaultValues(TArray<uint8> & InOutDefaultValues) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985005)

<a id="sym-985042"></a>

## UE::Insights::FTraceFilterByChangelist::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 191 · function

```
uint8 UE::Insights::FTraceFilterByChangelist::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

AST · строки 191–201

```
193 Если (InTrace.GetChangelist() == 0)
195   Возвращает (uint8)EChangelistCategory::Zero
197 Иначе
199   Возвращает (uint8)EChangelistCategory::NotZero
```

<a id="sym-985043"></a>

## UE::Insights::FTraceFilterByChangelist::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 203 · prototype

```
FText UE::Insights::FTraceFilterByChangelist::ValueToText(const uint8 InValue) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985006)

<a id="sym-985044"></a>

## UE::Insights::FTraceFilterByEngineVersion::FTraceFilterByEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 211 · prototype

```
UE::Insights::FTraceFilterByEngineVersion::FTraceFilterByEngineVersion()
```

[Разбор связанной реализации](symbols-0986.md#sym-985007)

<a id="sym-985045"></a>

## UE::Insights::FTraceFilterByEngineVersion::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 214 · function

```
FString UE::Insights::FTraceFilterByEngineVersion::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.GetEngineVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает InTrace.GetEngineVersion()
```

<a id="sym-985046"></a>

## UE::Insights::FTraceFilterBySize::FTraceFilterBySize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 237 · prototype

```
UE::Insights::FTraceFilterBySize::FTraceFilterBySize()
```

[Разбор связанной реализации](symbols-0986.md#sym-985008)

<a id="sym-985047"></a>

## UE::Insights::FTraceFilterBySize::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 240 · prototype

```
void UE::Insights::FTraceFilterBySize::AddDefaultValues(TArray<uint8> & InOutDefaultValues) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985009)

<a id="sym-985048"></a>

## UE::Insights::FTraceFilterBySize::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 242 · function

```
uint8 UE::Insights::FTraceFilterBySize::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

AST · строки 242–261

```
244 Объявляет — const uint64 TraceSize = InTrace.GetSize();
245 Если (TraceSize == 0)
247   Возвращает (uint8)ESizeCategory::Empty
249 Иначе
249   Если (TraceSize < 1024ull * 1024ull)
251     Возвращает (uint8)ESizeCategory::Small
253   Иначе
253     Если (TraceSize < 1024ull * 1024ull * 1024ull)
255       Возвращает (uint8)ESizeCategory::Medium
257     Иначе
259       Возвращает (uint8)ESizeCategory::Large
```

<a id="sym-985049"></a>

## UE::Insights::FTraceFilterBySize::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 263 · prototype

```
FText UE::Insights::FTraceFilterBySize::ValueToText(const uint8 InValue) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985010)

<a id="sym-985050"></a>

## UE::Insights::FTraceFilterByStatus::FTraceFilterByStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 271 · prototype

```
UE::Insights::FTraceFilterByStatus::FTraceFilterByStatus()
```

[Разбор связанной реализации](symbols-0986.md#sym-985011)

<a id="sym-985051"></a>

## UE::Insights::FTraceFilterByStatus::AddDefaultValues

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 274 · prototype

```
void UE::Insights::FTraceFilterByStatus::AddDefaultValues(TArray<bool> & InOutDefaultValues) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985012)

<a id="sym-985052"></a>

## UE::Insights::FTraceFilterByStatus::GetFilterValueForTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 276 · function

```
bool UE::Insights::FTraceFilterByStatus::GetFilterValueForTrace(const FTraceViewModel & InTrace) const
```

Возвращает результат InTrace.IsLive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–279

```
278 Возвращает InTrace.IsLive()
```

<a id="sym-985053"></a>

## UE::Insights::FTraceFilterByStatus::ValueToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceSetFilter.h, строка 281 · prototype

```
FText UE::Insights::FTraceFilterByStatus::ValueToText(const bool InValue) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985013)

<a id="sym-985054"></a>

## UE::Insights::FTraceViewModel::AnsiStringViewToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.cpp, строка 10 · function

```
FText UE::Insights::FTraceViewModel::AnsiStringViewToText(const FAnsiStringView & AnsiStringView)
```

AST · строки 10–14

```
12 Объявляет — FString FatString = FString::ConstructFromPtrSize(AnsiStringView.GetData(), AnsiStringView.Len());
13 Возвращает FText::FromString(FatString)
```

<a id="sym-985055"></a>

## UE::Insights::FTraceViewModel::SetEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.cpp, строка 16 · function

```
void UE::Insights::FTraceViewModel::SetEngineVersion(const FString & InEngineVersion)
```

AST · строки 16–90

```
18 Объявляет — FString Version = InEngineVersion;
20 Если (Version.IsEmpty())
22   Объявляет — FString BranchString = BranchText.ToString();
23   Если (!BranchString.IsEmpty())
25     Объявляет — FStringView UE4ReleasePrefix = TEXTVIEW("++UE4+Release-");
26     Объявляет — FStringView UE5ReleasePrefix = TEXTVIEW("++UE5+Release-");
27     Если (BranchString.StartsWith(UE5ReleasePrefix))
29       Записывает в Version значение BranchString.RightChop(UE5ReleasePrefix.Len())
31     Иначе
31       Если (BranchString.StartsWith(TEXTVIEW("++UE5+")) || BranchString.StartsWith(TEXTVIEW("UE5")))
34         Записывает в Version значение "5"
36       Иначе
36         Если (BranchString.StartsWith(UE4ReleasePrefix))
38           Записывает в Version значение BranchString.RightChop(UE4ReleasePrefix.Len())
40         Иначе
40           Если (BranchString.StartsWith(TEXTVIEW("++UE4+")) || BranchString.StartsWith(TEXTVIEW("UE4")))
43             Записывает в Version значение "4"
47 Иначе
47   Если (!BuildVersionText.IsEmpty())
50     Объявляет — int32 Index = Version.Find(BuildVersionText.ToString(), ESearchCase::CaseSensitive);
51     Если (Index > 0 && Version[Index - 1] == TEXT('-'))
53       Вызывает Version.LeftInline(Index - 1)
57 Записывает в EngineVersionText значение FText::FromString(Version)
59 Объявляет — auto ReadVersionNumber = [](FString& InOutVersion) -> uint64 { if (InOutVersion.IsEmpty()) { return 0ull; } int32 Index = 0; while (Index < InOutVersion.Len() && InOutVersion[Index] >= TEXT('0') && InOutVersion[Index] <= TEXT('9')) { ++Index; } FString VersionNumberString = InOutVersion.Left(Index); int32 VersionNumber = FCString::Atoi(*VersionNumberString); if (Index < InOutVersion.Len() && InOutVersion[Index] == TEXT('.')) { InOutVersion.RightChopInline(Index + 1); } else { InOutVersion.Reset(); } return uint64(FMath::Max(0, VersionNumber)) + 1; // +1 is to sort "5.0" after "5" };
85 Объявляет — uint64 Major = ReadVersionNumber(Version);
86 Объявляет — uint64 Minor = ReadVersionNumber(Version);
87 Объявляет — uint64 Patch = ReadVersionNumber(Version);
89 Записывает в EngineVersionNumber значение (Major << 54) | (Minor << 44) | (Patch << 32) | uint64(Changelist)
```

<a id="sym-985056"></a>

## UE::Insights::FTraceViewModel::SetEngineVersion::__anon5e7cfc5d0102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.cpp, строка 60 · function

```
uint64 UE::Insights::FTraceViewModel::SetEngineVersion::__anon5e7cfc5d0102(FString& InOutVersion)
```

Лямбда AST · строки 60–83

```
59 Захват лямбды — []
61 Если (InOutVersion.IsEmpty())
63   Возвращает 0ull
65 Объявляет — int32 Index = 0;
66 Цикл с условием — while (Index < InOutVersion.Len() && InOutVersion[Index] >= TEXT('0') && InOutVersion[Index] <= TEXT('9'))
70   Операция — ++Index
72 Объявляет — FString VersionNumberString = InOutVersion.Left(Index);
73 Объявляет — int32 VersionNumber = FCString::Atoi(*VersionNumberString);
74 Если (Index < InOutVersion.Len() && InOutVersion[Index] == TEXT('.'))
76   Вызывает InOutVersion.RightChopInline(Index + 1)
78 Иначе
80   Вызывает InOutVersion.Reset()
82 Возвращает uint64(FMath::Max(0, VersionNumber)) + 1
```

<a id="sym-985057"></a>

## UE::Insights::FTraceViewModel::SetCommandLine

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.cpp, строка 92 · function

```
void UE::Insights::FTraceViewModel::SetCommandLine(const FString & InCommandLine)
```

AST · строки 92–95

```
94 Записывает в CommandLineText значение FText::FromString(InCommandLine.TrimStartAndEnd())
```

<a id="sym-985058"></a>

## UE::Insights::FTraceViewModel::SetVFSPaths

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.cpp, строка 97 · function

```
void UE::Insights::FTraceViewModel::SetVFSPaths(const FString & InVFSPaths)
```

AST · строки 97–121

```
99 Объявляет — TArray<FString> VFSPathsArray;
100 Вызывает InVFSPaths.ParseIntoArray(VFSPathsArray, TEXT(";"), true)
101 Объявляет — int32 NumVFSPaths = 0;
102 Объявляет — TStringBuilder<1024> VFSPathsBuilder;
103 Перебор — for (FString& Path : VFSPathsArray)
105   Вызывает Path.TrimStartAndEndInline()
106   Если (!Path.IsEmpty())
108     Если (NumVFSPaths & 1)
110       Вызывает VFSPathsBuilder.Append(TEXT(" \u2192 "))
112     Иначе
112       Если (NumVFSPaths > 0)
114         Вызывает VFSPathsBuilder.Append(TEXT("\n"))
116     Операция — ++NumVFSPaths
117     Вызывает VFSPathsBuilder.Append(Path)
120 Записывает в VFSPathsText значение FText::FromString(VFSPathsBuilder.ToString())
```

<a id="sym-985059"></a>

## UE::Insights::FTraceViewModel::FTraceViewModel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 25 · prototype

```
UE::Insights::FTraceViewModel::FTraceViewModel()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-985060"></a>

## UE::Insights::FTraceViewModel::GetChangeSerial

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 27 · function

```
uint64 UE::Insights::FTraceViewModel::GetChangeSerial() const
```

AST · строки 27–27

```
27 Возвращает ChangeSerial
```

<a id="sym-985061"></a>

## UE::Insights::FTraceViewModel::SetChangeSerial

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 28 · function

```
void UE::Insights::FTraceViewModel::SetChangeSerial(uint64 InChangeSerial)
```

Выполняет присваивание ChangeSerial из InChangeSerial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в ChangeSerial значение InChangeSerial
```

<a id="sym-985062"></a>

## UE::Insights::FTraceViewModel::GetId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 30 · function

```
uint32 UE::Insights::FTraceViewModel::GetId() const
```

AST · строки 30–30

```
30 Возвращает TraceId
```

<a id="sym-985063"></a>

## UE::Insights::FTraceViewModel::HasValidId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 31 · function

```
bool UE::Insights::FTraceViewModel::HasValidId() const
```

Результат определяет оператор != для левого операнда TraceId и правого операнда InvalidTraceId.

AST · строки 31–31

```
31 Возвращает TraceId != InvalidTraceId
```

<a id="sym-985064"></a>

## UE::Insights::FTraceViewModel::SetId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 32 · function

```
void UE::Insights::FTraceViewModel::SetId(uint32 InId)
```

Выполняет присваивание TraceId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в TraceId значение InId
```

<a id="sym-985065"></a>

## UE::Insights::FTraceViewModel::GetSize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 34 · function

```
uint64 UE::Insights::FTraceViewModel::GetSize() const
```

AST · строки 34–34

```
34 Возвращает Size
```

<a id="sym-985066"></a>

## UE::Insights::FTraceViewModel::SetSize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 35 · function

```
void UE::Insights::FTraceViewModel::SetSize(uint64 InSize)
```

Выполняет присваивание Size из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в Size значение InSize
```

<a id="sym-985067"></a>

## UE::Insights::FTraceViewModel::GetTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 37 · function

```
FDateTime UE::Insights::FTraceViewModel::GetTimestamp() const
```

AST · строки 37–37

```
37 Возвращает Timestamp
```

<a id="sym-985068"></a>

## UE::Insights::FTraceViewModel::SetTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 38 · function

```
void UE::Insights::FTraceViewModel::SetTimestamp(const FDateTime & InTimestamp)
```

Выполняет присваивание Timestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в Timestamp значение InTimestamp
```

<a id="sym-985069"></a>

## UE::Insights::FTraceViewModel::GetNameText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 40 · function

```
const FText & UE::Insights::FTraceViewModel::GetNameText() const
```

Границы Ctags · строки 40–40

```
40 Возвращает NameText
```

<a id="sym-985070"></a>

## UE::Insights::FTraceViewModel::GetName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 41 · function

```
const FString & UE::Insights::FTraceViewModel::GetName() const
```

Возвращает результат NameText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает NameText.ToString()
```

<a id="sym-985071"></a>

## UE::Insights::FTraceViewModel::SetName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 42 · function

```
void UE::Insights::FTraceViewModel::SetName(const FString & InName)
```

AST · строки 42–42

```
42 Записывает в NameText значение FText::FromString(InName)
```

<a id="sym-985072"></a>

## UE::Insights::FTraceViewModel::HasSameName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 43 · function

```
bool UE::Insights::FTraceViewModel::HasSameName(const FTraceViewModel & Other) const
```

AST · строки 43–43

```
43 Возвращает NameText.EqualTo(Other.GetNameText())
```

<a id="sym-985073"></a>

## UE::Insights::FTraceViewModel::GetUriText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 45 · function

```
const FText & UE::Insights::FTraceViewModel::GetUriText() const
```

Границы Ctags · строки 45–45

```
45 Возвращает UriText
```

<a id="sym-985074"></a>

## UE::Insights::FTraceViewModel::GetUri

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 46 · function

```
const FString & UE::Insights::FTraceViewModel::GetUri() const
```

Возвращает результат UriText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–46

```
46 Возвращает UriText.ToString()
```

<a id="sym-985075"></a>

## UE::Insights::FTraceViewModel::SetUri

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 47 · function

```
void UE::Insights::FTraceViewModel::SetUri(const FString & InUri)
```

AST · строки 47–47

```
47 Записывает в UriText значение FText::FromString(InUri)
```

<a id="sym-985076"></a>

## UE::Insights::FTraceViewModel::HasSameUri

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 48 · function

```
bool UE::Insights::FTraceViewModel::HasSameUri(const FTraceViewModel & Other) const
```

AST · строки 48–48

```
48 Возвращает UriText.EqualTo(Other.GetUriText())
```

<a id="sym-985077"></a>

## UE::Insights::FTraceViewModel::GetPlatformText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 50 · function

```
const FText & UE::Insights::FTraceViewModel::GetPlatformText() const
```

Границы Ctags · строки 50–50

```
50 Возвращает PlatformText
```

<a id="sym-985078"></a>

## UE::Insights::FTraceViewModel::GetPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 51 · function

```
const FString & UE::Insights::FTraceViewModel::GetPlatform() const
```

Возвращает результат PlatformText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–51

```
51 Возвращает PlatformText.ToString()
```

<a id="sym-985079"></a>

## UE::Insights::FTraceViewModel::SetPlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 52 · function

```
void UE::Insights::FTraceViewModel::SetPlatform(const FString & InPlatform)
```

AST · строки 52–52

```
52 Записывает в PlatformText значение FText::FromString(InPlatform)
```

<a id="sym-985080"></a>

## UE::Insights::FTraceViewModel::GetAppNameText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 54 · function

```
const FText & UE::Insights::FTraceViewModel::GetAppNameText() const
```

Границы Ctags · строки 54–54

```
54 Возвращает AppNameText
```

<a id="sym-985081"></a>

## UE::Insights::FTraceViewModel::GetAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 55 · function

```
const FString & UE::Insights::FTraceViewModel::GetAppName() const
```

Возвращает результат AppNameText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает AppNameText.ToString()
```

<a id="sym-985082"></a>

## UE::Insights::FTraceViewModel::SetAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 56 · function

```
void UE::Insights::FTraceViewModel::SetAppName(const FString & InAppName)
```

AST · строки 56–56

```
56 Записывает в AppNameText значение FText::FromString(InAppName)
```

<a id="sym-985083"></a>

## UE::Insights::FTraceViewModel::GetBuildConfiguration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 58 · function

```
EBuildConfiguration UE::Insights::FTraceViewModel::GetBuildConfiguration() const
```

AST · строки 58–58

```
58 Возвращает ConfigurationType
```

<a id="sym-985084"></a>

## UE::Insights::FTraceViewModel::SetBuildConfiguration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 59 · function

```
void UE::Insights::FTraceViewModel::SetBuildConfiguration(EBuildConfiguration InBuildConfiguration)
```

Выполняет присваивание ConfigurationType из InBuildConfiguration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в ConfigurationType значение InBuildConfiguration
```

<a id="sym-985085"></a>

## UE::Insights::FTraceViewModel::GetBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 61 · function

```
EBuildTargetType UE::Insights::FTraceViewModel::GetBuildTarget() const
```

AST · строки 61–61

```
61 Возвращает TargetType
```

<a id="sym-985086"></a>

## UE::Insights::FTraceViewModel::SetBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 62 · function

```
void UE::Insights::FTraceViewModel::SetBuildTarget(EBuildTargetType InBuildTarget)
```

Выполняет присваивание TargetType из InBuildTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в TargetType значение InBuildTarget
```

<a id="sym-985087"></a>

## UE::Insights::FTraceViewModel::GetBuildVersionText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 64 · function

```
const FText & UE::Insights::FTraceViewModel::GetBuildVersionText() const
```

Границы Ctags · строки 64–64

```
64 Возвращает BuildVersionText
```

<a id="sym-985088"></a>

## UE::Insights::FTraceViewModel::GetBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 65 · function

```
const FString & UE::Insights::FTraceViewModel::GetBuildVersion() const
```

Возвращает результат BuildVersionText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 65–65

```
65 Возвращает BuildVersionText.ToString()
```

<a id="sym-985089"></a>

## UE::Insights::FTraceViewModel::SetBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 66 · function

```
void UE::Insights::FTraceViewModel::SetBuildVersion(const FString & InBuildVersion)
```

AST · строки 66–66

```
66 Записывает в BuildVersionText значение FText::FromString(InBuildVersion)
```

<a id="sym-985090"></a>

## UE::Insights::FTraceViewModel::GetBuildBranchText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 68 · function

```
const FText & UE::Insights::FTraceViewModel::GetBuildBranchText() const
```

Границы Ctags · строки 68–68

```
68 Возвращает BranchText
```

<a id="sym-985091"></a>

## UE::Insights::FTraceViewModel::GetBuildBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 69 · function

```
const FString & UE::Insights::FTraceViewModel::GetBuildBranch() const
```

Возвращает результат BranchText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–69

```
69 Возвращает BranchText.ToString()
```

<a id="sym-985092"></a>

## UE::Insights::FTraceViewModel::SetBuildBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 70 · function

```
void UE::Insights::FTraceViewModel::SetBuildBranch(const FString & InBuildBranch)
```

AST · строки 70–70

```
70 Записывает в BranchText значение FText::FromString(InBuildBranch)
```

<a id="sym-985093"></a>

## UE::Insights::FTraceViewModel::GetChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 72 · function

```
uint32 UE::Insights::FTraceViewModel::GetChangelist() const
```

AST · строки 72–72

```
72 Возвращает Changelist
```

<a id="sym-985094"></a>

## UE::Insights::FTraceViewModel::SetChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 73 · function

```
void UE::Insights::FTraceViewModel::SetChangelist(uint32 InChangelist)
```

Выполняет присваивание Changelist из InChangelist. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в Changelist значение InChangelist
```

<a id="sym-985095"></a>

## UE::Insights::FTraceViewModel::GetEngineVersionText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 75 · function

```
const FText & UE::Insights::FTraceViewModel::GetEngineVersionText() const
```

Границы Ctags · строки 75–75

```
75 Возвращает EngineVersionText
```

<a id="sym-985096"></a>

## UE::Insights::FTraceViewModel::GetEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 76 · function

```
const FString & UE::Insights::FTraceViewModel::GetEngineVersion() const
```

Возвращает результат EngineVersionText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 76–76

```
76 Возвращает EngineVersionText.ToString()
```

<a id="sym-985097"></a>

## UE::Insights::FTraceViewModel::GetEngineVersionNumber

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 77 · function

```
uint64 UE::Insights::FTraceViewModel::GetEngineVersionNumber() const
```

AST · строки 77–77

```
77 Возвращает EngineVersionNumber
```

<a id="sym-985098"></a>

## UE::Insights::FTraceViewModel::SetEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 78 · prototype

```
void UE::Insights::FTraceViewModel::SetEngineVersion(const FString & InEngineVersion)
```

[Разбор связанной реализации](symbols-0986.md#sym-985055)

<a id="sym-985099"></a>

## UE::Insights::FTraceViewModel::GetCommandLineText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 80 · function

```
const FText & UE::Insights::FTraceViewModel::GetCommandLineText() const
```

Границы Ctags · строки 80–80

```
80 Возвращает CommandLineText
```

<a id="sym-985100"></a>

## UE::Insights::FTraceViewModel::GetCommandLine

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 81 · function

```
const FString & UE::Insights::FTraceViewModel::GetCommandLine() const
```

Возвращает результат CommandLineText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает CommandLineText.ToString()
```

<a id="sym-985101"></a>

## UE::Insights::FTraceViewModel::SetCommandLine

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 82 · prototype

```
void UE::Insights::FTraceViewModel::SetCommandLine(const FString & InCommandLine)
```

[Разбор связанной реализации](symbols-0986.md#sym-985057)

<a id="sym-985102"></a>

## UE::Insights::FTraceViewModel::GetVFSPathsText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 84 · function

```
const FText & UE::Insights::FTraceViewModel::GetVFSPathsText() const
```

Границы Ctags · строки 84–84

```
84 Возвращает VFSPathsText
```

<a id="sym-985103"></a>

## UE::Insights::FTraceViewModel::GetVFSPaths

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 85 · function

```
const FString & UE::Insights::FTraceViewModel::GetVFSPaths() const
```

Возвращает результат VFSPathsText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает VFSPathsText.ToString()
```

<a id="sym-985104"></a>

## UE::Insights::FTraceViewModel::SetVFSPaths

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 86 · prototype

```
void UE::Insights::FTraceViewModel::SetVFSPaths(const FString & InVFSPaths)
```

[Разбор связанной реализации](symbols-0986.md#sym-985058)

<a id="sym-985105"></a>

## UE::Insights::FTraceViewModel::IsLive

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 88 · function

```
bool UE::Insights::FTraceViewModel::IsLive() const
```

AST · строки 88–88

```
88 Возвращает bIsLive
```

<a id="sym-985106"></a>

## UE::Insights::FTraceViewModel::SetIsLive

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 89 · function

```
void UE::Insights::FTraceViewModel::SetIsLive(bool bOnOff)
```

Выполняет присваивание bIsLive из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в bIsLive значение bOnOff
```

<a id="sym-985107"></a>

## UE::Insights::FTraceViewModel::IsMetadataUpdated

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 91 · function

```
bool UE::Insights::FTraceViewModel::IsMetadataUpdated() const
```

AST · строки 91–91

```
91 Возвращает bIsMetadataUpdated
```

<a id="sym-985108"></a>

## UE::Insights::FTraceViewModel::SetIsMetadataUpdated

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 92 · function

```
void UE::Insights::FTraceViewModel::SetIsMetadataUpdated(bool bOnOff)
```

Выполняет присваивание bIsMetadataUpdated из bOnOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в bIsMetadataUpdated значение bOnOff
```

<a id="sym-985109"></a>

## UE::Insights::FTraceViewModel::IsRenaming

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 94 · function

```
bool UE::Insights::FTraceViewModel::IsRenaming() const
```

AST · строки 94–94

```
94 Возвращает bIsRenaming
```

<a id="sym-985110"></a>

## UE::Insights::FTraceViewModel::StartRenaming

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 95 · function

```
void UE::Insights::FTraceViewModel::StartRenaming()
```

Выполняет присваивание bIsRenaming из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в bIsRenaming значение true
```

<a id="sym-985111"></a>

## UE::Insights::FTraceViewModel::StopRenaming

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 96 · function

```
void UE::Insights::FTraceViewModel::StopRenaming()
```

Выполняет присваивание bIsRenaming из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–96

```
96 Записывает в bIsRenaming значение false
```

<a id="sym-985112"></a>

## UE::Insights::FTraceViewModel::GetRenameTextBox

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 97 · function

```
TSharedPtr<SEditableTextBox> UE::Insights::FTraceViewModel::GetRenameTextBox() const
```

Возвращает результат RenameTextBox.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает RenameTextBox.Pin()
```

<a id="sym-985113"></a>

## UE::Insights::FTraceViewModel::SetRenameTextBox

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 98 · function

```
void UE::Insights::FTraceViewModel::SetRenameTextBox(TWeakPtr<SEditableTextBox> InRenameTextBox)
```

Выполняет присваивание RenameTextBox из InRenameTextBox. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в RenameTextBox значение InRenameTextBox
```

<a id="sym-985114"></a>

## UE::Insights::FTraceViewModel::GetDirectoryColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 100 · function

```
const FSlateColor & UE::Insights::FTraceViewModel::GetDirectoryColor() const
```

Границы Ctags · строки 100–100

```
100 Возвращает DirectoryColor
```

<a id="sym-985115"></a>

## UE::Insights::FTraceViewModel::SetDirectoryColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 101 · function

```
void UE::Insights::FTraceViewModel::SetDirectoryColor(const FSlateColor & InColor)
```

Выполняет присваивание DirectoryColor из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в DirectoryColor значение InColor
```

<a id="sym-985116"></a>

## UE::Insights::FTraceViewModel::GetIpAddress

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 103 · function

```
const uint32 UE::Insights::FTraceViewModel::GetIpAddress() const
```

AST · строки 103–103

```
103 Возвращает IpAddress
```

<a id="sym-985117"></a>

## UE::Insights::FTraceViewModel::SetIpAddress

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 104 · function

```
void UE::Insights::FTraceViewModel::SetIpAddress(uint32 InIpAddress)
```

Выполняет присваивание IpAddress из InIpAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в IpAddress значение InIpAddress
```

<a id="sym-985118"></a>

## UE::Insights::FTraceViewModel::ConvertTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 106 · function

```
FDateTime UE::Insights::FTraceViewModel::ConvertTimestamp(uint64 InTimestamp)
```

AST · строки 106–109

```
108 Возвращает FDateTime(static_cast<int64>(InTimestamp))
```

<a id="sym-985119"></a>

## UE::Insights::FTraceViewModel::AnsiStringViewToText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/ViewModels/TraceViewModel.h, строка 111 · prototype

```
FText UE::Insights::FTraceViewModel::AnsiStringViewToText(const FAnsiStringView & AnsiStringView)
```

[Разбор связанной реализации](symbols-0986.md#sym-985054)

<a id="sym-985120"></a>

## UE::Insights::SConnectionWindow::SConnectionWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 43 · function

```
UE::Insights::SConnectionWindow::SConnectionWindow()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-985121"></a>

## UE::Insights::SConnectionWindow::~SConnectionWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 49 · function

```
UE::Insights::SConnectionWindow::~SConnectionWindow()
```

AST · строки 49–56

```
51 Если (ConnectTask && !ConnectTask->IsComplete())
53   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(ConnectTask)
54   Записывает в ConnectTask значение nullptr
```

<a id="sym-985122"></a>

## UE::Insights::SConnectionWindow::Construct

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 61 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::SConnectionWindow::Construct(const FArguments & InArgs,TSharedRef<UE::Trace::FStoreConnection> InTraceStoreConnection)
```

AST · строки 61–101

```
63 Записывает в TraceStoreConnection значение InTraceStoreConnection
65 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel)) ] ] // Overlay slot for the main window area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(3.0f, 3.0f) [ ConstructConnectPanel() ] ] ]
```

<a id="sym-985123"></a>

## UE::Insights::SConnectionWindow::ConstructConnectPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 107 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::SConnectionWindow::ConstructConnectPanel()
```

AST · строки 107–577

```
109 Объявляет — FText InitialChannelsExampleText = FText::FromString(FString::Printf(TEXT("default,counter,stats,file,loadtime,assetloadtime,task\ndefault=%s"), GInsightsDefaultChannelPreset));
111 Объявляет — TSharedRef<SWidget> Widget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Font.Large.Bold")) .Text(LOCTEXT("DirectTrace_Title", "Direct Trace")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 4.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DirectTrace_Subtitle", "Start Unreal Insights in \"listen for a Direct Trace stream\" mode...")) .IsEnabled(false) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("DirectTraceCmdLineParams_Text", "Direct Trace CmdLine Params")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .IsEnabled(false) .IsChecked(ECheckBoxState::Checked) [ SNew(STextBlock) .Text(LOCTEXT("ListenForDirectTrace_Text", "-ListenForDirectTrace")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .IsEnabled(false) .IsChecked(ECheckBoxState::Checked) [ SNew(STextBlock) .Text(LOCTEXT("DirectTracePort_Text", "-DirectTracePort=")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(DirectTracePortTextBox, SEditableTextBox) .MinDesiredWidth(60.0f) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .ToolTipText(LOCTEXT("DirectTracePort_Tooltip", "Port to be used by Unreal Insights to listen for a direct trace stream.")) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 8.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("MiscCmdLineParams_Text", "Misc CmdLine Params")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(AutoQuitCheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("AutoQuit_Text", "-AutoQuit")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(WaitForSymbolResolverCheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("WaitForSymbolResolver_Text", "-WaitForSymbolResolver")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(DisableFramerateThrottleCheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("DisableFramerateThrottle_Text", "-DisableFramerateThrottle")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(InsightsTestCheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("InsightsTest_Text", "-InsightsTest")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(NoUICheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("NoUI_Text", "-NoUI")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(DebugToolsCheckBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("DebugTools_Text", "-DebugTools")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 8.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("AdditionalCmdLineParams_Text", "Additional CmdLine Params")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(120.0f) [ SAssignNew(DirectTraceAdditionalParamsTextBox, SEditableTextBox) .RevertTextOnEscape(true) .SelectAllTextWhenFocused(true) .ToolTipText(LOCTEXT("DirectTraceAdditionalParams_Tooltip", "Additional command line parameter for launching Unreal Insights (Direct Trace mode).")) .MinDesiredWidth(40.0f) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .Text(LOCTEXT("StartUnrealInsights", "Start Unreal Insights")) .ToolTipText(LOCTEXT("StartUnrealInsights_ToolTip", "Start Unreal Insights in \"listen for a Direct Trace stream\" mode.")) .OnClicked(this, &SConnectionWindow::StartUnrealInsightsDirectTrace_OnClicked) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(SSeparator) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("Font.Large.Bold")) .Text(LOCTEXT("Connection_Title", "Connection")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 4.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Connection_Subtitle", "Late connect the trace source (game client, server, editor or other UE program) with the trace recorder/processor (the destination of trace data)...")) .IsEnabled(false) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 8.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TraceSource_Text", "Trace Source")) .ToolTipText(LOCTEXT("TraceSource_ToolTip", "Source of the trace stream (i.e. the trace emitter)\n\nThe IP address of the machine/console running the editor, game client/server or any UE application having trace enabled.")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(120.0f) [ SAssignNew(RunningInstanceAddressTextBox, SEditableTextBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 12.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("TraceDestination_Text", "Trace Destination")) .ToolTipText(LOCTEXT("TraceDestination_ToolTip", "Destination of the trace stream (i.e. the trace recorder/processor)\n\nThe IP address of the machine running UnrealTraceServer or\nthe IP address of the machine running Unreal Insights in Direct Trace mode.")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(120.0f) [ SAssignNew(TraceRecorderAddressTextBox, SEditableTextBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 8.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(200.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(LOCTEXT("InitialChannelsText", "Initial Channels")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(120.0f) [ SAssignNew(ChannelsTextBox, SEditableTextBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(220.0f, 4.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("InitialChannelsNoteText", "Comma-separated list of channels/presets to enable when connected.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(220.0f, 2.0f, 12.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) .Padding(FMargin(0.0f, 4.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("InitialChannelsExamplesTitle", "Examples")) ] + SHorizontalBox::Slot() .Padding(6.0f, 0.0f, 0.0f, 0.0f) [ SNew(SEditableTextBox) .IsReadOnly(true) .Text(InitialChannelsExampleText) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(220.0f, 2.0f, 12.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("InitialChannelsNote2Text", "Some channels/presets (like \"memory\") cannot be enabled on late connections.")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(12.0f, 8.0f, 12.0f, 12.0f) [ SNew(SBox) .HAlign(HAlign_Right) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .Text(LOCTEXT("Connect", "Connect")) .ToolTipText(LOCTEXT("ConnectToolTip", "Late connect the trace source (game client, server, editor or other UE program)\nwith the trace recorder/processor (the destination of trace data).")) .OnClicked(this, &SConnectionWindow::Connect_OnClicked) .IsEnabled_Lambda([this]() { return !bIsConnecting; }) ] ] // Notification area overlay + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(NotificationList, SNotificationList) ];
536 Вызывает DirectTracePortTextBox->SetText(FText::FromString(TEXT("1986")))
538 Объявляет — const FText LocalHost = FText::FromString(TEXT("127.0.0.1"));
540 Если (TraceStoreConnection->IsLocalHost())
542   Объявляет — TSharedPtr<FInternetAddr> RecorderAddr;
543   Если (ISocketSubsystem* Sockets = ISocketSubsystem::Get())
545     Объявляет — bool bCanBindAll = false;
546     Записывает в RecorderAddr значение Sockets->GetLocalHostAddr(*GLog, bCanBindAll)
548   Если (RecorderAddr.IsValid())
550     Объявляет — const FString RecorderAddrStr = RecorderAddr->ToString(false);
551     Вызывает TraceRecorderAddressTextBox->SetText(FText::FromString(RecorderAddrStr))
553   Иначе
555     Вызывает TraceRecorderAddressTextBox->SetText(LocalHost)
558 Иначе
560   Объявляет — uint32 StoreAddress = 0;
561   Объявляет — uint32 StorePort = 0;
562   Если (TraceStoreConnection->GetStoreAddressAndPort(StoreAddress, StorePort))
564     Объявляет — const FString RecorderAddrStr = FString::Printf(TEXT("%u.%u.%u.%u"), (StoreAddress >> 24) & 0xFF, (StoreAddress >> 16) & 0xFF, (StoreAddress >> 8) & 0xFF, StoreAddress & 0xFF);
565     Вызывает TraceRecorderAddressTextBox->SetText(FText::FromString(RecorderAddrStr))
567   Иначе
569     Вызывает TraceRecorderAddressTextBox->SetText(FText::FromString(TraceStoreConnection->GetLastStoreHost()))
573 Вызывает RunningInstanceAddressTextBox->SetText(LocalHost)
574 Вызывает ChannelsTextBox->SetText(FText::FromStringView(TEXT("default")))
576 Возвращает Widget
```

<a id="sym-985124"></a>

## UE::Insights::SConnectionWindow::ConstructConnectPanel::__anon9a2be2350102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 521 · function

```
UE::Insights::SConnectionWindow::ConstructConnectPanel::__anon9a2be2350102()
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [this]
521 Возвращает !bIsConnecting
```

<a id="sym-985125"></a>

## UE::Insights::SConnectionWindow::StartUnrealInsightsDirectTrace_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 582 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply UE::Insights::SConnectionWindow::StartUnrealInsightsDirectTrace_OnClicked()
```

AST · строки 582–629

```
584 Если (!DirectTracePortTextBox.IsValid())
586   Возвращает FReply::Handled()
589 Объявляет — const uint32 Port = FCString::Atoi(*DirectTracePortTextBox->GetText().ToString());
591 Объявляет — FString CmdLine = FString::Printf(TEXT("-ListenForDirectTrace -DirectTracePort=%u"), Port);
593 Если (AutoQuitCheckBox->IsChecked())
595   Вызывает CmdLine.Append(TEXT(" -AutoQuit"))
597 Если (WaitForSymbolResolverCheckBox->IsChecked())
599   Вызывает CmdLine.Append(TEXT(" -WaitForSymbolResolver"))
601 Если (DisableFramerateThrottleCheckBox->IsChecked())
603   Вызывает CmdLine.Append(TEXT(" -DisableFramerateThrottle"))
604 Операция — ;
605 Если (InsightsTestCheckBox->IsChecked())
607   Вызывает CmdLine.Append(TEXT(" -InsightsTest"))
609 Если (NoUICheckBox->IsChecked())
611   Вызывает CmdLine.Append(TEXT(" -NoUI"))
613 Если (DebugToolsCheckBox->IsChecked())
615   Вызывает CmdLine.Append(TEXT(" -DebugTools"))
618 Объявляет — FText AdditionalParams = DirectTraceAdditionalParamsTextBox->GetText();
619 Если (!AdditionalParams.IsEmpty())
621   Вызывает CmdLine.Append(TEXT(" "))
622   Вызывает CmdLine.Append(AdditionalParams.ToString())
625 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Start analysis (in separate process) for a direct trace (listen on port %u)", Port)
626 Вызывает FMiscUtils::OpenUnrealInsights(*CmdLine)
628 Возвращает FReply::Handled()
```

<a id="sym-985126"></a>

## UE::Insights::SConnectionWindow::Connect_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 633 · function

```
FReply UE::Insights::SConnectionWindow::Connect_OnClicked()
```

AST · строки 633–730

```
635 Объявляет — FText TraceRecorderAddressText = TraceRecorderAddressTextBox->GetText();
636 Если (TraceRecorderAddressText.IsEmptyOrWhitespace())
639   Возвращает FReply::Handled()
641 Объявляет — const FString& TraceRecorderAddressStr = TraceRecorderAddressText.ToString();
643 Объявляет — FText RunningInstanceAddressText = RunningInstanceAddressTextBox->GetText();
644 Если (RunningInstanceAddressText.IsEmptyOrWhitespace())
647   Возвращает FReply::Handled()
649 Объявляет — const FString& RunningInstanceAddressStr = RunningInstanceAddressText.ToString();
651 Объявляет — FGraphEventArray Prerequisites;
652 Объявляет — FGraphEventArray* PrerequisitesPtr = nullptr;
653 Если (ConnectTask.IsValid())
655   Вызывает Prerequisites.Add(ConnectTask)
656   Записывает в PrerequisitesPtr значение &Prerequisites
659 Объявляет — const FString ChannelsExpandedStr = ChannelsTextBox->GetText().ToString().Replace(TEXT("default"), GInsightsDefaultChannelPreset);
661 Объявляет — FGraphEventRef PreConnectTask = FFunctionGraphTask::CreateAndDispatchWhenReady( [this, TraceRecorderAddressStr, RunningInstanceAddressStr, ChannelsExpandedStr] { bIsConnecting = true; UE_LOGF(LogInsightsFrontend, Log, "[Connection] Try connecting to \"%ls\"...", *RunningInstanceAddressStr); UE::Trace::FControlClient ControlClient; FString IPStr, PortStr; RunningInstanceAddressStr.Split(TEXT(":"), &IPStr, &PortStr); uint16 Port = 1985; if (!PortStr.IsEmpty()) { Port = uint16(FCString::Atoi(*PortStr)); } else { IPStr = RunningInstanceAddressStr; } if (ControlClient.Connect(*IPStr, Port)) { UE_LOGF(LogInsightsFrontend, Log, "[Connection] SendSendTo(\"%ls\")...", *TraceRecorderAddressStr); ControlClient.SendSendTo(*TraceRecorderAddressStr); UE_LOGF(LogInsightsFrontend, Log, "[Connection] ToggleChannel(\"%ls\")...", *ChannelsExpandedStr); ControlClient.SendToggleChannel(*ChannelsExpandedStr, true); bIsConnectedSuccessfully = true; } else { bIsConnectedSuccessfully = false; } }, TStatId{}, PrerequisitesPtr, ENamedThreads::AnyBackgroundThreadNormalTask);
695 Записывает в ConnectTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( [this, RunningInstanceAddressStr] { if (bIsConnectedSuccessfully) { UE_LOGF(LogInsightsFrontend, Log, "[Connection] Successfully connected."); FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ConnectSuccess", "Successfully connected to \"{0}\"!"), FText::FromString(RunningInstanceAddressStr))); NotificationInfo.bFireAndForget = false; NotificationInfo.bUseLargeFont = false; NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.ExpireDuration = 10.0f; TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo); NotificationItem->SetCompletionState(SNotificationItem::CS_Success); NotificationItem->ExpireAndFadeout(); } else { UE_LOGF(LogInsightsFrontend, Warning, "[Connection] Failed to connect to \"%ls\"!", *RunningInstanceAddressStr); FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ConnectFailed", "Failed to connect to \"{0}\"!"), FText::FromString(RunningInstanceAddressStr))); NotificationInfo.bFireAndForget = false; NotificationInfo.bUseLargeFont = false; NotificationInfo.bUseSuccessFailIcons = true; NotificationInfo.ExpireDuration = 10.0f; TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo); NotificationItem->SetCompletionState(SNotificationItem::CS_Fail); NotificationItem->ExpireAndFadeout(); } bIsConnecting = false; }, TStatId{}, PreConnectTask, ENamedThreads::GameThread)
729 Возвращает FReply::Handled()
```

<a id="sym-985127"></a>

## UE::Insights::SConnectionWindow::Connect_OnClicked::__anon9a2be2350202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 663 · function

```
UE::Insights::SConnectionWindow::Connect_OnClicked::__anon9a2be2350202
```

Лямбда AST · строки 663–692

```
662 Захват лямбды — [this, TraceRecorderAddressStr, RunningInstanceAddressStr, ChannelsExpandedStr]
664 Записывает в bIsConnecting значение true
666 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[Connection] Try connecting to \"%ls\"...", *RunningInstanceAddressStr)
668 Объявляет — UE::Trace::FControlClient ControlClient;
669 Объявляет — FString IPStr, PortStr;
670 Вызывает RunningInstanceAddressStr.Split(TEXT(":"), &IPStr, &PortStr)
671 Объявляет — uint16 Port = 1985;
672 Если (!PortStr.IsEmpty())
674   Записывает в Port значение uint16(FCString::Atoi(*PortStr))
676 Иначе
678   Записывает в IPStr значение RunningInstanceAddressStr
680 Если (ControlClient.Connect(*IPStr, Port))
682   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[Connection] SendSendTo(\"%ls\")...", *TraceRecorderAddressStr)
683   Вызывает ControlClient.SendSendTo(*TraceRecorderAddressStr)
684   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[Connection] ToggleChannel(\"%ls\")...", *ChannelsExpandedStr)
685   Вызывает ControlClient.SendToggleChannel(*ChannelsExpandedStr, true)
686   Записывает в bIsConnectedSuccessfully значение true
688 Иначе
690   Записывает в bIsConnectedSuccessfully значение false
```

<a id="sym-985128"></a>

## UE::Insights::SConnectionWindow::Connect_OnClicked::__anon9a2be2350302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.cpp, строка 697 · function

```
UE::Insights::SConnectionWindow::Connect_OnClicked::__anon9a2be2350302
```

Лямбда AST · строки 697–726

```
696 Захват лямбды — [this, RunningInstanceAddressStr]
698 Если (bIsConnectedSuccessfully)
700   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[Connection] Successfully connected.")
702   Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ConnectSuccess", "Successfully connected to \"{0}\"!"), FText::FromString(RunningInstanceAddressStr)));
703   Записывает в NotificationInfo.bFireAndForget значение false
704   Записывает в NotificationInfo.bUseLargeFont значение false
705   Записывает в NotificationInfo.bUseSuccessFailIcons значение true
706   Записывает в NotificationInfo.ExpireDuration значение 10.0f
707   Объявляет — TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo);
708   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
709   Вызывает NotificationItem->ExpireAndFadeout()
711 Иначе
713   Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[Connection] Failed to connect to \"%ls\"!", *RunningInstanceAddressStr)
715   Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("ConnectFailed", "Failed to connect to \"{0}\"!"), FText::FromString(RunningInstanceAddressStr)));
716   Записывает в NotificationInfo.bFireAndForget значение false
717   Записывает в NotificationInfo.bUseLargeFont значение false
718   Записывает в NotificationInfo.bUseSuccessFailIcons значение true
719   Записывает в NotificationInfo.ExpireDuration значение 10.0f
720   Объявляет — TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo);
721   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
722   Вызывает NotificationItem->ExpireAndFadeout()
725 Записывает в bIsConnecting значение false
```

<a id="sym-985129"></a>

## UE::Insights::SConnectionWindow::SConnectionWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 31 · prototype

```
UE::Insights::SConnectionWindow::SConnectionWindow()
```

[Разбор связанной реализации](symbols-0986.md#sym-985120)

<a id="sym-985130"></a>

## UE::Insights::SConnectionWindow::~SConnectionWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 32 · prototype

```
UE::Insights::SConnectionWindow::~SConnectionWindow()
```

[Разбор связанной реализации](symbols-0986.md#sym-985121)

<a id="sym-985131"></a>

## UE::Insights::SConnectionWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 34 · function

```
UE::Insights::SConnectionWindow::SLATE_BEGIN_ARGS(SConnectionWindow)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-985132"></a>

## UE::Insights::SConnectionWindow::SLATE_END_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 35 · prototype

```
UE::Insights::SConnectionWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-985133"></a>

## UE::Insights::SConnectionWindow::ConstructConnectPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::Insights::SConnectionWindow::ConstructConnectPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-985134"></a>

## UE::Insights::SConnectionWindow::StartUnrealInsightsDirectTrace_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 42 · prototype

```
FReply UE::Insights::SConnectionWindow::StartUnrealInsightsDirectTrace_OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-985135"></a>

## UE::Insights::SConnectionWindow::Connect_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/SConnectionWindow.h, строка 43 · prototype

```
FReply UE::Insights::SConnectionWindow::Connect_OnClicked()
```

[Разбор связанной реализации](symbols-0986.md#sym-985126)

<a id="sym-985136"></a>

## UE::Insights::STraceDirectoryItem::Construct

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 36 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STraceDirectoryItem::Construct(const FArguments & InArgs,TSharedPtr<FTraceDirectoryModel> InModel,STraceStoreWindow * InWindow)
```

AST · строки 36–80

```
38 Записывает в Model значение InModel
39 Записывает в Window значение InWindow
41 Операция — ChildSlot [ SNew(SBorder) .Padding(2.0f, 1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f, 2.0f) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBox) .HeightOverride(16.0f) .WidthOverride(16.0f) [ SNew(SImage) .Image(FInsightsFrontendStyle::Get().GetBrush("Icons.UTraceStack")) .ColorAndOpacity(GetColor()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 2.0f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(Model->Path)) ] + SHorizontalBox::Slot() .Padding(4.0f, 2.0f) .AutoWidth() [ ConstructOperations() ] ] ]
```

<a id="sym-985137"></a>

## UE::Insights::STraceDirectoryItem::GetColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 85 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FSlateColor UE::Insights::STraceDirectoryItem::GetColor() const
```

AST · строки 85–92

```
87 Если (Model && Model->Color != NAME_None)
89   Возвращает FAppStyle::Get().GetSlateColor(Model->Color)
91 Возвращает FSlateColor::UseForeground()
```

<a id="sym-985138"></a>

## UE::Insights::STraceDirectoryItem::ConstructOperations

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 97 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceDirectoryItem::ConstructOperations()
```

AST · строки 97–159

```
99 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
101 Если (Model && EnumHasAllFlags(Model->Operations, ETraceDirOperations::ModifyStore))
103   Операция — Box->AddSlot() .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText_Raw(this, &STraceDirectoryItem::ModifyStoreTooltip) .OnClicked_Raw(this, &STraceDirectoryItem::OnModifyStore) .IsEnabled_Raw(this, &STraceDirectoryItem::CanModifyStore) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
118 Если (Model && EnumHasAllFlags(Model->Operations, ETraceDirOperations::Delete))
120   Операция — Box->AddSlot() .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("WatchDirsRemoveTooltip", "Removes the monitored directory. Files will not be deleted.")) .OnClicked_Raw(this, &STraceDirectoryItem::OnDelete) .IsEnabled_Raw(this, &STraceDirectoryItem::CanDelete) [ SNew(SImage) .Image(FInsightsFrontendStyle::Get().GetBrush("Icons.RemoveWatchDir")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
135 Если (Model && EnumHasAllFlags(Model->Operations, ETraceDirOperations::Explore))
138   Объявляет — bool bIsWatchDir = (Model && EnumHasAllFlags(Model->Operations, ETraceDirOperations::Delete));
140   Операция — Box->AddSlot() .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(bIsWatchDir ? LOCTEXT("ExploreWatchDirButtonToolTip", "Explores the monitored directory.") : LOCTEXT("ExploreTraceStoreDirButtonToolTip", "Explores the Trace Store Directory.")) .OnClicked_Raw(this, &STraceDirectoryItem::OnExplore) .IsEnabled_Raw(this, &STraceDirectoryItem::CanExplore) [ SNew(SImage) .Image(FInsightsCoreStyle::Get().GetBrush("Icons.FolderExplore")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
158 Возвращает Box
```

<a id="sym-985139"></a>

## UE::Insights::STraceDirectoryItem::CanExplore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 164 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool UE::Insights::STraceDirectoryItem::CanExplore() const
```

AST · строки 164–167

```
166 Возвращает Window && Window->GetTraceStoreConnection().CanChangeStoreSettings()
```

<a id="sym-985140"></a>

## UE::Insights::STraceDirectoryItem::OnExplore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 171 · function

```
FReply UE::Insights::STraceDirectoryItem::OnExplore()
```

AST · строки 171–180

```
173 Вызывает FSlateApplication::Get().CloseToolTip()
174 Если (Model)
176   Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(Model->Path));
177   Вызывает FPlatformProcess::ExploreFolder(*FullPath)
179 Возвращает FReply::Handled()
```

<a id="sym-985141"></a>

## UE::Insights::STraceDirectoryItem::CanDelete

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 184 · function

```
bool UE::Insights::STraceDirectoryItem::CanDelete() const
```

AST · строки 184–187

```
186 Возвращает Window && Window->GetTraceStoreConnection().CanChangeStoreSettings()
```

<a id="sym-985142"></a>

## UE::Insights::STraceDirectoryItem::OnDelete

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 191 · function

```
FReply UE::Insights::STraceDirectoryItem::OnDelete()
```

AST · строки 191–224

```
193 Вызывает FSlateApplication::Get().CloseToolTip()
196 Если (bInOperation)
198   Возвращает FReply::Handled()
201 Объявляет — TGuardValue<bool> OperationGuard(bInOperation, true);
203 Если (Model)
205   Объявляет — EDialogResponse Response = FMessageDialogUtils::ShowChoiceDialog(LOCTEXT("MonitoredDirRemoveConfirmTitle", "Confirm removing monitored directory"), FText::Format( LOCTEXT("MonitoredDirRemoveConfirmFmt", "This will remove \"{0}\" from monitored directories.\n\nConfirm removing monitored directory?"), FText::FromString(Model->Path)));
209   Если (Response == EDialogResponse::OK)
211     Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Removing monitored directory: \"%ls\"...", *Model->Path)
213     Объявляет — UE::Trace::FStoreClient* StoreClient = Window->GetTraceStoreConnection().GetStoreClient();
214     Если (!StoreClient || !StoreClient->SetStoreDirectories(nullptr, {}, { *Model->Path }))
217       Объявляет — FName LogListingName(TEXT("UnrealInsights"));
218       Вызывает FMessageLog(LogListingName).Error(LOCTEXT("StoreCommunicationFail", "Failed to change settings on the store service."))
223 Возвращает FReply::Handled()
```

<a id="sym-985143"></a>

## UE::Insights::STraceDirectoryItem::CanModifyStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 228 · function

```
bool UE::Insights::STraceDirectoryItem::CanModifyStore() const
```

AST · строки 228–233

```
230 Возвращает Window && !Window->HasAnyLiveTrace() && Window->GetTraceStoreConnection().CanChangeStoreSettings()
```

<a id="sym-985144"></a>

## UE::Insights::STraceDirectoryItem::OnModifyStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 237 · function

```
FReply UE::Insights::STraceDirectoryItem::OnModifyStore()
```

AST · строки 237–288

```
239 Вызывает FSlateApplication::Get().CloseToolTip()
242 Если (bInOperation)
244   Возвращает FReply::Handled()
246 Объявляет — TGuardValue<bool> OperationGuard(bInOperation, true);
248 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
250   Объявляет — const FString Title = LOCTEXT("SetTraceStoreDirectory_DialogTitle", "Set Trace Store Directory").ToString();
252   Объявляет — FString CurrentStoreDirectory = Window->GetStoreDirectory();
253   Объявляет — FString SelectedDirectory;
254   Объявляет — const bool bHasSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, CurrentStoreDirectory, SelectedDirectory);
260   Объявляет — const bool bIsWatchDir = Window->WatchDirectoriesModel.FindByPredicate([&](const auto& Directory) { return FPathViews::Equals(SelectedDirectory, Directory->Path); }) != nullptr;
261   Объявляет — const bool bIsCurrentStoreDir = FPathViews::Equals(SelectedDirectory, CurrentStoreDirectory);
263   Если (bHasSelected && !bIsCurrentStoreDir)
265     Вызывает FPaths::MakePlatformFilename(SelectedDirectory)
266     Вызывает FPaths::MakePlatformFilename(CurrentStoreDirectory)
267     Объявляет — const TArray<FString> AddWatchDirs = { CurrentStoreDirectory };
268     Объявляет — TArray<FString> RemoveWatchDirs;
269     Если (bIsWatchDir)
273       Вызывает RemoveWatchDirs.Emplace(SelectedDirectory)
276     Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Changing store directory: \"%ls\"...", *SelectedDirectory)
278     Объявляет — UE::Trace::FStoreClient* StoreClient = Window->GetTraceStoreConnection().GetStoreClient();
279     Если (!StoreClient || !StoreClient->SetStoreDirectories(*SelectedDirectory, AddWatchDirs, RemoveWatchDirs))
282       Объявляет — FName LogListingName(TEXT("UnrealInsights"));
283       Вызывает FMessageLog(LogListingName).Error(LOCTEXT("StoreCommunicationFail", "Failed to change settings on the store service."))
287 Возвращает FReply::Handled()
```

<a id="sym-985145"></a>

## UE::Insights::STraceDirectoryItem::OnModifyStore::__anonf56affc00102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 260 · function

```
UE::Insights::STraceDirectoryItem::OnModifyStore::__anonf56affc00102(const auto& Directory)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — [&]
260 Возвращает FPathViews::Equals(SelectedDirectory, Directory->Path)
```

<a id="sym-985146"></a>

## UE::Insights::STraceDirectoryItem::ModifyStoreTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.cpp, строка 292 · function

```
FText UE::Insights::STraceDirectoryItem::ModifyStoreTooltip() const
```

AST · строки 292–297

```
294 Возвращает CanModifyStore() ? LOCTEXT("SetTraceStoreDirButtonToolTip", "Sets the Trace Store Directory.") : LOCTEXT("SetTraceStoreDirButtonTooltipInactive", "Sets the Trace Store Directory.\nNot available while live trace sessions are running.")
```

<a id="sym-985147"></a>

## UE::Insights::ENUM_CLASS_FLAGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 29 · prototype

```
UE::Insights::ENUM_CLASS_FLAGS(ETraceDirOperations)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-985148"></a>

## UE::Insights::FTraceDirectoryModel::FTraceDirectoryModel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 36 · function

```
UE::Insights::FTraceDirectoryModel::FTraceDirectoryModel(FString && InPath,const FName & InColor,ETraceDirOperations InOperations)
```

AST · строки 36–37

```
37 Инициализирует — : Path(MoveTemp(InPath)), Color(InColor), Operations(InOperations)
37 Пустое тело функции.
```

<a id="sym-985149"></a>

## UE::Insights::STraceDirectoryItem::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 52 · function

```
UE::Insights::STraceDirectoryItem::SLATE_BEGIN_ARGS(STraceDirectoryItem)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-985150"></a>

## UE::Insights::STraceDirectoryItem::SLATE_END_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 53 · prototype

```
UE::Insights::STraceDirectoryItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-985151"></a>

## UE::Insights::STraceDirectoryItem::ConstructOperations

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 58 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceDirectoryItem::ConstructOperations()
```

Реализация для этой записи пока не установлена.

<a id="sym-985152"></a>

## UE::Insights::STraceDirectoryItem::GetColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 60 · prototype

```
FSlateColor UE::Insights::STraceDirectoryItem::GetColor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-985153"></a>

## UE::Insights::STraceDirectoryItem::CanModifyStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 62 · prototype

```
bool UE::Insights::STraceDirectoryItem::CanModifyStore() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985143)

<a id="sym-985154"></a>

## UE::Insights::STraceDirectoryItem::OnModifyStore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 63 · prototype

```
FReply UE::Insights::STraceDirectoryItem::OnModifyStore()
```

[Разбор связанной реализации](symbols-0986.md#sym-985144)

<a id="sym-985155"></a>

## UE::Insights::STraceDirectoryItem::ModifyStoreTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 64 · prototype

```
FText UE::Insights::STraceDirectoryItem::ModifyStoreTooltip() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985146)

<a id="sym-985156"></a>

## UE::Insights::STraceDirectoryItem::CanExplore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 66 · prototype

```
bool UE::Insights::STraceDirectoryItem::CanExplore() const
```

Реализация для этой записи пока не установлена.

<a id="sym-985157"></a>

## UE::Insights::STraceDirectoryItem::OnExplore

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 67 · prototype

```
FReply UE::Insights::STraceDirectoryItem::OnExplore()
```

[Разбор связанной реализации](symbols-0986.md#sym-985140)

<a id="sym-985158"></a>

## UE::Insights::STraceDirectoryItem::CanDelete

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 69 · prototype

```
bool UE::Insights::STraceDirectoryItem::CanDelete() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985141)

<a id="sym-985159"></a>

## UE::Insights::STraceDirectoryItem::OnDelete

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceDirectoryItem.h, строка 70 · prototype

```
FReply UE::Insights::STraceDirectoryItem::OnDelete()
```

[Разбор связанной реализации](symbols-0986.md#sym-985142)

<a id="sym-985160"></a>

## UE::Insights::STraceListRow::Construct

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 44 · function

```
void UE::Insights::STraceListRow::Construct(const FArguments & InArgs,TSharedPtr<FTraceViewModel> InTrace,TSharedRef<STraceStoreWindow> InParentWidget,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 44–50

```
46 Записывает в WeakTrace значение InTrace.ToWeakPtr()
47 Записывает в WeakParentWidget значение InParentWidget.ToWeakPtr()
49 Вызывает SMultiColumnTableRow<TSharedPtr<FTraceViewModel>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-985161"></a>

## UE::Insights::STraceListRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 55 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 55–235

```
57 Если (ColumnName == FTraceListColumns::Name)
59   Объявляет — TSharedPtr<SEditableTextBox> RenameTextBox;
61   Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) .Padding(FMargin(2.0f)) [ SNew(SImage) .Image(FInsightsFrontendStyle::Get().GetBrush("Icons.UTrace")) .ColorAndOpacity(this, &STraceListRow::GetColorForPath) ] ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .AutoWidth() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(STextBlock) .Visibility_Lambda([this]() { return IsRenaming() ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(this, &STraceListRow::GetTraceName) .ColorAndOpacity(this, &STraceListRow::GetTraceTextColor) .HighlightText(this, &STraceListRow::GetTraceNameHighlightText) .HighlightColor(FLinearColor(0.75f, 0.75f, 0.75f, 1.0f)) //.HighlightShape(FInsightsCoreStyle::Get().GetBrush("DarkGreenBrush")) .ToolTip(STraceListRow::GetTraceTooltip()) .AddMetaData(FDriverMetaData::Id("TraceList")) ] + SOverlay::Slot() [ SAssignNew(RenameTextBox, SEditableTextBox) .Padding(0.0f) .Visibility_Lambda([this]() { return IsRenaming() ? EVisibility::Visible : EVisibility::Collapsed; }) .Text(this, &STraceListRow::GetTraceName) .RevertTextOnEscape(true) .ClearKeyboardFocusOnCommit(true) .OnTextCommitted(this, &STraceListRow::RenameTextBox_OnValueCommitted) .ToolTip(STraceListRow::GetTraceTooltip()) ] ];
108   Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
109   Если (TracePin.IsValid())
113     Вызывает TracePin->SetRenameTextBox(RenameTextBox.ToWeakPtr())
116   Возвращает Widget
118 Иначе
118   Если (ColumnName == FTraceListColumns::Uri)
120     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceUri) .ToolTip(STraceListRow::GetTraceTooltip()) ]
128   Иначе
128     Если (ColumnName == FTraceListColumns::Platform)
130       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTracePlatform) .ToolTip(STraceListRow::GetTraceTooltip()) ]
138     Иначе
138       Если (ColumnName == FTraceListColumns::AppName)
140         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceAppName) .ToolTip(STraceListRow::GetTraceTooltip()) ]
148       Иначе
148         Если (ColumnName == FTraceListColumns::BuildConfig)
150           Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceBuildConfiguration) .ToolTip(STraceListRow::GetTraceTooltip()) ]
158         Иначе
158           Если (ColumnName == FTraceListColumns::BuildTarget)
160             Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceBuildTarget) .ToolTip(STraceListRow::GetTraceTooltip()) ]
168           Иначе
168             Если (ColumnName == FTraceListColumns::BuildVersion)
170               Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceBuildVersion) .ToolTip(STraceListRow::GetTraceTooltip()) ]
178             Иначе
178               Если (ColumnName == FTraceListColumns::BuildBranch)
180                 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceBranch) .ToolTip(STraceListRow::GetTraceTooltip()) ]
188               Иначе
188                 Если (ColumnName == FTraceListColumns::Changelist)
190                   Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceChangelist) .ToolTip(STraceListRow::GetTraceTooltip()) ]
198                 Иначе
198                   Если (ColumnName == FTraceListColumns::EngineVersion)
200                     Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceEngineVersion) .ToolTip(STraceListRow::GetTraceTooltip()) ]
208                   Иначе
208                     Если (ColumnName == FTraceListColumns::Size)
210                       Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceSize) .ColorAndOpacity(this, &STraceListRow::GetColorBySize) .ToolTip(STraceListRow::GetTraceTooltip()) ]
219                     Иначе
219                       Если (ColumnName == FTraceListColumns::Status)
221                         Возвращает SNew(SBox) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceStatus) .ToolTip(STraceListRow::GetTraceTooltip()) .AddMetaData(FDriverMetaData::Id("TraceStatusColumnList")) .ColorAndOpacity(FStyleColors::AccentRed) ]
231                       Иначе
233                         Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-985162"></a>

## UE::Insights::STraceListRow::GenerateWidgetForColumn::__anon72c71c100102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 85 · function

```
UE::Insights::STraceListRow::GenerateWidgetForColumn::__anon72c71c100102()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this]
85 Возвращает IsRenaming() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-985163"></a>

## UE::Insights::STraceListRow::GenerateWidgetForColumn::__anon72c71c100202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 99 · function

```
UE::Insights::STraceListRow::GenerateWidgetForColumn::__anon72c71c100202()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает IsRenaming() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-985164"></a>

## UE::Insights::STraceListRow::IsRenaming

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 240 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool UE::Insights::STraceListRow::IsRenaming() const
```

AST · строки 240–248

```
242 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
243 Если (TracePin.IsValid())
245   Возвращает TracePin->IsRenaming()
247 Возвращает false
```

<a id="sym-985165"></a>

## UE::Insights::STraceListRow::RenameTextBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 252 · function

```
void UE::Insights::STraceListRow::RenameTextBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 252–263

```
254 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
255 Если (TracePin.IsValid())
257   Если (InCommitType != ETextCommit::OnCleared)
259     Вызывает Rename(*TracePin, InText)
261   Вызывает TracePin->StopRenaming()
```

<a id="sym-985166"></a>

## UE::Insights::STraceListRow::Rename

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 267 · function

```
void UE::Insights::STraceListRow::Rename(FTraceViewModel & Trace,const FText & InText)
```

AST · строки 267–373

```
269 Объявляет — TSharedPtr<STraceStoreWindow> TraceStoreWindow = WeakParentWidget.Pin();
270 Если (!TraceStoreWindow.IsValid())
272   Завершает вызов без значения
275 Объявляет — const FString TraceName = Trace.GetName();
276 Объявляет — const FString NewTraceName = InText.ToString().TrimStartAndEnd();
278 Если (NewTraceName == TraceName || NewTraceName.IsEmpty())
280   Завершает вызов без значения
283 Если (Trace.IsLive())
285   Объявляет — FText Message = LOCTEXT("RenameLive", "Cannot rename a live session!");
286   Вызывает TraceStoreWindow->ShowFailMessage(Message)
287   Завершает вызов без значения
290 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Renaming \"%ls\" to \"%ls\"...", *TraceName, *NewTraceName)
292 Объявляет — const FString TraceFile = Trace.GetUri();
293 Объявляет — const FString NewTraceFile = FPaths::Combine(FPaths::GetPath(TraceFile), NewTraceName + TEXT(".utrace"));
295 Объявляет — FText Reason;
296 Объявляет — bool bHasReservedCharacters = false;
297 Цикл — for (const TCHAR* P = *NewTraceName; *P; ++P)
299   Если (*P == TEXT('/') || *P == TEXT('\\'))
301     Записывает в bHasReservedCharacters значение true
302     Записывает в Reason значение LOCTEXT("RenameReservedCharacters", "Name may not contain / or \\ characters.")
303     Выходит из ближайшего цикла или switch — break;
306 Если (bHasReservedCharacters || !FPaths::ValidatePath(NewTraceFile, &Reason))
308   Объявляет — FText Message = FText::Format(LOCTEXT("RenameFailFmt3", "Failed to rename \"{0}\" to \"{1}\"!\n{2}"), Trace.GetNameText(), FText::FromString(NewTraceName), Reason);
309   Вызывает TraceStoreWindow->ShowFailMessage(Message)
310   Завершает вызов без значения
313 Если (FPaths::FileExists(NewTraceFile))
315   Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to rename \"%ls\" to \"%ls\"! File already exists.", *TraceName, *NewTraceName)
317   Объявляет — FText Message = FText::Format(LOCTEXT("RenameFailFmt1", "Failed to rename \"{0}\" to \"{1}\"!\nFile already exists."), Trace.GetNameText(), FText::FromString(NewTraceName));
318   Вызывает TraceStoreWindow->ShowFailMessage(Message)
319   Завершает вызов без значения
322 Если (!FPaths::FileExists(TraceFile) || !IFileManager::Get().Move(*NewTraceFile, *TraceFile, false))
325   Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to rename \"%ls\" to \"%ls\"!", *TraceName, *NewTraceName)
327   Объявляет — FText Message = FText::Format(LOCTEXT("RenameFailFmt2", "Failed to rename \"{0}\" to \"{1}\"!"), Trace.GetNameText(), FText::FromString(NewTraceName));
328   Вызывает TraceStoreWindow->ShowFailMessage(Message)
329   Завершает вызов без значения
332 Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Renamed utrace file (\"%ls\").", *NewTraceFile)
333 Вызывает Trace.SetName(NewTraceName)
334 Вызывает Trace.SetUri(NewTraceFile)
336 Вызывает TraceStoreWindow->TraceViewModelMap.Remove(Trace.GetId())
337 Вызывает Trace.SetId(FTraceViewModel::InvalidTraceId)
338 Вызывает Trace.SetChangeSerial(0)
340 Объявляет — const FString CacheFile = FPaths::ChangeExtension(TraceFile, TEXT("ucache"));
341 Если (FPaths::FileExists(CacheFile))
343   Объявляет — const FString NewCacheFile = FPaths::Combine(FPaths::GetPath(CacheFile), NewTraceName + TEXT(".ucache"));
344   Если (IFileManager::Get().Move(*NewCacheFile, *CacheFile, true))
346     Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Renamed ucache file (\"%ls\").", *NewCacheFile)
353 Объявляет — const FString SidecarFile = TraceFile + TEXT(".ini");
354 Если (FPaths::FileExists(SidecarFile))
356   Объявляет — const FString NewSidecarFile = NewTraceFile + TEXT(".ini");
357   Если (FPaths::FileExists(NewSidecarFile))
359     Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Sidecar ini file already exists at destination, keeping both: \"%ls\" (old) and \"%ls\" (existing).", *SidecarFile, *NewSidecarFile)
363   Иначе
363     Если (IFileManager::Get().Move(*NewSidecarFile, *SidecarFile, /*Replace*/ false))
365       Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Renamed sidecar ini file (\"%ls\").", *NewSidecarFile)
369 Объявляет — FText Message = FText::Format(LOCTEXT("RenameSuccessFmt", "Renamed \"{0}\" to \"{1}\"."), FText::FromString(TraceName), FText::FromString(NewTraceName));
370 Вызывает TraceStoreWindow->ShowSuccessMessage(Message)
372 Записывает в TraceStoreWindow->bSetKeyboardFocusOnNextTick значение true
```

<a id="sym-985167"></a>

## UE::Insights::STraceListRow::GetTraceIndexAndId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 377 · function

```
FText UE::Insights::STraceListRow::GetTraceIndexAndId() const
```

AST · строки 377–389

```
379 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
380 Если (TracePin.IsValid())
382   Объявляет — const FString TraceIdStr = FString::Printf(TEXT("0x%X"), TracePin->GetId());
383   Возвращает FText::FromString(TraceIdStr)
385 Иначе
387   Возвращает FText::GetEmpty()
```

<a id="sym-985168"></a>

## UE::Insights::STraceListRow::GetTraceName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 393 · function

```
FText UE::Insights::STraceListRow::GetTraceName() const
```

AST · строки 393–404

```
395 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
396 Если (TracePin.IsValid())
398   Возвращает TracePin->GetNameText()
400 Иначе
402   Возвращает FText::GetEmpty()
```

<a id="sym-985169"></a>

## UE::Insights::STraceListRow::GetTraceTextColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 408 · function

```
FSlateColor UE::Insights::STraceListRow::GetTraceTextColor() const
```

AST · строки 408–421

```
410 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
411 Если (TracePin.IsValid())
413   Если (!TracePin->HasValidId())
415     Возвращает FSlateColor(EStyleColor::White25)
418 Возвращает IsSelected() || IsHovered() ? FSlateColor(EStyleColor::ForegroundHover) : FSlateColor(EStyleColor::Foreground)
```

<a id="sym-985170"></a>

## UE::Insights::STraceListRow::GetTraceNameHighlightText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 425 · function

```
FText UE::Insights::STraceListRow::GetTraceNameHighlightText() const
```

AST · строки 425–446

```
427 Объявляет — TSharedPtr<STraceStoreWindow> ParentWidgetPin = WeakParentWidget.Pin();
428 Если (ParentWidgetPin.IsValid())
430   Если (!ParentWidgetPin->bSearchByCommandLine && ParentWidgetPin->FilterByNameSearchBox.IsValid())
432     Объявляет — const FText SearchText = ParentWidgetPin->FilterByNameSearchBox->GetText();
433     Объявляет — bool bQuotesRemoved = false;
434     Объявляет — const FString SearchString = SearchText.ToString().TrimQuotes(&bQuotesRemoved);
435     Если (bQuotesRemoved)
437       Возвращает FText::FromString(SearchString)
439     Иначе
441       Возвращает SearchText
445 Возвращает FText::GetEmpty()
```

<a id="sym-985171"></a>

## UE::Insights::STraceListRow::GetTraceUri

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 450 · function

```
FText UE::Insights::STraceListRow::GetTraceUri() const
```

AST · строки 450–461

```
452 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
453 Если (TracePin.IsValid())
455   Возвращает TracePin->GetUriText()
457 Иначе
459   Возвращает FText::GetEmpty()
```

<a id="sym-985172"></a>

## UE::Insights::STraceListRow::GetColorForPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 465 · function

```
FSlateColor UE::Insights::STraceListRow::GetColorForPath() const
```

AST · строки 465–476

```
467 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
468 Если (TracePin.IsValid())
470   Возвращает TracePin->GetDirectoryColor()
472 Иначе
474   Возвращает FSlateColor::UseForeground()
```

<a id="sym-985173"></a>

## UE::Insights::STraceListRow::GetTracePlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 480 · function

```
FText UE::Insights::STraceListRow::GetTracePlatform() const
```

AST · строки 480–491

```
482 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
483 Если (TracePin.IsValid())
485   Возвращает TracePin->GetPlatformText()
487 Иначе
489   Возвращает FText::GetEmpty()
```

<a id="sym-985174"></a>

## UE::Insights::STraceListRow::GetTraceAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 495 · function

```
FText UE::Insights::STraceListRow::GetTraceAppName() const
```

AST · строки 495–506

```
497 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
498 Если (TracePin.IsValid())
500   Возвращает TracePin->GetAppNameText()
502 Иначе
504   Возвращает FText::GetEmpty()
```

<a id="sym-985175"></a>

## UE::Insights::STraceListRow::GetTraceBuildConfiguration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 510 · function

```
FText UE::Insights::STraceListRow::GetTraceBuildConfiguration() const
```

AST · строки 510–521

```
512 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
513 Если (TracePin.IsValid())
515   Если (TracePin->GetBuildConfiguration() != EBuildConfiguration::Unknown)
517     Возвращает EBuildConfigurations::ToText(TracePin->GetBuildConfiguration())
520 Возвращает FText::GetEmpty()
```

<a id="sym-985176"></a>

## UE::Insights::STraceListRow::GetTraceBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 525 · function

```
FText UE::Insights::STraceListRow::GetTraceBuildTarget() const
```

AST · строки 525–536

```
527 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
528 Если (TracePin.IsValid())
530   Если (TracePin->GetBuildTarget() != EBuildTargetType::Unknown)
532     Возвращает FText::FromString(LexToString(TracePin->GetBuildTarget()))
535 Возвращает FText::GetEmpty()
```

<a id="sym-985177"></a>

## UE::Insights::STraceListRow::GetTraceBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 540 · function

```
FText UE::Insights::STraceListRow::GetTraceBuildVersion() const
```

AST · строки 540–551

```
542 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
543 Если (TracePin.IsValid())
545   Возвращает TracePin->GetBuildVersionText()
547 Иначе
549   Возвращает FText::GetEmpty()
```

<a id="sym-985178"></a>

## UE::Insights::STraceListRow::GetTraceBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 555 · function

```
FText UE::Insights::STraceListRow::GetTraceBranch() const
```

AST · строки 555–566

```
557 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
558 Если (TracePin.IsValid())
560   Возвращает TracePin->GetBuildBranchText()
562 Иначе
564   Возвращает FText::GetEmpty()
```

<a id="sym-985179"></a>

## UE::Insights::STraceListRow::GetTraceChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 570 · function

```
FText UE::Insights::STraceListRow::GetTraceChangelist() const
```

AST · строки 570–581

```
572 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
573 Если (TracePin.IsValid())
575   Возвращает FText::AsNumber(TracePin->GetChangelist(), &FNumberFormattingOptions::DefaultNoGrouping())
577 Иначе
579   Возвращает FText::GetEmpty()
```

<a id="sym-985180"></a>

## UE::Insights::STraceListRow::TraceChangelistVisibility

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 585 · function

```
EVisibility UE::Insights::STraceListRow::TraceChangelistVisibility() const
```

AST · строки 585–596

```
587 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
588 Если (TracePin.IsValid())
590   Возвращает TracePin->GetChangelist() != 0 ? EVisibility::Visible : EVisibility::Collapsed
592 Иначе
594   Возвращает EVisibility::Collapsed
```

<a id="sym-985181"></a>

## UE::Insights::STraceListRow::GetTraceEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 600 · function

```
FText UE::Insights::STraceListRow::GetTraceEngineVersion() const
```

AST · строки 600–611

```
602 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
603 Если (TracePin.IsValid())
605   Возвращает TracePin->GetEngineVersionText()
607 Иначе
609   Возвращает FText::GetEmpty()
```

<a id="sym-985182"></a>

## UE::Insights::STraceListRow::GetTraceCommandLine

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 615 · function

```
FText UE::Insights::STraceListRow::GetTraceCommandLine() const
```

AST · строки 615–626

```
617 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
618 Если (TracePin.IsValid())
620   Возвращает TracePin->GetCommandLineText()
622 Иначе
624   Возвращает FText::GetEmpty()
```

<a id="sym-985183"></a>

## UE::Insights::STraceListRow::GetTraceCommandLineHighlightText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 630 · function

```
FText UE::Insights::STraceListRow::GetTraceCommandLineHighlightText() const
```

AST · строки 630–651

```
632 Объявляет — TSharedPtr<STraceStoreWindow> ParentWidgetPin = WeakParentWidget.Pin();
633 Если (ParentWidgetPin.IsValid())
635   Если (ParentWidgetPin->bSearchByCommandLine && ParentWidgetPin->FilterByNameSearchBox.IsValid())
637     Объявляет — const FText SearchText = ParentWidgetPin->FilterByNameSearchBox->GetText();
638     Объявляет — bool bQuotesRemoved = false;
639     Объявляет — const FString SearchString = SearchText.ToString().TrimQuotes(&bQuotesRemoved);
640     Если (bQuotesRemoved)
642       Возвращает FText::FromString(SearchString)
644     Иначе
646       Возвращает SearchText
650 Возвращает FText::GetEmpty()
```

<a id="sym-985184"></a>

## UE::Insights::STraceListRow::GetTraceVFSPaths

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 655 · function

```
FText UE::Insights::STraceListRow::GetTraceVFSPaths() const
```

AST · строки 655–666

```
657 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
658 Если (TracePin.IsValid())
660   Возвращает TracePin->GetVFSPathsText()
662 Иначе
664   Возвращает FText::GetEmpty()
```

<a id="sym-985185"></a>

## UE::Insights::STraceListRow::GetTraceTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 670 · function

```
FText UE::Insights::STraceListRow::GetTraceTimestamp() const
```

AST · строки 670–681

```
672 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
673 Если (TracePin.IsValid())
675   Возвращает FText::AsDate(TracePin->GetTimestamp())
677 Иначе
679   Возвращает FText::GetEmpty()
```

<a id="sym-985186"></a>

## UE::Insights::STraceListRow::GetTraceTimestampForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 685 · function

```
FText UE::Insights::STraceListRow::GetTraceTimestampForTooltip() const
```

AST · строки 685–696

```
687 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
688 Если (TracePin.IsValid())
690   Возвращает FText::AsDateTime(TracePin->GetTimestamp())
692 Иначе
694   Возвращает FText::GetEmpty()
```

<a id="sym-985187"></a>

## UE::Insights::STraceListRow::GetTraceSize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 700 · function

```
FText UE::Insights::STraceListRow::GetTraceSize() const
```

AST · строки 700–715

```
702 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
703 Если (TracePin.IsValid())
709   Возвращает FText::Format(LOCTEXT("SessionFileSizeFormatKiB", "{0} KiB"), TracePin->GetSize() / 1024)
711 Иначе
713   Возвращает FText::GetEmpty()
```

<a id="sym-985188"></a>

## UE::Insights::STraceListRow::GetTraceSizeForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 719 · function

```
FText UE::Insights::STraceListRow::GetTraceSizeForTooltip() const
```

AST · строки 719–737

```
721 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
722 Если (TracePin.IsValid())
724   Если (TracePin->GetSize() > 1024)
726     Возвращает FText::Format(LOCTEXT("TraceTooltip_FileSize2", "{0} bytes ({1})"), FText::AsNumber(TracePin->GetSize()), FText::AsMemory(TracePin->GetSize()))
728   Иначе
730     Возвращает FText::Format(LOCTEXT("TraceTooltip_FileSize1", "{0} bytes"), FText::AsNumber(TracePin->GetSize()))
733 Иначе
735   Возвращает FText::GetEmpty()
```

<a id="sym-985189"></a>

## UE::Insights::STraceListRow::GetColorBySize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 741 · function

```
FSlateColor UE::Insights::STraceListRow::GetColorBySize() const
```

AST · строки 741–776

```
743 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
744 Если (TracePin.IsValid())
746   Если (TracePin->GetSize() < 1024ULL * 1024ULL)
749     Объявляет — TSharedRef<ITypedTableView<TSharedPtr<FTraceViewModel>>> OwnerWidget = OwnerTablePtr.Pin().ToSharedRef();
750     Объявляет — const TSharedPtr<FTraceViewModel>* MyItem = OwnerWidget->Private_ItemFromWidget(this);
751     Объявляет — const bool IsSelected = OwnerWidget->Private_IsItemSelected(*MyItem);
752     Если (IsSelected)
754       Возвращает FSlateColor(FLinearColor(0.75f, 0.75f, 0.75f, 1.0f))
756     Иначе
758       Возвращает FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f, 1.0f))
761   Иначе
761     Если (TracePin->GetSize() < 1024ULL * 1024ULL * 1024ULL)
764       Возвращает FSlateColor(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
766     Иначе
769       Возвращает FSlateColor(FLinearColor(1.0f, 0.5f, 0.5f, 1.0f))
772 Иначе
774   Возвращает FSlateColor(FLinearColor(0.0f, 0.0f, 0.0f, 1.0f))
```

<a id="sym-985190"></a>

## UE::Insights::STraceListRow::GetTraceStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 780 · function

```
FText UE::Insights::STraceListRow::GetTraceStatus() const
```

AST · строки 780–791

```
782 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
783 Если (TracePin.IsValid())
785   Если (TracePin->IsLive())
787     Возвращает LOCTEXT("LiveTraceStatus", "LIVE")
790 Возвращает FText::GetEmpty()
```

<a id="sym-985191"></a>

## UE::Insights::STraceListRow::GetTraceStatusForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 795 · function

```
FText UE::Insights::STraceListRow::GetTraceStatusForTooltip() const
```

AST · строки 795–816

```
797 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
798 Если (TracePin.IsValid())
800   Если (TracePin->IsLive())
802     Объявляет — const uint32 IpAddress = TracePin->GetIpAddress();
803     Объявляет — FString Ip = FString::Printf(TEXT("%d.%d.%d.%d"), (IpAddress >> 24) & 0xFF, (IpAddress >> 16) & 0xFF, (IpAddress >> 8) & 0xFF, IpAddress & 0xFF);
808     Возвращает FText::Format(LOCTEXT("LiveTraceStatusFmt", "LIVE ({0})"), FText::FromString(Ip))
810   Иначе
812     Возвращает LOCTEXT("OfflineTraceStatus", "Offline")
815 Возвращает FText::GetEmpty()
```

<a id="sym-985192"></a>

## UE::Insights::STraceListRow::GetTraceTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 820 · function

```
TSharedPtr<IToolTip> UE::Insights::STraceListRow::GetTraceTooltip() const
```

AST · строки 820–823

```
822 Возвращает SNew(SLazyToolTip, SharedThis(this))
```

<a id="sym-985193"></a>

## UE::Insights::STraceListRow::CreateTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 828 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedPtr<SToolTip> UE::Insights::STraceListRow::CreateTooltip() const
```

AST · строки 828–933

```
830 Объявляет — TSharedPtr<FTraceViewModel> TracePin = WeakTrace.Pin();
831 Если (TracePin.IsValid())
833   Объявляет — TSharedPtr<SGridPanel> GridPanel;
834   Объявляет — TSharedPtr<SToolTip> TraceTooltip = SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(-7.0f, -7.0f, -7.0f, 0.0f)) .AutoHeight() [ SNew(SBorder) .Padding(FMargin(6.0f, 6.0f, 6.0f, 6.0f)) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 2.0f, 2.0f, 2.0f)) .FillWidth(1.0f) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceName) //.Font(FAppStyle::Get().GetFontStyle("Font.Large")) // 14 .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) ] + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 2.0f, 2.0f, 2.0f)) .AutoWidth() [ SNew(STextBlock) //.Font(FAppStyle::Get().GetFontStyle("Font.Large")) // 14 .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) .Text(this, &STraceListRow::GetTraceIndexAndId) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(-7.0f, 1.0f, -7.0f, 0.0f)) .AutoHeight() [ SNew(SBorder) .Padding(FMargin(6.0f, 6.0f, 6.0f, 4.0f)) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel)) [ SNew(STextBlock) .Text(this, &STraceListRow::GetTraceUri) //.Font(FAppStyle::Get().GetFontStyle("SmallFont")) // 8 .Font(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(-7.0f, 0.0f, -7.0f, -7.0f)) [ SNew(SBorder) .Padding(FMargin(6.0f, 0.0f, 6.0f, 4.0f)) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel)) [ SAssignNew(GridPanel, SGridPanel) ] ] ];
905   Объявляет — int32 Row = 0;
906   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_CommandLine", "Command Line:"), &STraceListRow::GetTraceCommandLine, &STraceListRow::GetTraceCommandLineHighlightText)
907   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Platform", "Platform:"), &STraceListRow::GetTracePlatform)
908   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_AppName", "App Name:"), &STraceListRow::GetTraceAppName)
909   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_BuildConfig", "Build Config:"), &STraceListRow::GetTraceBuildConfiguration)
910   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_BuildTarget", "Build Target:"), &STraceListRow::GetTraceBuildTarget)
911   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_BuildVersion", "Build Version:"), &STraceListRow::GetTraceBuildVersion)
912   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Branch", "Build Branch:"), &STraceListRow::GetTraceBranch)
913   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Changelist", "Changelist:"), &STraceListRow::GetTraceChangelist, nullptr, &STraceListRow::TraceChangelistVisibility)
914   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_EngineVersion", "Engine Version:"), &STraceListRow::GetTraceEngineVersion)
915   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_VFSPaths", "VFS Paths:"), &STraceListRow::GetTraceVFSPaths)
916   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Timestamp", "Timestamp:"), &STraceListRow::GetTraceTimestampForTooltip)
917   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Size", "File Size:"), &STraceListRow::GetTraceSizeForTooltip)
918   Вызывает AddGridPanelRow(GridPanel, Row++, LOCTEXT("TraceTooltip_Status", "Status:"), &STraceListRow::GetTraceStatusForTooltip)
920   Возвращает TraceTooltip
922 Иначе
924   Объявляет — TSharedPtr<SToolTip> TraceTooltip = SNew(SToolTip) [ SNew(STextBlock) .Text(LOCTEXT("TraceTooltip_NA", "N/A")) ];
931   Возвращает TraceTooltip
```

<a id="sym-985194"></a>

## UE::Insights::STraceListRow::AddGridPanelRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 939 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STraceListRow::AddGridPanelRow(TSharedPtr<SGridPanel> Grid,int32 Row,const FText & InHeaderText,typename TAttribute<FText>::FGetter::template TConstMethodPtr<STraceListRow> InValueTextFn,typename TAttribute<FText>::FGetter::template TConstMethodPtr<STraceListRow> InHighlightTextFn,typename TAttribute<EVisibility>::FGetter::template TConstMethodPtr<STraceListRow> InVisibilityFn) const
```

AST · строки 939–999

```
944 Объявляет — SGridPanel::FSlot* Slot0 = nullptr;
945 Операция — Grid->AddSlot(0, Row) .Expose(Slot0) .Padding(2.0f) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text(InHeaderText) .ColorAndOpacity(FSlateColor(EStyleColor::White25)) ]
955 Объявляет — SGridPanel::FSlot* Slot1 = nullptr;
957 Если (InHighlightTextFn)
959   Операция — Grid->AddSlot(1, Row) .Expose(Slot1) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, InValueTextFn) .HighlightText(this, InHighlightTextFn) .HighlightShape(FInsightsCoreStyle::Get().GetBrush("DarkGreenBrush")) .WrapTextAt(1024.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) ]
973 Иначе
975   Операция — Grid->AddSlot(1, Row) .Expose(Slot1) .Padding(2.0f) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, InValueTextFn) .WrapTextAt(1024.0f) .WrappingPolicy(ETextWrappingPolicy::AllowPerCharacterWrapping) .ColorAndOpacity(FSlateColor(EStyleColor::Foreground)) ]
988 Если (InVisibilityFn)
990   Вызывает Slot0->GetWidget()->SetVisibility(MakeAttributeSP(this, InVisibilityFn))
991   Вызывает Slot1->GetWidget()->SetVisibility(MakeAttributeSP(this, InVisibilityFn))
993 Иначе
995   Объявляет — auto Fn = MakeAttributeSP(this, InValueTextFn);
996   Вызывает Slot0->GetWidget()->SetVisibility(MakeAttributeLambda([this, Fn]() { return Fn.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }))
997   Вызывает Slot1->GetWidget()->SetVisibility(MakeAttributeLambda([this, Fn]() { return Fn.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }))
```

<a id="sym-985195"></a>

## UE::Insights::STraceListRow::AddGridPanelRow::__anon72c71c100302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 996 · function

```
UE::Insights::STraceListRow::AddGridPanelRow::__anon72c71c100302()
```

Лямбда AST · строки 996–996

```
996 Захват лямбды — [this, Fn]
996 Возвращает Fn.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-985196"></a>

## UE::Insights::STraceListRow::AddGridPanelRow::__anon72c71c100402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.cpp, строка 997 · function

```
UE::Insights::STraceListRow::AddGridPanelRow::__anon72c71c100402()
```

Лямбда AST · строки 997–997

```
997 Захват лямбды — [this, Fn]
997 Возвращает Fn.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-985197"></a>

## UE::Insights::STraceListRow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 45 · function

```
UE::Insights::STraceListRow::SLATE_BEGIN_ARGS(STraceListRow)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-985198"></a>

## UE::Insights::STraceListRow::Construct

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 49 · prototype

```
void UE::Insights::STraceListRow::Construct(const FArguments & InArgs,TSharedPtr<FTraceViewModel> InTrace,TSharedRef<STraceStoreWindow> InParentWidget,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0986.md#sym-985160)

<a id="sym-985199"></a>

## UE::Insights::STraceListRow::GenerateWidgetForColumn

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

Реализация для этой записи пока не установлена.

<a id="sym-985200"></a>

## UE::Insights::STraceListRow::IsRenaming

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 53 · prototype

```
bool UE::Insights::STraceListRow::IsRenaming() const
```

Реализация для этой записи пока не установлена.

<a id="sym-985201"></a>

## UE::Insights::STraceListRow::RenameTextBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 54 · prototype

```
void UE::Insights::STraceListRow::RenameTextBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0986.md#sym-985165)

<a id="sym-985202"></a>

## UE::Insights::STraceListRow::Rename

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 55 · prototype

```
void UE::Insights::STraceListRow::Rename(FTraceViewModel & Trace,const FText & InText)
```

[Разбор связанной реализации](symbols-0986.md#sym-985166)

<a id="sym-985203"></a>

## UE::Insights::STraceListRow::GetTraceIndexAndId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 57 · prototype

```
FText UE::Insights::STraceListRow::GetTraceIndexAndId() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985167)

<a id="sym-985204"></a>

## UE::Insights::STraceListRow::GetTraceName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 58 · prototype

```
FText UE::Insights::STraceListRow::GetTraceName() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985168)

<a id="sym-985205"></a>

## UE::Insights::STraceListRow::GetTraceTextColor

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 59 · prototype

```
FSlateColor UE::Insights::STraceListRow::GetTraceTextColor() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985169)

<a id="sym-985206"></a>

## UE::Insights::STraceListRow::GetTraceNameHighlightText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 60 · prototype

```
FText UE::Insights::STraceListRow::GetTraceNameHighlightText() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985170)

<a id="sym-985207"></a>

## UE::Insights::STraceListRow::GetTraceUri

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 61 · prototype

```
FText UE::Insights::STraceListRow::GetTraceUri() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985171)

<a id="sym-985208"></a>

## UE::Insights::STraceListRow::GetColorForPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 62 · prototype

```
FSlateColor UE::Insights::STraceListRow::GetColorForPath() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985172)

<a id="sym-985209"></a>

## UE::Insights::STraceListRow::GetTracePlatform

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 63 · prototype

```
FText UE::Insights::STraceListRow::GetTracePlatform() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985173)

<a id="sym-985210"></a>

## UE::Insights::STraceListRow::GetTraceAppName

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 64 · prototype

```
FText UE::Insights::STraceListRow::GetTraceAppName() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985174)

<a id="sym-985211"></a>

## UE::Insights::STraceListRow::GetTraceEngineVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 65 · prototype

```
FText UE::Insights::STraceListRow::GetTraceEngineVersion() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985181)

<a id="sym-985212"></a>

## UE::Insights::STraceListRow::GetTraceBuildVersion

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 66 · prototype

```
FText UE::Insights::STraceListRow::GetTraceBuildVersion() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985177)

<a id="sym-985213"></a>

## UE::Insights::STraceListRow::GetTraceBranch

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 67 · prototype

```
FText UE::Insights::STraceListRow::GetTraceBranch() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985178)

<a id="sym-985214"></a>

## UE::Insights::STraceListRow::GetTraceChangelist

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 68 · prototype

```
FText UE::Insights::STraceListRow::GetTraceChangelist() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985179)

<a id="sym-985215"></a>

## UE::Insights::STraceListRow::TraceChangelistVisibility

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 69 · prototype

```
EVisibility UE::Insights::STraceListRow::TraceChangelistVisibility() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985180)

<a id="sym-985216"></a>

## UE::Insights::STraceListRow::GetTraceBuildConfiguration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 70 · prototype

```
FText UE::Insights::STraceListRow::GetTraceBuildConfiguration() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985175)

<a id="sym-985217"></a>

## UE::Insights::STraceListRow::GetTraceBuildTarget

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 71 · prototype

```
FText UE::Insights::STraceListRow::GetTraceBuildTarget() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985176)

<a id="sym-985218"></a>

## UE::Insights::STraceListRow::GetTraceCommandLine

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 72 · prototype

```
FText UE::Insights::STraceListRow::GetTraceCommandLine() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985182)

<a id="sym-985219"></a>

## UE::Insights::STraceListRow::GetTraceCommandLineHighlightText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 73 · prototype

```
FText UE::Insights::STraceListRow::GetTraceCommandLineHighlightText() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985183)

<a id="sym-985220"></a>

## UE::Insights::STraceListRow::GetTraceVFSPaths

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 74 · prototype

```
FText UE::Insights::STraceListRow::GetTraceVFSPaths() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985184)

<a id="sym-985221"></a>

## UE::Insights::STraceListRow::GetTraceTimestamp

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 75 · prototype

```
FText UE::Insights::STraceListRow::GetTraceTimestamp() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985185)

<a id="sym-985222"></a>

## UE::Insights::STraceListRow::GetTraceTimestampForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 76 · prototype

```
FText UE::Insights::STraceListRow::GetTraceTimestampForTooltip() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985186)

<a id="sym-985223"></a>

## UE::Insights::STraceListRow::GetTraceSize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 77 · prototype

```
FText UE::Insights::STraceListRow::GetTraceSize() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985187)

<a id="sym-985224"></a>

## UE::Insights::STraceListRow::GetTraceSizeForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 78 · prototype

```
FText UE::Insights::STraceListRow::GetTraceSizeForTooltip() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985188)

<a id="sym-985225"></a>

## UE::Insights::STraceListRow::GetColorBySize

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 79 · prototype

```
FSlateColor UE::Insights::STraceListRow::GetColorBySize() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985189)

<a id="sym-985226"></a>

## UE::Insights::STraceListRow::GetTraceStatus

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 80 · prototype

```
FText UE::Insights::STraceListRow::GetTraceStatus() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985190)

<a id="sym-985227"></a>

## UE::Insights::STraceListRow::GetTraceStatusForTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 81 · prototype

```
FText UE::Insights::STraceListRow::GetTraceStatusForTooltip() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985191)

<a id="sym-985228"></a>

## UE::Insights::STraceListRow::GetTraceTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 82 · prototype

```
TSharedPtr<IToolTip> UE::Insights::STraceListRow::GetTraceTooltip() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985192)

<a id="sym-985229"></a>

## UE::Insights::STraceListRow::CreateTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 85 · prototype

```
TSharedPtr<SToolTip> UE::Insights::STraceListRow::CreateTooltip() const
```

Комментарий исходника

```
ILazyToolTipCreator
```

<a id="sym-985230"></a>

## UE::Insights::STraceListRow::AddGridPanelRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceListRow.h, строка 88 · prototype

```
void UE::Insights::STraceListRow::AddGridPanelRow(TSharedPtr<SGridPanel> Grid,int32 Row,const FText & InHeaderText,typename TAttribute<FText>::FGetter::template TConstMethodPtr<STraceListRow> InValueTextFn,typename TAttribute<FText>::FGetter::template TConstMethodPtr<STraceListRow> InHighlightTextFn=nullptr,typename TAttribute<EVisibility>::FGetter::template TConstMethodPtr<STraceListRow> InVisibilityFn=nullptr) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 906](symbols-0986.md#sym-985193)

<a id="sym-985231"></a>

## UE::Insights::STraceStoreWindow::STraceStoreWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 80 · function

```
UE::Insights::STraceStoreWindow::STraceStoreWindow()
```

AST · строки 80–88

```
81 Инициализирует — : TableImporter(MakeShared<FTableImporter>(LogListingName))
83 Записывает в SortColumn значение FTraceListColumns::Date
84 Записывает в SortMode значение EColumnSortMode::Ascending
87 Вызывает ServerControls.Emplace(TEXT("127.0.0.1"), 0, FAppStyle::Get().GetStyleSetName())
```

<a id="sym-985232"></a>

## UE::Insights::STraceStoreWindow::~STraceStoreWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 92 · function

```
UE::Insights::STraceStoreWindow::~STraceStoreWindow()
```

AST · строки 92–107

```
94 Если (OnTickHandle.IsValid())
96   Вызывает FTSTicker::RemoveTicker(OnTickHandle)
99 Ветка препроцессора — #if WITH_EDITOR
100   Если (DurationActive > 0.0f && FEngineAnalytics::IsAvailable())
102     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Insights.Usage.SessionBrowser"), FAnalyticsEventAttribute(TEXT("Duration"), DurationActive))
106 Вызывает DisableAutoConnect()
```

<a id="sym-985233"></a>

## UE::Insights::STraceStoreWindow::Construct

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 112 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::Insights::STraceStoreWindow::Construct(const FArguments & InArgs,TSharedRef<UE::Trace::FStoreConnection> InTraceStoreConnection)
```

AST · строки 112–244

```
114 Записывает в TraceStoreConnection значение InTraceStoreConnection
115 Вызывает StoreBrowser.Reset(new FStoreBrowser(InTraceStoreConnection))
117 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(FSlateColor(EStyleColor::Panel)) ] ] // Overlay slot for the main window area + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(MainContentPanel, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .Padding(6.0f, 8.0f, 12.0f, 0.0f) [ ConstructTraceStoreDirectoryPanel() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ ConstructFiltersToolbar() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) .Padding(3.0f, 0.0f, 3.0f, 4.0f) [ ConstructSessionsPanel() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() .Padding(12.0f, 4.0f, 12.0f, 8.0f) [ ConstructLoadPanel() ] ] // Overlay for fake splash-screen. + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(0.0f) [ SNew(SBox) .Visibility(this, &STraceStoreWindow::SplashScreenOverlay_Visibility) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PopupText.Background")) .BorderBackgroundColor(this, &STraceStoreWindow::SplashScreenOverlay_ColorAndOpacity) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &STraceStoreWindow::GetSplashScreenOverlayText) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity(this, &STraceStoreWindow::SplashScreenOverlay_TextColorAndOpacity) ] ] ] ] // Notification area overlay + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SAssignNew(NotificationList, SNotificationList) ] // Settings dialog overlay + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Expose(OverlaySettingsSlot) ]
226 Записывает в OnTick значение FTickerDelegate::CreateSP(this, &STraceStoreWindow::CoreTick)
227 Записывает в OnTickHandle значение FTSTicker::GetCoreTicker().AddTicker(OnTick, 0.0f)
229 Вызывает CreateFilters()
231 Если (StoreHostTextBox)
233   Вызывает StoreHostTextBox->SetText(FText::FromString(TraceStoreConnection->GetLastStoreHost()))
236 Вызывает RefreshTraceList()
238 Если (AutoConnect_IsChecked() == ECheckBoxState::Checked)
240   Вызывает EnableAutoConnect()
243 Записывает в bSetKeyboardFocusOnNextTick значение true
```

<a id="sym-985234"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 250 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructFiltersToolbar()
```

AST · строки 250–429

```
252 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
253 Вызывает ToolbarBuilder.SetStyle(&FInsightsCoreStyle::Get(), "SecondaryToolbar")
255 Вызывает ToolbarBuilder.BeginSection("Filters")
258 Вызывает ToolbarBuilder.AddWidget( SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .HAlign(HAlign_Center) .Padding(3.0f) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { bSearchByCommandLine = (NewState == ECheckBoxState::Checked); OnFilterChanged(); }) .IsChecked_Lambda([this]() { return bSearchByCommandLine ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .ToolTipText(LOCTEXT("ToggleNameFilter_Tooltip", "Toggle between filtering the list of trace sessions by name or by command line.")) [ SNew(SBox) .Padding(1.0f) [ SNew(SImage) .Image(FInsightsFrontendStyle::Get().GetBrush("Icons.Console")) ] ])
276 Вызывает ToolbarBuilder.AddWidget( SNew(SBox) .MaxDesiredWidth(400.0f) [ SAssignNew(FilterByNameSearchBox, SSearchBox) .MinDesiredWidth(150.0f) .HintText_Lambda([this]() { return bSearchByCommandLine ? LOCTEXT("CmdLineFilter_Hint", "Command Line") : LOCTEXT("NameFilter_Hint", "Name"); }) .ToolTipText_Lambda([this]() { return bSearchByCommandLine ? LOCTEXT("CmdLineFilter_Tooltip", "Type here to filter the list of trace sessions by command line.") : LOCTEXT("NameFilter_Tooltip", "Type here to filter the list of trace sessions by name."); }) .IsEnabled_Lambda([this]() { return TraceViewModels.Num() > 0; }) .OnTextChanged(this, &STraceStoreWindow::FilterByNameSearchBox_OnTextChanged) .DelayChangeNotificationsWhileTyping(true) ])
300 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakePlatformFilterMenu), LOCTEXT("FilterByPlatformText", "Platform"), LOCTEXT("FilterByPlatformToolTip", "Filters the list of trace sessions by platform."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
309 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeAppNameFilterMenu), LOCTEXT("FilterByAppNameText", "App Name"), LOCTEXT("FilterByAppNameToolTip", "Filters the list of trace sessions by application name."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
318 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeBuildConfigFilterMenu), LOCTEXT("FilterByBuildConfigText", "Config"), LOCTEXT("FilterByBuildConfigToolTip", "Filters the list of trace sessions by build configuration."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
327 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeBuildTargetFilterMenu), LOCTEXT("FilterByBuildTargetText", "Target"), LOCTEXT("FilterByBuildTargetToolTip", "Filters the list of trace sessions by build target."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
336 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeBuildVersionFilterMenu), LOCTEXT("FilterByBuildVersionText", "Build Version"), LOCTEXT("FilterByBuildVersionToolTip", "Filters the list of trace sessions by Build Version."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
345 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeBranchFilterMenu), LOCTEXT("FilterByBranchText", "Branch"), LOCTEXT("FilterByBranchToolTip", "Filters the list of trace sessions by branch."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
353 Ветка препроцессора — #if 0
355   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeChangelistFilterMenu), LOCTEXT("FilterByChangelistText", "Changelist"), LOCTEXT("FilterByChangelistToolTip", "Filters the list of trace sessions by changelist."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
365 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeEngineVersionFilterMenu), LOCTEXT("FilterByEngineVersionText", "Engine Version"), LOCTEXT("FilterByEngineVersionToolTip", "Filters the list of trace sessions by Engine Version."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
374 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeSizeFilterMenu), LOCTEXT("FilterBySizeText", "Size"), LOCTEXT("FilterBySizeToolTip", "Filters the list of trace sessions by size."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
383 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &STraceStoreWindow::MakeStatusFilterMenu), LOCTEXT("FilterByStatusText", "Status"), LOCTEXT("FilterByStatusToolTip", "Filters the list of trace sessions by status.."), FSlateIcon(FInsightsFrontendStyle::GetStyleSetName(), "Icons.Filter.ToolBar"), false)
391 Вызывает ToolbarBuilder.EndSection()
393 Объявляет — FSlimHorizontalToolBarBuilder RightSideToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
394 Вызывает RightSideToolbarBuilder.SetStyle(&FInsightsCoreStyle::Get(), "PrimaryToolbar")
395 Вызывает RightSideToolbarBuilder.BeginSection("FilterStats")
398 Вызывает RightSideToolbarBuilder.AddWidget( SNew(SBox) .VAlign(VAlign_Bottom) .Padding(FMargin(4.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(this, &STraceStoreWindow::GetFilterStatsText) ])
407 Вызывает RightSideToolbarBuilder.EndSection()
409 Возвращает SNew(SHorizontalBox) .Visibility(this, &STraceStoreWindow::VisibleIfConnected) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(0.0f) [ ToolbarBuilder.MakeWidget() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f) [ RightSideToolbarBuilder.MakeWidget() ]
```

<a id="sym-985235"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 263 · function

```
UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810102(ECheckBoxState NewState)
```

Лямбда AST · строки 263–263

```
263 Захват лямбды — [this]
263 Записывает в bSearchByCommandLine значение (NewState == ECheckBoxState::Checked)
263 Вызывает OnFilterChanged()
```

<a id="sym-985236"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 264 · function

```
UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810202()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает bSearchByCommandLine ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-985237"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 283 · function

```
UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810302()
```

Лямбда AST · строки 283–287

```
282 Захват лямбды — [this]
284 Возвращает bSearchByCommandLine ? LOCTEXT("CmdLineFilter_Hint", "Command Line") : LOCTEXT("NameFilter_Hint", "Name")
```

<a id="sym-985238"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 289 · function

```
UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810402()
```

Лямбда AST · строки 289–293

```
288 Захват лямбды — [this]
290 Возвращает bSearchByCommandLine ? LOCTEXT("CmdLineFilter_Tooltip", "Type here to filter the list of trace sessions by command line.") : LOCTEXT("NameFilter_Tooltip", "Type here to filter the list of trace sessions by name.")
```

<a id="sym-985239"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 294 · function

```
UE::Insights::STraceStoreWindow::ConstructFiltersToolbar::__anon5f33cd810502()
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — [this]
294 Возвращает TraceViewModels.Num() > 0
```

<a id="sym-985240"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 435 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructSessionsPanel()
```

AST с фрагментами · строки 435–641

```
437 Объявляет — TSharedRef<SWidget> Widget = SAssignNew(TraceListView, SListView<TSharedPtr<FTraceViewModel>>) .Visibility(this, &STraceStoreWindow::HiddenIfNotConnected) .IsFocusable(true) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &STraceStoreWindow::TraceList_OnSelectionChanged) .OnMouseButtonDoubleClick(this, &STraceStoreWindow::TraceList_OnMouseButtonDoubleClick) .ListItemsSource(&FilteredTraceViewModels) .OnGenerateRow(this, &STraceStoreWindow::TraceList_OnGenerateRow) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &STraceStoreWindow::TraceList_GetMenuContent)) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(FTraceListColumns::Name) .FillWidth(0.25f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::Name) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("NameColumn", "Name")) .ColorAndOpacity_Lambda([this] { return FilterByName->GetRawFilterText().IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::Platform) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::Platform) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakePlatformColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("PlatformColumn", "Platform")) .ColorAndOpacity_Lambda([this] { return FilterByPlatform->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::AppName) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::AppName) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeAppNameColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("AppNameColumn", "App Name")) .ColorAndOpacity_Lambda([this] { return FilterByAppName->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::BuildConfig) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::BuildConfig) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeBuildConfigColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("BuildConfigColumn", "Build Config")) .ColorAndOpacity_Lambda([this] { return FilterByBuildConfig->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::BuildTarget) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::BuildTarget) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeBuildTargetColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("BuildTargetColumn", "Build Target")) .ColorAndOpacity_Lambda([this] { return FilterByBuildTarget->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::BuildVersion) .FillWidth(0.25f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::BuildVersion) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeBuildVersionColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BuildVersionColumn", "Build Version")) .ColorAndOpacity_Lambda([this] { return FilterByBuildVersion->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::BuildBranch) .FillWidth(0.2f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::BuildBranch) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeBranchColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("BranchColumn", "Build Branch")) .ColorAndOpacity_Lambda([this] { return FilterByBranch->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] #if 0 + SHeaderRow::Column(FTraceListColumns::Changelist) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::Changelist) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeChangelistColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ChangelistColumn", "CL")) .ColorAndOpacity_Lambda([this] { return FilterByChangelist->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] #endif + SHeaderRow::Column(FTraceListColumns::EngineVersion) .FillWidth(0.1f) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::EngineVersion) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeEngineVersionColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("EngineVersionColumn", "UE")) .ColorAndOpacity_Lambda([this] { return FilterByEngineVersion->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::Size) .FixedWidth(100.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .InitialSortMode(EColumnSortMode::Descending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::Size) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeSizeColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("SizeColumn", "File Size")) .ColorAndOpacity_Lambda([this] { return FilterBySize->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] + SHeaderRow::Column(FTraceListColumns::Status) .FixedWidth(60.0f) .HAlignHeader(HAlign_Right) .HAlignCell(HAlign_Right) .InitialSortMode(EColumnSortMode::Ascending) .SortMode(this, &STraceStoreWindow::GetSortModeForColumn, FTraceListColumns::Status) .OnSort(this, &STraceStoreWindow::OnSortModeChanged) .OnGetMenuContent(this, &STraceStoreWindow::MakeStatusColumnHeaderMenu) [ SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(24.0f) [ SNew(STextBlock) .Text(LOCTEXT("StatusColumn", "Status")) .ColorAndOpacity_Lambda([this] { return FilterByStatus->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f); }) ] ] );
640 Возвращает Widget
```

<a id="sym-985241"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 463 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810602
```

Лямбда AST · строки 463–463

```
463 Захват лямбды — [this]
463 Возвращает FilterByName->GetRawFilterText().IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985242"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810702

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 480 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810702
```

Лямбда AST · строки 480–480

```
480 Захват лямбды — [this]
480 Возвращает FilterByPlatform->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985243"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810802

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 497 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810802
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — [this]
497 Возвращает FilterByAppName->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985244"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810902

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 514 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810902
```

Лямбда AST · строки 514–514

```
514 Захват лямбды — [this]
514 Возвращает FilterByBuildConfig->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985245"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810a02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 531 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810a02
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [this]
531 Возвращает FilterByBuildTarget->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985246"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810b02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 547 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810b02
```

Лямбда AST · строки 547–547

```
547 Захват лямбды — [this]
547 Возвращает FilterByBuildVersion->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985247"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810c02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 563 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810c02
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [this]
563 Возвращает FilterByBranch->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985248"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810d02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 597 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810d02
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [this]
597 Возвращает FilterByEngineVersion->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985249"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810e02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 616 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810e02
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [this]
616 Возвращает FilterBySize->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985250"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810f02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 635 · function

```
UE::Insights::STraceStoreWindow::ConstructSessionsPanel::__anon5f33cd810f02
```

Лямбда AST · строки 635–635

```
635 Захват лямбды — [this]
635 Возвращает FilterByStatus->IsEmpty() ? FLinearColor(0.5f, 0.5f, 0.5f, 1.0f) : FLinearColor(0.3f, 0.75f, 1.0f, 1.0f)
```

<a id="sym-985251"></a>

## UE::Insights::STraceStoreWindow::ConstructLoadPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 647 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructLoadPanel()
```

AST · строки 647–695

```
649 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SBox) .HAlign(HAlign_Left) [ ConstructAutoStartPanel() ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton")) .IsEnabled(this, &STraceStoreWindow::Open_IsEnabled) .OnClicked(this, &STraceStoreWindow::Open_OnClicked) .ToolTipText(LOCTEXT("OpenButtonTooltip", "Start analysis for selected trace session.")) .AddMetaData(FDriverMetaData::Id("OpenTraceButton")) .ContentPadding(FMargin(0.0f, 0.0f, 0.0f, 0.0f)) .Content() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DialogButtonText")) .Justification(ETextJustify::Center) .Text(LOCTEXT("OpenButtonText", "Open Trace")) ] ] ] + SHorizontalBox::Slot() .Padding(FMargin(6.0f, 0.0f, 0.0f, 0.0f)) .AutoWidth() [ SNew(SComboButton) .ToolTipText(LOCTEXT("MRU_Tooltip", "Open a trace file or choose a trace session.")) .OnGetMenuContent(this, &STraceStoreWindow::MakeTraceListMenu) .HasDownArrow(true) ];
694 Возвращает Widget
```

<a id="sym-985252"></a>

## UE::Insights::STraceStoreWindow::ConstructTraceStoreDirectoryPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 701 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructTraceStoreDirectoryPanel()
```

AST · строки 701–924

```
703 Объявляет — TSharedRef<SWidget> Widget = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) .Visibility(this, &STraceStoreWindow::VisibleIfNotConnected) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text_Raw(this, &STraceStoreWindow::GetConnectionStatusTooltip) .ColorAndOpacity(EStyleColor::Error) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 0.0f) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ManageStoreSettingsTooltip", "Manage store settings.")) .OnClicked(this, &STraceStoreWindow::StoreSettingsArea_Toggle) [ SNew(SImage) .Image_Raw(this, &STraceStoreWindow::StoreSettingsToggle_Icon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Raw(this, &STraceStoreWindow::GetConnectionStatusIcon) .ToolTip(SNew(SToolTip) .Text_Raw(this, &STraceStoreWindow::GetConnectionStatusTooltip)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StoreHostText", "Store Host:")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(StoreHostTextBox, SEditableTextBox) .IsReadOnly(true) .BackgroundColor(FSlateColor(EStyleColor::Background)) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &STraceStoreWindow::VisibleIfConnected) .Text(LOCTEXT("TraceStoreDirText", "Directory:")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SAssignNew(StoreDirTextBox, SEditableTextBox) .Visibility(this, &STraceStoreWindow::VisibleIfConnected) .IsReadOnly(true) .BackgroundColor(FSlateColor(EStyleColor::Background)) .Text(this, &STraceStoreWindow::GetTraceStoreDirectory) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &STraceStoreWindow::VisibleIfConnected) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .ToolTipText(LOCTEXT("ExploreTraceStoreDirButtonToolTip", "Explores the Trace Store Directory.")) .OnClicked(this, &STraceStoreWindow::ExploreTraceStoreDirectory_OnClicked) .AddMetaData(FDriverMetaData::Id("ExploreTraceStoreDirButton")) .IsEnabled(this, &STraceStoreWindow::CanChangeStoreSettings) [ SNew(SImage) .Image(FInsightsCoreStyle::Get().GetBrush("Icons.FolderExplore")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .AutoHeight() .MaxHeight(400) .Padding(0.0f, 8.0f) .HAlign(HAlign_Left) [ SAssignNew(StoreSettingsArea, SScrollBox) .Orientation(Orient_Vertical) .Visibility(EVisibility::Collapsed) + SScrollBox::Slot() [ SNew(SVerticalBox) .Visibility(this, &STraceStoreWindow::VisibleIfNotConnected) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) [ SNew(STextBlock) .Text(LOCTEXT("NotConnected", "Not connected to a Trace Server!")) .ColorAndOpacity(EStyleColor::Warning) ] ] + SScrollBox::Slot() [ SNew(SVerticalBox) .Visibility(this, &STraceStoreWindow::VisibleIfConnected) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StoreDirLabel", "Trace Store Directory (new traces will be stored here):")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) [ SAssignNew(StoreDirListView, SListView<TSharedPtr<FTraceDirectoryModel>>) .ListItemsSource(&StoreDirectoryModel) .OnGenerateRow(this, &STraceStoreWindow::TraceDirs_OnGenerateRow) .SelectionMode(ESelectionMode::None) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("WatchDirsLabel", "Additional directories to monitor for traces:")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) [ SAssignNew(WatchDirsListView, SListView<TSharedPtr<FTraceDirectoryModel>>) .ListItemsSource(&WatchDirectoriesModel) .OnGenerateRow(this, &STraceStoreWindow::TraceDirs_OnGenerateRow) .SelectionMode(ESelectionMode::None) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f) .HAlign(HAlign_Left) [ SNew(SButton) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ToolTipText(LOCTEXT("WatchDirsAddTooltip", "Adds an additional directory to monitor for traces.")) .IsEnabled(this, &STraceStoreWindow::CanChangeStoreSettings) .OnClicked(this, &STraceStoreWindow::AddWatchDir_Clicked) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FInsightsFrontendStyle::Get().GetBrush("Icons.AddWatchDir")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromStringView(TEXTVIEW("Add Directory..."))) ] ] ] ] ] ;
923 Возвращает Widget
```

<a id="sym-985253"></a>

## UE::Insights::STraceStoreWindow::ConstructAutoStartPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 930 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructAutoStartPanel()
```

AST · строки 930–1011

```
932 Объявляет — TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("AutoStart_Tooltip", "Enable auto-start analysis for LIVE trace sessions.")) .IsChecked(this, &STraceStoreWindow::AutoStart_IsChecked) .OnCheckStateChanged(this, &STraceStoreWindow::AutoStart_OnCheckStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("AutoStart_Text", "Auto-start (LIVE)")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .MaxDesiredWidth(200.0f) [ SAssignNew(AutoStartPlatformFilter, SSearchBox) .InitialText(FText::FromString(GetSettings().GetAutoStartAnalysisPlatform())) .OnTextCommitted(this, &STraceStoreWindow::AutoStartPlatformFilterBox_OnValueCommitted) .HintText(LOCTEXT("AutoStartPlatformFilter_Hint", "Platform")) .ToolTipText(LOCTEXT("AutoStartPlatformFilter_Tooltip", "Type here to specify the Platform filter.\nAuto-start analysis will be enabled only for live trace sessions with this specified Platform.")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .MaxDesiredWidth(200.0f) [ SAssignNew(AutoStartAppNameFilter, SSearchBox) .InitialText(FText::FromString(GetSettings().GetAutoStartAnalysisAppName())) .OnTextCommitted(this, &STraceStoreWindow::AutoStartAppNameFilterBox_OnValueCommitted) .HintText(LOCTEXT("AutoStartAppNameFilter_Hint", "AppName")) .ToolTipText(LOCTEXT("AutoStartAppNameFilter_Tooltip", "Type here to specify the AppName filter.\nAuto-start analysis will be enabled only for live trace sessions with this specified AppName.")) ] ];
984 Операция — Box->AddSlot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SSeparator) .Orientation(Orient_Vertical) ]
994 Операция — Box->AddSlot() .AutoWidth() .Padding(6.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("AutoConnect_Tooltip", "Signal to UE applications to auto-connect with local trace server and start tracing if Insights is running.")) .IsChecked(this, &STraceStoreWindow::AutoConnect_IsChecked) .OnCheckStateChanged(this, &STraceStoreWindow::AutoConnect_OnCheckStateChanged) [ SNew(STextBlock) .Text(LOCTEXT("AutoConnect_Text", "Auto-connect")) ] ]
1010 Возвращает Box
```

<a id="sym-985254"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnGenerateRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1017 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> UE::Insights::STraceStoreWindow::TraceList_OnGenerateRow(TSharedPtr<FTraceViewModel> InTrace,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1017–1020

```
1019 Возвращает SNew(STraceListRow, InTrace, SharedThis(this), OwnerTable)
```

<a id="sym-985255"></a>

## UE::Insights::STraceStoreWindow::GetConnectionStatusTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1025 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText UE::Insights::STraceStoreWindow::GetConnectionStatusTooltip() const
```

AST · строки 1025–1059

```
1027 Объявляет — static FText Connected = LOCTEXT("Connected", "Connected to the trace server.\nServer version: {0}\nRecorder port: {1}, Store port: {2}");
1028 Объявляет — static FText NotConnected = LOCTEXT("NoConnection", "Unable to connect to trace server.");
1029 Объявляет — static FText Connecting = LOCTEXT("Connecting", "Trying to connect to trace server.");
1030 Объявляет — static FText Disconnected = LOCTEXT("Disconnected", "Connection to trace server has been lost. Attempting to reconnect in {0} seconds.");
1032 Объявляет — const FStoreBrowser::EConnectionStatus Status = StoreBrowser->GetConnectionStatus();
1034 Выбор ветви — switch (Status)
1036   Ветка FStoreBrowser::EConnectionStatus::Connected
1038     Вызывает StoreBrowser->LockSettings()
1039     Объявляет — FText Version = FText::FromString(StoreBrowser->GetVersion());
1040     Объявляет — const uint32 RecorderPort = StoreBrowser->GetRecorderPort();
1041     Объявляет — const uint32 StorePort = StoreBrowser->GetStorePort();
1042     Вызывает StoreBrowser->UnlockSettings()
1043     Возвращает FText::Format(Connected, Version, FText::AsNumber(RecorderPort, &FNumberFormattingOptions::DefaultNoGrouping()), FText::AsNumber(StorePort, &FNumberFormattingOptions::DefaultNoGrouping()) )
1050   Ветка FStoreBrowser::EConnectionStatus::NoConnection
1051     Возвращает NotConnected
1053   Ветка FStoreBrowser::EConnectionStatus::Connecting
1054     Возвращает Connecting
1056   Ветка default
1057     Возвращает FText::Format(Disconnected, FText::AsNumber(static_cast<uint32>(Status)))
```

<a id="sym-985256"></a>

## UE::Insights::STraceStoreWindow::GetConnectionStatusIcon

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1063 · function

```
const FSlateBrush * UE::Insights::STraceStoreWindow::GetConnectionStatusIcon() const
```

AST · строки 1063–1069

```
1065 Объявляет — const FStoreBrowser::EConnectionStatus Status = StoreBrowser->GetConnectionStatus();
1066 Возвращает (Status == FStoreBrowser::EConnectionStatus::Connected) ? FInsightsFrontendStyle::Get().GetBrush("Icons.Online") : FInsightsFrontendStyle::Get().GetBrush("Icons.Offline")
```

<a id="sym-985257"></a>

## UE::Insights::STraceStoreWindow::VisibleIfNotConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1073 · function

```
EVisibility UE::Insights::STraceStoreWindow::VisibleIfNotConnected() const
```

AST · строки 1073–1079

```
1075 Объявляет — const FStoreBrowser::EConnectionStatus Status = StoreBrowser->GetConnectionStatus();
1076 Возвращает (Status == FStoreBrowser::EConnectionStatus::Connected) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-985258"></a>

## UE::Insights::STraceStoreWindow::VisibleIfConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1083 · function

```
EVisibility UE::Insights::STraceStoreWindow::VisibleIfConnected() const
```

AST · строки 1083–1089

```
1085 Объявляет — const FStoreBrowser::EConnectionStatus Status = StoreBrowser->GetConnectionStatus();
1086 Возвращает (Status == FStoreBrowser::EConnectionStatus::Connected) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-985259"></a>

## UE::Insights::STraceStoreWindow::HiddenIfNotConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1093 · function

```
EVisibility UE::Insights::STraceStoreWindow::HiddenIfNotConnected() const
```

AST · строки 1093–1099

```
1095 Объявляет — const FStoreBrowser::EConnectionStatus Status = StoreBrowser->GetConnectionStatus();
1096 Возвращает (Status == FStoreBrowser::EConnectionStatus::Connected) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-985260"></a>

## UE::Insights::STraceStoreWindow::TraceList_GetMenuContent

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1103 · function

```
TSharedPtr<SWidget> UE::Insights::STraceStoreWindow::TraceList_GetMenuContent()
```

AST · строки 1103–1168

```
1105 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1106 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, NULL);
1108 Вызывает MenuBuilder.BeginSection("Misc")
1111 Объявляет — FMenuEntryParams MenuEntry;
1112 Записывает в MenuEntry.LabelOverride значение LOCTEXT("ContextMenu_Rename", "Rename...")
1113 Записывает в MenuEntry.InputBindingOverride значение LOCTEXT("ContextMenu_Rename_InputBinding", "F2")
1114 Записывает в MenuEntry.ToolTipOverride значение LOCTEXT("ContextMenu_Rename_ToolTip", "Starts renaming of the selected trace file.")
1115 Записывает в MenuEntry.IconOverride значение FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.Rename")
1116 Записывает в MenuEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &STraceStoreWindow::RenameSelectedTrace), FCanExecuteAction::CreateSP(this, &STraceStoreWindow::CanRenameSelectedTrace))
1119 Записывает в MenuEntry.UserInterfaceActionType значение EUserInterfaceActionType::Button
1120 Вызывает MenuBuilder.AddMenuEntry(MenuEntry)
1123 Объявляет — FMenuEntryParams MenuEntry;
1124 Записывает в MenuEntry.LabelOverride значение LOCTEXT("ContextMenu_Delete", "Delete")
1125 Записывает в MenuEntry.InputBindingOverride значение LOCTEXT("ContextMenu_Delete_InputBinding", "Del")
1126 Записывает в MenuEntry.ToolTipOverride значение LOCTEXT("ContextMenu_Delete_ToolTip", "Deletes the selected trace files.")
1127 Записывает в MenuEntry.IconOverride значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Delete")
1128 Записывает в MenuEntry.DirectActions значение FUIAction( FExecuteAction::CreateSP(this, &STraceStoreWindow::DeleteSelectedTraces), FCanExecuteAction::CreateSP(this, &STraceStoreWindow::CanDeleteSelectedTraces))
1131 Записывает в MenuEntry.UserInterfaceActionType значение EUserInterfaceActionType::Button
1132 Вызывает MenuBuilder.AddMenuEntry(MenuEntry)
1134 Вызывает MenuBuilder.AddSeparator()
1136 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_CopyTraceId", "Copy Trace Id"), LOCTEXT("ContextMenu_CopyTraceId_ToolTip", "Copies the unique id of the selected trace session."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &STraceStoreWindow::CopyTraceId), FCanExecuteAction::CreateSP(this, &STraceStoreWindow::CanCopyTraceId)), NAME_None, EUserInterfaceActionType::Button)
1146 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_CopyUri", "Copy Full Path"), LOCTEXT("ContextMenu_CopyUri_ToolTip", "Copies the full path of the selected trace file."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FUIAction( FExecuteAction::CreateSP(this, &STraceStoreWindow::CopyFullPath), FCanExecuteAction::CreateSP(this, &STraceStoreWindow::CanCopyFullPath)), NAME_None, EUserInterfaceActionType::Button)
1156 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ContextMenu_OpenContainingFolder", "Open Containing Folder"), LOCTEXT("ContextMenu_OpenContainingFolder_ToolTip", "Opens the containing folder of the selected trace file."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction( FExecuteAction::CreateSP(this, &STraceStoreWindow::OpenContainingFolder), FCanExecuteAction::CreateSP(this, &STraceStoreWindow::CanOpenContainingFolder)), NAME_None, EUserInterfaceActionType::Button)
1167 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985261"></a>

## UE::Insights::STraceStoreWindow::CanRenameSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1172 · function

```
bool UE::Insights::STraceStoreWindow::CanRenameSelectedTrace() const
```

AST · строки 1172–1182

```
1174 Если (!CanChangeStoreSettings())
1176   Возвращает false
1178 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1179 Возвращает SelectedTrace.IsValid() && SelectedTrace->HasValidId() && !SelectedTrace->IsLive()
```

<a id="sym-985262"></a>

## UE::Insights::STraceStoreWindow::RenameSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1186 · function

```
void UE::Insights::STraceStoreWindow::RenameSelectedTrace()
```

AST · строки 1186–1203

```
1188 Вызывает FSlateApplication::Get().CloseToolTip()
1190 Если (!CanRenameSelectedTrace())
1192   Завершает вызов без значения
1195 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1196 Вызывает SelectedTrace->StartRenaming()
1198 Объявляет — TSharedPtr<SEditableTextBox> RenameTextBox = SelectedTrace->GetRenameTextBox();
1199 Если (RenameTextBox.IsValid())
1201   Вызывает FSlateApplication::Get().SetKeyboardFocus(RenameTextBox.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-985263"></a>

## UE::Insights::STraceStoreWindow::CanDeleteSelectedTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1207 · function

```
bool UE::Insights::STraceStoreWindow::CanDeleteSelectedTraces() const
```

AST · строки 1207–1224

```
1209 Если (!CanChangeStoreSettings() || TraceListView->GetNumItemsSelected() == 0)
1212   Возвращает false
1215 Объявляет — TArray<TSharedPtr<FTraceViewModel>> SelectedTraces = TraceListView->GetSelectedItems();
1216 Перебор — for (const TSharedPtr<FTraceViewModel>& SelectedTrace : SelectedTraces)
1218   Если (SelectedTrace->HasValidId() && !SelectedTrace->IsLive())
1220     Возвращает true
1223 Возвращает false
```

<a id="sym-985264"></a>

## UE::Insights::STraceStoreWindow::DeleteSelectedTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1228 · function

```
void UE::Insights::STraceStoreWindow::DeleteSelectedTraces()
```

AST · строки 1228–1334

```
1230 Вызывает FSlateApplication::Get().CloseToolTip()
1232 Если (!CanDeleteSelectedTraces())
1234   Завершает вызов без значения
1237 Объявляет — TArray<TSharedPtr<FTraceViewModel>> TracesToDelete = TraceListView->GetSelectedItems();
1239 Вызывает TracesToDelete.RemoveAll([](const TSharedPtr<FTraceViewModel>& InTrace) { return !InTrace->HasValidId() || InTrace->IsLive(); })
1240 Если (TracesToDelete.Num() == 0)
1242   Завершает вызов без значения
1245 Если (bIsDeleteTraceConfirmWindowVisible)
1248   Объявляет — FText Title = LOCTEXT("ConfirmToDeleteTraceFile_Title", "Unreal Insights");
1249   Объявляет — TStringBuilder<2048> TraceFilesToDelete;
1250   Цикл — for (int32 TraceIndex = 0; TraceIndex < TracesToDelete.Num() && TraceIndex < 3; ++TraceIndex)
1252     Вызывает TraceFilesToDelete.Append(TracesToDelete[TraceIndex]->GetUri())
1253     Вызывает TraceFilesToDelete.Append(TEXT("\n"))
1255   Если (TracesToDelete.Num() > 3)
1257     Вызывает TraceFilesToDelete.Append(TEXT("...\n"))
1259   Объявляет — FText ConfirmMessage = FText::Format(LOCTEXT("ConfirmToDeleteTraceFile", "You are about to delete {0} trace {0}|plural(one=file,other=files):\n\n{1}\nPress OK to continue."), TracesToDelete.Num(), FText::FromStringView(TraceFilesToDelete.ToView()));
1261   Объявляет — EAppReturnType::Type OkToDelete = FMessageDialog::Open(EAppMsgType::OkCancel, ConfirmMessage, Title);
1262   Если (OkToDelete == EAppReturnType::Cancel)
1264     Завершает вызов без значения
1269 Объявляет — int32 TraceIndexToSelect = -1;
1270 Цикл — for (int32 TraceIndex = 0; TraceIndex < TracesToDelete.Num(); ++TraceIndex)
1272   Объявляет — FTraceViewModel* TraceVM = TracesToDelete[TraceIndex].Get();
1273   Объявляет — int32 FilteredTraceIndex = FilteredTraceViewModels.IndexOfByPredicate([TraceVM](const TSharedPtr<FTraceViewModel>& VM) { return VM.Get() == TraceVM; });
1274   Если (FilteredTraceIndex + 1 >= 0 && FilteredTraceIndex + 1 < FilteredTraceViewModels.Num() && !TraceListView->IsItemSelected(FilteredTraceViewModels[FilteredTraceIndex + 1]))
1278     Если (FilteredTraceIndex + 1> TraceIndexToSelect)
1280       Записывает в TraceIndexToSelect значение FilteredTraceIndex + 1
1283   Иначе
1284     Если (FilteredTraceIndex - 1 >= 0 && FilteredTraceIndex - 1 < FilteredTraceViewModels.Num() && !TraceListView->IsItemSelected(FilteredTraceViewModels[FilteredTraceIndex - 1]))
1288       Если (FilteredTraceIndex - 1 > TraceIndexToSelect)
1290         Записывает в TraceIndexToSelect значение FilteredTraceIndex - 1
1294 Объявляет — TSharedPtr<FTraceViewModel> TraceToSelect = (TraceIndexToSelect >= 0) ? FilteredTraceViewModels[TraceIndexToSelect] : nullptr;
1297 Объявляет — int32 NumDeletedTraces = 0;
1298 Цикл — for (int32 TraceIndex = 0; TraceIndex < TracesToDelete.Num(); ++TraceIndex)
1300   Объявляет — const TSharedPtr<FTraceViewModel>& TraceToDelete = TracesToDelete[TraceIndex];
1301   Если (DeleteTrace(TraceToDelete))
1303     Операция — ++NumDeletedTraces
1305     Вызывает TraceListView->SetItemSelection(TraceToDelete, false)
1307     Вызывает FilteredTraceViewModels.Remove(TraceToDelete)
1309     Вызывает TraceViewModels.Remove(TraceToDelete)
1310     Вызывает TraceViewModelMap.Remove(TraceToDelete->GetId())
1314 Если (NumDeletedTraces == TracesToDelete.Num())
1316   Объявляет — FText Message = FText::Format(LOCTEXT("DeleteSuccessFmt", "Successfully deleted {0} trace {0}|plural(one=file,other=files)."), NumDeletedTraces);
1317   Вызывает ShowSuccessMessage(Message)
1320   Если (TraceToSelect.IsValid())
1322     Вызывает TraceListView->SetItemSelection(TraceToSelect, true)
1323     Записывает в bIsUserSelectedTrace значение true
1326 Иначе
1328   Объявляет — FText Message = FText::Format(LOCTEXT("FailedToDeleteAllTracesFmt", "Deleted {0} trace {0}|plural(one=file,other=files). Failed to delete {1} trace {1}|plural(one=file,other=files)!"), NumDeletedTraces, TracesToDelete.Num() - NumDeletedTraces);
1330   Вызывает ShowFailMessage(Message)
1333 Вызывает OnTraceListChanged()
```

<a id="sym-985265"></a>

## UE::Insights::STraceStoreWindow::DeleteSelectedTraces::__anon5f33cd811002

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1239 · function

```
UE::Insights::STraceStoreWindow::DeleteSelectedTraces::__anon5f33cd811002(const TSharedPtr<FTraceViewModel>& InTrace)
```

Лямбда AST · строки 1239–1239

```
1239 Захват лямбды — []
1239 Возвращает !InTrace->HasValidId() || InTrace->IsLive()
```

<a id="sym-985266"></a>

## UE::Insights::STraceStoreWindow::DeleteSelectedTraces::__anon5f33cd811102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1273 · function

```
UE::Insights::STraceStoreWindow::DeleteSelectedTraces::__anon5f33cd811102(const TSharedPtr<FTraceViewModel>& VM)
```

Лямбда AST · строки 1273–1273

```
1273 Захват лямбды — [TraceVM]
1273 Возвращает VM.Get() == TraceVM
```

<a id="sym-985267"></a>

## UE::Insights::STraceStoreWindow::DeleteTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1338 · function

```
bool UE::Insights::STraceStoreWindow::DeleteTrace(const TSharedPtr<FTraceViewModel> & TraceToDelete)
```

AST · строки 1338–1382

```
1340 Объявляет — FString TraceName = TraceToDelete->GetName();
1341 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Deleting \"%ls\"...", *TraceName)
1343 Если (TraceToDelete->IsLive())
1345   Объявляет — FText Message = FText::Format(LOCTEXT("CannotDeleteLiveTraceFmt", "Cannot delete a live trace (\"{0}\")!"), FText::FromString(TraceName));
1346   Вызывает ShowFailMessage(Message)
1347   Возвращает false
1350 Объявляет — FString TraceFile = TraceToDelete->GetUri();
1351 Если (!FPaths::FileExists(TraceFile) || !IFileManager::Get().Delete(*TraceFile))
1353   Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to delete trace file (\"%ls\")!", *TraceFile)
1355   Объявляет — FText Message = FText::Format(LOCTEXT("DeleteFailFmt", "Failed to delete \"{0}\"!"), FText::FromString(TraceName));
1356   Вызывает ShowFailMessage(Message)
1357   Возвращает false
1360 Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Deleted utrace file (\"%ls\").", *TraceFile)
1362 Объявляет — FString CacheFile = FPaths::ChangeExtension(TraceFile, TEXT("ucache"));
1363 Если (FPaths::FileExists(CacheFile))
1365   Если (IFileManager::Get().Delete(*CacheFile))
1367     Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Deleted ucache file (\"%ls\").", *CacheFile)
1372 Объявляет — const FString SidecarFile = TraceFile + TEXT(".ini");
1373 Если (FPaths::FileExists(SidecarFile))
1375   Если (IFileManager::Get().Delete(*SidecarFile))
1377     Вызывает UE_LOGF(LogInsightsFrontend, Verbose, "[TraceStore] Deleted sidecar ini file (\"%ls\").", *SidecarFile)
1381 Возвращает true
```

<a id="sym-985268"></a>

## UE::Insights::STraceStoreWindow::CanCopyTraceId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1386 · function

```
bool UE::Insights::STraceStoreWindow::CanCopyTraceId() const
```

AST · строки 1386–1390

```
1388 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1389 Возвращает SelectedTrace.IsValid() && SelectedTrace->HasValidId()
```

<a id="sym-985269"></a>

## UE::Insights::STraceStoreWindow::CopyTraceId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1394 · function

```
void UE::Insights::STraceStoreWindow::CopyTraceId()
```

AST · строки 1394–1402

```
1396 Если (CanCopyTraceId())
1398   Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1399   Объявляет — FString ClipboardText = FString::Printf(TEXT("0x%X"), SelectedTrace->GetId());
1400   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ClipboardText)
```

<a id="sym-985270"></a>

## UE::Insights::STraceStoreWindow::CanCopyFullPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1406 · function

```
bool UE::Insights::STraceStoreWindow::CanCopyFullPath() const
```

AST · строки 1406–1410

```
1408 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1409 Возвращает SelectedTrace.IsValid() && SelectedTrace->HasValidId()
```

<a id="sym-985271"></a>

## UE::Insights::STraceStoreWindow::CopyFullPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1414 · function

```
void UE::Insights::STraceStoreWindow::CopyFullPath()
```

AST · строки 1414–1421

```
1416 Если (CanCopyFullPath())
1418   Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1419   Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedTrace->GetUri())
```

<a id="sym-985272"></a>

## UE::Insights::STraceStoreWindow::CanOpenContainingFolder

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1425 · function

```
bool UE::Insights::STraceStoreWindow::CanOpenContainingFolder() const
```

AST · строки 1425–1433

```
1427 Если (!CanChangeStoreSettings())
1429   Возвращает false
1431 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1432 Возвращает SelectedTrace.IsValid() && SelectedTrace->HasValidId()
```

<a id="sym-985273"></a>

## UE::Insights::STraceStoreWindow::OpenContainingFolder

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1437 · function

```
void UE::Insights::STraceStoreWindow::OpenContainingFolder()
```

AST · строки 1437–1446

```
1439 Вызывает FSlateApplication::Get().CloseToolTip()
1441 Если (CanOpenContainingFolder())
1443   Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
1444   Вызывает FPlatformProcess::ExploreFolder(*SelectedTrace->GetUri())
```

<a id="sym-985274"></a>

## UE::Insights::STraceStoreWindow::HasAnyLiveTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1450 · function

```
bool UE::Insights::STraceStoreWindow::HasAnyLiveTrace() const
```

AST · строки 1450–1453

```
1452 Возвращает TraceViewModels.FindByPredicate([](const TSharedPtr<FTraceViewModel>& Trace) { return Trace->IsLive(); }) != nullptr
```

<a id="sym-985275"></a>

## UE::Insights::STraceStoreWindow::HasAnyLiveTrace::__anon5f33cd811202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1452 · function

```
UE::Insights::STraceStoreWindow::HasAnyLiveTrace::__anon5f33cd811202(const TSharedPtr<FTraceViewModel>& Trace)
```

Лямбда AST · строки 1452–1452

```
1452 Захват лямбды — []
1452 Возвращает Trace->IsLive()
```

<a id="sym-985276"></a>

## UE::Insights::STraceStoreWindow::ShowSplashScreenOverlay

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1457 · function

```
void UE::Insights::STraceStoreWindow::ShowSplashScreenOverlay()
```

Выполняет присваивание SplashScreenOverlayFadeTime из 3.5f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1457–1460

```
1459 Записывает в SplashScreenOverlayFadeTime значение 3.5f
```

<a id="sym-985277"></a>

## UE::Insights::STraceStoreWindow::TickSplashScreenOverlay

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1464 · function

```
void UE::Insights::STraceStoreWindow::TickSplashScreenOverlay(const float InDeltaTime)
```

AST · строки 1464–1470

```
1466 Если (SplashScreenOverlayFadeTime > 0.0f)
1468   Записывает в SplashScreenOverlayFadeTime значение FMath::Max(0.0f, SplashScreenOverlayFadeTime - InDeltaTime)
```

<a id="sym-985278"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlayOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1474 · function

```
float UE::Insights::STraceStoreWindow::SplashScreenOverlayOpacity() const
```

AST · строки 1474–1488

```
1476 Объявляет — constexpr float FadeInStartTime = 3.5f;
1477 Объявляет — constexpr float FadeInEndTime = 3.0f;
1478 Объявляет — constexpr float FadeOutStartTime = 1.0f;
1479 Объявляет — constexpr float FadeOutEndTime = 0.0f;
1481 Объявляет — const float Opacity = SplashScreenOverlayFadeTime > FadeInStartTime ? 0.0f : SplashScreenOverlayFadeTime > FadeInEndTime ? 1.0f - (SplashScreenOverlayFadeTime - FadeInEndTime) / (FadeInStartTime - FadeInEndTime) : SplashScreenOverlayFadeTime > FadeOutStartTime ? 1.0f : SplashScreenOverlayFadeTime > FadeOutEndTime ? (SplashScreenOverlayFadeTime - FadeOutEndTime) / (FadeOutStartTime - FadeOutEndTime) : 0.0f;
1487 Возвращает Opacity
```

<a id="sym-985279"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_Visibility

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1492 · function

```
EVisibility UE::Insights::STraceStoreWindow::SplashScreenOverlay_Visibility() const
```

AST · строки 1492–1495

```
1494 Возвращает SplashScreenOverlayFadeTime > 0.0f ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-985280"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_ColorAndOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1499 · function

```
FSlateColor UE::Insights::STraceStoreWindow::SplashScreenOverlay_ColorAndOpacity() const
```

AST · строки 1499–1502

```
1501 Возвращает FSlateColor(FLinearColor(0.7f, 0.7f, 0.7f, SplashScreenOverlayOpacity()))
```

<a id="sym-985281"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_TextColorAndOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1506 · function

```
FSlateColor UE::Insights::STraceStoreWindow::SplashScreenOverlay_TextColorAndOpacity() const
```

AST · строки 1506–1509

```
1508 Возвращает FSlateColor(FLinearColor(0.8f, 0.8f, 0.8f, SplashScreenOverlayOpacity()))
```

<a id="sym-985282"></a>

## UE::Insights::STraceStoreWindow::GetSplashScreenOverlayText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1513 · function

```
FText UE::Insights::STraceStoreWindow::GetSplashScreenOverlayText() const
```

AST · строки 1513–1516

```
1515 Возвращает FText::Format(LOCTEXT("StartAnalysis", "Starting analysis...\n{0}"), FText::FromString(SplashScreenOverlayTraceFile))
```

<a id="sym-985283"></a>

## UE::Insights::STraceStoreWindow::RefreshTraces_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1520 · function

```
FReply UE::Insights::STraceStoreWindow::RefreshTraces_OnClicked()
```

AST · строки 1520–1524

```
1522 Вызывает RefreshTraceList()
1523 Возвращает FReply::Handled()
```

<a id="sym-985284"></a>

## UE::Insights::STraceStoreWindow::GetColorByPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1528 · function

```
FSlateColor UE::Insights::STraceStoreWindow::GetColorByPath(const FString & Uri)
```

AST · строки 1528–1541

```
1530 Объявляет — const FStringView UriBase = FPathViews::GetPath(Uri);
1531 Объявляет — const TSharedPtr<FTraceDirectoryModel>* Dir = WatchDirectoriesModel.FindByPredicate([&](const TSharedPtr<FTraceDirectoryModel>& Dir) { return FPathViews::Equals(UriBase, Dir->Path); });
1535 Если (Dir)
1537   Возвращает FAppStyle::Get().GetSlateColor((*Dir)->Color)
1540 Возвращает FSlateColor::UseForeground()
```

<a id="sym-985285"></a>

## UE::Insights::STraceStoreWindow::GetColorByPath::__anon5f33cd811302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1532 · function

```
UE::Insights::STraceStoreWindow::GetColorByPath::__anon5f33cd811302(const TSharedPtr<FTraceDirectoryModel>& Dir)
```

Лямбда AST · строки 1532–1534

```
1531 Захват лямбды — [&]
1533 Возвращает FPathViews::Equals(UriBase, Dir->Path)
```

<a id="sym-985286"></a>

## UE::Insights::STraceStoreWindow::RefreshTraceList

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1545 · function

```
void UE::Insights::STraceStoreWindow::RefreshTraceList()
```

AST · строки 1545–1699

```
1547 Объявляет — FStopwatch StopwatchTotal;
1548 Вызывает StopwatchTotal.Start()
1550 Объявляет — int32 AddedTraces = 0;
1551 Объявляет — int32 RemovedTraces = 0;
1552 Объявляет — int32 UpdatedTraces = 0;
1553 Объявляет — bool bSettingsChanged = false;
1556 Вызывает StoreBrowser->LockSettings()
1558 Объявляет — const uint32 NewSettingsChangeSerial = StoreBrowser->GetSettingsChangeSerial();
1559 Если (NewSettingsChangeSerial != SettingsChangeSerial)
1561   Записывает в SettingsChangeSerial значение NewSettingsChangeSerial
1566   Если (!StoreBrowser->GetHost().Equals(TEXT("127.0.0.1")) && ServerControls.Num() == 1)
1568     Вызывает ServerControls.Emplace(*StoreBrowser->GetHost(), StoreBrowser->GetStorePort(), FAppStyle::Get().GetStyleSetName())
1572   Если (StoreHostTextBox)
1574     Вызывает StoreHostTextBox->SetText(FText::FromString(StoreBrowser->GetHost()))
1578   Если (StoreDirTextBox)
1580     Вызывает StoreDirTextBox->SetText(FText::FromString(StoreBrowser->GetStoreDirectory()))
1584   Вызывает StoreDirectoryModel.Empty(1)
1585   Вызывает StoreDirectoryModel.Push(MakeShared<FTraceDirectoryModel>( FString(StoreBrowser->GetStoreDirectory()), NAME_None, ETraceDirOperations::ModifyStore|ETraceDirOperations::Explore ))
1590   Если (StoreDirListView)
1592     Вызывает StoreDirListView->RequestListRefresh()
1596   Объявляет — static const FName DirColor[] = { FName("Colors.AccentBlue"), FName("Colors.AccentGreen"), FName("Colors.AccentYellow"), FName("Colors.AccentOrange"), FName("Colors.AccentPurple"), FName("Colors.AccentPink") };
1605   Объявляет — int32 ColorIdx = 0;
1606   Вызывает WatchDirectoriesModel.Empty()
1607   Перебор — for (const auto& Dir : StoreBrowser->GetWatchDirectories())
1609     Вызывает WatchDirectoriesModel.Emplace(MakeShared<FTraceDirectoryModel>( FString(Dir), DirColor[ColorIdx], ETraceDirOperations::Delete|ETraceDirOperations::Explore ))
1614     Записывает в ColorIdx значение FMath::WrapExclusive(++ColorIdx, (int32)0, int32(UE_ARRAY_COUNT(DirColor)))
1616   Если (WatchDirsListView)
1618     Вызывает WatchDirsListView->RequestListRefresh()
1621   Записывает в bSettingsChanged значение true
1624 Вызывает StoreBrowser->UnlockSettings()
1625 Вызывает StoreBrowser->LockTraces()
1627 Объявляет — const uint32 NewTracesChangeSerial = StoreBrowser->GetTracesChangeSerial();
1628 Если (NewTracesChangeSerial != TracesChangeSerial || bSettingsChanged)
1630   Записывает в TracesChangeSerial значение NewTracesChangeSerial
1633   Объявляет — const TArray<TSharedPtr<FStoreBrowserTraceInfo>>& InTraces = StoreBrowser->GetTraces();
1634   Объявляет — const TMap<uint32, TSharedPtr<FStoreBrowserTraceInfo>>& InTraceMap = StoreBrowser->GetTraceMap();
1638   Объявляет — int32 TraceViewModelCount = TraceViewModels.Num();
1639   Цикл — for (int32 TraceIndex = 0; TraceIndex < TraceViewModelCount; ++TraceIndex)
1641     Объявляет — FTraceViewModel& Trace = *TraceViewModels[TraceIndex];
1642     Объявляет — const TSharedPtr<FStoreBrowserTraceInfo>* InTracePtrPtr = InTraceMap.Find(Trace.GetId());
1643     Если (!InTracePtrPtr)
1646       Операция — RemovedTraces++
1647       Вызывает TraceViewModels.RemoveAtSwap(TraceIndex)
1648       Вызывает TraceViewModelMap.Remove(Trace.GetId())
1649       Операция — TraceIndex--
1650       Операция — TraceViewModelCount--
1656   Перебор — for (const TSharedPtr<FStoreBrowserTraceInfo>& InTracePtr : InTraces)
1658     Объявляет — const FStoreBrowserTraceInfo& SourceTrace = *InTracePtr;
1659     Объявляет — TSharedPtr<FTraceViewModel>* TracePtrPtr = TraceViewModelMap.Find(SourceTrace.TraceId);
1660     Если (TracePtrPtr)
1662       Объявляет — FTraceViewModel& Trace = **TracePtrPtr;
1663       Если (Trace.GetChangeSerial() != SourceTrace.ChangeSerial || bSettingsChanged)
1666         Операция — UpdatedTraces++
1667         Вызывает UpdateTrace(Trace, SourceTrace)
1670     Иначе
1673       Операция — AddedTraces++
1674       Объявляет — TSharedPtr<FTraceViewModel> TracePtr = MakeShared<FTraceViewModel>();
1675       Вызывает TracePtr->SetId(SourceTrace.TraceId)
1676       Вызывает UpdateTrace(*TracePtr, SourceTrace)
1677       Вызывает TraceViewModels.Add(TracePtr)
1678       Вызывает TraceViewModelMap.Add(TracePtr->GetId(), TracePtr)
1683 Вызывает StoreBrowser->UnlockTraces()
1686 Если (AddedTraces > 0 || RemovedTraces > 0)
1689   Вызывает OnTraceListChanged()
1692 Вызывает StopwatchTotal.Stop()
1693 Объявляет — const double Duration = StopwatchTotal.GetAccumulatedTime();
1694 Если ((Duration > 0.0001) && (UpdatedTraces > 0 || AddedTraces > 0 || RemovedTraces > 0))
1696   Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] The trace list refreshed in %.0f ms (%d traces : %d updated, %d added, %d removed).", Duration * 1000.0, TraceViewModels.Num(), UpdatedTraces, AddedTraces, RemovedTraces)
```

<a id="sym-985287"></a>

## UE::Insights::STraceStoreWindow::IsConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1703 · function

```
bool UE::Insights::STraceStoreWindow::IsConnected() const
```

AST · строки 1703–1706

```
1705 Возвращает StoreBrowser->GetConnectionStatus() == FStoreBrowser::EConnectionStatus::Connected
```

<a id="sym-985288"></a>

## UE::Insights::STraceStoreWindow::UpdateTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1710 · function

```
void UE::Insights::STraceStoreWindow::UpdateTrace(FTraceViewModel & InOutTrace,const FStoreBrowserTraceInfo & InSourceTrace)
```

AST · строки 1710–1771

```
1712 Вызывает check(InOutTrace.GetId() == InSourceTrace.TraceId)
1714 Вызывает InOutTrace.SetChangeSerial(InSourceTrace.ChangeSerial)
1716 Вызывает InOutTrace.SetName(InSourceTrace.Name)
1717 Вызывает InOutTrace.SetUri(InSourceTrace.Uri)
1718 Вызывает InOutTrace.SetDirectoryColor(GetColorByPath(InSourceTrace.Uri))
1720 Вызывает InOutTrace.SetTimestamp(InSourceTrace.Timestamp)
1721 Вызывает InOutTrace.SetSize(InSourceTrace.Size)
1723 Вызывает InOutTrace.SetIsLive(InSourceTrace.bIsLive)
1724 Вызывает InOutTrace.SetIpAddress(InSourceTrace.IpAddress)
1727 Если (!InOutTrace.IsMetadataUpdated() && InSourceTrace.MetadataUpdateCount == 0)
1729   Вызывает InOutTrace.SetIsMetadataUpdated(true)
1730   Вызывает InOutTrace.SetPlatform(InSourceTrace.Platform)
1731   Если (!InSourceTrace.ProjectName.IsEmpty())
1733     Вызывает InOutTrace.SetAppName(InSourceTrace.ProjectName)
1735   Иначе
1737     Вызывает InOutTrace.SetAppName(InSourceTrace.AppName)
1739   Вызывает InOutTrace.SetBuildConfiguration(InSourceTrace.ConfigurationType)
1740   Вызывает InOutTrace.SetBuildTarget(InSourceTrace.TargetType)
1741   Вызывает InOutTrace.SetBuildVersion(InSourceTrace.BuildVersion)
1742   Вызывает InOutTrace.SetBuildBranch(InSourceTrace.Branch)
1743   Вызывает InOutTrace.SetChangelist(InSourceTrace.Changelist)
1744   Вызывает InOutTrace.SetEngineVersion(InSourceTrace.EngineVersion)
1745   Вызывает InOutTrace.SetCommandLine(InSourceTrace.CommandLine)
1746   Вызывает InOutTrace.SetVFSPaths(InSourceTrace.VFSPaths)
1749 Объявляет — const FInsightsFrontendSettings& Settings = GetSettings();
1752 Если (InOutTrace.IsLive() && InOutTrace.IsMetadataUpdated() && Settings.IsAutoStartAnalysisEnabled() && // is auto start enabled? !AutoStartedSessions.Contains(InOutTrace.GetId()))
1757   Объявляет — const FString& AutoStartPlatformFilterStr = Settings.GetAutoStartAnalysisPlatform();
1758   Объявляет — const FString& AutoStartAppNameFilterStr = Settings.GetAutoStartAnalysisAppName();
1761   Если ((AutoStartPlatformFilterStr.IsEmpty() || FCString::Strcmp(*AutoStartPlatformFilterStr, *InOutTrace.GetPlatform()) == 0) && (AutoStartAppNameFilterStr.IsEmpty() || FCString::Strcmp(*AutoStartAppNameFilterStr, *InOutTrace.GetAppName()) == 0) && (AutoStartConfigurationTypeFilter == EBuildConfiguration::Unknown || AutoStartConfigurationTypeFilter == InOutTrace.GetBuildConfiguration()) && (AutoStartTargetTypeFilter == EBuildTargetType::Unknown || AutoStartTargetTypeFilter == InOutTrace.GetBuildTarget()))
1766     Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Auto starting analysis for trace with id 0x%08X...", InOutTrace.GetId())
1767     Вызывает AutoStartedSessions.Add(InOutTrace.GetId())
1768     Вызывает OpenTraceSession(InOutTrace.GetId())
```

<a id="sym-985289"></a>

## UE::Insights::STraceStoreWindow::OnTraceListChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1775 · function

```
void UE::Insights::STraceStoreWindow::OnTraceListChanged()
```

AST · строки 1775–1780

```
1777 Вызывает UpdateFiltering()
1778 Вызывает UpdateSorting()
1779 Вызывает UpdateTraceListView()
```

<a id="sym-985290"></a>

## UE::Insights::STraceStoreWindow::UpdateTraceListView

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1784 · function

```
void UE::Insights::STraceStoreWindow::UpdateTraceListView()
```

AST · строки 1784–1854

```
1786 Если (!TraceListView)
1788   Завершает вызов без значения
1791 Объявляет — TArray<TSharedPtr<FTraceViewModel>> NewSelectedTraces;
1792 Если (bIsUserSelectedTrace)
1795   Объявляет — TArray<TSharedPtr<FTraceViewModel>> SelectedTraces = TraceListView->GetSelectedItems();
1796   Перебор — for (const TSharedPtr<FTraceViewModel>& SelectedTrace : SelectedTraces)
1798     Объявляет — TSharedPtr<FTraceViewModel>* FoundNewTrace = TraceViewModelMap.Find(SelectedTrace->GetId());
1799     Если (!FoundNewTrace)
1801       Записывает в FoundNewTrace значение TraceViewModels.FindByPredicate([SelectedTrace](const TSharedPtr<FTraceViewModel>& Trace) { return Trace->HasSameUri(*SelectedTrace); })
1803     Если (!FoundNewTrace)
1805       Записывает в FoundNewTrace значение TraceViewModels.FindByPredicate([SelectedTrace](const TSharedPtr<FTraceViewModel>& Trace) { return Trace->HasSameName(*SelectedTrace); })
1807     Если (FoundNewTrace)
1809       Вызывает NewSelectedTraces.Add(*FoundNewTrace)
1814 Объявляет — double DistanceFromTop = TraceListView->GetScrollDistance().Y;
1815 Объявляет — double DistanceFromBottom = TraceListView->GetScrollDistanceRemaining().Y;
1817 Вызывает TraceListView->RebuildList()
1820 Если (NewSelectedTraces.Num() == 0 && FilteredTraceViewModels.Num() > 0)
1822   Если ((SortColumn == FTraceListColumns::Date && SortMode == EColumnSortMode::Ascending) || (SortColumn == FTraceListColumns::Status && SortMode == EColumnSortMode::Ascending))
1826     Вызывает NewSelectedTraces.Add(FilteredTraceViewModels.Last())
1827     Записывает в DistanceFromTop значение 1.0
1828     Записывает в DistanceFromBottom значение 0.0
1830   Иначе
1833     Вызывает NewSelectedTraces.Add(FilteredTraceViewModels[0])
1834     Записывает в DistanceFromTop значение 0.0
1835     Записывает в DistanceFromBottom значение 1.0
1839 Если (FMath::IsNearlyZero(DistanceFromBottom, 1.0E-8))
1841   Вызывает TraceListView->ScrollToBottom()
1843 Иначе
1843   Если (FMath::IsNearlyZero(DistanceFromTop, 1.0E-8))
1845     Вызывает TraceListView->ScrollToTop()
1849 Если (NewSelectedTraces.Num() > 0)
1851   Вызывает TraceListView->ClearSelection()
1852   Вызывает TraceListView->SetItemSelection(NewSelectedTraces, true)
```

<a id="sym-985291"></a>

## UE::Insights::STraceStoreWindow::UpdateTraceListView::__anon5f33cd811402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1801 · function

```
UE::Insights::STraceStoreWindow::UpdateTraceListView::__anon5f33cd811402(const TSharedPtr<FTraceViewModel>& Trace)
```

Лямбда AST · строки 1801–1801

```
1801 Захват лямбды — [SelectedTrace]
1801 Возвращает Trace->HasSameUri(*SelectedTrace)
```

<a id="sym-985292"></a>

## UE::Insights::STraceStoreWindow::UpdateTraceListView::__anon5f33cd811502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1805 · function

```
UE::Insights::STraceStoreWindow::UpdateTraceListView::__anon5f33cd811502(const TSharedPtr<FTraceViewModel>& Trace)
```

Лямбда AST · строки 1805–1805

```
1805 Захват лямбды — [SelectedTrace]
1805 Возвращает Trace->HasSameName(*SelectedTrace)
```

<a id="sym-985293"></a>

## UE::Insights::STraceStoreWindow::GetSingleSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1858 · function

```
TSharedPtr<FTraceViewModel> UE::Insights::STraceStoreWindow::GetSingleSelectedTrace() const
```

AST · строки 1858–1861

```
1860 Возвращает (TraceListView->GetNumItemsSelected() == 1) ? TraceListView->GetSelectedItems()[0] : nullptr
```

<a id="sym-985294"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnSelectionChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1865 · function

```
void UE::Insights::STraceStoreWindow::TraceList_OnSelectionChanged(TSharedPtr<FTraceViewModel> TraceSession,ESelectInfo::Type SelectInfo)
```

AST · строки 1865–1871

```
1867 Если (SelectInfo != ESelectInfo::Direct)
1869   Записывает в bIsUserSelectedTrace значение true
```

<a id="sym-985295"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnMouseButtonDoubleClick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1875 · function

```
void UE::Insights::STraceStoreWindow::TraceList_OnMouseButtonDoubleClick(TSharedPtr<FTraceViewModel> TraceSession)
```

Передаёт управление OpenTraceSession с аргументами TraceSession. Сам вызов записан как отдельная инструкция.

AST · строки 1875–1878

```
1877 Вызывает OpenTraceSession(TraceSession)
```

<a id="sym-985296"></a>

## UE::Insights::STraceStoreWindow::AutoStart_IsChecked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1882 · function

```
ECheckBoxState UE::Insights::STraceStoreWindow::AutoStart_IsChecked() const
```

AST · строки 1882–1885

```
1884 Возвращает GetSettings().IsAutoStartAnalysisEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-985297"></a>

## UE::Insights::STraceStoreWindow::AutoStart_OnCheckStateChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1889 · function

```
void UE::Insights::STraceStoreWindow::AutoStart_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 1889–1897

```
1891 Если (AutoStart_IsChecked() == NewState)
1893   Завершает вызов без значения
1896 Вызывает GetSettings().SetAndSaveAutoStartAnalysis(!GetSettings().IsAutoStartAnalysisEnabled())
```

<a id="sym-985298"></a>

## UE::Insights::STraceStoreWindow::AutoConnect_IsChecked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1901 · function

```
ECheckBoxState UE::Insights::STraceStoreWindow::AutoConnect_IsChecked() const
```

AST · строки 1901–1904

```
1903 Возвращает GetSettings().IsAutoConnectEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-985299"></a>

## UE::Insights::STraceStoreWindow::AutoConnect_OnCheckStateChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1908 · function

```
void UE::Insights::STraceStoreWindow::AutoConnect_OnCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 1908–1925

```
1910 Если (AutoConnect_IsChecked() == NewState)
1912   Завершает вызов без значения
1915 Вызывает GetSettings().SetAndSaveAutoConnect(!GetSettings().IsAutoConnectEnabled())
1917 Если (GetSettings().IsAutoConnectEnabled())
1919   Вызывает EnableAutoConnect()
1921 Иначе
1923   Вызывает DisableAutoConnect()
```

<a id="sym-985300"></a>

## UE::Insights::STraceStoreWindow::EnableAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1929 · function

```
void UE::Insights::STraceStoreWindow::EnableAutoConnect()
```

AST · строки 1929–1949

```
1931 Ветка препроцессора — #if PLATFORM_WINDOWS
1932   Вызывает ensure(AutoConnectEvent == nullptr)
1935   Записывает в AutoConnectEvent значение CreateEvent(NULL, true, false, TEXT("Local\\UnrealInsightsAutoConnect"))
1936   Если (AutoConnectEvent == nullptr || GetLastError() != ERROR_SUCCESS)
1938     Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to create AutoConnect event.")
1940   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
1941     Вызывает ensure(AutoConnectEvent == SEM_FAILED)
1942     Вызывает sem_unlink("/UnrealInsightsAutoConnect")
1943     Записывает в AutoConnectEvent значение sem_open("/UnrealInsightsAutoConnect", O_CREAT | O_WRONLY | O_EXCL, 0644, 1)
1944     Если (AutoConnectEvent == SEM_FAILED)
1946       Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to create AutoConnect semaphore: %d", errno)
```

<a id="sym-985301"></a>

## UE::Insights::STraceStoreWindow::DisableAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1953 · function

```
void UE::Insights::STraceStoreWindow::DisableAutoConnect()
```

AST · строки 1953–1972

```
1955 Ветка препроцессора — #if PLATFORM_WINDOWS
1956   Если (AutoConnectEvent != nullptr)
1958     Вызывает CloseHandle(AutoConnectEvent)
1959     Записывает в AutoConnectEvent значение nullptr
1961   Ветка препроцессора — #elif PLATFORM_MAC || PLATFORM_LINUX
1962     Если (AutoConnectEvent != SEM_FAILED)
1964       Вызывает sem_close(AutoConnectEvent)
1965       Записывает в AutoConnectEvent значение SEM_FAILED
1966       Если (sem_unlink("/UnrealInsightsAutoConnect"))
1968         Вызывает UE_LOGF(LogInsightsFrontend, Warning, "[TraceStore] Failed to remove AutoConnect semaphore: %d", errno)
```

<a id="sym-985302"></a>

## UE::Insights::STraceStoreWindow::Tick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1976 · function

```
void UE::Insights::STraceStoreWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1976–1978

```
1977 Пустое тело функции.
```

<a id="sym-985303"></a>

## UE::Insights::STraceStoreWindow::CoreTick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 1982 · function

```
bool UE::Insights::STraceStoreWindow::CoreTick(float DeltaTime)
```

AST · строки 1982–2008

```
1985 Объявляет — static uint64 NextTimestamp = 0;
1986 Объявляет — uint64 Time = FPlatformTime::Cycles64();
1987 Если (Time > NextTimestamp)
1989   Объявляет — const uint64 WaitTime = static_cast<uint64>(0.5 / FPlatformTime::GetSecondsPerCycle64());
1990   Записывает в NextTimestamp значение Time + WaitTime
1991   Вызывает RefreshTraceList()
1993   Если (bFilterStatsTextIsDirty)
1995     Вызывает UpdateFilterStatsText()
1999 Если (bSetKeyboardFocusOnNextTick)
2001   Записывает в bSetKeyboardFocusOnNextTick значение false
2002   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
2003   Вызывает FSlateApplication::Get().SetKeyboardFocus(TraceListView)
2006 Вызывает TickSplashScreenOverlay(DeltaTime)
2007 Возвращает true
```

<a id="sym-985304"></a>

## UE::Insights::STraceStoreWindow::UpdateActiveDuration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2012 · function

```
EActiveTimerReturnType UE::Insights::STraceStoreWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

AST · строки 2012–2018

```
2014 Обновляет DurationActive операцией += с InDeltaTime
2017 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-985305"></a>

## UE::Insights::STraceStoreWindow::OnMouseEnter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2022 · function

```
void UE::Insights::STraceStoreWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 2022–2030

```
2024 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
2026 Если (!ActiveTimerHandle.IsValid())
2028   Записывает в ActiveTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &STraceStoreWindow::UpdateActiveDuration))
```

<a id="sym-985306"></a>

## UE::Insights::STraceStoreWindow::OnMouseLeave

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2034 · function

```
void UE::Insights::STraceStoreWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2034–2043

```
2036 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
2038 Объявляет — auto PinnedActiveTimerHandle = ActiveTimerHandle.Pin();
2039 Если (PinnedActiveTimerHandle.IsValid())
2041   Вызывает UnRegisterActiveTimer(PinnedActiveTimerHandle.ToSharedRef())
```

<a id="sym-985307"></a>

## UE::Insights::STraceStoreWindow::OnKeyDown

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2047 · function

```
FReply UE::Insights::STraceStoreWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2047–2074

```
2052 Если (InKeyEvent.GetKey() == EKeys::F5)
2054   Вызывает StoreBrowser->Refresh()
2055   Записывает в SettingsChangeSerial значение 0
2056   Записывает в TracesChangeSerial значение 0
2057   Вызывает TraceViewModels.Reset()
2058   Вызывает TraceViewModelMap.Reset()
2059   Вызывает OnTraceListChanged()
2060   Возвращает FReply::Handled()
2062 Иначе
2062   Если (InKeyEvent.GetKey() == EKeys::F2)
2064     Вызывает RenameSelectedTrace()
2065     Возвращает FReply::Handled()
2067   Иначе
2067     Если (InKeyEvent.GetKey() == EKeys::Delete)
2069       Вызывает DeleteSelectedTraces()
2070       Возвращает FReply::Handled()
2073 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-985308"></a>

## UE::Insights::STraceStoreWindow::OnDragOver

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2078 · function

```
FReply UE::Insights::STraceStoreWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2078–2102

```
2080 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
2081 Если (DragDropOp.IsValid())
2083   Если (DragDropOp->HasFiles())
2085     Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
2086     Если (Files.Num() == 1)
2088       Объявляет — const FString DraggedFileExtension = FPaths::GetExtension(Files[0], true);
2089       Если (DraggedFileExtension == TEXT(".utrace"))
2091         Возвращает FReply::Handled()
2093       Если (DraggedFileExtension == TEXT(".csv") || DraggedFileExtension == TEXT(".tsv"))
2095         Возвращает FReply::Handled()
2101 Возвращает SCompoundWidget::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-985309"></a>

## UE::Insights::STraceStoreWindow::OnDrop

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2106 · function

```
FReply UE::Insights::STraceStoreWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2106–2134

```
2108 Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
2109 Если (DragDropOp.IsValid())
2111   Если (DragDropOp->HasFiles())
2114     Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
2115     Если (Files.Num() == 1)
2117       Объявляет — const FString DraggedFileExtension = FPaths::GetExtension(Files[0], true);
2118       Если (DraggedFileExtension == TEXT(".utrace"))
2120         Вызывает OpenTraceFile(Files[0])
2121         Возвращает FReply::Handled()
2124       Если (DraggedFileExtension == TEXT(".csv") || DraggedFileExtension == TEXT(".tsv"))
2126         Вызывает TableImporter->ImportFile(Files[0])
2127         Возвращает FReply::Handled()
2133 Возвращает SCompoundWidget::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-985310"></a>

## UE::Insights::STraceStoreWindow::Open_IsEnabled

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2138 · function

```
bool UE::Insights::STraceStoreWindow::Open_IsEnabled() const
```

AST · строки 2138–2142

```
2140 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
2141 Возвращает SelectedTrace.IsValid() && SelectedTrace->HasValidId()
```

<a id="sym-985311"></a>

## UE::Insights::STraceStoreWindow::Open_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2146 · function

```
FReply UE::Insights::STraceStoreWindow::Open_OnClicked()
```

AST · строки 2146–2151

```
2148 Объявляет — TSharedPtr<FTraceViewModel> SelectedTrace = GetSingleSelectedTrace();
2149 Вызывает OpenTraceSession(SelectedTrace)
2150 Возвращает FReply::Handled()
```

<a id="sym-985312"></a>

## UE::Insights::STraceStoreWindow::ShowOpenTraceFileDialog

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2155 · function

```
bool UE::Insights::STraceStoreWindow::ShowOpenTraceFileDialog(FString & OutTraceFile) const
```

AST · строки 2155–2190

```
2157 Если (OpenTraceFileDefaultDirectory.IsEmpty())
2159   Записывает в OpenTraceFileDefaultDirectory значение FPaths::ConvertRelativePathToFull(TraceStoreConnection->GetStoreDir())
2162 Объявляет — TArray<FString> OutFiles;
2163 Объявляет — bool bOpened = false;
2165 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
2166 Если (DesktopPlatform != nullptr)
2168   Вызывает FSlateApplication::Get().CloseToolTip()
2170   Записывает в bOpened значение DesktopPlatform->OpenFileDialog ( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT("LoadTrace_FileDesc", "Open trace file...").ToString(), OpenTraceFileDefaultDirectory, TEXT(""), LOCTEXT("LoadTrace_FileFilter", "Trace files (*.utrace)|*.utrace|All files (*.*)|*.*").ToString(), EFileDialogFlags::None, OutFiles )
2182 Если (bOpened == true && OutFiles.Num() == 1)
2184   Записывает в OutTraceFile значение OutFiles[0]
2185   Записывает в OpenTraceFileDefaultDirectory значение FPaths::GetPath(OutTraceFile)
2186   Возвращает true
2189 Возвращает false
```

<a id="sym-985313"></a>

## UE::Insights::STraceStoreWindow::OpenTraceFile

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2194 · function

```
void UE::Insights::STraceStoreWindow::OpenTraceFile()
```

AST · строки 2194–2201

```
2196 Объявляет — FString TraceFile;
2197 Если (ShowOpenTraceFileDialog(TraceFile))
2199   Вызывает OpenTraceFile(TraceFile)
```

<a id="sym-985314"></a>

## UE::Insights::STraceStoreWindow::OpenTraceFile

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2205 · function

```
void UE::Insights::STraceStoreWindow::OpenTraceFile(const FString & InTraceFile)
```

AST · строки 2205–2219

```
2207 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Start analysis (in separate process) for trace file: \"%ls\"", *InTraceFile)
2209 Объявляет — FString CmdLine = TEXT("-OpenTraceFile=\"") + InTraceFile + TEXT("\"");
2211 Объявляет — FString ExtraCmdParams;
2212 Вызывает GetExtraCommandLineParams(ExtraCmdParams)
2213 Обновляет CmdLine операцией += с ExtraCmdParams
2215 Вызывает FMiscUtils::OpenUnrealInsights(*CmdLine)
2217 Записывает в SplashScreenOverlayTraceFile значение FPaths::GetBaseFilename(InTraceFile)
2218 Вызывает ShowSplashScreenOverlay()
```

<a id="sym-985315"></a>

## UE::Insights::STraceStoreWindow::OpenTraceSession

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2223 · function

```
void UE::Insights::STraceStoreWindow::OpenTraceSession(TSharedPtr<FTraceViewModel> InTraceSession)
```

AST · строки 2223–2229

```
2225 Если (InTraceSession.IsValid() && InTraceSession->HasValidId())
2227   Вызывает OpenTraceSession(InTraceSession->GetId())
```

<a id="sym-985316"></a>

## UE::Insights::STraceStoreWindow::OpenTraceSession

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2233 · function

```
void UE::Insights::STraceStoreWindow::OpenTraceSession(uint32 InTraceId)
```

AST · строки 2233–2265

```
2235 Объявляет — uint32 StoreAddress = 0;
2236 Объявляет — uint32 StorePort = 0;
2237 Если (!TraceStoreConnection->GetStoreAddressAndPort(StoreAddress, StorePort))
2239   Завершает вызов без значения
2242 Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Start analysis (in separate process) for trace id: 0x%08X", InTraceId)
2244 Объявляет — FString CmdLine = FString::Printf(TEXT("-OpenTraceId=0x%X -Store=%u.%u.%u.%u:%u"), InTraceId, (StoreAddress >> 24) & 0xFF, (StoreAddress >> 16) & 0xFF, (StoreAddress >> 8) & 0xFF, (StoreAddress ) & 0xFF, StorePort);
2252 Объявляет — FString ExtraCmdParams;
2253 Вызывает GetExtraCommandLineParams(ExtraCmdParams)
2254 Обновляет CmdLine операцией += с ExtraCmdParams
2256 Вызывает FMiscUtils::OpenUnrealInsights(*CmdLine)
2258 Объявляет — TSharedPtr<FTraceViewModel>* TraceSessionPtrPtr = TraceViewModelMap.Find(InTraceId);
2259 Если (TraceSessionPtrPtr)
2261   Объявляет — FTraceViewModel& TraceSession = **TraceSessionPtrPtr;
2262   Записывает в SplashScreenOverlayTraceFile значение FPaths::GetBaseFilename(TraceSession.GetUri())
2264 Вызывает ShowSplashScreenOverlay()
```

<a id="sym-985317"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2269 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeTraceListMenu()
```

AST · строки 2269–2419

```
2271 Вызывает FSlateApplication::Get().CloseToolTip()
2273 Вызывает RefreshTraceList()
2275 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2277 Вызывает MenuBuilder.BeginSection("Misc", LOCTEXT("TraceListMenu_Section_Misc", "Misc"))
2279 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenFileButtonLabel", "Open Trace File..."), LOCTEXT("OpenFileButtonTooltip", "Starts analysis for a specified trace file."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateSP(this, &STraceStoreWindow::OpenTraceFile)), NAME_None, EUserInterfaceActionType::Button)
2287 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportTableButtonLabel", "Import Table..."), LOCTEXT("ImportTableButtonTooltip", "Opens .csv or .tsv file."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.ImportTable"), FUIAction(FExecuteAction::CreateLambda([this]{ TableImporter->StartImportProcess(); })), NAME_None, EUserInterfaceActionType::Button)
2295 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DiffTablesButtonLabel", "Diff Tables..."), LOCTEXT("DiffTablesButtonTooltip", "Opens two table files in diff mode."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.FolderOpen"), FUIAction(FExecuteAction::CreateLambda([this]{ TableImporter->StartDiffProcess(); })), NAME_None, EUserInterfaceActionType::Button)
2304 Вызывает MenuBuilder.EndSection()
2306 Вызывает MenuBuilder.BeginSection("AvailableTraces", LOCTEXT("TraceListMenu_Section_AvailableTraces", "Top Most Recently Created Traces"))
2309 Объявляет — TArray<TSharedPtr<FTraceViewModel>> SortedTraces(TraceViewModels);
2310 Вызывает Algo::SortBy(SortedTraces, [](const TSharedPtr<FTraceViewModel>& Trace) { return Trace->GetTimestamp(); })
2312 Объявляет — int32 TraceCountLimit = 10;
2315 Цикл — for (int32 TraceIndex = SortedTraces.Num() - 1; TraceIndex >= 0 && TraceCountLimit > 0; --TraceIndex, --TraceCountLimit)
2317   Объявляет — const FTraceViewModel& Trace = *SortedTraces[TraceIndex];
2319   Объявляет — FText Label = Trace.GetNameText();
2320   Если (Trace.IsLive())
2322     Записывает в Label значение FText::Format(LOCTEXT("LiveTraceTextFmt", "{0} (LIVE!)"), Label)
2325   Вызывает MenuBuilder.AddMenuEntry( Label, TAttribute<FText>(), // no tooltip FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &STraceStoreWindow::OpenTraceSession, Trace.GetId())), NAME_None, EUserInterfaceActionType::Button)
2334 Вызывает MenuBuilder.EndSection()
2336 Вызывает MenuBuilder.BeginSection("UnrealTraceServer", LOCTEXT("TraceListMenu_Section_Server", "Server"))
2338 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ServerControlLabel", "Unreal Trace Server"), LOCTEXT("ServerControlTooltip", "Info and controls for the Unreal Trace Server instances"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& MenuBuilder) { for (auto& ServerControl : ServerControls) { ServerControl.MakeMenu(MenuBuilder); } }), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Server"))
2351 Вызывает MenuBuilder.EndSection()
2353 Вызывает MenuBuilder.BeginSection("DebugOptions", LOCTEXT("TraceListMenu_Section_DebugOptions", "Debug Options"))
2357 Объявляет — FUIAction ToogleAutomationTestsAction;
2358 Записывает в ToogleAutomationTestsAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { this->SetEnableAutomaticTesting(!this->GetEnableAutomaticTesting()); })
2362 Записывает в ToogleAutomationTestsAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([this]() { return this->GetEnableAutomaticTesting() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
2367 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableAutomatedTesting", "Enable Session Automation Testing"), LOCTEXT("EnableAutomatedTestingDesc", "Activates the automatic test system for new sessions opened from this window."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.TestAutomation"), ToogleAutomationTestsAction, NAME_None, EUserInterfaceActionType::ToggleButton)
2378 Объявляет — FUIAction ToogleDebugToolsAction;
2379 Записывает в ToogleDebugToolsAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { this->SetEnableDebugTools(!this->GetEnableDebugTools()); })
2383 Записывает в ToogleDebugToolsAction.GetActionCheckState значение FGetActionCheckState::CreateLambda([this]() { return this->GetEnableDebugTools() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })
2388 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EnableDebugTools", "Enable Debug Tools"), LOCTEXT("EnableDebugToolsDesc", "Enables debug tools for new sessions opened from this window."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.Debug"), ToogleDebugToolsAction, NAME_None, EUserInterfaceActionType::ToggleButton)
2397 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2400   Объявляет — FUIAction OpenStarshipSuiteAction;
2401   Записывает в OpenStarshipSuiteAction.ExecuteAction значение FExecuteAction::CreateLambda([this]() { ::RestoreStarshipSuite(); })
2406   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenStarshipSuite", "Starship Test Suite"), LOCTEXT("OpenStarshipSuiteDesc", "Opens the Starship UX test suite."), FSlateIcon(FInsightsCoreStyle::GetStyleSetName(), "Icons.Test"), OpenStarshipSuiteAction, NAME_None, EUserInterfaceActionType::Button)
2416 Вызывает MenuBuilder.EndSection()
2418 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985318"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2291 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811602
```

Лямбда AST · строки 2291–2291

```
2291 Захват лямбды — [this]
2291 Вызывает TableImporter->StartImportProcess()
```

<a id="sym-985319"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811702

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2299 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811702
```

Лямбда AST · строки 2299–2299

```
2299 Захват лямбды — [this]
2299 Вызывает TableImporter->StartDiffProcess()
```

<a id="sym-985320"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811802

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2310 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811802(const TSharedPtr<FTraceViewModel>& Trace)
```

Лямбда AST · строки 2310–2310

```
2310 Захват лямбды — []
2310 Возвращает Trace->GetTimestamp()
```

<a id="sym-985321"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811902

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2342 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811902(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 2342–2347

```
2341 Захват лямбды — [this]
2343 Перебор — for (auto& ServerControl : ServerControls)
2345   Вызывает ServerControl.MakeMenu(MenuBuilder)
```

<a id="sym-985322"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811a02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2359 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811a02()
```

Лямбда AST · строки 2359–2361

```
2358 Захват лямбды — [this]
2360 Вызывает this->SetEnableAutomaticTesting(!this->GetEnableAutomaticTesting())
```

<a id="sym-985323"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811b02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2363 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811b02()
```

Лямбда AST · строки 2363–2365

```
2362 Захват лямбды — [this]
2364 Возвращает this->GetEnableAutomaticTesting() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-985324"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811c02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2380 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811c02()
```

Лямбда AST · строки 2380–2382

```
2379 Захват лямбды — [this]
2381 Вызывает this->SetEnableDebugTools(!this->GetEnableDebugTools())
```

<a id="sym-985325"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811d02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2384 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811d02()
```

Лямбда AST · строки 2384–2386

```
2383 Захват лямбды — [this]
2385 Возвращает this->GetEnableDebugTools() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-985326"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811e02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2402 · function

```
UE::Insights::STraceStoreWindow::MakeTraceListMenu::__anon5f33cd811e02()
```

Лямбда AST · строки 2402–2404

```
2401 Захват лямбды — [this]
2403 Вызывает ::RestoreStarshipSuite()
```

<a id="sym-985327"></a>

## UE::Insights::STraceStoreWindow::MakePlatformColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2423 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakePlatformColumnHeaderMenu()
```

AST · строки 2423–2434

```
2425 Вызывает FSlateApplication::Get().CloseToolTip()
2427 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2429 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_PlatformFilter", "Platform Filter"))
2430 Вызывает BuildPlatformFilterSubMenu(MenuBuilder)
2431 Вызывает MenuBuilder.EndSection()
2433 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985328"></a>

## UE::Insights::STraceStoreWindow::MakePlatformFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2438 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakePlatformFilterMenu()
```

AST · строки 2438–2449

```
2440 Вызывает FSlateApplication::Get().CloseToolTip()
2442 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2444 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_PlatformFilter", "Platform Filter"))
2445 Вызывает BuildPlatformFilterSubMenu(MenuBuilder)
2446 Вызывает MenuBuilder.EndSection()
2448 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985329"></a>

## UE::Insights::STraceStoreWindow::BuildPlatformFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2453 · function

```
void UE::Insights::STraceStoreWindow::BuildPlatformFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByPlatform->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2453–2456

```
2455 Вызывает FilterByPlatform->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985330"></a>

## UE::Insights::STraceStoreWindow::MakeAppNameColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2460 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeAppNameColumnHeaderMenu()
```

AST · строки 2460–2471

```
2462 Вызывает FSlateApplication::Get().CloseToolTip()
2464 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2466 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_AppNameFilter", "App Name Filter"))
2467 Вызывает BuildAppNameFilterSubMenu(MenuBuilder)
2468 Вызывает MenuBuilder.EndSection()
2470 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985331"></a>

## UE::Insights::STraceStoreWindow::MakeAppNameFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2475 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeAppNameFilterMenu()
```

AST · строки 2475–2486

```
2477 Вызывает FSlateApplication::Get().CloseToolTip()
2479 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2481 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_AppNameFilter", "App Name Filter"))
2482 Вызывает BuildAppNameFilterSubMenu(MenuBuilder)
2483 Вызывает MenuBuilder.EndSection()
2485 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985332"></a>

## UE::Insights::STraceStoreWindow::BuildAppNameFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2490 · function

```
void UE::Insights::STraceStoreWindow::BuildAppNameFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByAppName->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2490–2493

```
2492 Вызывает FilterByAppName->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985333"></a>

## UE::Insights::STraceStoreWindow::MakeBuildConfigColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2497 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildConfigColumnHeaderMenu()
```

AST · строки 2497–2508

```
2499 Вызывает FSlateApplication::Get().CloseToolTip()
2501 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2503 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_BuildConfigFilter", "Build Config Filter"))
2504 Вызывает BuildBuildConfigFilterSubMenu(MenuBuilder)
2505 Вызывает MenuBuilder.EndSection()
2507 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985334"></a>

## UE::Insights::STraceStoreWindow::MakeBuildConfigFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2512 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildConfigFilterMenu()
```

AST · строки 2512–2523

```
2514 Вызывает FSlateApplication::Get().CloseToolTip()
2516 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2518 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_BuildConfigFilter", "Build Config Filter"))
2519 Вызывает BuildBuildConfigFilterSubMenu(MenuBuilder)
2520 Вызывает MenuBuilder.EndSection()
2522 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985335"></a>

## UE::Insights::STraceStoreWindow::BuildBuildConfigFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2527 · function

```
void UE::Insights::STraceStoreWindow::BuildBuildConfigFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByBuildConfig->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2527–2530

```
2529 Вызывает FilterByBuildConfig->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985336"></a>

## UE::Insights::STraceStoreWindow::MakeBuildTargetColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2534 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildTargetColumnHeaderMenu()
```

AST · строки 2534–2545

```
2536 Вызывает FSlateApplication::Get().CloseToolTip()
2538 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2540 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_BuildTargetFilter", "Build Target Filter"))
2541 Вызывает BuildBuildTargetFilterSubMenu(MenuBuilder)
2542 Вызывает MenuBuilder.EndSection()
2544 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985337"></a>

## UE::Insights::STraceStoreWindow::MakeBuildTargetFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2549 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildTargetFilterMenu()
```

AST · строки 2549–2560

```
2551 Вызывает FSlateApplication::Get().CloseToolTip()
2553 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2555 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_BuildTargetFilter", "Build Target Filter"))
2556 Вызывает BuildBuildTargetFilterSubMenu(MenuBuilder)
2557 Вызывает MenuBuilder.EndSection()
2559 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985338"></a>

## UE::Insights::STraceStoreWindow::BuildBuildTargetFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2564 · function

```
void UE::Insights::STraceStoreWindow::BuildBuildTargetFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByBuildTarget->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2564–2567

```
2566 Вызывает FilterByBuildTarget->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985339"></a>

## UE::Insights::STraceStoreWindow::MakeBuildVersionColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2571 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildVersionColumnHeaderMenu()
```

AST · строки 2571–2582

```
2573 Вызывает FSlateApplication::Get().CloseToolTip()
2575 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2577 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_BuildVersionFilter", "Build Version Filter"))
2578 Вызывает BuildBuildVersionFilterSubMenu(MenuBuilder)
2579 Вызывает MenuBuilder.EndSection()
2581 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985340"></a>

## UE::Insights::STraceStoreWindow::MakeBuildVersionFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2586 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildVersionFilterMenu()
```

AST · строки 2586–2597

```
2588 Вызывает FSlateApplication::Get().CloseToolTip()
2590 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2592 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_BuildVersionFilter", "Build Version Filter"))
2593 Вызывает BuildBuildVersionFilterSubMenu(MenuBuilder)
2594 Вызывает MenuBuilder.EndSection()
2596 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985341"></a>

## UE::Insights::STraceStoreWindow::BuildBuildVersionFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2601 · function

```
void UE::Insights::STraceStoreWindow::BuildBuildVersionFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByBuildVersion->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2601–2604

```
2603 Вызывает FilterByBuildVersion->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985342"></a>

## UE::Insights::STraceStoreWindow::MakeBranchColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2608 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBranchColumnHeaderMenu()
```

AST · строки 2608–2619

```
2610 Вызывает FSlateApplication::Get().CloseToolTip()
2612 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2614 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_BranchFilter", "Branch Filter"))
2615 Вызывает BuildBranchFilterSubMenu(MenuBuilder)
2616 Вызывает MenuBuilder.EndSection()
2618 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985343"></a>

## UE::Insights::STraceStoreWindow::MakeBranchFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2623 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBranchFilterMenu()
```

AST · строки 2623–2634

```
2625 Вызывает FSlateApplication::Get().CloseToolTip()
2627 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2629 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_BranchFilter", "Branch Filter"))
2630 Вызывает BuildBranchFilterSubMenu(MenuBuilder)
2631 Вызывает MenuBuilder.EndSection()
2633 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985344"></a>

## UE::Insights::STraceStoreWindow::BuildBranchFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2638 · function

```
void UE::Insights::STraceStoreWindow::BuildBranchFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByBranch->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2638–2641

```
2640 Вызывает FilterByBranch->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985345"></a>

## UE::Insights::STraceStoreWindow::MakeChangelistColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2645 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeChangelistColumnHeaderMenu()
```

AST · строки 2645–2656

```
2647 Вызывает FSlateApplication::Get().CloseToolTip()
2649 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2651 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_ChangelistFilter", "Changelist Filter"))
2652 Вызывает BuildChangelistFilterSubMenu(MenuBuilder)
2653 Вызывает MenuBuilder.EndSection()
2655 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985346"></a>

## UE::Insights::STraceStoreWindow::MakeChangelistFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2660 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeChangelistFilterMenu()
```

AST · строки 2660–2671

```
2662 Вызывает FSlateApplication::Get().CloseToolTip()
2664 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2666 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_ChangelistFilter", "Changelist Filter"))
2667 Вызывает BuildChangelistFilterSubMenu(MenuBuilder)
2668 Вызывает MenuBuilder.EndSection()
2670 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985347"></a>

## UE::Insights::STraceStoreWindow::BuildChangelistFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2675 · function

```
void UE::Insights::STraceStoreWindow::BuildChangelistFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByChangelist->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2675–2678

```
2677 Вызывает FilterByChangelist->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985348"></a>

## UE::Insights::STraceStoreWindow::MakeEngineVersionColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2682 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeEngineVersionColumnHeaderMenu()
```

AST · строки 2682–2693

```
2684 Вызывает FSlateApplication::Get().CloseToolTip()
2686 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2688 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_EngineVersionFilter", "Engine Version Filter"))
2689 Вызывает BuildEngineVersionFilterSubMenu(MenuBuilder)
2690 Вызывает MenuBuilder.EndSection()
2692 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985349"></a>

## UE::Insights::STraceStoreWindow::MakeEngineVersionFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2697 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeEngineVersionFilterMenu()
```

AST · строки 2697–2708

```
2699 Вызывает FSlateApplication::Get().CloseToolTip()
2701 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2703 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_EngineVersionFilter", "Engine Version Filter"))
2704 Вызывает BuildEngineVersionFilterSubMenu(MenuBuilder)
2705 Вызывает MenuBuilder.EndSection()
2707 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985350"></a>

## UE::Insights::STraceStoreWindow::BuildEngineVersionFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2712 · function

```
void UE::Insights::STraceStoreWindow::BuildEngineVersionFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByEngineVersion->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2712–2715

```
2714 Вызывает FilterByEngineVersion->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985351"></a>

## UE::Insights::STraceStoreWindow::MakeSizeColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2719 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeSizeColumnHeaderMenu()
```

AST · строки 2719–2730

```
2721 Вызывает FSlateApplication::Get().CloseToolTip()
2723 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2725 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_SizeFilter", "Size Filter"))
2726 Вызывает BuildSizeFilterSubMenu(MenuBuilder)
2727 Вызывает MenuBuilder.EndSection()
2729 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985352"></a>

## UE::Insights::STraceStoreWindow::MakeSizeFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2734 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeSizeFilterMenu()
```

AST · строки 2734–2745

```
2736 Вызывает FSlateApplication::Get().CloseToolTip()
2738 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2740 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_SizeFilter", "Size Filter"))
2741 Вызывает BuildSizeFilterSubMenu(MenuBuilder)
2742 Вызывает MenuBuilder.EndSection()
2744 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985353"></a>

## UE::Insights::STraceStoreWindow::BuildSizeFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2749 · function

```
void UE::Insights::STraceStoreWindow::BuildSizeFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterBySize->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2749–2752

```
2751 Вызывает FilterBySize->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985354"></a>

## UE::Insights::STraceStoreWindow::MakeStatusColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2756 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeStatusColumnHeaderMenu()
```

AST · строки 2756–2767

```
2758 Вызывает FSlateApplication::Get().CloseToolTip()
2760 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2762 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("ColumnHeaderMenuSection_StatusFilter", "Status Filter"))
2763 Вызывает BuildStatusFilterSubMenu(MenuBuilder)
2764 Вызывает MenuBuilder.EndSection()
2766 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985355"></a>

## UE::Insights::STraceStoreWindow::MakeStatusFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2771 · function

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeStatusFilterMenu()
```

AST · строки 2771–2782

```
2773 Вызывает FSlateApplication::Get().CloseToolTip()
2775 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
2777 Вызывает MenuBuilder.BeginSection("Filter", LOCTEXT("MenuSection_StatusFilter", "Status Filter"))
2778 Вызывает BuildStatusFilterSubMenu(MenuBuilder)
2779 Вызывает MenuBuilder.EndSection()
2781 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-985356"></a>

## UE::Insights::STraceStoreWindow::BuildStatusFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2786 · function

```
void UE::Insights::STraceStoreWindow::BuildStatusFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

Передаёт управление FilterByStatus->BuildMenu с аргументами InMenuBuilder, *this. Сам вызов записан как отдельная инструкция.

AST · строки 2786–2789

```
2788 Вызывает FilterByStatus->BuildMenu(InMenuBuilder, *this)
```

<a id="sym-985357"></a>

## UE::Insights::STraceStoreWindow::GetTraceStoreDirectory

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2793 · function

```
FText UE::Insights::STraceStoreWindow::GetTraceStoreDirectory() const
```

AST · строки 2793–2796

```
2795 Возвращает FText::FromString(FPaths::ConvertRelativePathToFull(GetStoreDirectory()))
```

<a id="sym-985358"></a>

## UE::Insights::STraceStoreWindow::ExploreTraceStoreDirectory_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2800 · function

```
FReply UE::Insights::STraceStoreWindow::ExploreTraceStoreDirectory_OnClicked()
```

AST · строки 2800–2805

```
2802 Объявляет — FString FullPath(FPaths::ConvertRelativePathToFull(GetStoreDirectory()));
2803 Вызывает FPlatformProcess::ExploreFolder(*FullPath)
2804 Возвращает FReply::Handled()
```

<a id="sym-985359"></a>

## UE::Insights::STraceStoreWindow::CanChangeStoreSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2809 · function

```
bool UE::Insights::STraceStoreWindow::CanChangeStoreSettings() const
```

Возвращает результат TraceStoreConnection->CanChangeStoreSettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2809–2812

```
2811 Возвращает TraceStoreConnection->CanChangeStoreSettings()
```

<a id="sym-985360"></a>

## UE::Insights::STraceStoreWindow::TraceDirs_OnGenerateRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2816 · function

```
TSharedRef<ITableRow> UE::Insights::STraceStoreWindow::TraceDirs_OnGenerateRow(TSharedPtr<FTraceDirectoryModel> Item,const TSharedRef<STableViewBase> & Owner)
```

AST · строки 2816–2823

```
2818 Возвращает SNew(STableRow<TSharedPtr<FTraceDirectoryModel>>, Owner) .Content() [ SNew(STraceDirectoryItem, Item, this) ]
```

<a id="sym-985361"></a>

## UE::Insights::STraceStoreWindow::StoreSettingsArea_Toggle

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2827 · function

```
FReply UE::Insights::STraceStoreWindow::StoreSettingsArea_Toggle() const
```

AST · строки 2827–2841

```
2829 Если (StoreSettingsArea)
2831   Если (StoreSettingsArea->GetVisibility() == EVisibility::Visible)
2833     Вызывает StoreSettingsArea->SetVisibility(EVisibility::Collapsed)
2835   Иначе
2837     Вызывает StoreSettingsArea->SetVisibility(EVisibility::Visible)
2840 Возвращает FReply::Handled()
```

<a id="sym-985362"></a>

## UE::Insights::STraceStoreWindow::StoreSettingsToggle_Icon

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2845 · function

```
const FSlateBrush * UE::Insights::STraceStoreWindow::StoreSettingsToggle_Icon() const
```

AST · строки 2845–2850

```
2847 Возвращает (StoreSettingsArea && StoreSettingsArea->GetVisibility() == EVisibility::Visible) ? FInsightsFrontendStyle::Get().GetBrush("Icons.Expanded") : FInsightsFrontendStyle::Get().GetBrush("Icons.Expand")
```

<a id="sym-985363"></a>

## UE::Insights::STraceStoreWindow::AddWatchDir_Clicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2854 · function

```
FReply UE::Insights::STraceStoreWindow::AddWatchDir_Clicked()
```

AST · строки 2854–2884

```
2856 Вызывает FSlateApplication::Get().CloseToolTip()
2857 Если (IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get())
2859   Объявляет — const FString Title = LOCTEXT("AddWatchDirectory_DialogTitle", "Add Monitored Directory").ToString();
2861   Объявляет — const FString& CurrentStoreDirectory = StoreDirectoryModel.IsEmpty() ? FString() : StoreDirectoryModel.Last()->Path;
2862   Объявляет — FString SelectedDirectory;
2863   Объявляет — const bool bHasSelected = DesktopPlatform->OpenDirectoryDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(AsShared()), Title, CurrentStoreDirectory, SelectedDirectory);
2869   Если (bHasSelected && !FPathViews::Equals(SelectedDirectory, CurrentStoreDirectory))
2871     Вызывает FPaths::MakePlatformFilename(SelectedDirectory)
2873     Вызывает UE_LOGF(LogInsightsFrontend, Log, "[TraceStore] Adding monitored directory: \"%ls\"...", *SelectedDirectory)
2875     Объявляет — UE::Trace::FStoreClient* StoreClient = TraceStoreConnection->GetStoreClient();
2876     Если (!StoreClient || !StoreClient->SetStoreDirectories(nullptr, { (*SelectedDirectory) }, {}))
2879       Вызывает FMessageLog(LogListingName).Error(LOCTEXT("StoreCommunicationFail", "Failed to change settings on the store service."))
2883 Возвращает FReply::Handled()
```

<a id="sym-985364"></a>

## UE::Insights::STraceStoreWindow::GetStoreDirectory

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2888 · function

```
FString UE::Insights::STraceStoreWindow::GetStoreDirectory() const
```

AST · строки 2888–2891

```
2890 Возвращает StoreDirectoryModel.IsEmpty() ? FString() : StoreDirectoryModel.Last()->Path
```

<a id="sym-985365"></a>

## UE::Insights::STraceStoreWindow::OpenSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2895 · function

```
void UE::Insights::STraceStoreWindow::OpenSettings()
```

AST · строки 2895–2911

```
2897 Ветка препроцессора — #if 0
2898   Вызывает MainContentPanel->SetEnabled(false)
2899   Операция — (*OverlaySettingsSlot) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PopupText.Background")) .Padding(8.0f) [ SNew(SInsightsSettings) .OnClose(this, &STraceStoreWindow::CloseSettings) .SettingPtr(&STraceStoreWindow::GetSettings()) ] ]
```

<a id="sym-985366"></a>

## UE::Insights::STraceStoreWindow::CloseSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2915 · function

```
void UE::Insights::STraceStoreWindow::CloseSettings()
```

AST · строки 2915–2923

```
2918 Операция — (*OverlaySettingsSlot) [ SNullWidget::NullWidget ]
2922 Вызывает MainContentPanel->SetEnabled(true)
```

<a id="sym-985367"></a>

## UE::Insights::STraceStoreWindow::GetExtraCommandLineParams

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2927 · function

```
void UE::Insights::STraceStoreWindow::GetExtraCommandLineParams(FString & OutParams) const
```

AST · строки 2927–2945

```
2929 Если (bEnableAutomaticTesting)
2931   Вызывает OutParams.Append(TEXT(" -InsightsTest"))
2933 Если (bEnableDebugTools)
2935   Вызывает OutParams.Append(TEXT(" -DebugTools"))
2937 Если (bStartProcessWithStompMalloc)
2939   Вызывает OutParams.Append(TEXT(" -stompmalloc"))
2941 Если (bDisableFramerateThrottle)
2943   Вызывает OutParams.Append(TEXT(" -DisableFramerateThrottle"))
```

<a id="sym-985368"></a>

## UE::Insights::STraceStoreWindow::FilterByNameSearchBox_OnTextChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2949 · function

```
void UE::Insights::STraceStoreWindow::FilterByNameSearchBox_OnTextChanged(const FText & InFilterText)
```

AST · строки 2949–2954

```
2951 Вызывает FilterByName->SetRawFilterText(InFilterText)
2952 Вызывает FilterByNameSearchBox->SetError(FilterByName->GetFilterErrorText())
2953 Вызывает OnFilterChanged()
```

<a id="sym-985369"></a>

## UE::Insights::STraceStoreWindow::OnFilterChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2958 · function

```
void UE::Insights::STraceStoreWindow::OnFilterChanged()
```

AST · строки 2958–2963

```
2960 Вызывает UpdateFiltering()
2961 Вызывает UpdateSorting()
2962 Вызывает UpdateTraceListView()
```

<a id="sym-985370"></a>

## UE::Insights::STraceStoreWindow::GetAllAvailableTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2967 · function

```
const TArray<TSharedPtr<FTraceViewModel>> & UE::Insights::STraceStoreWindow::GetAllAvailableTraces() const
```

Границы Ctags · строки 2967–2970

```
2969 Возвращает TraceViewModels
```

<a id="sym-985371"></a>

## UE::Insights::STraceStoreWindow::CreateFilters

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 2974 · function

```
void UE::Insights::STraceStoreWindow::CreateFilters()
```

AST · строки 2974–3010

```
2976 Записывает в Filters значение MakeShared<FTraceViewModelFilterCollection>()
2978 Записывает в FilterByName значение MakeShared<FTraceTextFilter>(FTraceTextFilter::FItemToStringArray::CreateSP(this, &STraceStoreWindow::HandleItemToStringArray))
2979 Вызывает Filters->Add(FilterByName)
2981 Записывает в FilterByPlatform значение MakeShared<FTraceFilterByPlatform>()
2982 Вызывает Filters->Add(FilterByPlatform)
2984 Записывает в FilterByAppName значение MakeShared<FTraceFilterByAppName>()
2985 Вызывает Filters->Add(FilterByAppName)
2987 Записывает в FilterByBuildConfig значение MakeShared<FTraceFilterByBuildConfig>()
2988 Вызывает Filters->Add(FilterByBuildConfig)
2990 Записывает в FilterByBuildTarget значение MakeShared<FTraceFilterByBuildTarget>()
2991 Вызывает Filters->Add(FilterByBuildTarget)
2993 Записывает в FilterByBuildVersion значение MakeShared<FTraceFilterByBuildVersion>()
2994 Вызывает Filters->Add(FilterByBuildVersion)
2996 Записывает в FilterByBranch значение MakeShared<FTraceFilterByBranch>()
2997 Вызывает Filters->Add(FilterByBranch)
2999 Записывает в FilterByChangelist значение MakeShared<FTraceFilterByChangelist>()
3000 Вызывает Filters->Add(FilterByChangelist)
3002 Записывает в FilterByEngineVersion значение MakeShared<FTraceFilterByEngineVersion>()
3003 Вызывает Filters->Add(FilterByEngineVersion)
3005 Записывает в FilterBySize значение MakeShared<FTraceFilterBySize>()
3006 Вызывает Filters->Add(FilterBySize)
3008 Записывает в FilterByStatus значение MakeShared<FTraceFilterByStatus>()
3009 Вызывает Filters->Add(FilterByStatus)
```

<a id="sym-985372"></a>

## UE::Insights::STraceStoreWindow::HandleItemToStringArray

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3014 · function

```
void UE::Insights::STraceStoreWindow::HandleItemToStringArray(const FTraceViewModel & InTrace,TArray<FString> & OutSearchStrings) const
```

AST · строки 3014–3024

```
3016 Если (bSearchByCommandLine)
3018   Вызывает OutSearchStrings.Add(InTrace.GetCommandLine())
3020 Иначе
3022   Вызывает OutSearchStrings.Add(InTrace.GetName())
```

<a id="sym-985373"></a>

## UE::Insights::STraceStoreWindow::UpdateFiltering

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3028 · function

```
void UE::Insights::STraceStoreWindow::UpdateFiltering()
```

AST · строки 3028–3060

```
3030 Вызывает FilteredTraceViewModels.Reset()
3032 Если (FilterByName->GetRawFilterText().IsEmpty() && FilterByPlatform->IsEmpty() && FilterByAppName->IsEmpty() && FilterByBuildConfig->IsEmpty() && FilterByBuildTarget->IsEmpty() && FilterByBuildVersion->IsEmpty() && FilterByBranch->IsEmpty() && FilterByChangelist->IsEmpty() && FilterByEngineVersion->IsEmpty() && FilterBySize->IsEmpty() && FilterByStatus->IsEmpty())
3045   Записывает в FilteredTraceViewModels значение TraceViewModels
3047 Иначе
3049   Перебор — for (const TSharedPtr<FTraceViewModel>& Trace : TraceViewModels)
3051     Объявляет — const bool bIsTraceVisible = Filters->PassesAllFilters(*Trace.Get());
3052     Если (bIsTraceVisible)
3054       Вызывает FilteredTraceViewModels.Add(Trace)
3059 Вызывает UpdateFilterStatsText()
```

<a id="sym-985374"></a>

## UE::Insights::STraceStoreWindow::UpdateFilterStatsText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3064 · function

```
void UE::Insights::STraceStoreWindow::UpdateFilterStatsText()
```

AST · строки 3064–3100

```
3066 Записывает в bFilterStatsTextIsDirty значение false
3068 Объявляет — uint64 FilterdTotalSize = 0;
3069 Перебор — for (const TSharedPtr<FTraceViewModel>& Trace : FilteredTraceViewModels)
3071   Обновляет FilterdTotalSize операцией += с Trace->GetSize()
3072   Если (Trace->IsLive())
3074     Записывает в bFilterStatsTextIsDirty значение true
3079 Если (FilteredTraceViewModels.Num() > 1000)
3081   Записывает в bFilterStatsTextIsDirty значение false
3084 Объявляет — FNumberFormattingOptions FormattingOptionsSize;
3085 Записывает в FormattingOptionsSize.MaximumFractionalDigits значение 1
3087 Если (FilteredTraceViewModels.Num() == TraceViewModels.Num())
3089   Записывает в FilterStatsText значение FText::Format(LOCTEXT("FilterStatsText_Fmt1", "{0} trace sessions ({1})"), FText::AsNumber(TraceViewModels.Num()), FText::AsMemory(FilterdTotalSize, &FormattingOptionsSize))
3093 Иначе
3095   Записывает в FilterStatsText значение FText::Format(LOCTEXT("FilterStatsText_Fmt2", "{0} / {1} trace sessions ({2})"), FText::AsNumber(FilteredTraceViewModels.Num()), FText::AsNumber(TraceViewModels.Num()), FText::AsMemory(FilterdTotalSize, &FormattingOptionsSize))
```

<a id="sym-985375"></a>

## UE::Insights::STraceStoreWindow::GetSortModeForColumn

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3104 · function

```
EColumnSortMode::Type UE::Insights::STraceStoreWindow::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 3104–3107

```
3106 Возвращает ColumnId == SortColumn ? SortMode : EColumnSortMode::None
```

<a id="sym-985376"></a>

## UE::Insights::STraceStoreWindow::OnSortModeChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3111 · function

```
void UE::Insights::STraceStoreWindow::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 3111–3117

```
3113 Записывает в SortColumn значение ColumnId
3114 Записывает в SortMode значение InSortMode
3115 Вызывает UpdateSorting()
3116 Вызывает UpdateTraceListView()
```

<a id="sym-985377"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3121 · function

```
void UE::Insights::STraceStoreWindow::UpdateSorting()
```

AST · строки 3121–3391

```
3123 Если (SortColumn == FTraceListColumns::Date)
3125   Если (SortMode == EColumnSortMode::Ascending)
3127     Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetTimestamp() < B->GetTimestamp(); })
3133   Иначе
3135     Вызывает FilteredTraceViewModels.Sort([](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetTimestamp() > B->GetTimestamp(); })
3139 Иначе
3139   Если (SortColumn == FTraceListColumns::Name)
3141     Если (SortMode == EColumnSortMode::Ascending)
3143       Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetNameText().CompareTo(B->GetNameText()) < 0; })
3149     Иначе
3151       Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetNameText().CompareTo(A->GetNameText()) < 0; })
3158   Иначе
3158     Если (SortColumn == FTraceListColumns::Uri)
3160       Если (SortMode == EColumnSortMode::Ascending)
3162         Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetUriText().CompareTo(B->GetUriText()) < 0; })
3168       Иначе
3170         Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetUriText().CompareTo(A->GetUriText()) < 0; })
3177     Иначе
3177       Если (SortColumn == FTraceListColumns::Platform)
3179         Если (SortMode == EColumnSortMode::Ascending)
3181           Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { int32 CompareResult = A->GetPlatformText().CompareTo(B->GetPlatformText()); return CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0; })
3188         Иначе
3190           Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { int32 CompareResult = B->GetPlatformText().CompareTo(A->GetPlatformText()); return CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0; })
3198       Иначе
3198         Если (SortColumn == FTraceListColumns::AppName)
3200           Если (SortMode == EColumnSortMode::Ascending)
3202             Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { int32 CompareResult = A->GetAppNameText().CompareTo(B->GetAppNameText()); return CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0; })
3209           Иначе
3211             Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { int32 CompareResult = B->GetAppNameText().CompareTo(A->GetAppNameText()); return CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0; })
3219         Иначе
3219           Если (SortColumn == FTraceListColumns::BuildConfig)
3221             Если (SortMode == EColumnSortMode::Ascending)
3223               Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildConfiguration() == B->GetBuildConfiguration() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildConfiguration() < B->GetBuildConfiguration(); })
3231             Иначе
3233               Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildConfiguration() == B->GetBuildConfiguration() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildConfiguration() > B->GetBuildConfiguration(); })
3242           Иначе
3242             Если (SortColumn == FTraceListColumns::BuildTarget)
3244               Если (SortMode == EColumnSortMode::Ascending)
3246                 Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildTarget() == B->GetBuildTarget() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildTarget() < B->GetBuildTarget(); })
3254               Иначе
3256                 Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildTarget() == B->GetBuildTarget() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildTarget() > B->GetBuildTarget(); })
3265             Иначе
3265               Если (SortColumn == FTraceListColumns::BuildVersion)
3267                 Если (SortMode == EColumnSortMode::Ascending)
3269                   Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildVersionText().CompareTo(B->GetBuildVersionText()) < 0; })
3275                 Иначе
3277                   Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetBuildVersionText().CompareTo(A->GetBuildVersionText()) < 0; })
3284               Иначе
3284                 Если (SortColumn == FTraceListColumns::BuildBranch)
3286                   Если (SortMode == EColumnSortMode::Ascending)
3288                     Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetBuildBranchText().CompareTo(B->GetBuildBranchText()) < 0; })
3294                   Иначе
3296                     Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetBuildBranchText().CompareTo(A->GetBuildBranchText()) < 0; })
3303                 Иначе
3303                   Если (SortColumn == FTraceListColumns::Changelist)
3305                     Если (SortMode == EColumnSortMode::Ascending)
3307                       Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetChangelist() < B->GetChangelist(); })
3313                     Иначе
3315                       Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetChangelist() < A->GetChangelist(); })
3322                   Иначе
3322                     Если (SortColumn == FTraceListColumns::EngineVersion)
3324                       Если (SortMode == EColumnSortMode::Ascending)
3326                         Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetEngineVersionNumber() < B->GetEngineVersionNumber(); })
3332                       Иначе
3334                         Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return B->GetEngineVersionNumber() < A->GetEngineVersionNumber(); })
3341                     Иначе
3341                       Если (SortColumn == FTraceListColumns::Size)
3343                         Если (SortMode == EColumnSortMode::Ascending)
3345                           Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetSize() < B->GetSize(); })
3351                         Иначе
3353                           Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->GetSize() > B->GetSize(); })
3360                       Иначе
3360                         Если (SortColumn == FTraceListColumns::Status)
3362                           Если (SortMode == EColumnSortMode::Ascending)
3364                             Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->IsLive() == B->IsLive() ? A->GetTimestamp() < B->GetTimestamp() : B->IsLive(); })
3372                           Иначе
3374                             Вызывает FilteredTraceViewModels.Sort( [](const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B) { return A->IsLive() == B->IsLive() ? A->GetTimestamp() < B->GetTimestamp() : A->IsLive(); })
3383                         Иначе
3385                           Вызывает Algo::SortBy(FilteredTraceViewModels, [](const TSharedPtr<FTraceViewModel>& Trace) { return Trace->GetTimestamp(); })
```

<a id="sym-985378"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd811f02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3129 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd811f02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3129–3131

```
3128 Захват лямбды — []
3130 Возвращает A->GetTimestamp() < B->GetTimestamp()
```

<a id="sym-985379"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812002

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3136 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812002(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3136–3136

```
3135 Захват лямбды — []
3136 Возвращает A->GetTimestamp() > B->GetTimestamp()
```

<a id="sym-985380"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3145 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812102(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3145–3147

```
3144 Захват лямбды — []
3146 Возвращает A->GetNameText().CompareTo(B->GetNameText()) < 0
```

<a id="sym-985381"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3153 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812202(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3153–3155

```
3152 Захват лямбды — []
3154 Возвращает B->GetNameText().CompareTo(A->GetNameText()) < 0
```

<a id="sym-985382"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3164 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812302(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3164–3166

```
3163 Захват лямбды — []
3165 Возвращает A->GetUriText().CompareTo(B->GetUriText()) < 0
```

<a id="sym-985383"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3172 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812402(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3172–3174

```
3171 Захват лямбды — []
3173 Возвращает B->GetUriText().CompareTo(A->GetUriText()) < 0
```

<a id="sym-985384"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3183 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812502(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3183–3186

```
3182 Захват лямбды — []
3184 Объявляет — int32 CompareResult = A->GetPlatformText().CompareTo(B->GetPlatformText());
3185 Возвращает CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0
```

<a id="sym-985385"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3192 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812602(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3192–3195

```
3191 Захват лямбды — []
3193 Объявляет — int32 CompareResult = B->GetPlatformText().CompareTo(A->GetPlatformText());
3194 Возвращает CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0
```

<a id="sym-985386"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812702

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3204 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812702(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3204–3207

```
3203 Захват лямбды — []
3205 Объявляет — int32 CompareResult = A->GetAppNameText().CompareTo(B->GetAppNameText());
3206 Возвращает CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0
```

<a id="sym-985387"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812802

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3213 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812802(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3213–3216

```
3212 Захват лямбды — []
3214 Объявляет — int32 CompareResult = B->GetAppNameText().CompareTo(A->GetAppNameText());
3215 Возвращает CompareResult == 0 ? A->GetTimestamp() < B->GetTimestamp() : CompareResult < 0
```

<a id="sym-985388"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812902

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3225 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812902(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3225–3229

```
3224 Захват лямбды — []
3226 Возвращает A->GetBuildConfiguration() == B->GetBuildConfiguration() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildConfiguration() < B->GetBuildConfiguration()
```

<a id="sym-985389"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812a02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3235 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812a02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3235–3239

```
3234 Захват лямбды — []
3236 Возвращает A->GetBuildConfiguration() == B->GetBuildConfiguration() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildConfiguration() > B->GetBuildConfiguration()
```

<a id="sym-985390"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812b02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3248 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812b02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3248–3252

```
3247 Захват лямбды — []
3249 Возвращает A->GetBuildTarget() == B->GetBuildTarget() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildTarget() < B->GetBuildTarget()
```

<a id="sym-985391"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812c02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3258 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812c02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3258–3262

```
3257 Захват лямбды — []
3259 Возвращает A->GetBuildTarget() == B->GetBuildTarget() ? A->GetTimestamp() < B->GetTimestamp() : A->GetBuildTarget() > B->GetBuildTarget()
```

<a id="sym-985392"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812d02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3271 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812d02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3271–3273

```
3270 Захват лямбды — []
3272 Возвращает A->GetBuildVersionText().CompareTo(B->GetBuildVersionText()) < 0
```

<a id="sym-985393"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812e02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3279 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812e02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3279–3281

```
3278 Захват лямбды — []
3280 Возвращает B->GetBuildVersionText().CompareTo(A->GetBuildVersionText()) < 0
```

<a id="sym-985394"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812f02

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3290 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd812f02(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3290–3292

```
3289 Захват лямбды — []
3291 Возвращает A->GetBuildBranchText().CompareTo(B->GetBuildBranchText()) < 0
```

<a id="sym-985395"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813002

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3298 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813002(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3298–3300

```
3297 Захват лямбды — []
3299 Возвращает B->GetBuildBranchText().CompareTo(A->GetBuildBranchText()) < 0
```

<a id="sym-985396"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813102

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3309 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813102(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3309–3311

```
3308 Захват лямбды — []
3310 Возвращает A->GetChangelist() < B->GetChangelist()
```

<a id="sym-985397"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813202

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3317 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813202(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3317–3319

```
3316 Захват лямбды — []
3318 Возвращает B->GetChangelist() < A->GetChangelist()
```

<a id="sym-985398"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813302

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3328 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813302(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3328–3330

```
3327 Захват лямбды — []
3329 Возвращает A->GetEngineVersionNumber() < B->GetEngineVersionNumber()
```

<a id="sym-985399"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813402

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3336 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813402(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3336–3338

```
3335 Захват лямбды — []
3337 Возвращает B->GetEngineVersionNumber() < A->GetEngineVersionNumber()
```

<a id="sym-985400"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813502

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3347 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813502(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3347–3349

```
3346 Захват лямбды — []
3348 Возвращает A->GetSize() < B->GetSize()
```

<a id="sym-985401"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813602

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3355 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813602(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3355–3357

```
3354 Захват лямбды — []
3356 Возвращает A->GetSize() > B->GetSize()
```

<a id="sym-985402"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813702

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3366 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813702(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3366–3370

```
3365 Захват лямбды — []
3367 Возвращает A->IsLive() == B->IsLive() ? A->GetTimestamp() < B->GetTimestamp() : B->IsLive()
```

<a id="sym-985403"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813802

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3376 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813802(const TSharedPtr<FTraceViewModel>& A, const TSharedPtr<FTraceViewModel>& B)
```

Лямбда AST · строки 3376–3380

```
3375 Захват лямбды — []
3377 Возвращает A->IsLive() == B->IsLive() ? A->GetTimestamp() < B->GetTimestamp() : A->IsLive()
```

<a id="sym-985404"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813902

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3387 · function

```
UE::Insights::STraceStoreWindow::UpdateSorting::__anon5f33cd813902(const TSharedPtr<FTraceViewModel>& Trace)
```

Лямбда AST · строки 3387–3389

```
3386 Захват лямбды — []
3388 Возвращает Trace->GetTimestamp()
```

<a id="sym-985405"></a>

## UE::Insights::STraceStoreWindow::ShowSuccessMessage

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3395 · function

```
void UE::Insights::STraceStoreWindow::ShowSuccessMessage(FText & InMessage)
```

AST · строки 3395–3405

```
3397 Объявляет — FNotificationInfo NotificationInfo(InMessage);
3398 Записывает в NotificationInfo.bFireAndForget значение false
3399 Записывает в NotificationInfo.bUseLargeFont значение false
3400 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
3401 Записывает в NotificationInfo.ExpireDuration значение 3.0f
3402 Объявляет — TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo);
3403 Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
3404 Вызывает NotificationItem->ExpireAndFadeout()
```

<a id="sym-985406"></a>

## UE::Insights::STraceStoreWindow::ShowFailMessage

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3409 · function

```
void UE::Insights::STraceStoreWindow::ShowFailMessage(FText & InMessage)
```

AST · строки 3409–3419

```
3411 Объявляет — FNotificationInfo NotificationInfo(InMessage);
3412 Записывает в NotificationInfo.bFireAndForget значение false
3413 Записывает в NotificationInfo.bUseLargeFont значение false
3414 Записывает в NotificationInfo.bUseSuccessFailIcons значение true
3415 Записывает в NotificationInfo.ExpireDuration значение 3.0f
3416 Объявляет — TSharedRef<SNotificationItem> NotificationItem = NotificationList->AddNotification(NotificationInfo);
3417 Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
3418 Вызывает NotificationItem->ExpireAndFadeout()
```

<a id="sym-985407"></a>

## UE::Insights::STraceStoreWindow::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3423 · function

```
FInsightsFrontendSettings & UE::Insights::STraceStoreWindow::GetSettings()
```

Границы Ctags · строки 3423–3427

```
3425 Объявляет — FTraceInsightsFrontendModule& Module = FModuleManager::Get().LoadModuleChecked<FTraceInsightsFrontendModule>("TraceInsightsFrontend");
3426 Возвращает Module.GetSettings()
```

<a id="sym-985408"></a>

## UE::Insights::STraceStoreWindow::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3431 · function

```
const FInsightsFrontendSettings & UE::Insights::STraceStoreWindow::GetSettings() const
```

Границы Ctags · строки 3431–3435

```
3433 Объявляет — FTraceInsightsFrontendModule& Module = FModuleManager::Get().LoadModuleChecked<FTraceInsightsFrontendModule>("TraceInsightsFrontend");
3434 Возвращает Module.GetSettings()
```

<a id="sym-985409"></a>

## UE::Insights::STraceStoreWindow::AutoStartPlatformFilterBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3438 · function

```
void UE::Insights::STraceStoreWindow::AutoStartPlatformFilterBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 3438–3441

```
3440 Вызывает GetSettings().SetAndSaveAutoStartAnalysisPlatform(InText.ToString())
```

<a id="sym-985410"></a>

## UE::Insights::STraceStoreWindow::AutoStartAppNameFilterBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.cpp, строка 3445 · function

```
void UE::Insights::STraceStoreWindow::AutoStartAppNameFilterBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 3445–3448

```
3447 Вызывает GetSettings().SetAndSaveAutoStartAnalysisAppName(InText.ToString())
```

<a id="sym-985411"></a>

## UE::Insights::STraceStoreWindow::STraceStoreWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 77 · prototype

```
UE::Insights::STraceStoreWindow::STraceStoreWindow()
```

[Разбор связанной реализации](symbols-0986.md#sym-985231)

<a id="sym-985412"></a>

## UE::Insights::STraceStoreWindow::~STraceStoreWindow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 78 · prototype

```
UE::Insights::STraceStoreWindow::~STraceStoreWindow()
```

[Разбор связанной реализации](symbols-0986.md#sym-985232)

<a id="sym-985413"></a>

## UE::Insights::STraceStoreWindow::SLATE_BEGIN_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 80 · function

```
UE::Insights::STraceStoreWindow::SLATE_BEGIN_ARGS(STraceStoreWindow)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-985414"></a>

## UE::Insights::STraceStoreWindow::SLATE_END_ARGS

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 81 · prototype

```
UE::Insights::STraceStoreWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-985415"></a>

## UE::Insights::STraceStoreWindow::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 88 · prototype

```
FInsightsFrontendSettings & UE::Insights::STraceStoreWindow::GetSettings()
```

[Разбор связанной реализации](symbols-0986.md#sym-985407)

<a id="sym-985416"></a>

## UE::Insights::STraceStoreWindow::GetSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 89 · prototype

```
const FInsightsFrontendSettings & UE::Insights::STraceStoreWindow::GetSettings() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985408)

<a id="sym-985417"></a>

## UE::Insights::STraceStoreWindow::OpenSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 91 · prototype

```
void UE::Insights::STraceStoreWindow::OpenSettings()
```

[Разбор связанной реализации](symbols-0986.md#sym-985365)

<a id="sym-985418"></a>

## UE::Insights::STraceStoreWindow::CloseSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 92 · prototype

```
void UE::Insights::STraceStoreWindow::CloseSettings()
```

[Разбор связанной реализации](symbols-0986.md#sym-985366)

<a id="sym-985419"></a>

## UE::Insights::STraceStoreWindow::GetExtraCommandLineParams

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 96 · prototype

```
void UE::Insights::STraceStoreWindow::GetExtraCommandLineParams(FString & OutParams) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985367)

<a id="sym-985420"></a>

## UE::Insights::STraceStoreWindow::SetEnableAutomaticTesting

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 98 · function

```
void UE::Insights::STraceStoreWindow::SetEnableAutomaticTesting(bool InValue)
```

Выполняет присваивание bEnableAutomaticTesting из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в bEnableAutomaticTesting значение InValue
```

<a id="sym-985421"></a>

## UE::Insights::STraceStoreWindow::GetEnableAutomaticTesting

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 99 · function

```
bool UE::Insights::STraceStoreWindow::GetEnableAutomaticTesting() const
```

AST · строки 99–99

```
99 Возвращает bEnableAutomaticTesting
```

<a id="sym-985422"></a>

## UE::Insights::STraceStoreWindow::SetEnableDebugTools

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 101 · function

```
void UE::Insights::STraceStoreWindow::SetEnableDebugTools(bool InValue)
```

Выполняет присваивание bEnableDebugTools из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–101

```
101 Записывает в bEnableDebugTools значение InValue
```

<a id="sym-985423"></a>

## UE::Insights::STraceStoreWindow::GetEnableDebugTools

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 102 · function

```
bool UE::Insights::STraceStoreWindow::GetEnableDebugTools() const
```

AST · строки 102–102

```
102 Возвращает bEnableDebugTools
```

<a id="sym-985424"></a>

## UE::Insights::STraceStoreWindow::SetStartProcessWithStompMalloc

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 104 · function

```
void UE::Insights::STraceStoreWindow::SetStartProcessWithStompMalloc(bool InValue)
```

Выполняет присваивание bStartProcessWithStompMalloc из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–104

```
104 Записывает в bStartProcessWithStompMalloc значение InValue
```

<a id="sym-985425"></a>

## UE::Insights::STraceStoreWindow::GetStartProcessWithStompMalloc

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 105 · function

```
bool UE::Insights::STraceStoreWindow::GetStartProcessWithStompMalloc() const
```

AST · строки 105–105

```
105 Возвращает bStartProcessWithStompMalloc
```

<a id="sym-985426"></a>

## UE::Insights::STraceStoreWindow::SetDisableFramerateThrottle

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 107 · function

```
void UE::Insights::STraceStoreWindow::SetDisableFramerateThrottle(bool InValue)
```

Выполняет присваивание bDisableFramerateThrottle из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–107

```
107 Записывает в bDisableFramerateThrottle значение InValue
```

<a id="sym-985427"></a>

## UE::Insights::STraceStoreWindow::GetDisableFramerateThrottle

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 108 · function

```
bool UE::Insights::STraceStoreWindow::GetDisableFramerateThrottle() const
```

AST · строки 108–108

```
108 Возвращает bDisableFramerateThrottle
```

<a id="sym-985428"></a>

## UE::Insights::STraceStoreWindow::SetDeleteTraceConfirmationWindowVisibility

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 110 · function

```
void UE::Insights::STraceStoreWindow::SetDeleteTraceConfirmationWindowVisibility(bool bIsVisible)
```

Выполняет присваивание bIsDeleteTraceConfirmWindowVisible из bIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в bIsDeleteTraceConfirmWindowVisible значение bIsVisible
```

<a id="sym-985429"></a>

## UE::Insights::STraceStoreWindow::OnFilterChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 114 · prototype

```
void UE::Insights::STraceStoreWindow::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0986.md#sym-985369)

<a id="sym-985430"></a>

## UE::Insights::STraceStoreWindow::GetAllAvailableTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 115 · prototype

```
const TArray<TSharedPtr<FTraceViewModel>> & UE::Insights::STraceStoreWindow::GetAllAvailableTraces() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985370)

<a id="sym-985431"></a>

## UE::Insights::STraceStoreWindow::HasValidTraceStoreConnection

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 117 · function

```
bool UE::Insights::STraceStoreWindow::HasValidTraceStoreConnection() const
```

Возвращает результат TraceStoreConnection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает TraceStoreConnection.IsValid()
```

<a id="sym-985432"></a>

## UE::Insights::STraceStoreWindow::GetTraceStoreConnection

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 118 · function

```
UE::Trace::FStoreConnection & UE::Insights::STraceStoreWindow::GetTraceStoreConnection()
```

Границы Ctags · строки 118–118

```
118 Возвращает *TraceStoreConnection
```

<a id="sym-985433"></a>

## UE::Insights::STraceStoreWindow::IsConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 119 · prototype

```
bool UE::Insights::STraceStoreWindow::IsConnected() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985287)

<a id="sym-985434"></a>

## UE::Insights::STraceStoreWindow::ConstructFiltersToolbar

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 122 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructFiltersToolbar()
```

Реализация для этой записи пока не установлена.

<a id="sym-985435"></a>

## UE::Insights::STraceStoreWindow::ConstructSessionsPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 123 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructSessionsPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-985436"></a>

## UE::Insights::STraceStoreWindow::ConstructLoadPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 124 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructLoadPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-985437"></a>

## UE::Insights::STraceStoreWindow::GetConnectionStatusTooltip

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 125 · prototype

```
FText UE::Insights::STraceStoreWindow::GetConnectionStatusTooltip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-985438"></a>

## UE::Insights::STraceStoreWindow::GetConnectionStatusIcon

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 126 · prototype

```
const FSlateBrush * UE::Insights::STraceStoreWindow::GetConnectionStatusIcon() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985256)

<a id="sym-985439"></a>

## UE::Insights::STraceStoreWindow::VisibleIfConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 127 · prototype

```
EVisibility UE::Insights::STraceStoreWindow::VisibleIfConnected() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985258)

<a id="sym-985440"></a>

## UE::Insights::STraceStoreWindow::VisibleIfNotConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 128 · prototype

```
EVisibility UE::Insights::STraceStoreWindow::VisibleIfNotConnected() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985257)

<a id="sym-985441"></a>

## UE::Insights::STraceStoreWindow::HiddenIfNotConnected

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 129 · prototype

```
EVisibility UE::Insights::STraceStoreWindow::HiddenIfNotConnected() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985259)

<a id="sym-985442"></a>

## UE::Insights::STraceStoreWindow::ConstructTraceStoreDirectoryPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 130 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructTraceStoreDirectoryPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-985443"></a>

## UE::Insights::STraceStoreWindow::ConstructAutoStartPanel

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 131 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::ConstructAutoStartPanel()
```

Реализация для этой записи пока не установлена.

<a id="sym-985444"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnGenerateRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 134 · prototype

```
TSharedRef<ITableRow> UE::Insights::STraceStoreWindow::TraceList_OnGenerateRow(TSharedPtr<FTraceViewModel> InTrace,const TSharedRef<STableViewBase> & OwnerTable)
```

Комментарий исходника

```
Generate a new row for the Traces list view.
```

<a id="sym-985445"></a>

## UE::Insights::STraceStoreWindow::TraceList_GetMenuContent

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 136 · prototype

```
TSharedPtr<SWidget> UE::Insights::STraceStoreWindow::TraceList_GetMenuContent()
```

[Разбор связанной реализации](symbols-0986.md#sym-985260)

<a id="sym-985446"></a>

## UE::Insights::STraceStoreWindow::CanRenameSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 138 · prototype

```
bool UE::Insights::STraceStoreWindow::CanRenameSelectedTrace() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985261)

<a id="sym-985447"></a>

## UE::Insights::STraceStoreWindow::RenameSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 139 · prototype

```
void UE::Insights::STraceStoreWindow::RenameSelectedTrace()
```

[Разбор связанной реализации](symbols-0986.md#sym-985262)

<a id="sym-985448"></a>

## UE::Insights::STraceStoreWindow::CanDeleteSelectedTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 141 · prototype

```
bool UE::Insights::STraceStoreWindow::CanDeleteSelectedTraces() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985263)

<a id="sym-985449"></a>

## UE::Insights::STraceStoreWindow::DeleteSelectedTraces

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 142 · prototype

```
void UE::Insights::STraceStoreWindow::DeleteSelectedTraces()
```

[Разбор связанной реализации](symbols-0986.md#sym-985264)

<a id="sym-985450"></a>

## UE::Insights::STraceStoreWindow::DeleteTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 143 · prototype

```
bool UE::Insights::STraceStoreWindow::DeleteTrace(const TSharedPtr<FTraceViewModel> & TraceToDelete)
```

[Разбор связанной реализации](symbols-0986.md#sym-985267)

<a id="sym-985451"></a>

## UE::Insights::STraceStoreWindow::CanCopyTraceId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 145 · prototype

```
bool UE::Insights::STraceStoreWindow::CanCopyTraceId() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985268)

<a id="sym-985452"></a>

## UE::Insights::STraceStoreWindow::CopyTraceId

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 146 · prototype

```
void UE::Insights::STraceStoreWindow::CopyTraceId()
```

[Разбор связанной реализации](symbols-0986.md#sym-985269)

<a id="sym-985453"></a>

## UE::Insights::STraceStoreWindow::CanCopyFullPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 148 · prototype

```
bool UE::Insights::STraceStoreWindow::CanCopyFullPath() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985270)

<a id="sym-985454"></a>

## UE::Insights::STraceStoreWindow::CopyFullPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 149 · prototype

```
void UE::Insights::STraceStoreWindow::CopyFullPath()
```

[Разбор связанной реализации](symbols-0986.md#sym-985271)

<a id="sym-985455"></a>

## UE::Insights::STraceStoreWindow::CanOpenContainingFolder

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 151 · prototype

```
bool UE::Insights::STraceStoreWindow::CanOpenContainingFolder() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985272)

<a id="sym-985456"></a>

## UE::Insights::STraceStoreWindow::OpenContainingFolder

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 152 · prototype

```
void UE::Insights::STraceStoreWindow::OpenContainingFolder()
```

[Разбор связанной реализации](symbols-0986.md#sym-985273)

<a id="sym-985457"></a>

## UE::Insights::STraceStoreWindow::HasAnyLiveTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 154 · prototype

```
bool UE::Insights::STraceStoreWindow::HasAnyLiveTrace() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985274)

<a id="sym-985458"></a>

## UE::Insights::STraceStoreWindow::ShowSplashScreenOverlay

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 159 · prototype

```
void UE::Insights::STraceStoreWindow::ShowSplashScreenOverlay()
```

[Разбор связанной реализации](symbols-0986.md#sym-985276)

<a id="sym-985459"></a>

## UE::Insights::STraceStoreWindow::TickSplashScreenOverlay

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 160 · prototype

```
void UE::Insights::STraceStoreWindow::TickSplashScreenOverlay(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0986.md#sym-985277)

<a id="sym-985460"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlayOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 161 · prototype

```
float UE::Insights::STraceStoreWindow::SplashScreenOverlayOpacity() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985278)

<a id="sym-985461"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_Visibility

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 163 · prototype

```
EVisibility UE::Insights::STraceStoreWindow::SplashScreenOverlay_Visibility() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985279)

<a id="sym-985462"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_ColorAndOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 164 · prototype

```
FSlateColor UE::Insights::STraceStoreWindow::SplashScreenOverlay_ColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985280)

<a id="sym-985463"></a>

## UE::Insights::STraceStoreWindow::SplashScreenOverlay_TextColorAndOpacity

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 165 · prototype

```
FSlateColor UE::Insights::STraceStoreWindow::SplashScreenOverlay_TextColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985281)

<a id="sym-985464"></a>

## UE::Insights::STraceStoreWindow::GetSplashScreenOverlayText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 166 · prototype

```
FText UE::Insights::STraceStoreWindow::GetSplashScreenOverlayText() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985282)

<a id="sym-985465"></a>

## UE::Insights::STraceStoreWindow::Open_IsEnabled

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 170 · prototype

```
bool UE::Insights::STraceStoreWindow::Open_IsEnabled() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985310)

<a id="sym-985466"></a>

## UE::Insights::STraceStoreWindow::Open_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 171 · prototype

```
FReply UE::Insights::STraceStoreWindow::Open_OnClicked()
```

[Разбор связанной реализации](symbols-0986.md#sym-985311)

<a id="sym-985467"></a>

## UE::Insights::STraceStoreWindow::ShowOpenTraceFileDialog

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 178 · prototype

```
bool UE::Insights::STraceStoreWindow::ShowOpenTraceFileDialog(FString & OutTraceFile) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985312)

Комментарий исходника

```
Shows the open file dialog for choosing a trace file.
@param OutTraceFile - The chosen trace file, if successful
@return True, if successful.
```

<a id="sym-985468"></a>

## UE::Insights::STraceStoreWindow::OpenTraceFile

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 180 · prototype

```
void UE::Insights::STraceStoreWindow::OpenTraceFile()
```

[Разбор связанной реализации](symbols-0986.md#sym-985313)

<a id="sym-985469"></a>

## UE::Insights::STraceStoreWindow::OpenTraceFile

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 181 · prototype

```
void UE::Insights::STraceStoreWindow::OpenTraceFile(const FString & InTraceFile)
```

[Разбор связанной реализации](symbols-0986.md#sym-985314)

<a id="sym-985470"></a>

## UE::Insights::STraceStoreWindow::OpenTraceSession

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 183 · prototype

```
void UE::Insights::STraceStoreWindow::OpenTraceSession(TSharedPtr<FTraceViewModel> InTrace)
```

[Разбор связанной реализации](symbols-0986.md#sym-985315)

<a id="sym-985471"></a>

## UE::Insights::STraceStoreWindow::OpenTraceSession

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 184 · prototype

```
void UE::Insights::STraceStoreWindow::OpenTraceSession(uint32 InTraceId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985316)

<a id="sym-985472"></a>

## UE::Insights::STraceStoreWindow::MakeTraceListMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 189 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeTraceListMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985317)

<a id="sym-985473"></a>

## UE::Insights::STraceStoreWindow::MakePlatformColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 191 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakePlatformColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985327)

<a id="sym-985474"></a>

## UE::Insights::STraceStoreWindow::MakePlatformFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 192 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakePlatformFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985328)

<a id="sym-985475"></a>

## UE::Insights::STraceStoreWindow::BuildPlatformFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 193 · prototype

```
void UE::Insights::STraceStoreWindow::BuildPlatformFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985329)

<a id="sym-985476"></a>

## UE::Insights::STraceStoreWindow::MakeAppNameColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 195 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeAppNameColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985330)

<a id="sym-985477"></a>

## UE::Insights::STraceStoreWindow::MakeAppNameFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 196 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeAppNameFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985331)

<a id="sym-985478"></a>

## UE::Insights::STraceStoreWindow::BuildAppNameFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 197 · prototype

```
void UE::Insights::STraceStoreWindow::BuildAppNameFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985332)

<a id="sym-985479"></a>

## UE::Insights::STraceStoreWindow::MakeBuildConfigColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 199 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildConfigColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985333)

<a id="sym-985480"></a>

## UE::Insights::STraceStoreWindow::MakeBuildConfigFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 200 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildConfigFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985334)

<a id="sym-985481"></a>

## UE::Insights::STraceStoreWindow::BuildBuildConfigFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 201 · prototype

```
void UE::Insights::STraceStoreWindow::BuildBuildConfigFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985335)

<a id="sym-985482"></a>

## UE::Insights::STraceStoreWindow::MakeBuildTargetColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 203 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildTargetColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985336)

<a id="sym-985483"></a>

## UE::Insights::STraceStoreWindow::MakeBuildTargetFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 204 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildTargetFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985337)

<a id="sym-985484"></a>

## UE::Insights::STraceStoreWindow::BuildBuildTargetFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 205 · prototype

```
void UE::Insights::STraceStoreWindow::BuildBuildTargetFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985338)

<a id="sym-985485"></a>

## UE::Insights::STraceStoreWindow::MakeBuildVersionColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 207 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildVersionColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985339)

<a id="sym-985486"></a>

## UE::Insights::STraceStoreWindow::MakeBuildVersionFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 208 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBuildVersionFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985340)

<a id="sym-985487"></a>

## UE::Insights::STraceStoreWindow::BuildBuildVersionFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 209 · prototype

```
void UE::Insights::STraceStoreWindow::BuildBuildVersionFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985341)

<a id="sym-985488"></a>

## UE::Insights::STraceStoreWindow::MakeBranchColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 211 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBranchColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985342)

<a id="sym-985489"></a>

## UE::Insights::STraceStoreWindow::MakeBranchFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 212 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeBranchFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985343)

<a id="sym-985490"></a>

## UE::Insights::STraceStoreWindow::BuildBranchFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 213 · prototype

```
void UE::Insights::STraceStoreWindow::BuildBranchFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985344)

<a id="sym-985491"></a>

## UE::Insights::STraceStoreWindow::MakeChangelistColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 215 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeChangelistColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985345)

<a id="sym-985492"></a>

## UE::Insights::STraceStoreWindow::MakeChangelistFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 216 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeChangelistFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985346)

<a id="sym-985493"></a>

## UE::Insights::STraceStoreWindow::BuildChangelistFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 217 · prototype

```
void UE::Insights::STraceStoreWindow::BuildChangelistFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985347)

<a id="sym-985494"></a>

## UE::Insights::STraceStoreWindow::MakeEngineVersionColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 219 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeEngineVersionColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985348)

<a id="sym-985495"></a>

## UE::Insights::STraceStoreWindow::MakeEngineVersionFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 220 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeEngineVersionFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985349)

<a id="sym-985496"></a>

## UE::Insights::STraceStoreWindow::BuildEngineVersionFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 221 · prototype

```
void UE::Insights::STraceStoreWindow::BuildEngineVersionFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985350)

<a id="sym-985497"></a>

## UE::Insights::STraceStoreWindow::MakeSizeColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 223 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeSizeColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985351)

<a id="sym-985498"></a>

## UE::Insights::STraceStoreWindow::MakeSizeFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 224 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeSizeFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985352)

<a id="sym-985499"></a>

## UE::Insights::STraceStoreWindow::BuildSizeFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 225 · prototype

```
void UE::Insights::STraceStoreWindow::BuildSizeFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985353)

<a id="sym-985500"></a>

## UE::Insights::STraceStoreWindow::MakeStatusColumnHeaderMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 227 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeStatusColumnHeaderMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985354)

<a id="sym-985501"></a>

## UE::Insights::STraceStoreWindow::MakeStatusFilterMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 228 · prototype

```
TSharedRef<SWidget> UE::Insights::STraceStoreWindow::MakeStatusFilterMenu()
```

[Разбор связанной реализации](symbols-0986.md#sym-985355)

<a id="sym-985502"></a>

## UE::Insights::STraceStoreWindow::BuildStatusFilterSubMenu

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 229 · prototype

```
void UE::Insights::STraceStoreWindow::BuildStatusFilterSubMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0986.md#sym-985356)

<a id="sym-985503"></a>

## UE::Insights::STraceStoreWindow::RefreshTraces_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 231 · prototype

```
FReply UE::Insights::STraceStoreWindow::RefreshTraces_OnClicked()
```

[Разбор связанной реализации](symbols-0986.md#sym-985283)

<a id="sym-985504"></a>

## UE::Insights::STraceStoreWindow::GetColorByPath

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 232 · prototype

```
FSlateColor UE::Insights::STraceStoreWindow::GetColorByPath(const FString & Uri)
```

[Разбор связанной реализации](symbols-0986.md#sym-985284)

<a id="sym-985505"></a>

## UE::Insights::STraceStoreWindow::RefreshTraceList

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 234 · prototype

```
void UE::Insights::STraceStoreWindow::RefreshTraceList()
```

[Разбор связанной реализации](symbols-0986.md#sym-985286)

<a id="sym-985506"></a>

## UE::Insights::STraceStoreWindow::UpdateTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 235 · prototype

```
void UE::Insights::STraceStoreWindow::UpdateTrace(FTraceViewModel & InOutTrace,const FStoreBrowserTraceInfo & InSourceTrace)
```

[Разбор связанной реализации](symbols-0986.md#sym-985288)

<a id="sym-985507"></a>

## UE::Insights::STraceStoreWindow::OnTraceListChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 236 · prototype

```
void UE::Insights::STraceStoreWindow::OnTraceListChanged()
```

[Разбор связанной реализации](symbols-0986.md#sym-985289)

<a id="sym-985508"></a>

## UE::Insights::STraceStoreWindow::GetSingleSelectedTrace

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 238 · prototype

```
TSharedPtr<FTraceViewModel> UE::Insights::STraceStoreWindow::GetSingleSelectedTrace() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985293)

<a id="sym-985509"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnSelectionChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 240 · prototype

```
void UE::Insights::STraceStoreWindow::TraceList_OnSelectionChanged(TSharedPtr<FTraceViewModel> InTrace,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0986.md#sym-985294)

<a id="sym-985510"></a>

## UE::Insights::STraceStoreWindow::TraceList_OnMouseButtonDoubleClick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 241 · prototype

```
void UE::Insights::STraceStoreWindow::TraceList_OnMouseButtonDoubleClick(TSharedPtr<FTraceViewModel> InTrace)
```

[Разбор связанной реализации](symbols-0986.md#sym-985295)

<a id="sym-985511"></a>

## UE::Insights::STraceStoreWindow::AutoStart_IsChecked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 246 · prototype

```
ECheckBoxState UE::Insights::STraceStoreWindow::AutoStart_IsChecked() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985296)

<a id="sym-985512"></a>

## UE::Insights::STraceStoreWindow::AutoStart_OnCheckStateChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 247 · prototype

```
void UE::Insights::STraceStoreWindow::AutoStart_OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0986.md#sym-985297)

<a id="sym-985513"></a>

## UE::Insights::STraceStoreWindow::AutoConnect_IsChecked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 252 · prototype

```
ECheckBoxState UE::Insights::STraceStoreWindow::AutoConnect_IsChecked() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985298)

<a id="sym-985514"></a>

## UE::Insights::STraceStoreWindow::AutoConnect_OnCheckStateChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 253 · prototype

```
void UE::Insights::STraceStoreWindow::AutoConnect_OnCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0986.md#sym-985299)

<a id="sym-985515"></a>

## UE::Insights::STraceStoreWindow::GetTraceStoreDirectory

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 258 · prototype

```
FText UE::Insights::STraceStoreWindow::GetTraceStoreDirectory() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985357)

<a id="sym-985516"></a>

## UE::Insights::STraceStoreWindow::ExploreTraceStoreDirectory_OnClicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 259 · prototype

```
FReply UE::Insights::STraceStoreWindow::ExploreTraceStoreDirectory_OnClicked()
```

[Разбор связанной реализации](symbols-0986.md#sym-985358)

<a id="sym-985517"></a>

## UE::Insights::STraceStoreWindow::GetStoreDirectory

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 261 · prototype

```
FString UE::Insights::STraceStoreWindow::GetStoreDirectory() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985364)

<a id="sym-985518"></a>

## UE::Insights::STraceStoreWindow::CanChangeStoreSettings

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 263 · prototype

```
bool UE::Insights::STraceStoreWindow::CanChangeStoreSettings() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985359)

<a id="sym-985519"></a>

## UE::Insights::STraceStoreWindow::TraceDirs_OnGenerateRow

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 265 · prototype

```
TSharedRef<ITableRow> UE::Insights::STraceStoreWindow::TraceDirs_OnGenerateRow(TSharedPtr<FTraceDirectoryModel> Item,const TSharedRef<STableViewBase> & Owner)
```

[Разбор связанной реализации](symbols-0986.md#sym-985360)

<a id="sym-985520"></a>

## UE::Insights::STraceStoreWindow::StoreSettingsArea_Toggle

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 267 · prototype

```
FReply UE::Insights::STraceStoreWindow::StoreSettingsArea_Toggle() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985361)

<a id="sym-985521"></a>

## UE::Insights::STraceStoreWindow::StoreSettingsToggle_Icon

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 268 · prototype

```
const FSlateBrush * UE::Insights::STraceStoreWindow::StoreSettingsToggle_Icon() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985362)

<a id="sym-985522"></a>

## UE::Insights::STraceStoreWindow::AddWatchDir_Clicked

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 270 · prototype

```
FReply UE::Insights::STraceStoreWindow::AddWatchDir_Clicked()
```

[Разбор связанной реализации](symbols-0986.md#sym-985363)

<a id="sym-985523"></a>

## UE::Insights::STraceStoreWindow::UpdateActiveDuration

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 277 · prototype

```
EActiveTimerReturnType UE::Insights::STraceStoreWindow::UpdateActiveDuration(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0986.md#sym-985304)

Комментарий исходника

```
Updates the amount of time the profiler has been active.
```

<a id="sym-985524"></a>

## UE::Insights::STraceStoreWindow::Tick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 286 · prototype

```
void UE::Insights::STraceStoreWindow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0986.md#sym-985302)

Комментарий исходника

```
Ticks this widget.  Override in derived classes, but always call the parent implementation.

@param  AllottedGeometry The space allotted for this widget
@param  InCurrentTime  Current absolute real time
@param  InDeltaTime  Real time passed since last tick
```

<a id="sym-985525"></a>

## UE::Insights::STraceStoreWindow::OnMouseEnter

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 294 · prototype

```
void UE::Insights::STraceStoreWindow::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985305)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has entered it. This event is NOT bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
```

<a id="sym-985526"></a>

## UE::Insights::STraceStoreWindow::OnMouseLeave

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 301 · prototype

```
void UE::Insights::STraceStoreWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985306)

Комментарий исходника

```
The system will use this event to notify a widget that the cursor has left it. This event is NOT bubbled.

@param MouseEvent Information about the input event
```

<a id="sym-985527"></a>

## UE::Insights::STraceStoreWindow::OnKeyDown

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 311 · prototype

```
FReply UE::Insights::STraceStoreWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985307)

Комментарий исходника

```
Called after a key is pressed when this widget has focus

@param MyGeometry The Geometry of the widget receiving the event
@param  InKeyEvent  Key event

@return  Returns whether the event was handled, along with other possible actions
```

<a id="sym-985528"></a>

## UE::Insights::STraceStoreWindow::OnDrop

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 321 · prototype

```
FReply UE::Insights::STraceStoreWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985309)

Комментарий исходника

```
Called when the user is dropping something onto a widget; terminates drag and drop.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-985529"></a>

## UE::Insights::STraceStoreWindow::OnDragOver

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 331 · prototype

```
FReply UE::Insights::STraceStoreWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985308)

Комментарий исходника

```
Called during drag and drop when the mouse is being dragged over a widget.

@param MyGeometry      The geometry of the widget receiving the event.
@param DragDropEvent   The drag and drop event.

@return A reply that indicated whether this event was handled.
```

<a id="sym-985530"></a>

## UE::Insights::STraceStoreWindow::CoreTick

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 334 · prototype

```
bool UE::Insights::STraceStoreWindow::CoreTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0986.md#sym-985303)

Комментарий исходника

```
Updates this class, done through FCoreTicker. Updates also when the page is not visible, unlike the Tick() function
```

<a id="sym-985531"></a>

## UE::Insights::STraceStoreWindow::FilterByNameSearchBox_OnTextChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 339 · prototype

```
void UE::Insights::STraceStoreWindow::FilterByNameSearchBox_OnTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0986.md#sym-985368)

<a id="sym-985532"></a>

## UE::Insights::STraceStoreWindow::GetFilterStatsText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 341 · function

```
FText UE::Insights::STraceStoreWindow::GetFilterStatsText() const
```

AST · строки 341–341

```
341 Возвращает FilterStatsText
```

<a id="sym-985533"></a>

## UE::Insights::STraceStoreWindow::CreateFilters

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 343 · prototype

```
void UE::Insights::STraceStoreWindow::CreateFilters()
```

[Разбор связанной реализации](symbols-0986.md#sym-985371)

<a id="sym-985534"></a>

## UE::Insights::STraceStoreWindow::HandleItemToStringArray

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 352 · prototype

```
void UE::Insights::STraceStoreWindow::HandleItemToStringArray(const FTraceViewModel & InTrace,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985372)

Комментарий исходника

```
Populates OutSearchStrings with the strings that should be used in searching.

@param GroupOrStatNodePtr - the group and stat node to get a text description from.
@param OutSearchStrings   - an array of strings to use in searching.
```

<a id="sym-985535"></a>

## UE::Insights::STraceStoreWindow::UpdateFiltering

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 354 · prototype

```
void UE::Insights::STraceStoreWindow::UpdateFiltering()
```

[Разбор связанной реализации](symbols-0986.md#sym-985373)

<a id="sym-985536"></a>

## UE::Insights::STraceStoreWindow::UpdateFilterStatsText

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 356 · prototype

```
void UE::Insights::STraceStoreWindow::UpdateFilterStatsText()
```

[Разбор связанной реализации](symbols-0986.md#sym-985374)

<a id="sym-985537"></a>

## UE::Insights::STraceStoreWindow::GetSortModeForColumn

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 361 · prototype

```
EColumnSortMode::Type UE::Insights::STraceStoreWindow::GetSortModeForColumn(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985375)

<a id="sym-985538"></a>

## UE::Insights::STraceStoreWindow::OnSortModeChanged

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 362 · prototype

```
void UE::Insights::STraceStoreWindow::OnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0986.md#sym-985376)

<a id="sym-985539"></a>

## UE::Insights::STraceStoreWindow::UpdateSorting

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 364 · prototype

```
void UE::Insights::STraceStoreWindow::UpdateSorting()
```

[Разбор связанной реализации](symbols-0986.md#sym-985377)

<a id="sym-985540"></a>

## UE::Insights::STraceStoreWindow::UpdateTraceListView

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 368 · prototype

```
void UE::Insights::STraceStoreWindow::UpdateTraceListView()
```

[Разбор связанной реализации](symbols-0986.md#sym-985290)

<a id="sym-985541"></a>

## UE::Insights::STraceStoreWindow::ShowSuccessMessage

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 370 · prototype

```
void UE::Insights::STraceStoreWindow::ShowSuccessMessage(FText & InMessage)
```

[Разбор связанной реализации](symbols-0986.md#sym-985405)

<a id="sym-985542"></a>

## UE::Insights::STraceStoreWindow::ShowFailMessage

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 371 · prototype

```
void UE::Insights::STraceStoreWindow::ShowFailMessage(FText & InMessage)
```

[Разбор связанной реализации](symbols-0986.md#sym-985406)

<a id="sym-985543"></a>

## UE::Insights::STraceStoreWindow::EnableAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 373 · prototype

```
void UE::Insights::STraceStoreWindow::EnableAutoConnect()
```

[Разбор связанной реализации](symbols-0986.md#sym-985300)

<a id="sym-985544"></a>

## UE::Insights::STraceStoreWindow::DisableAutoConnect

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 374 · prototype

```
void UE::Insights::STraceStoreWindow::DisableAutoConnect()
```

[Разбор связанной реализации](symbols-0986.md#sym-985301)

<a id="sym-985545"></a>

## UE::Insights::STraceStoreWindow::AutoStartPlatformFilterBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 376 · prototype

```
void UE::Insights::STraceStoreWindow::AutoStartPlatformFilterBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0986.md#sym-985409)

<a id="sym-985546"></a>

## UE::Insights::STraceStoreWindow::AutoStartAppNameFilterBox_OnValueCommitted

Source/Developer/TraceInsightsFrontend/Private/InsightsFrontend/Widgets/STraceStoreWindow.h, строка 377 · prototype

```
void UE::Insights::STraceStoreWindow::AutoStartAppNameFilterBox_OnValueCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0986.md#sym-985410)

<a id="sym-985547"></a>

## UE::Insights::FInsightsFrontendStyle::Initialize

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 24 · prototype

```
void UE::Insights::FInsightsFrontendStyle::Initialize()
```

[Разбор связанной реализации](symbols-0985.md#sym-984838)

<a id="sym-985548"></a>

## UE::Insights::FInsightsFrontendStyle::Shutdown

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 25 · prototype

```
void UE::Insights::FInsightsFrontendStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0985.md#sym-984840)

<a id="sym-985549"></a>

## UE::Insights::FInsightsFrontendStyle::GetStyleSetName

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 27 · prototype

```
FName UE::Insights::FInsightsFrontendStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0985.md#sym-984841)

<a id="sym-985550"></a>

## UE::Insights::FInsightsFrontendStyle::Get

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 28 · prototype

```
const ISlateStyle & UE::Insights::FInsightsFrontendStyle::Get()
```

[Разбор связанной реализации](symbols-0985.md#sym-984837)

<a id="sym-985551"></a>

## UE::Insights::FInsightsFrontendStyle::GetColor

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 30 · function

```
const FLinearColor & UE::Insights::FInsightsFrontendStyle::GetColor(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetColor с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–33

```
32 Возвращает StyleInstance->GetColor(PropertyName, Specifier)
```

<a id="sym-985552"></a>

## UE::Insights::FInsightsFrontendStyle::GetBrush

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 35 · function

```
const FSlateBrush * UE::Insights::FInsightsFrontendStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-985553"></a>

## UE::Insights::FInsightsFrontendStyle::GetOutlineBrush

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 40 · function

```
const FSlateBrush * UE::Insights::FInsightsFrontendStyle::GetOutlineBrush(EHorizontalAlignment HAlign)
```

AST · строки 40–54

```
42 Если (HAlign == HAlign_Left)
44   Возвращает StyleInstance->GetBrush("Border.L")
46 Иначе
46   Если (HAlign == HAlign_Right)
48     Возвращает StyleInstance->GetBrush("Border.R")
50   Иначе
52     Возвращает StyleInstance->GetBrush("Border.TB")
```

<a id="sym-985554"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::FStyle

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 59 · prototype

```
UE_API UE::Insights::FInsightsFrontendStyle::FStyle::FStyle(const FName & InStyleSetName)
```

[Разбор связанной реализации](symbols-0985.md#sym-984842)

<a id="sym-985555"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::Initialize

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 61 · prototype

```
UE_API void UE::Insights::FInsightsFrontendStyle::FStyle::Initialize()
```

[Разбор связанной реализации](symbols-0985.md#sym-984844)

<a id="sym-985556"></a>

## UE::Insights::FInsightsFrontendStyle::FStyle::SyncParentStyles

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 63 · prototype

```
UE_API void UE::Insights::FInsightsFrontendStyle::FStyle::SyncParentStyles()
```

[Разбор связанной реализации](symbols-0985.md#sym-984843)

<a id="sym-985557"></a>

## UE::Insights::FInsightsFrontendStyle::Create

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/InsightsFrontendStyle.h, строка 76 · prototype

```
TSharedRef<FInsightsFrontendStyle::FStyle> UE::Insights::FInsightsFrontendStyle::Create()
```

[Разбор связанной реализации](symbols-0985.md#sym-984839)

<a id="sym-985558"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/Common/Log.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInsightsFrontend,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-985559"></a>

## ITraceInsightsFrontendModule::~ITraceInsightsFrontendModule

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 40 · prototype

```
ITraceInsightsFrontendModule::~ITraceInsightsFrontendModule()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-985560"></a>

## ITraceInsightsFrontendModule::ConnectToStore

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 42 · prototype

```
bool ITraceInsightsFrontendModule::ConnectToStore(const TCHAR * InStoreHost,uint32 InStorePort=0)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985561"></a>

## ITraceInsightsFrontendModule::CreateFrontendWindow

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 44 · prototype

```
void ITraceInsightsFrontendModule::CreateFrontendWindow(const UE::Insights::FCreateFrontendWindowParams & Params)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985562"></a>

## ITraceInsightsFrontendModule::GetTraceStoreWindow

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 46 · prototype

```
TSharedPtr<UE::Insights::STraceStoreWindow> ITraceInsightsFrontendModule::GetTraceStoreWindow() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985563"></a>

## ITraceInsightsFrontendModule::GetConnectionWindow

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 47 · prototype

```
TSharedPtr<UE::Insights::SConnectionWindow> ITraceInsightsFrontendModule::GetConnectionWindow() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985564"></a>

## ITraceInsightsFrontendModule::RunAutomationTests

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/ITraceInsightsFrontendModule.h, строка 52 · prototype

```
void ITraceInsightsFrontendModule::RunAutomationTests(const FString & InCmd)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-985565"></a>

## UE::Insights::FTraceServerControl::FTraceServerControl

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 26 · prototype

```
UE_API UE::Insights::FTraceServerControl::FTraceServerControl(const TCHAR * Host,uint32 Port=0,FName StyleSet=NAME_None)
```

[Разбор связанной реализации](symbols-0985.md#sym-984918)

<a id="sym-985566"></a>

## UE::Insights::FTraceServerControl::~FTraceServerControl

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 27 · prototype

```
UE_API UE::Insights::FTraceServerControl::~FTraceServerControl()
```

[Разбор связанной реализации](symbols-0985.md#sym-984919)

<a id="sym-985567"></a>

## UE::Insights::FTraceServerControl::MakeMenu

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 29 · prototype

```
UE_API void UE::Insights::FTraceServerControl::MakeMenu(FMenuBuilder & Builder)
```

Реализация для этой записи пока не установлена.

<a id="sym-985568"></a>

## UE::Insights::FTraceServerControl::ChangeState

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 41 · prototype

```
UE_API bool UE::Insights::FTraceServerControl::ChangeState(EState Expected,EState ChangeTo,uint32 Attempts=1)
```

[Разбор связанной реализации](symbols-0985.md#sym-984925)

<a id="sym-985569"></a>

## UE::Insights::FTraceServerControl::TriggerStatusUpdate

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 43 · prototype

```
UE_API void UE::Insights::FTraceServerControl::TriggerStatusUpdate()
```

[Разбор связанной реализации](symbols-0985.md#sym-984926)

<a id="sym-985570"></a>

## UE::Insights::FTraceServerControl::UpdateStatus

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 44 · prototype

```
UE_API void UE::Insights::FTraceServerControl::UpdateStatus()
```

[Разбор связанной реализации](symbols-0985.md#sym-984928)

<a id="sym-985571"></a>

## UE::Insights::FTraceServerControl::ResetStatus

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 45 · prototype

```
UE_API void UE::Insights::FTraceServerControl::ResetStatus()
```

[Разбор связанной реализации](symbols-0985.md#sym-984929)

<a id="sym-985572"></a>

## UE::Insights::FTraceServerControl::CanServerBeStarted

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 47 · function

```
bool UE::Insights::FTraceServerControl::CanServerBeStarted() const
```

AST · строки 47–47

```
47 Возвращает !bIsCancelRequested && bIsLocalHost && State.load(std::memory_order_relaxed) == EState::NotConnected
```

<a id="sym-985573"></a>

## UE::Insights::FTraceServerControl::CanServerBeStopped

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 48 · function

```
bool UE::Insights::FTraceServerControl::CanServerBeStopped() const
```

AST · строки 48–48

```
48 Возвращает !bIsCancelRequested && bIsLocalHost && State.load(std::memory_order_relaxed) == EState::Connected
```

<a id="sym-985574"></a>

## UE::Insights::FTraceServerControl::AreControlsEnabled

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 49 · function

```
bool UE::Insights::FTraceServerControl::AreControlsEnabled() const
```

AST · строки 49–49

```
49 Возвращает !bIsCancelRequested && bIsLocalHost && State.load(std::memory_order_relaxed) == EState::Connected
```

<a id="sym-985575"></a>

## UE::Insights::FTraceServerControl::IsSponsored

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 50 · function

```
bool UE::Insights::FTraceServerControl::IsSponsored() const
```

Возвращает результат bSponsored.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает bSponsored.load(std::memory_order_relaxed)
```

<a id="sym-985576"></a>

## UE::Insights::FTraceServerControl::OnStart_Clicked

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 52 · prototype

```
UE_API void UE::Insights::FTraceServerControl::OnStart_Clicked()
```

[Разбор связанной реализации](symbols-0985.md#sym-984930)

<a id="sym-985577"></a>

## UE::Insights::FTraceServerControl::OnStop_Clicked

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 53 · prototype

```
UE_API void UE::Insights::FTraceServerControl::OnStop_Clicked()
```

[Разбор связанной реализации](symbols-0985.md#sym-984932)

<a id="sym-985578"></a>

## UE::Insights::FTraceServerControl::OnSponsored_Changed

Source/Developer/TraceInsightsFrontend/Public/InsightsFrontend/StoreService/TraceServerControl.h, строка 54 · prototype

```
UE_API void UE::Insights::FTraceServerControl::OnSponsored_Changed()
```

[Разбор связанной реализации](symbols-0985.md#sym-984934)

<a id="sym-985579"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAnalysisCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-985580"></a>

## TraceServices::FAnalysisCache::FFileContents::FFileContents

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 26 · function

```
TraceServices::FAnalysisCache::FFileContents::FFileContents(const TCHAR * FilePath)
```

Границы Ctags с фрагментами · строки 26–89

```
29 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
31 Если (FParse::Param(FCommandLine::Get(), TEXT("disableanalysiscache")))
33   Вызывает UE_LOGF(LogAnalysisCache, Display, "Putting cache in transient mode.")
34   Записывает в bTransientMode значение true
35   Завершает вызов без значения
42 Если (const int64 FileSize = PlatformFile.FileSize(*CacheFilePath); FileSize > 0)
44   Если (const TUniquePtr<IFileHandle> File(PlatformFile.OpenRead(*CacheFilePath)); File.IsValid())
46     Если (const bool Result = Load(); !Result)
48       Вызывает UE_LOGF(LogAnalysisCache, Error, "Failed to open cache file table of contents.")
49       Записывает в bTransientMode значение true
55     Объявляет — uint32 MinimalExpectedSizePerVersion[] = {0, ReservedSizeV1, ReservedSizeV2};
56     Если (Version < UE_ARRAY_COUNT(MinimalExpectedSizePerVersion) && FileSize > MinimalExpectedSizePerVersion[Version] && Blocks.IsEmpty())
58       Вызывает UE_LOGF(LogAnalysisCache, Error, "Cache file has written several blocks but table of contents contains no blocks. This is likely caused by abnormal program termination. Please delete \"%ls\". Putting cache in transient mode.", *CacheFilePath)
59       Вызывает IndexEntries.Empty()
60       Записывает в bTransientMode значение true
61       Завершает вызов без значения
64     Вызывает UE_LOGF(LogAnalysisCache, VeryVerbose, "Cache contains %d blocks:", Blocks.Num())
65     Вызывает UE_LOGF(LogAnalysisCache, VeryVerbose, "   %10ls   %10ls   %13ls   %13ls   %13ls", TEXT("Cache index"), TEXT("Block index"), TEXT("Offset"), TEXT("Uncompressed"), TEXT("Compressed"))
67     Перебор — for (const FFileContents::FBlockEntry& Block : Blocks)
69       Вызывает UE_LOG(LogAnalysisCache, VeryVerbose, TEXT("   %10d   %10d   %10" UINT64_FMT " kb   %10" UINT64_FMT " kb   %10" UINT64_FMT " kb"), GetCacheId(Block.BlockKey), GetBlockIndex(Block.BlockKey), Block.Offset / 1024, Block.UncompressedSize / 1024, Block.CompressedSize / 1024)
74   Иначе
77     Вызывает UE_LOGF(LogAnalysisCache, Warning, "Unable to read the cache file %ls, possibly already open in another session. Putting cache in transient mode.", *CacheFilePath)
80     Записывает в bTransientMode значение true
85 Если (!Version)
87   Записывает в Version значение CurrentVersion
```

<a id="sym-985581"></a>

## TraceServices::FAnalysisCache::FFileContents::~FFileContents

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 92 · function

```
TraceServices::FAnalysisCache::FFileContents::~FFileContents()
```

Границы Ctags · строки 92–102

```
95 Если (!Blocks.IsEmpty())
97   Если (const bool Result = Save(); !Result )
99     Вызывает UE_LOGF(LogAnalysisCache, Error, "Failed to update cache files table of contents.")
```

<a id="sym-985582"></a>

## TraceServices::FAnalysisCache::FFileContents::GetId

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 105 · function

```
FCacheId TraceServices::FAnalysisCache::FFileContents::GetId(const TCHAR * Name,uint16 Flags)
```

Границы Ctags · строки 105–120

```
107 Объявляет — const FIndexEntry* Entry = Algo::FindByPredicate(IndexEntries, [Name](const FIndexEntry& Entry){ return Entry.Name.Equals(Name); });
108 Если (Entry)
110   Возвращает Entry->Id
114 Объявляет — const uint32 NewId = IndexEntries.Num() + 1;
115 Объявляет — FIndexEntry& NewEntry = IndexEntries.AddZeroed_GetRef();
116 Записывает в NewEntry.Name значение Name
117 Записывает в NewEntry.Id значение NewId
118 Записывает в NewEntry.Flags значение uint32(Flags)
119 Возвращает NewId
```

<a id="sym-985583"></a>

## TraceServices::FAnalysisCache::FFileContents::GetId::__anon7d95f22f0102

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 107 · function

```
TraceServices::FAnalysisCache::FFileContents::GetId::__anon7d95f22f0102(const FIndexEntry& Entry)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [Name]
107 Возвращает Entry.Name.Equals(Name)
```

<a id="sym-985584"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFlags

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 123 · function

```
uint16 TraceServices::FAnalysisCache::FFileContents::GetFlags(FCacheId InId)
```

Границы Ctags · строки 123–131

```
125 Объявляет — const FIndexEntry* Entry = Algo::FindBy(IndexEntries, InId, &FIndexEntry::Id);
126 Если (Entry)
128   Возвращает uint16(Entry->Flags & 0xffff)
130 Возвращает 0
```

<a id="sym-985585"></a>

## TraceServices::FAnalysisCache::FFileContents::GetUserData

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 134 · function

```
FMutableMemoryView TraceServices::FAnalysisCache::FFileContents::GetUserData(FCacheId InId)
```

Границы Ctags · строки 134–142

```
136 Объявляет — FIndexEntry* Entry = Algo::FindBy(IndexEntries, InId, &FIndexEntry::Id);
137 Если (Entry)
139   Возвращает FMutableMemoryView(Entry->UserData, UserDataSize)
141 Возвращает FMutableMemoryView()
```

<a id="sym-985586"></a>

## TraceServices::FAnalysisCache::FFileContents::Save

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 145 · function

```
bool TraceServices::FAnalysisCache::FFileContents::Save()
```

Границы Ctags · строки 145–165

```
147 Объявляет — IFileHandle* File = GetFileHandleForWrite();
148 Если (!File)
150   Возвращает true
153 Вызывает File->Seek(0)
155 Вызывает check(Version > 0)
156 Выбор ветви — switch(Version)
158   Ветка 1
159     Возвращает SaveVersion1(File)
160   Ветка 2
161     Возвращает SaveVersion2(File)
164 Возвращает false
```

<a id="sym-985587"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion1Index

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 168 · function

```
void TraceServices::FAnalysisCache::FFileContents::SaveVersion1Index(FCbWriter & Writer)
```

Границы Ctags · строки 168–188

```
170 Вызывает Writer.BeginArray(ANSITEXTVIEW("Index"))
171 Перебор — for (auto Entry : IndexEntries)
173   Вызывает Writer.BeginObject()
174   Операция — Writer << ANSITEXTVIEW("N") << Entry.Name
175   Операция — Writer << ANSITEXTVIEW("I") << Entry.Id
176   Операция — Writer << ANSITEXTVIEW("F") << Entry.Flags
177   Вызывает Writer.AddBinary(ANSITEXTVIEW("UD"), &Entry.UserData, UserDataSize)
178   Вызывает Writer.EndObject()
180 Вызывает Writer.EndArray()
181 Вызывает Writer.BeginArray(ANSITEXTVIEW("Blocks"))
182 Перебор — for (const FBlockEntry& Entry : Blocks)
184   Вызывает Writer.AddBinary(&Entry, sizeof(FBlockEntry))
186 Вызывает Writer.EndArray()
```

<a id="sym-985588"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion1

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 191 · function

```
bool TraceServices::FAnalysisCache::FFileContents::SaveVersion1(IFileHandle * File)
```

Границы Ctags · строки 191–206

```
193 Объявляет — FCbWriter Writer;
194 Вызывает Writer.BeginObject()
195 Операция — Writer << "Version" << 1
196 Вызывает SaveVersion1Index(Writer)
197 Вызывает Writer.EndObject()
199 Объявляет — FCbPackage Package(Writer.Save().AsObject());
201 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(ReservedSizeV1);
202 Объявляет — FBufferWriter BufferWriter(Buffer.GetData(), Buffer.GetSize());
203 Вызывает Package.Save(BufferWriter)
205 Возвращает File->Write((uint8*)Buffer.GetData(), Buffer.GetSize())
```

<a id="sym-985589"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion2

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 209 · function

```
bool TraceServices::FAnalysisCache::FFileContents::SaveVersion2(IFileHandle * File)
```

Границы Ctags · строки 209–232

```
211 Вызывает check (Version != 0)
214 Объявляет — ANSICHAR Magic[] = "UC";
215 Вызывает File->Write((uint8*)Magic,2)
216 Вызывает File->Write((uint8*)&Version, 4)
217 Вызывает checkSlow(File->Tell() == IndexOffset)
220 Объявляет — FCbWriter Writer;
221 Вызывает Writer.BeginObject()
222 Вызывает SaveVersion1Index(Writer)
223 Вызывает Writer.EndObject()
225 Объявляет — FCbPackage Package(Writer.Save().AsObject());
227 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(ReservedSizeV2);
228 Объявляет — FBufferWriter BufferWriter(Buffer.GetData(), Buffer.GetSize());
229 Вызывает Package.Save(BufferWriter)
231 Возвращает File->Write((uint8*)Buffer.GetData(), Buffer.GetSize())
```

<a id="sym-985590"></a>

## TraceServices::FAnalysisCache::FFileContents::Load

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 235 · function

```
bool TraceServices::FAnalysisCache::FFileContents::Load()
```

Границы Ctags · строки 235–262

```
237 Объявляет — IFileHandle* File = GetFileHandleForRead();
238 Если (!File)
240   Возвращает true
244 Записывает в Version значение ReadHeader(File)
245 Если (Version > CurrentVersion)
247   Вызывает UE_LOGF(LogAnalysisCache, Warning, "Cache file of unknown version (%u), cannot load.", Version)
248   Возвращает false
251 Вызывает UE_LOGF(LogAnalysisCache, Display, "Loading cache file (version %u).", Version)
253 Выбор ветви — switch(Version)
255   Ветка 1
256     Возвращает LoadVersion1(File)
257   Ветка 2
258     Возвращает LoadVersion2(File)
261 Возвращает false
```

<a id="sym-985591"></a>

## TraceServices::FAnalysisCache::FFileContents::ReadHeader

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 265 · function

```
uint32 TraceServices::FAnalysisCache::FFileContents::ReadHeader(IFileHandle * File)
```

Границы Ctags · строки 265–284

```
267 Объявляет — uint32 Version = 0;
268 Объявляет — uint8 Header[IndexOffset];
269 Вызывает File->Seek(0)
270 Вызывает File->Read((uint8*)&Header, IndexOffset)
271 Если (Header[0] != 'U' || Header[1] != 'C')
274   Записывает в Version значение 1
275   Вызывает File->Seek(0)
277 Иначе
280   Записывает в Version значение *(uint32*)&Header[2]
283 Возвращает Version
```

<a id="sym-985592"></a>

## TraceServices::FAnalysisCache::FFileContents::WriteHeader

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 287 · function

```
bool TraceServices::FAnalysisCache::FFileContents::WriteHeader(IFileHandle * File,uint32 Version)
```

Границы Ctags · строки 287–296

```
289 Объявляет — bool bSuccess = true;
290 Вызывает File->Seek(0)
291 Объявляет — ANSICHAR Magic[] = "UC";
292 Обновляет bSuccess операцией &= с File->Write((uint8*)Magic,2)
293 Обновляет bSuccess операцией &= с File->Write((uint8*)&Version, 4)
294 Вызывает checkSlow(File->Tell() == IndexOffset)
295 Возвращает bSuccess
```

<a id="sym-985593"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion1Index

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 299 · function

```
void TraceServices::FAnalysisCache::FFileContents::LoadVersion1Index(const FCbPackage & Package)
```

Границы Ctags · строки 299–328

```
301 Объявляет — FCbArrayView IndexArray = Package.GetObject().Find(ANSITEXTVIEW("Index")).AsArrayView();
302 Вызывает IndexEntries.Reserve(static_cast<int32>(IndexArray.Num()))
303 Перебор — for (FCbFieldView IndexEntry : IndexArray)
305   Объявляет — FCbObjectView IndexEntryObj = IndexEntry.AsObjectView();
306   Объявляет — FUtf8StringView NameView = IndexEntryObj[ANSITEXTVIEW("N")].AsString();
307   Объявляет — const uint32 Id = IndexEntryObj[ANSITEXTVIEW("I")].AsUInt32();
308   Объявляет — const uint32 Flags = IndexEntryObj[ANSITEXTVIEW("F")].AsUInt32();
309   Объявляет — FMemoryView UserData = IndexEntryObj[ANSITEXTVIEW("UD")].AsBinaryView();
310   Объявляет — FIndexEntry& Entry = IndexEntries.AddZeroed_GetRef();
311   Записывает в Entry.Name значение FString(NameView)
312   Записывает в Entry.Id значение Id
313   Записывает в Entry.Flags значение Flags
314   Объявляет — FMutableMemoryView UserDataDst(&Entry.UserData, UserDataSize);
315   Объявляет — FMutableMemoryView Remainder = UserDataDst.CopyFrom(UserData);
316   Вызывает check(Remainder.GetSize() == 0)
319 Объявляет — FCbArrayView BlockArray = Package.GetObject().Find(ANSITEXTVIEW("Blocks")).AsArrayView();
320 Вызывает Blocks.Reserve(static_cast<int32>(BlockArray.Num()))
322 Перебор — for (FCbFieldView BlockEntryView : BlockArray)
324   Объявляет — FBlockEntry& Block = Blocks.AddZeroed_GetRef();
325   Объявляет — FMutableMemoryView BlockView = FMutableMemoryView(&Block, sizeof(FBlockEntry));
326   Вызывает BlockView.CopyFrom(BlockEntryView.AsBinaryView())
```

<a id="sym-985594"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion1

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 331 · function

```
bool TraceServices::FAnalysisCache::FFileContents::LoadVersion1(IFileHandle * File)
```

Границы Ctags · строки 331–349

```
333 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(ReservedSizeV1);
334 Вызывает File->Read((uint8*)Buffer.GetData(), Buffer.GetSize())
336 Объявляет — FMemoryReaderView Ar(MakeArrayView<uint8>((uint8*)Buffer.GetData(), IntCastChecked<int32>(Buffer.GetSize())));
338 Объявляет — FCbPackage Package;
339 Если (!Package.TryLoad(Ar))
341   Возвращает false
344 Записывает в Version значение Package.GetObject().Find("Version").AsUInt32()
346 Вызывает LoadVersion1Index(Package)
348 Возвращает true
```

<a id="sym-985595"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion2

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 353 · function

```
bool TraceServices::FAnalysisCache::FFileContents::LoadVersion2(IFileHandle * File)
```

Границы Ctags · строки 353–369

```
355 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(ReservedSizeV2);
356 Вызывает File->Read((uint8*)Buffer.GetData(), Buffer.GetSize())
358 Объявляет — FMemoryReaderView Ar(MakeArrayView<uint8>((uint8*)Buffer.GetData(), IntCastChecked<int32>(Buffer.GetSize())));
360 Объявляет — FCbPackage Package;
361 Если (!Package.TryLoad(Ar))
363   Возвращает false
366 Вызывает LoadVersion1Index(Package)
368 Возвращает true
```

<a id="sym-985596"></a>

## TraceServices::FAnalysisCache::FFileContents::UpdateBlock

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 372 · function

```
uint64 TraceServices::FAnalysisCache::FFileContents::UpdateBlock(FMemoryView Block,BlockKeyType BlockKey)
```

Границы Ctags с фрагментами · строки 372–422

```
374 Объявляет — IFileHandle* File = GetFileHandleForWrite();
375 Если (!File)
377   Возвращает 0
380 Объявляет — const int32 EntryIndex = Algo::BinarySearchBy(Blocks, BlockKey, [&](const FBlockEntry& InEntry) { return InEntry.BlockKey; });
381 Объявляет — const FIoHash CurrentHash = FIoHash::HashBuffer(Block);
383 Если (EntryIndex != INDEX_NONE)
385   Объявляет — FBlockEntry& Entry = Blocks[EntryIndex];
387   Если (CurrentHash != Entry.Hash)
390     Вызывает File->Seek(Entry.Offset)
391     Если (!File->Write((const uint8*)Block.GetData(), Block.GetSize()))
393       Вызывает UE_LOG(LogAnalysisCache, Error, TEXT("Failed to update block 0x%x at offset %" UINT64_FMT " kb"), BlockKey, Entry.Offset / 1024)
394       Возвращает 0
397     Записывает в Entry.Hash значение CurrentHash
398     Возвращает Block.GetSize()
401 Иначе
404   Объявляет — const bool bSeekResult = File->SeekFromEnd(0);
405   Вызывает check(bSeekResult)
406   Объявляет — const uint64 Offset = File->Tell();
407   Вызывает checkf(Offset >= ReservedSizeV2, TEXT("Offset (%" UINT64_FMT ") is larger than reserved size (%u)"), Offset, ReservedSizeV2)
408   Если (!File->Write((const uint8*) Block.GetData(), Block.GetSize()))
410     Вызывает UE_LOG(LogAnalysisCache, Error, TEXT("Failed to update block 0x%x at offset %" UINT64_FMT " kb"), BlockKey, Offset / 1024)
411     Возвращает 0
415   Вызывает Blocks.Emplace(FBlockEntry{BlockKey, 0, Offset, 0, Block.GetSize(), CurrentHash})
416   Вызывает Algo::SortBy(Blocks, [](const FBlockEntry& Entry){ return Entry.BlockKey; })
418   Возвращает Block.GetSize()
421 Возвращает 0
```

<a id="sym-985597"></a>

## TraceServices::FAnalysisCache::FFileContents::UpdateBlock::__anon7d95f22f0202

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 380 · function

```
TraceServices::FAnalysisCache::FFileContents::UpdateBlock::__anon7d95f22f0202(const FBlockEntry& InEntry)
```

Лямбда AST · строки 380–380

```
380 Захват лямбды — [&]
380 Возвращает InEntry.BlockKey
```

<a id="sym-985598"></a>

## TraceServices::FAnalysisCache::FFileContents::UpdateBlock::__anon7d95f22f0302

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 416 · function

```
TraceServices::FAnalysisCache::FFileContents::UpdateBlock::__anon7d95f22f0302(const FBlockEntry& Entry)
```

Лямбда AST · строки 416–416

```
416 Захват лямбды — []
416 Возвращает Entry.BlockKey
```

<a id="sym-985599"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadBlock

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 425 · function

```
uint64 TraceServices::FAnalysisCache::FFileContents::LoadBlock(FMutableMemoryView Block,BlockKeyType BlockKey)
```

Границы Ctags с фрагментами · строки 425–457

```
427 Объявляет — IFileHandle* File = GetFileHandleForRead();
428 Если (!File)
430   Возвращает 0
433 Объявляет — const int32 EntryIndex = Algo::BinarySearchBy(Blocks, BlockKey, [&](const FBlockEntry& InEntry) { return InEntry.BlockKey; });
434 Если (EntryIndex == INDEX_NONE)
436   Вызывает UE_LOGF(LogAnalysisCache, Error, "Trying to load unknown block 0x%x.", BlockKey)
437   Возвращает 0
440 Объявляет — const FBlockEntry& Entry = Blocks[EntryIndex];
441 Вызывает check(Entry.UncompressedSize <= Block.GetSize())
443 Если (!File->Seek(Entry.Offset))
445   Вызывает UE_LOG(LogAnalysisCache, Error, TEXT("Block 0x%x was located on an invalid offset %" UINT64_FMT " kb."), BlockKey, Entry.Offset / 1024)
446   Возвращает 0
450 Если (!File->Read((uint8*)Block.GetData(), Entry.UncompressedSize))
452   Вызывает UE_LOG(LogAnalysisCache, Error, TEXT("Unable to read block 0x%x on offset %" UINT64_FMT " kb with size %" UINT64_FMT " kb."), BlockKey, Entry.Offset / 1024, Entry.UncompressedSize / 1024)
453   Возвращает 0
456 Возвращает Block.GetSize()
```

<a id="sym-985600"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadBlock::__anon7d95f22f0402

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 433 · function

```
TraceServices::FAnalysisCache::FFileContents::LoadBlock::__anon7d95f22f0402(const FBlockEntry& InEntry)
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [&]
433 Возвращает InEntry.BlockKey
```

<a id="sym-985601"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFileHandleForWrite

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 460 · function

```
IFileHandle * TraceServices::FAnalysisCache::FFileContents::GetFileHandleForWrite()
```

Границы Ctags · строки 460–493

```
462 Если (bTransientMode)
464   Возвращает nullptr
467 Если (CacheFileWrite.IsValid())
469   Возвращает CacheFileWrite.Get()
472 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
473 Объявляет — const bool bCreated = !PlatformFile.FileExists(*CacheFilePath);
475 Записывает в CacheFileWrite значение TUniquePtr<IFileHandle>(PlatformFile.OpenWrite(*CacheFilePath, true, true))
476 Если (!CacheFileWrite.IsValid())
479   Вызывает UE_LOGF(LogAnalysisCache, Warning, "Unable to write to the cache file %ls, possibly already open in another session. Putting cache in transient mode.", *CacheFilePath)
482   Записывает в bTransientMode значение true
483   Возвращает nullptr
486 Если (bCreated)
489   Вызывает Save()
492 Возвращает CacheFileWrite.Get()
```

<a id="sym-985602"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFileHandleForRead

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 496 · function

```
IFileHandle * TraceServices::FAnalysisCache::FFileContents::GetFileHandleForRead()
```

Границы Ctags · строки 496–522

```
498 Если (bTransientMode)
500   Возвращает nullptr
503 Если (CacheFile.IsValid())
505   Возвращает CacheFile.Get()
508 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
509 Записывает в CacheFile значение TUniquePtr<IFileHandle>(PlatformFile.OpenRead(*CacheFilePath, true))
511 Если (!CacheFile.IsValid())
514   Вызывает UE_LOGF(LogAnalysisCache, Warning, "Unable to read the cache file %ls, possibly already open in another session. Putting cache in transient mode.", *CacheFilePath)
517   Записывает в bTransientMode значение true
518   Возвращает nullptr
521 Возвращает CacheFile.Get()
```

<a id="sym-985603"></a>

## TraceServices::FAnalysisCache::FAnalysisCache

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 525 · function

```
TraceServices::FAnalysisCache::FAnalysisCache(const TCHAR * Path)
```

AST · строки 525–542

```
526 Инициализирует — : Stats()
532 Объявляет — FString CacheFilePath(Path);
533 Записывает в CacheFilePath значение FPaths::SetExtension(CacheFilePath, TEXT(".ucache"))
534 Записывает в Contents значение MakeUnique<FFileContents>(*CacheFilePath)
537 Перебор — for (const FFileContents::FBlockEntry& Block : Contents->Blocks)
539   Объявляет — const uint32 CacheId = GetCacheId(Block.BlockKey);
540   Операция — IndexBlockCount.FindOrAdd(CacheId)++
```

<a id="sym-985604"></a>

## TraceServices::FAnalysisCache::~FAnalysisCache

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 545 · function

```
TraceServices::FAnalysisCache::~FAnalysisCache()
```

AST · строки 545–554

```
548 Вызывает CachedBlocks.Empty()
550 Вызывает Contents.Reset()
552 Вызывает UE_LOGF(LogAnalysisCache, Display, "Closing analysis cache, %0.2f MiB read, %0.2f MiB written.", double(Stats.BytesRead) / (1024.0 * 1024.0), double(Stats.BytesWritten) / (1024.0 * 1024.0))
```

<a id="sym-985605"></a>

## TraceServices::FAnalysisCache::GetCacheId

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 557 · function

```
uint32 TraceServices::FAnalysisCache::GetCacheId(const TCHAR * Name,uint16 Flags)
```

Возвращает результат Contents->GetId с аргументами Name, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–560

```
559 Возвращает Contents->GetId(Name, Flags)
```

<a id="sym-985606"></a>

## TraceServices::FAnalysisCache::GetUserData

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 563 · function

```
FMutableMemoryView TraceServices::FAnalysisCache::GetUserData(FCacheId CacheId)
```

Возвращает результат Contents->GetUserData с аргументами CacheId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–566

```
565 Возвращает Contents->GetUserData(CacheId)
```

<a id="sym-985607"></a>

## TraceServices::FAnalysisCache::CreateBlocks

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 569 · function

```
FSharedBuffer TraceServices::FAnalysisCache::CreateBlocks(FCacheId CacheId,uint32 BlockCount)
```

AST · строки 569–594

```
571 Объявляет — const uint32 BlockIndex = IndexBlockCount.FindOrAdd(CacheId);
572 Объявляет — const BlockKeyType BlockKey = CreateBlockKey(CacheId, BlockIndex);
575 Объявляет — const uint64 TotalBytes = IAnalysisCache::BlockSizeBytes * BlockCount;
576 Объявляет — void* Block = FMemory::Malloc(TotalBytes, BlockAlignment);
577 Вызывает FMemory::Memzero(Block, TotalBytes)
578 Объявляет — FSharedBuffer Blocks = FSharedBuffer::TakeOwnership(Block, TotalBytes, [this, CacheId, BlockIndex](void* InBlock, uint64 Size) { ReleaseBlocks((uint8*)InBlock, CacheId, BlockIndex, Size); });
584 Обновляет IndexBlockCount[CacheId] операцией += с BlockCount
587 Если (!(Contents->GetFlags(CacheId) & ECacheFlags_NoGlobalCaching))
589   Вызывает check(!CachedBlocks.Contains(BlockKey))
590   Вызывает CachedBlocks.Add(BlockKey, FSharedBuffer::MakeView(Blocks.GetView(), Blocks))
593 Возвращает Blocks
```

<a id="sym-985608"></a>

## TraceServices::FAnalysisCache::CreateBlocks::__anon7d95f22f0502

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 579 · function

```
TraceServices::FAnalysisCache::CreateBlocks::__anon7d95f22f0502(void* InBlock, uint64 Size)
```

Лямбда AST · строки 579–581

```
578 Захват лямбды — [this, CacheId, BlockIndex]
580 Вызывает ReleaseBlocks((uint8*)InBlock, CacheId, BlockIndex, Size)
```

<a id="sym-985609"></a>

## TraceServices::FAnalysisCache::GetBlocks

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 597 · function

```
FSharedBuffer TraceServices::FAnalysisCache::GetBlocks(FCacheId CacheId,uint32 BlockIndexStart,uint32 BlockCount)
```

AST · строки 597–641

```
599 Объявляет — const BlockKeyType CacheBlockKey = CreateBlockKey(CacheId, BlockIndexStart);
601 Объявляет — const uint32 ExistingBlockCount = IndexBlockCount.FindOrAdd(CacheId);
602 Если (BlockIndexStart >= ExistingBlockCount || (BlockIndexStart + BlockCount) > ExistingBlockCount)
604   Вызывает UE_LOGF(LogAnalysisCache, Error, "Block range %u to %u is invalid for cache id %u.", BlockIndexStart, BlockIndexStart + BlockCount, CacheId)
606   Возвращает FSharedBuffer()
611 Если (FSharedBuffer* Block = CachedBlocks.Find(CacheBlockKey))
613   Возвращает *Block
617 Объявляет — const uint64 TotalBytes = IAnalysisCache::BlockSizeBytes * BlockCount;
618 Объявляет — uint8* BlockBuffer = (uint8*)FMemory::Malloc(TotalBytes, BlockAlignment);
620 Цикл — for (uint32 Block = 0; Block < BlockCount; ++Block)
622   Объявляет — const BlockKeyType BlockKey = CreateBlockKey(CacheId, BlockIndexStart + Block);
623   Объявляет — const FMutableMemoryView BlockView(BlockBuffer + (Block*IAnalysisCache::BlockSizeBytes), IAnalysisCache::BlockSizeBytes);
624   Объявляет — const uint64 BytesRead = Contents->LoadBlock(BlockView, BlockKey);
625   Обновляет Stats.BytesRead операцией += с BytesRead
629 Объявляет — FSharedBuffer Blocks = FSharedBuffer::TakeOwnership(BlockBuffer, TotalBytes, [this, CacheId, BlockIndexStart](void* Block, uint64 Size) { ReleaseBlocks((uint8*)Block, CacheId, BlockIndexStart, Size); });
635 Если (!(Contents->GetFlags(CacheId) & ECacheFlags_NoGlobalCaching))
637   Вызывает CachedBlocks.Add(CacheBlockKey, Blocks)
640 Возвращает Blocks
```

<a id="sym-985610"></a>

## TraceServices::FAnalysisCache::GetBlocks::__anon7d95f22f0602

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 630 · function

```
TraceServices::FAnalysisCache::GetBlocks::__anon7d95f22f0602(void* Block, uint64 Size)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this, CacheId, BlockIndexStart]
631 Вызывает ReleaseBlocks((uint8*)Block, CacheId, BlockIndexStart, Size)
```

<a id="sym-985611"></a>

## TraceServices::FAnalysisCache::ReleaseBlocks

Source/Developer/TraceServices/Private/AnalysisCache.cpp, строка 644 · function

```
void TraceServices::FAnalysisCache::ReleaseBlocks(uint8 * BlockBuffer,FCacheId CacheId,uint32 BlockIndexStart,uint64 Size)
```

AST · строки 644–655

```
646 Объявляет — const uint32 BlockCount = IntCastChecked<uint32>(Size / IAnalysisCache::BlockSizeBytes);
647 Цикл — for (uint32 Block = 0; Block < BlockCount; ++Block)
649   Объявляет — const void* BlockStart = BlockBuffer + (Block * IAnalysisCache::BlockSizeBytes);
650   Объявляет — const FMemoryView BlockView = FMemoryView(BlockStart, IAnalysisCache::BlockSizeBytes);
651   Объявляет — const BlockKeyType BlockKey = CreateBlockKey(CacheId, BlockIndexStart + Block);
652   Объявляет — const uint64 BytesWritten = Contents->UpdateBlock(BlockView, BlockKey);
653   Обновляет Stats.BytesWritten операцией += с BytesWritten
```

<a id="sym-985612"></a>

## TraceServices::FAnalysisCache::FAnalysisCache

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 23 · prototype

```
TraceServices::FAnalysisCache::FAnalysisCache(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0986.md#sym-985603)

<a id="sym-985613"></a>

## TraceServices::FAnalysisCache::GetCacheId

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 26 · prototype

```
FCacheId TraceServices::FAnalysisCache::GetCacheId(const TCHAR * Name,uint16 Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-985614"></a>

## TraceServices::FAnalysisCache::GetUserData

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 27 · prototype

```
FMutableMemoryView TraceServices::FAnalysisCache::GetUserData(FCacheId CacheId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985606)

<a id="sym-985615"></a>

## TraceServices::FAnalysisCache::CreateBlocks

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 28 · prototype

```
FSharedBuffer TraceServices::FAnalysisCache::CreateBlocks(FCacheId CacheId,uint32 Count)
```

[Разбор связанной реализации](symbols-0986.md#sym-985607)

<a id="sym-985616"></a>

## TraceServices::FAnalysisCache::GetBlocks

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 29 · prototype

```
FSharedBuffer TraceServices::FAnalysisCache::GetBlocks(FCacheId CacheId,uint32 BlockIndexStart,uint32 BlockCount=1)
```

[Разбор связанной реализации](symbols-0986.md#sym-985609)

<a id="sym-985617"></a>

## TraceServices::FAnalysisCache::FFileContents::FFileContents

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 55 · prototype

```
TraceServices::FAnalysisCache::FFileContents::FFileContents(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-0986.md#sym-985580)

<a id="sym-985618"></a>

## TraceServices::FAnalysisCache::FFileContents::~FFileContents

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 56 · prototype

```
TraceServices::FAnalysisCache::FFileContents::~FFileContents()
```

[Разбор связанной реализации](symbols-0986.md#sym-985581)

<a id="sym-985619"></a>

## TraceServices::FAnalysisCache::FFileContents::GetId

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 57 · prototype

```
FCacheId TraceServices::FAnalysisCache::FFileContents::GetId(const TCHAR * Name,uint16 Flags)
```

[Разбор связанной реализации](symbols-0986.md#sym-985582)

<a id="sym-985620"></a>

## TraceServices::FAnalysisCache::FFileContents::GetUserData

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 58 · prototype

```
FMutableMemoryView TraceServices::FAnalysisCache::FFileContents::GetUserData(FCacheId Id)
```

[Разбор связанной реализации](symbols-0986.md#sym-985585)

<a id="sym-985621"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFlags

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 59 · prototype

```
uint16 TraceServices::FAnalysisCache::FFileContents::GetFlags(FCacheId Id)
```

[Разбор связанной реализации](symbols-0986.md#sym-985584)

<a id="sym-985622"></a>

## TraceServices::FAnalysisCache::FFileContents::Save

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 60 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::Save()
```

[Разбор связанной реализации](symbols-0986.md#sym-985586)

<a id="sym-985623"></a>

## TraceServices::FAnalysisCache::FFileContents::Load

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 61 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::Load()
```

[Разбор связанной реализации](symbols-0986.md#sym-985590)

<a id="sym-985624"></a>

## TraceServices::FAnalysisCache::FFileContents::UpdateBlock

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 62 · prototype

```
uint64 TraceServices::FAnalysisCache::FFileContents::UpdateBlock(FMemoryView Block,BlockKeyType BlockKey)
```

[Разбор связанной реализации](symbols-0986.md#sym-985596)

<a id="sym-985625"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadBlock

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 63 · prototype

```
uint64 TraceServices::FAnalysisCache::FFileContents::LoadBlock(FMutableMemoryView Block,BlockKeyType BlockKey)
```

[Разбор связанной реализации](symbols-0986.md#sym-985599)

<a id="sym-985626"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFileHandleForWrite

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 64 · prototype

```
IFileHandle * TraceServices::FAnalysisCache::FFileContents::GetFileHandleForWrite()
```

[Разбор связанной реализации](symbols-0986.md#sym-985601)

<a id="sym-985627"></a>

## TraceServices::FAnalysisCache::FFileContents::GetFileHandleForRead

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 65 · prototype

```
IFileHandle * TraceServices::FAnalysisCache::FFileContents::GetFileHandleForRead()
```

[Разбор связанной реализации](symbols-0986.md#sym-985602)

<a id="sym-985628"></a>

## TraceServices::FAnalysisCache::FFileContents::ReadHeader

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 95 · prototype

```
uint32 TraceServices::FAnalysisCache::FFileContents::ReadHeader(IFileHandle * File)
```

[Разбор связанной реализации](symbols-0986.md#sym-985591)

<a id="sym-985629"></a>

## TraceServices::FAnalysisCache::FFileContents::WriteHeader

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 96 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::WriteHeader(IFileHandle * File,uint32 Version)
```

[Разбор связанной реализации](symbols-0986.md#sym-985592)

<a id="sym-985630"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion1Index

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 97 · prototype

```
void TraceServices::FAnalysisCache::FFileContents::LoadVersion1Index(const FCbPackage & Package)
```

[Разбор связанной реализации](symbols-0986.md#sym-985593)

<a id="sym-985631"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion1Index

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 98 · prototype

```
void TraceServices::FAnalysisCache::FFileContents::SaveVersion1Index(FCbWriter & Writer)
```

[Разбор связанной реализации](symbols-0986.md#sym-985587)

<a id="sym-985632"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion1

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 99 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::SaveVersion1(IFileHandle * File)
```

[Разбор связанной реализации](symbols-0986.md#sym-985588)

<a id="sym-985633"></a>

## TraceServices::FAnalysisCache::FFileContents::SaveVersion2

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 100 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::SaveVersion2(IFileHandle * File)
```

[Разбор связанной реализации](symbols-0986.md#sym-985589)

<a id="sym-985634"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion1

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 101 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::LoadVersion1(IFileHandle * File)
```

[Разбор связанной реализации](symbols-0986.md#sym-985594)

<a id="sym-985635"></a>

## TraceServices::FAnalysisCache::FFileContents::LoadVersion2

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 102 · prototype

```
bool TraceServices::FAnalysisCache::FFileContents::LoadVersion2(IFileHandle * File)
```

[Разбор связанной реализации](symbols-0986.md#sym-985595)

<a id="sym-985636"></a>

## TraceServices::FAnalysisCache::ReleaseBlocks

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 122 · prototype

```
void TraceServices::FAnalysisCache::ReleaseBlocks(uint8 * BlockBuffer,FCacheId CacheId,uint32 BlockIndexStart,uint64 Size)
```

[Разбор связанной реализации](symbols-0986.md#sym-985611)

Комментарий исходника

```
Called when a shared buffer is released. Checks if content has change and updates cached block correspondingly
and finally frees memory.
@param BlockBuffer Allocated memory
@param CacheId Unique cache id
@param BlockIndexStart Block index for this cache entry
@param Size of buffer
```

<a id="sym-985637"></a>

## TraceServices::FAnalysisCache::CreateBlockKey

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 130 · function

```
BlockKeyType TraceServices::FAnalysisCache::CreateBlockKey(FCacheId CacheId,uint32 BlockIndex)
```

AST · строки 130–136

```
134 Вызывает check(CacheId < 0xfff && BlockIndex < 0x000fffff && CacheId > 0)
135 Возвращает CacheId << 20 | BlockIndex
```

<a id="sym-985638"></a>

## TraceServices::FAnalysisCache::GetCacheId

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 143 · function

```
uint32 TraceServices::FAnalysisCache::GetCacheId(BlockKeyType BlockKey)
```

AST · строки 143–146

```
145 Возвращает (BlockKey & 0xfff00000) >> 20
```

<a id="sym-985639"></a>

## TraceServices::FAnalysisCache::GetBlockIndex

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 153 · function

```
uint32 TraceServices::FAnalysisCache::GetBlockIndex(BlockKeyType BlockKey)
```

AST · строки 153–156

```
155 Возвращает BlockKey & 0x000fffff
```

<a id="sym-985640"></a>

## TraceServices::FAnalysisCache::FAnalysisCache

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 158 · prototype

```
TraceServices::FAnalysisCache::FAnalysisCache()
```

Явное объявление · строки 158–158

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-985641"></a>

## TraceServices::FAnalysisCache::FAnalysisCache

Source/Developer/TraceServices/Private/AnalysisCache.h, строка 159 · prototype

```
TraceServices::FAnalysisCache::FAnalysisCache(FAnalysisCache & Other)
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-985642"></a>

## TraceServices::FAnalyzerWrapper::FAnalyzerWrapper

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 37 · function

```
TraceServices::FAnalyzerWrapper::FAnalyzerWrapper(TSharedRef<UE::Trace::IAnalyzer> InAnalyzer)
```

AST · строки 37–40

```
38 Инициализирует — : InnerAnalyzer(InAnalyzer)
39 Пустое тело функции.
```

<a id="sym-985643"></a>

## TraceServices::FAnalyzerWrapper::~FAnalyzerWrapper

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 42 · function

```
TraceServices::FAnalyzerWrapper::~FAnalyzerWrapper()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-985644"></a>

## TraceServices::FAnalyzerWrapper::OnAnalysisBegin

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 46 · function

```
void TraceServices::FAnalyzerWrapper::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

Передаёт управление InnerAnalyzer->OnAnalysisBegin с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает InnerAnalyzer->OnAnalysisBegin(Context)
```

<a id="sym-985645"></a>

## TraceServices::FAnalyzerWrapper::OnAnalysisEnd

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 51 · function

```
void TraceServices::FAnalyzerWrapper::OnAnalysisEnd()
```

Передаёт управление InnerAnalyzer->OnAnalysisEnd с аргументами /*Context*/. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает InnerAnalyzer->OnAnalysisEnd(/*Context*/)
```

<a id="sym-985646"></a>

## TraceServices::FAnalyzerWrapper::OnEvent

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 56 · function

```
bool TraceServices::FAnalyzerWrapper::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

Возвращает результат InnerAnalyzer->OnEvent с аргументами RouteId, Style, Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает InnerAnalyzer->OnEvent(RouteId, Style, Context)
```

<a id="sym-985647"></a>

## TraceServices::FAnalysisSessionLock::ReadAccessCheck

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 73 · function

```
void TraceServices::FAnalysisSessionLock::ReadAccessCheck() const
```

AST · строки 73–76

```
75 Вызывает checkf(GThreadCurrentSessionLock == this && (GThreadCurrentReadLockCount > 0 || GThreadCurrentWriteLockCount > 0) , TEXT("Trying to read from session outside of a ReadScope"))
```

<a id="sym-985648"></a>

## TraceServices::FAnalysisSessionLock::WriteAccessCheck

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 78 · function

```
void TraceServices::FAnalysisSessionLock::WriteAccessCheck() const
```

AST · строки 78–81

```
80 Вызывает checkf(GThreadCurrentSessionLock == this && GThreadCurrentWriteLockCount > 0, TEXT("Trying to write to session outside of an EditScope"))
```

<a id="sym-985649"></a>

## TraceServices::FAnalysisSessionLock::BeginRead

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 83 · function

```
void TraceServices::FAnalysisSessionLock::BeginRead()
```

AST · строки 83–92

```
85 Вызывает check(!GThreadCurrentSessionLock || GThreadCurrentSessionLock == this)
86 Вызывает checkf(GThreadCurrentWriteLockCount == 0, TEXT("Trying to lock for read while holding write access"))
87 Если (GThreadCurrentReadLockCount++ == 0)
89   Записывает в GThreadCurrentSessionLock значение this
90   Вызывает RWLock.ReadLock()
```

<a id="sym-985650"></a>

## TraceServices::FAnalysisSessionLock::EndRead

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 94 · function

```
void TraceServices::FAnalysisSessionLock::EndRead()
```

AST · строки 94–102

```
96 Вызывает check(GThreadCurrentReadLockCount > 0)
97 Если (--GThreadCurrentReadLockCount == 0)
99   Вызывает RWLock.ReadUnlock()
100   Записывает в GThreadCurrentSessionLock значение nullptr
```

<a id="sym-985651"></a>

## TraceServices::FAnalysisSessionLock::BeginEdit

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 104 · function

```
void TraceServices::FAnalysisSessionLock::BeginEdit()
```

AST · строки 104–113

```
106 Вызывает check(!GThreadCurrentSessionLock || GThreadCurrentSessionLock == this)
107 Вызывает checkf(GThreadCurrentReadLockCount == 0, TEXT("Trying to lock for edit while holding read access"))
108 Если (GThreadCurrentWriteLockCount++ == 0)
110   Записывает в GThreadCurrentSessionLock значение this
111   Вызывает RWLock.WriteLock()
```

<a id="sym-985652"></a>

## TraceServices::FAnalysisSessionLock::EndEdit

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 115 · function

```
void TraceServices::FAnalysisSessionLock::EndEdit()
```

AST · строки 115–123

```
117 Вызывает check(GThreadCurrentWriteLockCount > 0)
118 Если (--GThreadCurrentWriteLockCount == 0)
120   Вызывает RWLock.WriteUnlock()
121   Записывает в GThreadCurrentSessionLock значение nullptr
```

<a id="sym-985653"></a>

## TraceServices::FAnalysisSession::FAnalysisSession

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 125 · function

```
TraceServices::FAnalysisSession::FAnalysisSession(uint32 InTraceId,const TCHAR * SessionName,TUniquePtr<UE::Trace::IInDataStream> && InDataStream)
```

AST · строки 125–134

```
126 Инициализирует — : Name(SessionName) , TraceId(InTraceId) , DurationSeconds(0.0) , Allocator(32 << 20) , StringStore(Allocator) , Cache(*Name) , DataStream(MoveTemp(InDataStream))
133 Пустое тело функции.
```

<a id="sym-985654"></a>

## TraceServices::FAnalysisSession::~FAnalysisSession

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 136 · function

```
TraceServices::FAnalysisSession::~FAnalysisSession()
```

AST · строки 136–142

```
138 Цикл — for (int32 AnalyzerIndex = Analyzers.Num() - 1; AnalyzerIndex >= 0; --AnalyzerIndex)
140   Операция — delete Analyzers[AnalyzerIndex]
```

<a id="sym-985655"></a>

## TraceServices::FAnalysisSession::Start

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 144 · function

```
void TraceServices::FAnalysisSession::Start()
```

AST · строки 144–154

```
146 Объявляет — UE::Trace::FAnalysisContext Context;
147 Перебор — for (UE::Trace::IAnalyzer* Analyzer : ReadAnalyzers())
149   Вызывает Context.AddAnalyzer(*Analyzer)
151 Вызывает Context.SetMessageDelegate(UE::Trace::FMessageDelegate::CreateRaw(this, &FAnalysisSession::OnAnalysisMessage))
152 Вызывает Context.SetOnCompletedDelegate(UE::Trace::FOnCompletedDelegate::CreateRaw(this, &FAnalysisSession::OnAnalysisComplete))
153 Записывает в Processor значение Context.Process(*DataStream)
```

<a id="sym-985656"></a>

## TraceServices::FAnalysisSession::Stop

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 156 · function

```
void TraceServices::FAnalysisSession::Stop(bool bAndWait) const
```

AST · строки 156–167

```
158 Если (!bDataStreamClosed.exchange(true))
160   Вызывает DataStream->Close()
162 Вызывает Processor.Stop()
163 Если (bAndWait)
165   Вызывает Wait()
```

<a id="sym-985657"></a>

## TraceServices::FAnalysisSession::Wait

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 169 · function

```
void TraceServices::FAnalysisSession::Wait() const
```

Передаёт управление Processor.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает Processor.Wait()
```

<a id="sym-985658"></a>

## TraceServices::FAnalysisSession::OnAnalysisComplete

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 174 · function

```
void TraceServices::FAnalysisSession::OnAnalysisComplete()
```

AST · строки 174–180

```
176 Если (!bDataStreamClosed.exchange(true))
178   Вызывает DataStream->Close()
```

<a id="sym-985659"></a>

## TraceServices::FAnalysisSession::EnumerateMetadata

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 182 · function

```
void TraceServices::FAnalysisSession::EnumerateMetadata(TFunctionRef<void (const FTraceSessionMetadata & Metadata)> Callback) const
```

AST · строки 182–189

```
184 Вызывает Lock.ReadAccessCheck()
185 Перебор — for (const auto& KV : Metadata)
187   Вызывает Callback(KV.Value)
```

<a id="sym-985660"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 191 · function

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,int64 InValue)
```

AST · строки 191–198

```
193 Вызывает Lock.WriteAccessCheck()
194 Объявляет — FTraceSessionMetadata& Value = Metadata.Add(InName);
195 Записывает в Value.Name значение InName
196 Записывает в Value.Type значение FTraceSessionMetadata::EType::Int64
197 Записывает в Value.Int64Value значение InValue
```

<a id="sym-985661"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 200 · function

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,double InValue)
```

AST · строки 200–207

```
202 Вызывает Lock.WriteAccessCheck()
203 Объявляет — FTraceSessionMetadata& Value = Metadata.Add(InName);
204 Записывает в Value.Name значение InName
205 Записывает в Value.Type значение FTraceSessionMetadata::EType::Double
206 Записывает в Value.DoubleValue значение InValue
```

<a id="sym-985662"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 209 · function

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,FString InValue)
```

AST · строки 209–216

```
211 Вызывает Lock.WriteAccessCheck()
212 Объявляет — FTraceSessionMetadata& Value = Metadata.Add(InName);
213 Записывает в Value.Name значение InName
214 Записывает в Value.Type значение FTraceSessionMetadata::EType::String
215 Записывает в Value.StringValue значение InValue
```

<a id="sym-985663"></a>

## TraceServices::FAnalysisSession::GetNumPendingMessages

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 218 · function

```
uint32 TraceServices::FAnalysisSession::GetNumPendingMessages() const
```

Возвращает результат PendingMessagesCount.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает PendingMessagesCount.load()
```

<a id="sym-985664"></a>

## TraceServices::FAnalysisSession::DrainPendingMessages

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 223 · function

```
TArray<FAnalysisMessage> TraceServices::FAnalysisSession::DrainPendingMessages()
```

AST · строки 223–228

```
225 Вызывает Lock.WriteAccessCheck()
226 Вызывает PendingMessagesCount.store(0)
227 Возвращает MoveTemp(PendingMessages)
```

<a id="sym-985665"></a>

## TraceServices::FAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 230 · function

```
void TraceServices::FAnalysisSession::AddAnalyzer(UE::Trace::IAnalyzer * Analyzer)
```

AST · строки 230–234

```
232 Вызывает check(Analyzer != nullptr)
233 Вызывает Analyzers.Add(Analyzer)
```

<a id="sym-985666"></a>

## TraceServices::FAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 236 · function

```
void TraceServices::FAnalysisSession::AddAnalyzer(TSharedRef<UE::Trace::IAnalyzer> Analyzer)
```

AST · строки 236–239

```
238 Вызывает Analyzers.Add(new FAnalyzerWrapper(Analyzer))
```

<a id="sym-985667"></a>

## TraceServices::FAnalysisSession::AddProvider

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 241 · function

```
void TraceServices::FAnalysisSession::AddProvider(const FName & InName,TSharedPtr<IProvider> Provider,TSharedPtr<IEditableProvider> EditableProvider)
```

AST · строки 241–244

```
243 Вызывает Providers.Add(InName, MakeTuple(Provider, EditableProvider))
```

<a id="sym-985668"></a>

## TraceServices::FAnalysisSession::ReadProviderPrivate

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 246 · function

```
const IProvider * TraceServices::FAnalysisSession::ReadProviderPrivate(const FName & InName) const
```

AST · строки 246–257

```
248 Объявляет — const auto* FindIt = Providers.Find(InName);
249 Если (FindIt)
251   Возвращает FindIt->Key.Get()
253 Иначе
255   Возвращает nullptr
```

<a id="sym-985669"></a>

## TraceServices::FAnalysisSession::EditProviderPrivate

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 259 · function

```
IEditableProvider * TraceServices::FAnalysisSession::EditProviderPrivate(const FName & InName)
```

AST · строки 259–270

```
261 Объявляет — const auto* FindIt = Providers.Find(InName);
262 Если (FindIt)
264   Возвращает FindIt->Value.Get()
266 Иначе
268   Возвращает nullptr
```

<a id="sym-985670"></a>

## TraceServices::FAnalysisSession::OnAnalysisMessage

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 272 · function

```
void TraceServices::FAnalysisSession::OnAnalysisMessage(UE::Trace::EAnalysisMessageSeverity InSeverity,FStringView InMessage)
```

AST · строки 272–286

```
274 Объявляет — EMessageSeverity::Type Severity = EMessageSeverity::Type::Info;
275 Выбор ветви — switch(InSeverity)
277   Ветка UE::Trace::EAnalysisMessageSeverity::Error
277     Записывает в Severity значение EMessageSeverity::Type::Error
277     Выходит из ближайшего цикла или switch — break;
278   Ветка UE::Trace::EAnalysisMessageSeverity::Warning
278     Записывает в Severity значение EMessageSeverity::Type::Warning
278     Выходит из ближайшего цикла или switch — break;
279   Ветка UE::Trace::EAnalysisMessageSeverity::Info
279     Записывает в Severity значение EMessageSeverity::Type::Info
279     Выходит из ближайшего цикла или switch — break;
282 Вызывает Lock.BeginEdit()
283 Вызывает PendingMessages.Push(FAnalysisMessage { Severity, FString(InMessage)})
284 Вызывает PendingMessagesCount.fetch_add(1)
285 Вызывает Lock.EndEdit()
```

<a id="sym-985671"></a>

## TraceServices::FAnalysisService::FAnalysisService

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 288 · function

```
TraceServices::FAnalysisService::FAnalysisService(FModuleService & InModuleService)
```

AST · строки 288–291

```
289 Инициализирует — : ModuleService(InModuleService)
290 Пустое тело функции.
```

<a id="sym-985672"></a>

## TraceServices::FAnalysisService::~FAnalysisService

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 293 · function

```
TraceServices::FAnalysisService::~FAnalysisService()
```

AST · строки 293–295

```
294 Пустое тело функции.
```

<a id="sym-985673"></a>

## TraceServices::FAnalysisService::Analyze

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 297 · function

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::Analyze(const TCHAR * SessionUri)
```

AST · строки 297–302

```
299 Объявляет — TSharedPtr<const IAnalysisSession> AnalysisSession = StartAnalysis(SessionUri);
300 Вызывает AnalysisSession->Wait()
301 Возвращает AnalysisSession
```

<a id="sym-985674"></a>

## TraceServices::FAnalysisService::StartAnalysis

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 304 · function

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::StartAnalysis(const TCHAR * SessionUri)
```

AST · строки 304–315

```
306 Объявляет — UE::Trace::FFileDataStream* FileStream = new UE::Trace::FFileDataStream();
307 Если (!FileStream->Open(SessionUri, /*bAllowWrite=*/true))
309   Операция — delete FileStream
310   Возвращает nullptr
313 Объявляет — TUniquePtr<UE::Trace::IInDataStream> DataStream(FileStream);
314 Возвращает StartAnalysis(~0, SessionUri, MoveTemp(DataStream))
```

<a id="sym-985675"></a>

## TraceServices::FAnalysisService::StartAnalysis

Source/Developer/TraceServices/Private/AnalysisService.cpp, строка 317 · function

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::StartAnalysis(uint32 TraceId,const TCHAR * SessionName,TUniquePtr<UE::Trace::IInDataStream> && DataStream)
```

AST · строки 317–359

```
319 Объявляет — TSharedRef<FAnalysisSession> Session = MakeShared<FAnalysisSession>(TraceId, SessionName, MoveTemp(DataStream));
321 Объявляет — FAnalysisSessionEditScope _(*Session);
323 Объявляет — TSharedPtr<FBookmarkProvider> BookmarkProvider = MakeShared<FBookmarkProvider>(*Session);
324 Вызывает Session->AddProvider(GetBookmarkProviderName(), BookmarkProvider, BookmarkProvider)
326 Объявляет — TSharedPtr<FRegionProvider> RegionProvider = MakeShared<FRegionProvider>(*Session);
327 Вызывает Session->AddProvider(GetRegionProviderName(), RegionProvider, RegionProvider)
329 Объявляет — TSharedPtr<FLogProvider> LogProvider = MakeShared<FLogProvider>(*Session);
330 Вызывает Session->AddProvider(GetLogProviderName(), LogProvider, LogProvider)
332 Объявляет — TSharedPtr<FThreadProvider> ThreadProvider = MakeShared<FThreadProvider>(*Session);
333 Вызывает Session->AddProvider(GetThreadProviderName(), ThreadProvider, ThreadProvider)
335 Объявляет — TSharedPtr<FFrameProvider> FrameProvider = MakeShared<FFrameProvider>(*Session);
336 Вызывает Session->AddProvider(GetFrameProviderName(), FrameProvider)
338 Объявляет — TSharedPtr<FCounterProvider> CounterProvider = MakeShared<FCounterProvider>(*Session, *FrameProvider);
339 Вызывает Session->AddProvider(GetCounterProviderName(), CounterProvider, CounterProvider)
341 Объявляет — TSharedPtr<FChannelProvider> ChannelProvider = MakeShared<FChannelProvider>();
342 Вызывает Session->AddProvider(GetChannelProviderName(), ChannelProvider)
344 Объявляет — TSharedPtr<FScreenshotProvider> ScreenshotProvider = MakeShared<FScreenshotProvider>(*Session);
345 Вызывает Session->AddProvider(GetScreenshotProviderName(), ScreenshotProvider)
347 Объявляет — TSharedPtr<FDefinitionProvider> DefProvider = MakeShared<FDefinitionProvider>(&Session.Get());
348 Вызывает Session->AddProvider(GetDefinitionProviderName(), DefProvider, DefProvider)
350 Вызывает Session->AddAnalyzer(new FMiscTraceAnalyzer(*Session, *ThreadProvider, *LogProvider, *FrameProvider, *ChannelProvider, *ScreenshotProvider, *RegionProvider))
351 Вызывает Session->AddAnalyzer(new FBookmarksAnalyzer(*Session, *BookmarkProvider, LogProvider.Get()))
352 Вызывает Session->AddAnalyzer(new FLogTraceAnalyzer(*Session, *LogProvider))
353 Вызывает Session->AddAnalyzer(new FStringsAnalyzer(*Session))
355 Вызывает ModuleService.OnAnalysisBegin(*Session)
357 Вызывает Session->Start()
358 Возвращает Session
```

<a id="sym-985676"></a>

## TraceServices::FAnalysisSessionLock::ReadAccessCheck

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 25 · prototype

```
void TraceServices::FAnalysisSessionLock::ReadAccessCheck() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985647)

<a id="sym-985677"></a>

## TraceServices::FAnalysisSessionLock::WriteAccessCheck

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 26 · prototype

```
void TraceServices::FAnalysisSessionLock::WriteAccessCheck() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985648)

<a id="sym-985678"></a>

## TraceServices::FAnalysisSessionLock::BeginRead

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 28 · prototype

```
void TraceServices::FAnalysisSessionLock::BeginRead()
```

[Разбор связанной реализации](symbols-0986.md#sym-985649)

<a id="sym-985679"></a>

## TraceServices::FAnalysisSessionLock::EndRead

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 29 · prototype

```
void TraceServices::FAnalysisSessionLock::EndRead()
```

[Разбор связанной реализации](symbols-0986.md#sym-985650)

<a id="sym-985680"></a>

## TraceServices::FAnalysisSessionLock::BeginEdit

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 31 · prototype

```
void TraceServices::FAnalysisSessionLock::BeginEdit()
```

[Разбор связанной реализации](symbols-0986.md#sym-985651)

<a id="sym-985681"></a>

## TraceServices::FAnalysisSessionLock::EndEdit

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 32 · prototype

```
void TraceServices::FAnalysisSessionLock::EndEdit()
```

[Разбор связанной реализации](symbols-0986.md#sym-985652)

<a id="sym-985682"></a>

## TraceServices::FAnalysisSession::FAnalysisSession

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 42 · prototype

```
TraceServices::FAnalysisSession::FAnalysisSession(uint32 TraceId,const TCHAR * SessionName,TUniquePtr<UE::Trace::IInDataStream> && InDataStream)
```

[Разбор связанной реализации](symbols-0986.md#sym-985653)

<a id="sym-985683"></a>

## TraceServices::FAnalysisSession::~FAnalysisSession

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 43 · prototype

```
TraceServices::FAnalysisSession::~FAnalysisSession()
```

[Разбор связанной реализации](symbols-0986.md#sym-985654)

<a id="sym-985684"></a>

## TraceServices::FAnalysisSession::Start

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 45 · prototype

```
void TraceServices::FAnalysisSession::Start()
```

[Разбор связанной реализации](symbols-0986.md#sym-985655)

<a id="sym-985685"></a>

## TraceServices::FAnalysisSession::Stop

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 46 · prototype

```
void TraceServices::FAnalysisSession::Stop(bool bAndWait) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985656)

<a id="sym-985686"></a>

## TraceServices::FAnalysisSession::Wait

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 47 · prototype

```
void TraceServices::FAnalysisSession::Wait() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985657)

<a id="sym-985687"></a>

## TraceServices::FAnalysisSession::IsAnalysisComplete

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 48 · function

```
bool TraceServices::FAnalysisSession::IsAnalysisComplete() const
```

AST · строки 48–48

```
48 Возвращает !Processor.IsActive()
```

<a id="sym-985688"></a>

## TraceServices::FAnalysisSession::GetName

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 50 · function

```
const TCHAR * TraceServices::FAnalysisSession::GetName() const
```

AST · строки 50–50

```
50 Возвращает *Name
```

<a id="sym-985689"></a>

## TraceServices::FAnalysisSession::GetTraceId

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 51 · function

```
uint32 TraceServices::FAnalysisSession::GetTraceId() const
```

AST · строки 51–51

```
51 Возвращает TraceId
```

<a id="sym-985690"></a>

## TraceServices::FAnalysisSession::GetDurationSeconds

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 53 · function

```
double TraceServices::FAnalysisSession::GetDurationSeconds() const
```

AST · строки 53–53

```
53 Вызывает Lock.ReadAccessCheck()
53 Возвращает DurationSeconds
```

<a id="sym-985691"></a>

## TraceServices::FAnalysisSession::UpdateDurationSeconds

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 54 · function

```
void TraceServices::FAnalysisSession::UpdateDurationSeconds(double Duration)
```

AST · строки 54–54

```
54 Вызывает Lock.WriteAccessCheck()
54 Записывает в DurationSeconds значение FMath::Max(Duration, DurationSeconds)
```

<a id="sym-985692"></a>

## TraceServices::FAnalysisSession::GetBaseDateTime

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 56 · function

```
double TraceServices::FAnalysisSession::GetBaseDateTime() const
```

AST · строки 56–56

```
56 Возвращает BaseDateTime
```

<a id="sym-985693"></a>

## TraceServices::FAnalysisSession::SetBaseDateTime

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 57 · function

```
void TraceServices::FAnalysisSession::SetBaseDateTime(double InBaseDateTime)
```

Выполняет присваивание BaseDateTime из InBaseDateTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в BaseDateTime значение InBaseDateTime
```

<a id="sym-985694"></a>

## TraceServices::FAnalysisSession::GetMetadataCount

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 59 · function

```
uint32 TraceServices::FAnalysisSession::GetMetadataCount() const
```

AST · строки 59–59

```
59 Вызывает Lock.ReadAccessCheck()
59 Возвращает Metadata.Num()
```

<a id="sym-985695"></a>

## TraceServices::FAnalysisSession::EnumerateMetadata

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 60 · prototype

```
void TraceServices::FAnalysisSession::EnumerateMetadata(TFunctionRef<void (const FTraceSessionMetadata & Metadata)> Callback) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985659)

<a id="sym-985696"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 61 · prototype

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,int64 InValue)
```

[Разбор связанной реализации](symbols-0986.md#sym-985660)

<a id="sym-985697"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 62 · prototype

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,double InValue)
```

[Разбор связанной реализации](symbols-0986.md#sym-985661)

<a id="sym-985698"></a>

## TraceServices::FAnalysisSession::AddMetadata

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 63 · prototype

```
void TraceServices::FAnalysisSession::AddMetadata(FName InName,FString InValue)
```

[Разбор связанной реализации](symbols-0986.md#sym-985662)

<a id="sym-985699"></a>

## TraceServices::FAnalysisSession::GetNumPendingMessages

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 65 · prototype

```
uint32 TraceServices::FAnalysisSession::GetNumPendingMessages() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985663)

<a id="sym-985700"></a>

## TraceServices::FAnalysisSession::DrainPendingMessages

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 66 · prototype

```
TArray<FAnalysisMessage> TraceServices::FAnalysisSession::DrainPendingMessages()
```

[Разбор связанной реализации](symbols-0986.md#sym-985664)

<a id="sym-985701"></a>

## TraceServices::FAnalysisSession::GetLinearAllocator

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 68 · function

```
ILinearAllocator & TraceServices::FAnalysisSession::GetLinearAllocator()
```

Границы Ctags · строки 68–68

```
68 Возвращает Allocator
```

<a id="sym-985702"></a>

## TraceServices::FAnalysisSession::GetStringStore

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 69 · function

```
IStringStore & TraceServices::FAnalysisSession::GetStringStore()
```

Границы Ctags · строки 69–69

```
69 Возвращает StringStore
```

<a id="sym-985703"></a>

## TraceServices::FAnalysisSession::StoreString

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 70 · function

```
const TCHAR * TraceServices::FAnalysisSession::StoreString(const TCHAR * String)
```

Возвращает результат StringStore.Store с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает StringStore.Store(String)
```

<a id="sym-985704"></a>

## TraceServices::FAnalysisSession::StoreString

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 71 · function

```
const TCHAR * TraceServices::FAnalysisSession::StoreString(const FStringView & String)
```

Возвращает результат StringStore.Store с аргументами String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает StringStore.Store(String)
```

<a id="sym-985705"></a>

## TraceServices::FAnalysisSession::GetCache

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 73 · function

```
IAnalysisCache & TraceServices::FAnalysisSession::GetCache()
```

Границы Ctags · строки 73–73

```
73 Возвращает Cache
```

<a id="sym-985706"></a>

## TraceServices::FAnalysisSession::BeginRead

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 75 · function

```
void TraceServices::FAnalysisSession::BeginRead() const
```

Передаёт управление Lock.BeginRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает Lock.BeginRead()
```

<a id="sym-985707"></a>

## TraceServices::FAnalysisSession::EndRead

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 76 · function

```
void TraceServices::FAnalysisSession::EndRead() const
```

Передаёт управление Lock.EndRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–76

```
76 Вызывает Lock.EndRead()
```

<a id="sym-985708"></a>

## TraceServices::FAnalysisSession::BeginEdit

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 78 · function

```
void TraceServices::FAnalysisSession::BeginEdit()
```

Передаёт управление Lock.BeginEdit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает Lock.BeginEdit()
```

<a id="sym-985709"></a>

## TraceServices::FAnalysisSession::EndEdit

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 79 · function

```
void TraceServices::FAnalysisSession::EndEdit()
```

Передаёт управление Lock.EndEdit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает Lock.EndEdit()
```

<a id="sym-985710"></a>

## TraceServices::FAnalysisSession::ReadAccessCheck

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 81 · function

```
void TraceServices::FAnalysisSession::ReadAccessCheck() const
```

Возвращает результат Lock.ReadAccessCheck без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает Lock.ReadAccessCheck()
```

<a id="sym-985711"></a>

## TraceServices::FAnalysisSession::WriteAccessCheck

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 82 · function

```
void TraceServices::FAnalysisSession::WriteAccessCheck()
```

Возвращает результат Lock.WriteAccessCheck без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает Lock.WriteAccessCheck()
```

<a id="sym-985712"></a>

## TraceServices::FAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 84 · prototype

```
void TraceServices::FAnalysisSession::AddAnalyzer(UE::Trace::IAnalyzer * Analyzer)
```

[Разбор связанной реализации](symbols-0986.md#sym-985665)

<a id="sym-985713"></a>

## TraceServices::FAnalysisSession::AddAnalyzer

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 85 · prototype

```
void TraceServices::FAnalysisSession::AddAnalyzer(TSharedRef<UE::Trace::IAnalyzer> Analyzer)
```

[Разбор связанной реализации](symbols-0986.md#sym-985666)

<a id="sym-985714"></a>

## TraceServices::FAnalysisSession::AddProvider

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 86 · prototype

```
void TraceServices::FAnalysisSession::AddProvider(const FName & Name,TSharedPtr<IProvider> Provider,TSharedPtr<IEditableProvider> EditableProvider=nullptr)
```

[Разбор связанной реализации](symbols-0986.md#sym-985667)

<a id="sym-985715"></a>

## TraceServices::FAnalysisSession::ReadAnalyzers

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 88 · function

```
const TArray<UE::Trace::IAnalyzer * > TraceServices::FAnalysisSession::ReadAnalyzers()
```

AST · строки 88–88

```
88 Возвращает Analyzers
```

<a id="sym-985716"></a>

## TraceServices::FAnalysisSession::ReadProviderPrivate

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 91 · prototype

```
const IProvider * TraceServices::FAnalysisSession::ReadProviderPrivate(const FName & Name) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985668)

<a id="sym-985717"></a>

## TraceServices::FAnalysisSession::EditProviderPrivate

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 92 · prototype

```
IEditableProvider * TraceServices::FAnalysisSession::EditProviderPrivate(const FName & Name)
```

[Разбор связанной реализации](symbols-0986.md#sym-985669)

<a id="sym-985718"></a>

## TraceServices::FAnalysisSession::OnAnalysisMessage

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 94 · prototype

```
void TraceServices::FAnalysisSession::OnAnalysisMessage(UE::Trace::EAnalysisMessageSeverity Severity,FStringView Message)
```

[Разбор связанной реализации](symbols-0986.md#sym-985670)

<a id="sym-985719"></a>

## TraceServices::FAnalysisSession::OnAnalysisComplete

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 95 · prototype

```
void TraceServices::FAnalysisSession::OnAnalysisComplete()
```

[Разбор связанной реализации](symbols-0986.md#sym-985658)

<a id="sym-985720"></a>

## TraceServices::FAnalysisService::FAnalysisService

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 120 · prototype

```
TraceServices::FAnalysisService::FAnalysisService(FModuleService & ModuleService)
```

[Разбор связанной реализации](symbols-0986.md#sym-985671)

<a id="sym-985721"></a>

## TraceServices::FAnalysisService::~FAnalysisService

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 121 · prototype

```
TraceServices::FAnalysisService::~FAnalysisService()
```

[Разбор связанной реализации](symbols-0986.md#sym-985672)

<a id="sym-985722"></a>

## TraceServices::FAnalysisService::Analyze

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 122 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::Analyze(const TCHAR * SessionUri)
```

[Разбор связанной реализации](symbols-0986.md#sym-985673)

<a id="sym-985723"></a>

## TraceServices::FAnalysisService::StartAnalysis

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 123 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::StartAnalysis(const TCHAR * SessionUri)
```

[Разбор связанной реализации](symbols-0986.md#sym-985674)

<a id="sym-985724"></a>

## TraceServices::FAnalysisService::StartAnalysis

Source/Developer/TraceServices/Private/AnalysisServicePrivate.h, строка 124 · prototype

```
TSharedPtr<const IAnalysisSession> TraceServices::FAnalysisService::StartAnalysis(uint32 TraceId,const TCHAR * SessionName,TUniquePtr<UE::Trace::IInDataStream> && DataStream)
```

[Разбор связанной реализации](symbols-0986.md#sym-985675)

<a id="sym-985725"></a>

## TraceServices::CreateAnalysisSession

Source/Developer/TraceServices/Private/AnalyzerFactories.cpp, строка 11 · function

```
TSharedPtr<TraceServices::IAnalysisSession> TraceServices::CreateAnalysisSession(uint32 InTraceId,const TCHAR * InSessionName,TUniquePtr<UE::Trace::IInDataStream> && InDataStream)
```

AST · строки 11–14

```
13 Возвращает MakeShared<FAnalysisSession>(InTraceId, InSessionName, MoveTemp(InDataStream))
```

<a id="sym-985726"></a>

## TraceServices::CreateBookmarksAnalyzer

Source/Developer/TraceServices/Private/AnalyzerFactories.cpp, строка 16 · function

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateBookmarksAnalyzer(IAnalysisSession & InSession,IEditableBookmarkProvider & InEditableBookmarkProvider)
```

AST · строки 16–19

```
18 Возвращает MakeShared<FBookmarksAnalyzer>(InSession, InEditableBookmarkProvider, nullptr)
```

<a id="sym-985727"></a>

## TraceServices::CreateCountersAnalyzer

Source/Developer/TraceServices/Private/AnalyzerFactories.cpp, строка 21 · function

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateCountersAnalyzer(IAnalysisSession & InSession,IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCountersAnalyzer>(InSession, InEditableCounterProvider)
```

<a id="sym-985728"></a>

## TraceServices::CreateCpuProfilerAnalyzer

Source/Developer/TraceServices/Private/AnalyzerFactories.cpp, строка 26 · function

```
TSharedPtr<UE::Trace::IAnalyzer> TraceServices::CreateCpuProfilerAnalyzer(IAnalysisSession & InSession,IEditableTimingProfilerProvider & InEditableTimingProfilerProvider,IEditableThreadProvider & InEditableThreadProvider)
```

AST · строки 26–29

```
28 Возвращает MakeShared<FCpuProfilerAnalyzer>(InSession, InEditableTimingProfilerProvider, InEditableThreadProvider)
```

<a id="sym-985729"></a>

## TraceServices::FAllocationsAnalyzer::FAllocationsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 31 · function

```
TraceServices::FAllocationsAnalyzer::FAllocationsAnalyzer(IAnalysisSession & InSession,FAllocationsProvider & InAllocationsProvider,FMetadataProvider & InMetadataProvider)
```

AST · строки 31–36

```
32 Инициализирует — : Session(InSession) , AllocationsProvider(InAllocationsProvider) , MetadataProvider(InMetadataProvider)
35 Пустое тело функции.
```

<a id="sym-985730"></a>

## TraceServices::FAllocationsAnalyzer::~FAllocationsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 40 · function

```
TraceServices::FAllocationsAnalyzer::~FAllocationsAnalyzer()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-985731"></a>

## TraceServices::FAllocationsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 46 · function

```
void TraceServices::FAllocationsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 46–77

```
48 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
50 Вызывает Builder.RouteEvent(RouteId_Init, "Memory", "Init")
51 Вызывает Builder.RouteEvent(RouteId_Alloc, "Memory", "Alloc")
52 Вызывает Builder.RouteEvent(RouteId_AllocSystem, "Memory", "AllocSystem")
53 Вызывает Builder.RouteEvent(RouteId_AllocVideo, "Memory", "AllocVideo")
54 Вызывает Builder.RouteEvent(RouteId_Free, "Memory", "Free")
55 Вызывает Builder.RouteEvent(RouteId_FreeSystem, "Memory", "FreeSystem")
56 Вызывает Builder.RouteEvent(RouteId_FreeVideo, "Memory", "FreeVideo")
57 Вызывает Builder.RouteEvent(RouteId_ReallocAlloc, "Memory", "ReallocAlloc")
58 Вызывает Builder.RouteEvent(RouteId_ReallocAllocSystem, "Memory", "ReallocAllocSystem")
59 Вызывает Builder.RouteEvent(RouteId_ReallocFree, "Memory", "ReallocFree")
60 Вызывает Builder.RouteEvent(RouteId_ReallocFreeSystem, "Memory", "ReallocFreeSystem")
61 Вызывает Builder.RouteEvent(RouteId_HeapMarkAlloc, "Memory", "HeapMarkAlloc")
62 Вызывает Builder.RouteEvent(RouteId_HeapUnmarkAlloc, "Memory", "HeapUnmarkAlloc")
63 Вызывает Builder.RouteEvent(RouteId_UpdateAlloc, "Memory", "UpdateAlloc")
64 Вызывает Builder.RouteEvent(RouteId_MemSwapOp, "Memory", "MemorySwapOp")
65 Вызывает Builder.RouteEvent(RouteId_Marker, "Memory", "Marker")
66 Вызывает Builder.RouteEvent(RouteId_TagSpec, "Memory", "TagSpec")
67 Вызывает Builder.RouteEvent(RouteId_HeapSpec, "Memory", "HeapSpec")
68 Вызывает Builder.RouteEvent(RouteId_MemScopeTag, "Memory", "MemoryScope", true)
69 Вызывает Builder.RouteEvent(RouteId_MemScopePtr, "Memory", "MemoryScopePtr", true)
71 Ветка препроцессора — #if INSIGHTS_MEM_TRACE_METADATA_TEST
73   Объявляет — FProviderEditScopeLock _(MetadataProvider);
74   Записывает в TagIdMetadataType значение MetadataProvider.RegisterMetadataType(TEXT("MemTagId"), sizeof(TagIdType))
```

<a id="sym-985732"></a>

## TraceServices::FAllocationsAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 81 · function

```
void TraceServices::FAllocationsAnalyzer::OnAnalysisEnd()
```

AST · строки 81–96

```
83 Объявляет — double SessionTime;
85 Объявляет — FAnalysisSessionEditScope _(Session);
86 Записывает в SessionTime значение Session.GetDurationSeconds()
87 Если (LastMarkerSeconds > SessionTime)
89   Вызывает Session.UpdateDurationSeconds(LastMarkerSeconds)
92 Объявляет — const double Time = FMath::Max(SessionTime, LastMarkerSeconds);
94 Объявляет — FProviderEditScopeLock _(AllocationsProvider);
95 Вызывает AllocationsProvider.EditOnAnalysisCompleted(Time)
```

<a id="sym-985733"></a>

## TraceServices::FAllocationsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 100 · function

```
bool TraceServices::FAllocationsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 100–392

```
102 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAllocationsAnalyzer"))
104 Объявляет — const auto& EventData = Context.EventData;
105 Объявляет — HeapId RootHeap = EMemoryTraceRootHeap::SystemMemory;
107 Выбор ветви — switch (RouteId)
109   Ветка RouteId_Init
111     Объявляет — const uint32 Version = EventData.GetValue<uint32>("Version", 0);
113     Объявляет — using namespace AllocationsAnalyzer::Private;
114     Если (Version < MinSupportedVersion || Version > MaxSupportedVersion)
116       Вызывает UE_LOGF(LogTraceServices, Error, "[MemAlloc] Version %u for Memory trace events is not supported by the current analyzer. Supported versions: [%u .. %u]", Version, MinSupportedVersion, MaxSupportedVersion)
117       Выходит из ближайшего цикла или switch — break;
120     Объявляет — const double Time = GetCurrentTime();
121     Записывает в MarkerPeriod значение EventData.GetValue<uint32>("MarkerPeriod")
123     Объявляет — const uint8 MinAlignment = EventData.GetValue<uint8>("MinAlignment");
124     Записывает в SizeShift значение EventData.GetValue<uint8>("SizeShift")
126     Объявляет — uint64 PlatformPageSize = EventData.GetValue<uint64>("PageSize");
127     Если (PlatformPageSize < 4096)
129       Записывает в PlatformPageSize значение 4096
132     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
133     Вызывает AllocationsProvider.EditInit(Time, MinAlignment, PlatformPageSize)
134     Выходит из ближайшего цикла или switch — break;
137   Ветка RouteId_AllocSystem
138   Ветка RouteId_AllocVideo
139   Ветка RouteId_ReallocAllocSystem
141     Записывает в RootHeap значение RouteId == RouteId_AllocVideo ? EMemoryTraceRootHeap::VideoMemory : EMemoryTraceRootHeap::SystemMemory
144   Ветка RouteId_Alloc
145   Ветка RouteId_ReallocAlloc
154     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
155     Объявляет — const double Time = GetCurrentTime();
157     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
158     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
159     Записывает в RootHeap значение EventData.GetValue<uint8>("RootHeap", static_cast<uint8>(RootHeap))
161     Объявляет — uint64 SizeUpper = EventData.GetValue<uint32>("Size");
162     Объявляет — const uint8 SizeLowerMask = static_cast<uint8>((1u << SizeShift) - 1u);
163     Объявляет — const uint8 AlignmentPow2_SizeLower = EventData.GetValue<uint8>("AlignmentPow2_SizeLower");
164     Объявляет — const uint64 Size = (SizeUpper << SizeShift) | static_cast<uint64>(AlignmentPow2_SizeLower & SizeLowerMask);
165     Объявляет — const uint32 Alignment = 1u << (AlignmentPow2_SizeLower >> SizeShift);
167     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
168     Вызывает AllocationsProvider.EditAlloc(ThreadId, Time, CallstackId, Address, Size, Alignment, RootHeap)
169     Если (RouteId == RouteId_ReallocAlloc || RouteId == RouteId_ReallocAllocSystem)
171       Объявляет — const uint8 Tracker = 0;
172       Вызывает AllocationsProvider.EditPopTagFromPtr(ThreadId, Tracker)
174     Выходит из ближайшего цикла или switch — break;
177   Ветка RouteId_FreeSystem
178   Ветка RouteId_FreeVideo
179   Ветка RouteId_ReallocFreeSystem
181     Записывает в RootHeap значение RouteId == RouteId_FreeVideo ? EMemoryTraceRootHeap::VideoMemory : EMemoryTraceRootHeap::SystemMemory
184   Ветка RouteId_Free
185   Ветка RouteId_ReallocFree
187     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
188     Объявляет — const double Time = GetCurrentTime();
190     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
191     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
192     Записывает в RootHeap значение EventData.GetValue<uint8>("RootHeap", static_cast<uint8>(RootHeap))
194     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
195     Если (RouteId == RouteId_ReallocFree || RouteId == RouteId_ReallocFreeSystem)
197       Объявляет — const uint8 Tracker = 0;
198       Вызывает AllocationsProvider.EditPushTagFromPtr(ThreadId, Tracker, Address, RootHeap)
200     Вызывает AllocationsProvider.EditFree(ThreadId, Time, CallstackId, Address, RootHeap)
201     Выходит из ближайшего цикла или switch — break;
204   Ветка RouteId_HeapMarkAlloc
206     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
207     Объявляет — const double Time = GetCurrentTime();
209     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
210     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
211     Объявляет — const HeapId Heap = EventData.GetValue<uint16>("Heap", 0);
212     Объявляет — const EMemoryTraceHeapAllocationFlags Flags = EventData.GetValue<EMemoryTraceHeapAllocationFlags>("Flags");
214     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
215     Вызывает AllocationsProvider.EditMarkAllocationAsHeap(ThreadId, Time, CallstackId, Address, Heap, Flags)
216     Выходит из ближайшего цикла или switch — break;
219   Ветка RouteId_HeapUnmarkAlloc
221     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
222     Объявляет — const double Time = GetCurrentTime();
224     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
225     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
226     Объявляет — const HeapId Heap = EventData.GetValue<uint16>("Heap", 0);
228     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
229     Вызывает AllocationsProvider.EditUnmarkAllocationAsHeap(ThreadId, Time, CallstackId, Address, Heap)
230     Выходит из ближайшего цикла или switch — break;
233   Ветка RouteId_UpdateAlloc
235     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
236     Объявляет — const double Time = GetCurrentTime();
238     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
239     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
240     Записывает в RootHeap значение EventData.GetValue<uint8>("RootHeap", uint8(EMemoryTraceRootHeap::SystemMemory))
242     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
243     Вызывает AllocationsProvider.EditUpdateAlloc(ThreadId, Time, CallstackId, Address, RootHeap)
244     Выходит из ближайшего цикла или switch — break;
247   Ветка RouteId_MemSwapOp
249     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
250     Объявляет — const double Time = GetCurrentTime();
252     Объявляет — const uint64 Address = EventData.GetValue<uint64>("Address");
253     Объявляет — const uint32 CallstackId = EventData.GetValue<uint32>("CallstackId", 0);
254     Объявляет — const uint32 CompressedSize = EventData.GetValue<uint32>("CompressedSize");
255     Объявляет — const EMemoryTraceSwapOperation SwapOp = (EMemoryTraceSwapOperation)EventData.GetValue<uint8>("SwapOp");
257     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
258     Вызывает AllocationsProvider.EditSwapOp(ThreadId, Time, Address, SwapOp, CompressedSize, CallstackId)
259     Выходит из ближайшего цикла или switch — break;
262   Ветка RouteId_Marker
265     Объявляет — const uint64 Cycle = (BaseCycle == 0) ? EventData.GetValue<uint64>("Cycle") : BaseCycle + EventData.GetValue<uint32>("Cycle");
267     Если (ensure(Cycle >= LastMarkerCycle))
269       Объявляет — const double Seconds = Context.EventTime.AsSeconds(Cycle);
270       Вызывает check(Seconds >= LastMarkerSeconds)
271       Если (ensure((Seconds - LastMarkerSeconds < 5 * 60.0) || LastMarkerSeconds == 0.0f))
273         Записывает в LastMarkerCycle значение Cycle
274         Записывает в LastMarkerSeconds значение Seconds
276         Объявляет — FAnalysisSessionEditScope _(Session);
277         Объявляет — double SessionTime = Session.GetDurationSeconds();
278         Если (LastMarkerSeconds > SessionTime)
280           Вызывает Session.UpdateDurationSeconds(LastMarkerSeconds)
285     Выходит из ближайшего цикла или switch — break;
288   Ветка RouteId_TagSpec
290     Объявляет — const TagIdType Tag = Context.EventData.GetValue<TagIdType>("Tag");
291     Объявляет — const TagIdType Parent = Context.EventData.GetValue<TagIdType>("Parent");
293     Объявляет — FString Display;
294     Вызывает Context.EventData.GetString("Display", Display)
295     Объявляет — const TCHAR* DisplayString = Session.StoreString(*Display);
297     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
298     Вызывает AllocationsProvider.EditAddTagSpec(Tag, Parent, DisplayString)
299     Выходит из ближайшего цикла или switch — break;
302   Ветка RouteId_HeapSpec
304     Объявляет — const HeapId Id = EventData.GetValue<uint16>("Id");
305     Объявляет — const HeapId ParentId = EventData.GetValue<uint16>("ParentId");
306     Объявляет — const EMemoryTraceHeapFlags Flags = EventData.GetValue<EMemoryTraceHeapFlags>("Flags");
308     Объявляет — FStringView Name;
309     Вызывает EventData.GetString("Name", Name)
311     Объявляет — FProviderEditScopeLock _(AllocationsProvider);
312     Вызывает AllocationsProvider.EditHeapSpec(Id, ParentId, Name, Flags)
313     Выходит из ближайшего цикла или switch — break;
316   Ветка RouteId_MemScopeTag
318     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
319     Объявляет — const uint8 Tracker = 0;
321     Если (Style == EStyle::EnterScope)
323       Объявляет — const TagIdType Tag = Context.EventData.GetValue<TagIdType>("Tag");
325       Объявляет — FProviderEditScopeLock _(AllocationsProvider);
326       Вызывает AllocationsProvider.EditPushTag(ThreadId, Tracker, Tag)
328       Ветка препроцессора — #if INSIGHTS_MEM_TRACE_METADATA_TEST
330         Объявляет — FProviderEditScopeLock _(MetadataProvider);
331         Вызывает MetadataProvider.PushScopedMetadata(ThreadId, TagIdMetadataType, (void*)&Tag, sizeof(TagIdType))
335     Иначе
335       Если (ensure(Style == EStyle::LeaveScope))
337         Ветка препроцессора — #if INSIGHTS_MEM_TRACE_METADATA_TEST
339           Объявляет — FProviderEditScopeLock _(MetadataProvider);
340           Вызывает MetadataProvider.PopScopedMetadata(ThreadId, TagIdMetadataType)
344         Объявляет — FProviderEditScopeLock _(AllocationsProvider);
345         Вызывает AllocationsProvider.EditPopTag(ThreadId, Tracker)
348     Выходит из ближайшего цикла или switch — break;
351   Ветка RouteId_MemScopePtr
353     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
354     Объявляет — const uint8 Tracker = 0;
356     Если (Style == EStyle::EnterScope)
358       Объявляет — const uint64 Ptr = Context.EventData.GetValue<uint64>("Ptr");
359       Записывает в RootHeap значение EventData.GetValue<uint8>("RootHeap", uint8(EMemoryTraceRootHeap::SystemMemory))
362       Объявляет — FProviderEditScopeLock _(AllocationsProvider);
363       Вызывает AllocationsProvider.EditPushTagFromPtr(ThreadId, Tracker, Ptr, RootHeap)
365       Ветка препроцессора — #if INSIGHTS_MEM_TRACE_METADATA_TEST
367         Объявляет — FProviderEditScopeLock _(MetadataProvider);
368         Объявляет — TagIdType Tag = 0;
369         Вызывает MetadataProvider.PushScopedMetadata(ThreadId, TagIdMetadataType, (void*)&Tag, sizeof(TagIdType))
373     Иначе
373       Если (ensure(Style == EStyle::LeaveScope))
375         Ветка препроцессора — #if INSIGHTS_MEM_TRACE_METADATA_TEST
377           Объявляет — FProviderEditScopeLock _(MetadataProvider);
378           Вызывает MetadataProvider.PopScopedMetadata(ThreadId, TagIdMetadataType)
382         Объявляет — FProviderEditScopeLock _(AllocationsProvider);
384         Вызывает AllocationsProvider.EditPopTagFromPtr(ThreadId, Tracker)
387     Выходит из ближайшего цикла или switch — break;
391 Возвращает true
```

<a id="sym-985734"></a>

## TraceServices::FAllocationsAnalyzer::GetCurrentTime

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.cpp, строка 396 · function

```
double TraceServices::FAllocationsAnalyzer::GetCurrentTime() const
```

AST · строки 396–399

```
398 Возвращает LastMarkerSeconds
```

<a id="sym-985735"></a>

## TraceServices::FAllocationsAnalyzer::FAllocationsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 43 · prototype

```
TraceServices::FAllocationsAnalyzer::FAllocationsAnalyzer(IAnalysisSession & Session,FAllocationsProvider & AllocationsProvider,FMetadataProvider & MetadataProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985729)

<a id="sym-985736"></a>

## TraceServices::FAllocationsAnalyzer::~FAllocationsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 44 · prototype

```
TraceServices::FAllocationsAnalyzer::~FAllocationsAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985730)

<a id="sym-985737"></a>

## TraceServices::FAllocationsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 45 · prototype

```
void TraceServices::FAllocationsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985731)

<a id="sym-985738"></a>

## TraceServices::FAllocationsAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 46 · prototype

```
void TraceServices::FAllocationsAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985732)

<a id="sym-985739"></a>

## TraceServices::FAllocationsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 47 · prototype

```
bool TraceServices::FAllocationsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985733)

<a id="sym-985740"></a>

## TraceServices::FAllocationsAnalyzer::GetCurrentTime

Source/Developer/TraceServices/Private/Analyzers/AllocationsAnalysis.h, строка 48 · prototype

```
double TraceServices::FAllocationsAnalyzer::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0986.md#sym-985734)

<a id="sym-985741"></a>

## TraceServices::FBookmarksAnalyzer::FBookmarksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.cpp, строка 16 · function

```
TraceServices::FBookmarksAnalyzer::FBookmarksAnalyzer(IAnalysisSession & InSession,IEditableBookmarkProvider & InEditableBookmarkProvider,IEditableLogProvider * InEditableLogProvider)
```

AST · строки 16–31

```
17 Инициализирует — : Session(InSession) , EditableBookmarkProvider(InEditableBookmarkProvider) , EditableLogProvider(InEditableLogProvider)
21 Если (EditableLogProvider)
25   Объявляет — FAnalysisSessionEditScope _(Session);
26   Записывает в BookmarkLogCategoryId значение EditableLogProvider->RegisterCategory()
27   Объявляет — FLogCategoryInfo& BookmarkLogCategory = EditableLogProvider->GetCategory(BookmarkLogCategoryId);
28   Записывает в BookmarkLogCategory.Name значение TEXT("LogBookmark")
29   Записывает в BookmarkLogCategory.DefaultVerbosity значение ELogVerbosity::All
```

<a id="sym-985742"></a>

## TraceServices::FBookmarksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.cpp, строка 33 · function

```
void TraceServices::FBookmarksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 33–39

```
35 Объявляет — auto& Builder = Context.InterfaceBuilder;
37 Вызывает Builder.RouteEvent(RouteId_BookmarkSpec, "Misc", "BookmarkSpec")
38 Вызывает Builder.RouteEvent(RouteId_Bookmark, "Misc", "Bookmark")
```

<a id="sym-985743"></a>

## TraceServices::FBookmarksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.cpp, строка 41 · function

```
bool TraceServices::FBookmarksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 41–114

```
43 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FBookmarksAnalyzer"))
46 Объявляет — FAnalysisSessionEditScope _(Session);
48 Объявляет — const auto& EventData = Context.EventData;
49 Выбор ветви — switch (RouteId)
51   Ветка RouteId_BookmarkSpec
53     Объявляет — uint64 BookmarkPoint = EventData.GetValue<uint64>("BookmarkPoint");
54     Объявляет — const TCHAR* BookmarkFormatString = nullptr;
55     Объявляет — const TCHAR* BookmarkFile = nullptr;
56     Объявляет — int32 BookmarkLine = EventData.GetValue<int32>("Line");
58     Объявляет — FString FileName;
59     Если (EventData.GetString("FileName", FileName))
61       Записывает в BookmarkFile значение Session.StoreString(*FileName)
63       Объявляет — FString FormatString;
64       Вызывает EventData.GetString("FormatString", FormatString)
65       Записывает в BookmarkFormatString значение Session.StoreString(*FormatString)
67     Иначе
69       Объявляет — const ANSICHAR* File = reinterpret_cast<const ANSICHAR*>(EventData.GetAttachment());
70       Записывает в BookmarkFile значение Session.StoreString(ANSI_TO_TCHAR(File))
71       Записывает в BookmarkFormatString значение Session.StoreString(reinterpret_cast<const TCHAR*>(EventData.GetAttachment() + TCString<ANSICHAR>::Strlen(File) + 1))
77     Вызывает EditableBookmarkProvider.UpdateBookmarkSpec(BookmarkPoint, BookmarkFormatString, BookmarkFile, BookmarkLine)
80     Если (EditableLogProvider)
84       Вызывает EditableLogProvider->UpdateMessageSpec(BookmarkPoint, BookmarkLogCategoryId, BookmarkFormatString, BookmarkFile, BookmarkLine, ELogVerbosity::Log)
86     Выходит из ближайшего цикла или switch — break;
89   Ветка RouteId_Bookmark
91     Объявляет — uint64 BookmarkPoint = EventData.GetValue<uint64>("BookmarkPoint");
92     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
93     Объявляет — double Timestamp = Context.EventTime.AsSeconds(Cycle);
94     Объявляет — TArrayView<const uint8> FormatArgsView = FTraceAnalyzerUtils::LegacyAttachmentArray("FormatArgs", Context);
95     Объявляет — uint32 CallstackId = EventData.GetValue<uint32>("CallstackId");
100     Вызывает EditableBookmarkProvider.AppendBookmark(BookmarkPoint, Timestamp, CallstackId, FormatArgsView.GetData())
103     Если (EditableLogProvider)
107       Вызывает EditableLogProvider->AppendMessage(BookmarkPoint, Timestamp, FormatArgsView)
109     Выходит из ближайшего цикла или switch — break;
113 Возвращает true
```

<a id="sym-985744"></a>

## TraceServices::FBookmarksAnalyzer::FBookmarksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.h, строка 22 · prototype

```
TraceServices::FBookmarksAnalyzer::FBookmarksAnalyzer(IAnalysisSession & Session,IEditableBookmarkProvider & EditableBookmarkProvider,IEditableLogProvider * InEditableLogProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985741)

<a id="sym-985745"></a>

## TraceServices::FBookmarksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.h, строка 23 · prototype

```
void TraceServices::FBookmarksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985742)

<a id="sym-985746"></a>

## TraceServices::FBookmarksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/BookmarksTraceAnalysis.h, строка 24 · prototype

```
bool TraceServices::FBookmarksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985743)

<a id="sym-985747"></a>

## TraceServices::FCallstacksAnalyzer::FCallstacksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.cpp, строка 24 · function

```
TraceServices::FCallstacksAnalyzer::FCallstacksAnalyzer(IAnalysisSession & InSession,FCallstacksProvider * InProvider)
```

AST · строки 24–29

```
25 Инициализирует — : Session(InSession) , Provider(InProvider)
28 Вызывает check(Provider != nullptr)
```

<a id="sym-985748"></a>

## TraceServices::FCallstacksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.cpp, строка 32 · function

```
void TraceServices::FCallstacksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 32–39

```
34 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
35 Вызывает Builder.RouteEvent(RouteId_Callstack, "Memory", "CallstackSpec")
36 Вызывает Builder.RouteEvent(RouteId_CallstackXORAndRLE, "Memory", "CallstackSpecXORAndRLE")
37 Вызывает Builder.RouteEvent(RouteId_CallstackDelta7bit, "Memory", "CallstackSpecDelta7bit")
38 Вызывает Builder.RouteEvent(RouteId_CallstackDeltaVarInt, "Memory", "CallstackSpecDeltaVarInt")
```

<a id="sym-985749"></a>

## TraceServices::FCallstacksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.cpp, строка 42 · function

```
bool TraceServices::FCallstacksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 42–114

```
44 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FCallstacksAnalyzer"))
46 Объявляет — const auto CompressionRoute = [&](auto UncompressFunction) { const TArrayReader<uint8>& CompressedData = Context.EventData.GetArray<uint8>("CompressedFrames"); if (const uint32 Id = Context.EventData.GetValue<uint32>("CallstackId")) { TStaticArray<uint64, 255> Frames; uint32 TotalFrameCount = 0; const uint32 FrameCount = UncompressFunction( MakeArrayView(CompressedData.GetData(), CompressedData.Num()), Frames, TotalFrameCount ); check(FrameCount <= 255); if (TotalFrameCount != FrameCount) { UE_LOGF(LogTraceServices, Warning, "Callstack with Id=%u has %u frames, but it will be limited to %u frames!", Id, TotalFrameCount, FrameCount); } Provider->AddCallstack(Id, Frames.GetData(), uint8(FrameCount)); } };
68 Выбор ветви — switch (RouteId)
70   Ветка RouteId_Callstack
72     Объявляет — const TArrayReader<uint64>& Frames = Context.EventData.GetArray<uint64>("Frames");
73     Объявляет — uint8 NumFrames = (uint8)FMath::Min(255u, Frames.Num());
74     Если (const uint32 Id = Context.EventData.GetValue<uint32>("CallstackId"))
76       Если (NumFrames != Frames.Num())
78         Вызывает UE_LOGF(LogTraceServices, Warning, "Callstack with Id=%u has %u frames, but it will be limited to %u frames!", Id, Frames.Num(), NumFrames)
80       Вызывает Provider->AddCallstack(Id, Frames.GetData(), NumFrames)
83     Иначе
83       Если (const uint64 Hash = Context.EventData.GetValue<uint64>("Id"))
85         Если (NumFrames != Frames.Num())
87           Вызывает UE_LOGF(LogTraceServices, Warning, "Callstack with Hash=%llu has %u frames, but it will be limited to %u frames!", Hash, Frames.Num(), NumFrames)
89         Вызывает Provider->AddCallstackWithHash(Hash, Frames.GetData(), NumFrames)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка RouteId_CallstackXORAndRLE
96     Вызывает CompressionRoute(&FCallstackXORAndRLE::Uncompress)
98     Выходит из ближайшего цикла или switch — break;
100   Ветка RouteId_CallstackDelta7bit
102     Вызывает CompressionRoute(&FCallstackDelta7bit::Uncompress)
104     Выходит из ближайшего цикла или switch — break;
106   Ветка RouteId_CallstackDeltaVarInt
108     Вызывает CompressionRoute(&FCallstackDeltaVarInt::Uncompress)
110     Выходит из ближайшего цикла или switch — break;
113 Возвращает true
```

<a id="sym-985750"></a>

## TraceServices::FCallstacksAnalyzer::OnEvent::__anonbd394f880102

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.cpp, строка 47 · function

```
TraceServices::FCallstacksAnalyzer::OnEvent::__anonbd394f880102(auto UncompressFunction)
```

Лямбда AST · строки 47–66

```
46 Захват лямбды — [&]
48 Объявляет — const TArrayReader<uint8>& CompressedData = Context.EventData.GetArray<uint8>("CompressedFrames");
49 Если (const uint32 Id = Context.EventData.GetValue<uint32>("CallstackId"))
51   Объявляет — TStaticArray<uint64, 255> Frames;
52   Объявляет — uint32 TotalFrameCount = 0;
53   Объявляет — const uint32 FrameCount = UncompressFunction( MakeArrayView(CompressedData.GetData(), CompressedData.Num()), Frames, TotalFrameCount );
59   Вызывает check(FrameCount <= 255)
60   Если (TotalFrameCount != FrameCount)
62     Вызывает UE_LOGF(LogTraceServices, Warning, "Callstack with Id=%u has %u frames, but it will be limited to %u frames!", Id, TotalFrameCount, FrameCount)
64   Вызывает Provider->AddCallstack(Id, Frames.GetData(), uint8(FrameCount))
```

<a id="sym-985751"></a>

## TraceServices::FCallstacksAnalyzer::FCallstacksAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.h, строка 19 · prototype

```
TraceServices::FCallstacksAnalyzer::FCallstacksAnalyzer(IAnalysisSession & Session,FCallstacksProvider * Provider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985747)

<a id="sym-985752"></a>

## TraceServices::FCallstacksAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.h, строка 20 · prototype

```
void TraceServices::FCallstacksAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985748)

<a id="sym-985753"></a>

## TraceServices::FCallstacksAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CallstacksAnalysis.h, строка 21 · prototype

```
bool TraceServices::FCallstacksAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985749)

<a id="sym-985754"></a>

## TraceServices::FCookAnalyzer::FCookAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.cpp, строка 15 · function

```
TraceServices::FCookAnalyzer::FCookAnalyzer(IAnalysisSession & InSession,FCookProfilerProvider & InCookProfilerProvider)
```

AST · строки 15–19

```
16 Инициализирует — : Session(InSession) , CookProfilerProvider(InCookProfilerProvider)
18 Пустое тело функции.
```

<a id="sym-985755"></a>

## TraceServices::FCookAnalyzer::~FCookAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.cpp, строка 21 · function

```
TraceServices::FCookAnalyzer::~FCookAnalyzer()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-985756"></a>

## TraceServices::FCookAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.cpp, строка 25 · function

```
void TraceServices::FCookAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 25–38

```
27 Объявляет — auto& Builder = Context.InterfaceBuilder;
29 Вызывает Builder.RouteEvent(RouteId_Package, "CookTrace", "Package")
30 Вызывает Builder.RouteEvent(RouteId_PackageAssetClass, "CookTrace", "PackageAssetClass")
33 Вызывает Builder.RouteEvent(RouteId_PackageStat, "CookTrace", "PackageStat")
36 Вызывает Builder.RouteEvent(RouteId_PackageStatBeginScope, "CookTrace", "PackageStatBeginScope")
37 Вызывает Builder.RouteEvent(RouteId_PackageStatEndScope, "CookTrace", "PackageStatEndScope")
```

<a id="sym-985757"></a>

## TraceServices::FCookAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.cpp, строка 40 · function

```
bool TraceServices::FCookAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 40–142

```
42 Объявляет — const auto& EventData = Context.EventData;
43 Выбор ветви — switch (RouteId)
45   Ветка RouteId_Package
47     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
48     Объявляет — FString Name;
49     Вызывает EventData.GetString("Name", Name)
50     Объявляет — const TCHAR* PersistentName = Session.StoreString(Name);
52     Объявляет — FProviderEditScopeLock ProviderEditScope(CookProfilerProvider);
53     Объявляет — FPackageData* Package = CookProfilerProvider.EditPackage(Id);
54     Записывает в Package->Name значение PersistentName
55     Выходит из ближайшего цикла или switch — break;
57   Ветка RouteId_PackageStat
59     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
60     Объявляет — double Value = Context.EventTime.AsSecondsAbsolute(EventData.GetValue<uint64>("Duration"));
61     Объявляет — EPackageEventStatType StatType = (EPackageEventStatType) EventData.GetValue<uint8>("StatType");
63     Объявляет — FProviderEditScopeLock ProviderEditScope(CookProfilerProvider);
64     Объявляет — FPackageData* Package = CookProfilerProvider.EditPackage(Id);
65     Вызывает check(Package)
66     Выбор ветви — switch (StatType)
68       Ветка EPackageEventStatType::LoadPackage
71         Обновляет Package->LoadTimeIncl операцией += с Value
72         Выходит из ближайшего цикла или switch — break;
74       Ветка EPackageEventStatType::SavePackage
76         Записывает в Package->SaveTimeIncl значение Value
77         Выходит из ближайшего цикла или switch — break;
79       Ветка EPackageEventStatType::BeginCacheForCookedPlatformData
82         Обновляет Package->BeginCacheForCookedPlatformDataIncl операцией += с Value
83         Выходит из ближайшего цикла или switch — break;
85       Ветка EPackageEventStatType::IsCachedCookedPlatformDataLoaded
88         Обновляет Package->IsCachedCookedPlatformDataLoadedIncl операцией += с Value
89         Выходит из ближайшего цикла или switch — break;
91       Ветка default
93         Выходит из ближайшего цикла или switch — break;
96     Выходит из ближайшего цикла или switch — break;
98   Ветка RouteId_PackageStatBeginScope
100     Объявляет — uint64 PackageId = EventData.GetValue<uint64>("Id");
101     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Time"));
102     Объявляет — EPackageEventStatType StatType = (EPackageEventStatType)EventData.GetValue<uint8>("StatType");
104     Объявляет — FProviderEditScopeLock ProviderEditScope(CookProfilerProvider);
105     Вызывает CookProfilerProvider.AddScopeEntry(Context.ThreadInfo.GetId(), PackageId, Timestamp, StatType, true)
107     Объявляет — FAnalysisSessionEditScope _EditScope(Session);
108     Вызывает Session.UpdateDurationSeconds(Timestamp)
110     Выходит из ближайшего цикла или switch — break;
112   Ветка RouteId_PackageStatEndScope
114     Объявляет — uint64 PackageId = EventData.GetValue<uint64>("Id");
115     Объявляет — double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Time"));
116     Объявляет — EPackageEventStatType StatType = (EPackageEventStatType)EventData.GetValue<uint8>("StatType");
118     Объявляет — FProviderEditScopeLock ProviderEditScope(CookProfilerProvider);
119     Вызывает CookProfilerProvider.AddScopeEntry(Context.ThreadInfo.GetId(), PackageId, Timestamp, StatType, false)
121     Объявляет — FAnalysisSessionEditScope _EditScope(Session);
122     Вызывает Session.UpdateDurationSeconds(Timestamp)
124     Выходит из ближайшего цикла или switch — break;
126   Ветка RouteId_PackageAssetClass
128     Объявляет — uint64 Id = EventData.GetValue<uint64>("Id");
129     Объявляет — FString ClassName;
130     Вызывает EventData.GetString("ClassName", ClassName)
131     Объявляет — const TCHAR* PersistentClassName = Session.StoreString(ClassName);
133     Объявляет — FProviderEditScopeLock ProviderEditScope(CookProfilerProvider);
134     Объявляет — FPackageData* Package = CookProfilerProvider.EditPackage(Id);
135     Вызывает check(Package)
136     Записывает в Package->AssetClass значение PersistentClassName
137     Выходит из ближайшего цикла или switch — break;
141 Возвращает true
```

<a id="sym-985758"></a>

## TraceServices::FCookAnalyzer::FCookAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.h, строка 15 · prototype

```
TraceServices::FCookAnalyzer::FCookAnalyzer(IAnalysisSession & Session,FCookProfilerProvider & CookProfilerProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985754)

<a id="sym-985759"></a>

## TraceServices::FCookAnalyzer::~FCookAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.h, строка 16 · prototype

```
TraceServices::FCookAnalyzer::~FCookAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985755)

<a id="sym-985760"></a>

## TraceServices::FCookAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.h, строка 18 · prototype

```
void TraceServices::FCookAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985756)

<a id="sym-985761"></a>

## TraceServices::FCookAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CookAnalysis.h, строка 19 · prototype

```
bool TraceServices::FCookAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985757)

<a id="sym-985762"></a>

## TraceServices::FCountersAnalyzer::FTraceStatsHelper::FTraceStatsHelper

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 18 · function

```
TraceServices::FCountersAnalyzer::FTraceStatsHelper::FTraceStatsHelper(IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 18–42

```
20 Записывает в StatDefinitions значение { {TraceCounterType_Float, CounterDisplayHint_Bandwidth, TEXT("Trace/Bandwidth/Sent")}, {TraceCounterType_Float, CounterDisplayHint_Bandwidth, TEXT("Trace/Bandwidth/Emitted")}, {TraceCounterType_Float, CounterDisplayHint_Percent, TEXT("Trace/BlockPoolUsage")}, {TraceCounterType_Int, CounterDisplayHint_Memory, TEXT("Trace/Memory/MemoryUsed")}, {TraceCounterType_Int, CounterDisplayHint_Memory, TEXT("Trace/Memory/BlockPoolAllocated")}, {TraceCounterType_Int, CounterDisplayHint_Memory, TEXT("Trace/Memory/FixedBufferAllocated")}, {TraceCounterType_Int, CounterDisplayHint_Memory, TEXT("Trace/Memory/CacheAllocated")}, {TraceCounterType_Int, CounterDisplayHint_Memory, TEXT("Trace/Memory/SharedAllocated")}, }
31 Перебор — for (auto& StatDefinition : StatDefinitions)
33   Объявляет — IEditableCounter* Counter = InEditableCounterProvider.CreateEditableCounter();
34   Если (StatDefinition.Type == TraceCounterType_Float)
36     Вызывает Counter->SetIsFloatingPoint(true)
38   Вызывает Counter->SetName(StatDefinition.DisplayName)
39   Вызывает Counter->SetDisplayHint(StatDefinition.DisplayHint)
40   Записывает в StatDefinition.Counter значение Counter
```

<a id="sym-985763"></a>

## TraceServices::FCountersAnalyzer::FTraceStatsHelper::ProcessBwStatEvent

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 44 · function

```
void TraceServices::FCountersAnalyzer::FTraceStatsHelper::ProcessBwStatEvent(double Time,double DeltaTime,const FEventData & EventData)
```

AST · строки 44–51

```
46 Объявляет — const uint32 DeltaBytesSent = EventData.GetValue<uint32>("DeltaBytesSent");
47 Объявляет — const uint32 DeltaBytesEmitted = EventData.GetValue<uint32>("DeltaBytesEmitted");
49 Вызывает StatDefinitions[0].Counter->SetValue(Time, float(DeltaBytesSent)/DeltaTime)
50 Вызывает StatDefinitions[1].Counter->SetValue(Time, float(DeltaBytesEmitted)/DeltaTime)
```

<a id="sym-985764"></a>

## TraceServices::FCountersAnalyzer::FTraceStatsHelper::ProcessMemStatEvent

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 53 · function

```
void TraceServices::FCountersAnalyzer::FTraceStatsHelper::ProcessMemStatEvent(double Time,const FEventData & EventData)
```

AST · строки 53–68

```
55 Объявляет — const float BlockPoolUsage = EventData.GetValue<float>("BlockPoolUsage");
56 Объявляет — const uint64 MemoryUsed = EventData.GetValue<uint64>("MemoryUsed");
57 Объявляет — const uint64 BlockPoolAllocated = EventData.GetValue<uint64>("BlockPoolAllocated");
58 Объявляет — const uint32 FixedBufferAllocated = EventData.GetValue<uint32>("FixedBufferAllocated");
59 Объявляет — const uint32 CacheAllocated = EventData.GetValue<uint32>("CacheAllocated");
60 Объявляет — const uint32 SharedAllocated = EventData.GetValue<uint32>("SharedAllocated");
62 Вызывает StatDefinitions[2].Counter->SetValue(Time, BlockPoolUsage)
63 Вызывает StatDefinitions[3].Counter->SetValue(Time, int64(MemoryUsed))
64 Вызывает StatDefinitions[4].Counter->SetValue(Time, int64(BlockPoolAllocated))
65 Вызывает StatDefinitions[5].Counter->SetValue(Time, int64(FixedBufferAllocated))
66 Вызывает StatDefinitions[6].Counter->SetValue(Time, int64(CacheAllocated))
67 Вызывает StatDefinitions[7].Counter->SetValue(Time, int64(SharedAllocated))
```

<a id="sym-985765"></a>

## TraceServices::FCountersAnalyzer::FCountersAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 82 · function

```
TraceServices::FCountersAnalyzer::FCountersAnalyzer(IAnalysisSession & InSession,IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 82–86

```
83 Инициализирует — : Session(InSession) , EditableCounterProvider(InEditableCounterProvider)
85 Пустое тело функции.
```

<a id="sym-985766"></a>

## TraceServices::FCountersAnalyzer::~FCountersAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 88 · function

```
TraceServices::FCountersAnalyzer::~FCountersAnalyzer()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-985767"></a>

## TraceServices::FCountersAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 92 · function

```
void TraceServices::FCountersAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 92–101

```
94 Объявляет — auto& Builder = Context.InterfaceBuilder;
96 Вызывает Builder.RouteEvent(RouteId_Spec, "Counters", "Spec")
97 Вызывает Builder.RouteEvent(RouteId_SetValueInt, "Counters", "SetValueInt")
98 Вызывает Builder.RouteEvent(RouteId_SetValueFloat, "Counters", "SetValueFloat")
99 Вызывает Builder.RouteEvent(RouteId_TraceBwStats, "$Trace", "BandwidthStats")
100 Вызывает Builder.RouteEvent(RouteId_TraceMemStats, "$Trace", "MemoryStats")
```

<a id="sym-985768"></a>

## TraceServices::FCountersAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.cpp, строка 103 · function

```
bool TraceServices::FCountersAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 103–189

```
105 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FCountersAnalyzer"))
107 Объявляет — FAnalysisSessionEditScope _(Session);
109 Объявляет — const auto& EventData = Context.EventData;
110 Выбор ветви — switch (RouteId)
112   Ветка RouteId_Spec
114     Объявляет — uint16 CounterId = EventData.GetValue<uint16>("Id");
115     Объявляет — ETraceCounterType CounterType = static_cast<ETraceCounterType>(EventData.GetValue<uint8>("Type"));
116     Объявляет — ETraceCounterDisplayHint CounterDisplayHint = static_cast<ETraceCounterDisplayHint>(EventData.GetValue<uint8>("DisplayHint"));
117     Объявляет — IEditableCounter* EditableCounter = EditableCounterProvider.CreateEditableCounter();
118     Если (CounterType == TraceCounterType_Float)
120       Вызывает EditableCounter->SetIsFloatingPoint(true)
122     Если (CounterDisplayHint == TraceCounterDisplayHint_Memory)
124       Вызывает EditableCounter->SetDisplayHint(CounterDisplayHint_Memory)
126     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
127     Если (Name.IsEmpty())
129       Вызывает UE_LOGF(LogTraceServices, Warning, "Invalid counter name for counter %u.", uint32(CounterId))
130       Записывает в Name значение FString::Printf(TEXT("<noname counter %u>"), uint32(CounterId))
132     Вызывает EditableCounter->SetName(Session.StoreString(*Name))
133     Вызывает EditableCountersMap.Add(CounterId, EditableCounter)
134     Выходит из ближайшего цикла или switch — break;
136   Ветка RouteId_SetValueInt
138     Объявляет — const double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
139     Объявляет — const int64 Value = EventData.GetValue<int64>("Value");
140     Объявляет — const uint16 CounterId = EventData.GetValue<uint16>("CounterId");
141     Объявляет — IEditableCounter* FindEditableCounter = EditableCountersMap.FindRef(CounterId);
142     Если (ensure(FindEditableCounter))
144       Вызывает Session.UpdateDurationSeconds(Timestamp)
145       Вызывает FindEditableCounter->SetValue(Timestamp, Value)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка RouteId_SetValueFloat
151     Объявляет — const double Timestamp = Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle"));
152     Объявляет — const float Value = EventData.GetValue<float>("Value");
153     Объявляет — const uint16 CounterId = EventData.GetValue<uint16>("CounterId");
154     Объявляет — IEditableCounter* FindEditableCounter = EditableCountersMap.FindRef(CounterId);
155     Если (ensure(FindEditableCounter))
157       Вызывает Session.UpdateDurationSeconds(Timestamp)
158       Вызывает FindEditableCounter->SetValue(Timestamp, Value)
160     Выходит из ближайшего цикла или switch — break;
163   Ветка RouteId_TraceBwStats
164   Ветка RouteId_TraceMemStats
166     Если (!TraceStatsHelper)
168       Записывает в TraceStatsHelper значение MakeUnique<FTraceStatsHelper>(EditableCounterProvider)
170     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
171     Объявляет — const double Time = Context.EventTime.AsSecondsAbsolute(Cycle);
172     Вызывает Session.UpdateDurationSeconds(Time)
173     Если (RouteId == RouteId_TraceBwStats)
175       Объявляет — const double Delta = FMath::Max(Context.EventTime.AsSecondsAbsolute(Cycle - LastStatTimeCycle), UE_DOUBLE_SMALL_NUMBER);
176       Вызывает TraceStatsHelper->ProcessBwStatEvent(Time, Delta, EventData)
177       Записывает в LastStatTimeCycle значение Cycle
179     Иначе
181       Вызывает TraceStatsHelper->ProcessMemStatEvent(Time, EventData)
183     Выходит из ближайшего цикла или switch — break;
188 Возвращает true
```

<a id="sym-985769"></a>

## TraceServices::FCountersAnalyzer::FCountersAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.h, строка 19 · prototype

```
TraceServices::FCountersAnalyzer::FCountersAnalyzer(IAnalysisSession & Session,IEditableCounterProvider & EditableCounterProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985765)

<a id="sym-985770"></a>

## TraceServices::FCountersAnalyzer::~FCountersAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.h, строка 20 · prototype

```
TraceServices::FCountersAnalyzer::~FCountersAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985766)

<a id="sym-985771"></a>

## TraceServices::FCountersAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.h, строка 21 · prototype

```
void TraceServices::FCountersAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985767)

<a id="sym-985772"></a>

## TraceServices::FCountersAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CountersTraceAnalysis.h, строка 22 · prototype

```
bool TraceServices::FCountersAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985768)

<a id="sym-985773"></a>

## TraceServices::FCpuProfilerAnalyzer::FCpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 37 · function

```
TraceServices::FCpuProfilerAnalyzer::FCpuProfilerAnalyzer(IAnalysisSession & InSession,IEditableTimingProfilerProvider & InEditableTimingProfilerProvider,IEditableThreadProvider & InEditableThreadProvider)
```

AST · строки 37–42

```
38 Инициализирует — : Session(InSession) , EditableTimingProfilerProvider(InEditableTimingProfilerProvider) , EditableThreadProvider(InEditableThreadProvider)
41 Пустое тело функции.
```

<a id="sym-985774"></a>

## TraceServices::FCpuProfilerAnalyzer::~FCpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 46 · function

```
TraceServices::FCpuProfilerAnalyzer::~FCpuProfilerAnalyzer()
```

AST · строки 46–53

```
48 Перебор — for (auto& KV : ThreadStatesMap)
50   Объявляет — FThreadState* ThreadState = KV.Value;
51   Операция — delete ThreadState
```

<a id="sym-985775"></a>

## TraceServices::FCpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 57 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 57–71

```
59 Объявляет — auto& Builder = Context.InterfaceBuilder;
61 Вызывает Builder.RouteEvent(RouteId_EventSpec, "CpuProfiler", "EventSpec")
62 Вызывает Builder.RouteEvent(RouteId_EndThread, "CpuProfiler", "EndThread")
63 Вызывает Builder.RouteEvent(RouteId_EventBatchV3, "CpuProfiler", "EventBatchV3")
64 Вызывает Builder.RouteEvent(RouteId_EventBatchV2, "CpuProfiler", "EventBatchV2")
65 Вызывает Builder.RouteEvent(RouteId_EventBatch, "CpuProfiler", "EventBatch")
66 Вызывает Builder.RouteEvent(RouteId_EndCapture, "CpuProfiler", "EndCapture")
67 Вызывает Builder.RouteEvent(RouteId_MetadataSpec, "CpuProfiler", "MetadataSpec")
68 Вызывает Builder.RouteEvent(RouteId_Metadata, "CpuProfiler", "Metadata")
70 Вызывает Builder.RouteLoggerEvents(RouteId_CpuScope, "Cpu", true)
```

<a id="sym-985776"></a>

## TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 75 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd()
```

AST · строки 75–135

```
77 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FCpuProfilerAnalyzer"))
79 Перебор — for (auto& KV : ThreadStatesMap)
81   Объявляет — FThreadState& ThreadState = *KV.Value;
83   Если (ThreadState.LastCycle != ~0ull)
85     Объявляет — FAnalysisSessionEditScope _(Session);
86     Вызывает DispatchRemainingPendingEvents(ThreadState)
87     Вызывает EndOpenEvents(ThreadState, std::numeric_limits<double>::infinity())
90   Вызывает check(ThreadState.PendingEvents.Num() == 0)
91   Вызывает check(ThreadState.ScopeStack.Num() == 0)
94 Объявляет — bool bPossibleOutputEventTypeIssue = false;
95 Вызывает ScopeNameToTimerIdMap.ValueSort([](const FTimerInfo& A, const FTimerInfo& B) { return A.Count > B.Count; })
96 Перебор — for (auto& KV : ScopeNameToTimerIdMap)
98   Если (KV.Value.Count < 1000)
100     Выходит из ближайшего цикла или switch — break;
102   Вызывает UE_LOGF(LogTraceServices, Warning, "[CpuProfiler] Timer defined %u times! (id=%d name=\"%ls\")", KV.Value.Count, KV.Value.Id, (const TCHAR*)KV.Key)
103   Записывает в bPossibleOutputEventTypeIssue значение true
105 Если (bPossibleOutputEventTypeIssue)
107   Вызывает UE_LOGF(LogTraceServices, Warning, "[CpuProfiler] Possible incorrect use of FCpuProfilerTrace::OutputEventType()!")
110 Если (NumTimerWarnings > 0)
112   Вызывает UE_LOGF(LogTraceServices, Warning, "[CpuProfiler] Number of timer/metadata warnings: %u", NumTimerWarnings)
115 Вызывает UE_LOGF(LogTraceServices, Log, "[CpuProfiler] Analysis completed (%d threads, %d timers, %d spec ids, %llu scopes, %llu bytes, %.1f bytes/scope).", ThreadStatesMap.Num(), ScopeNameToTimerIdMap.Num(), SpecIdToTimerIdMap.Num(), TotalScopeCount, TotalEventSize, (double)TotalEventSize / (double)TotalScopeCount)
124 Перебор — for (auto& KV : ThreadStatesMap)
126   Объявляет — FThreadState* ThreadState = KV.Value;
127   Операция — delete ThreadState
129 Вызывает ThreadStatesMap.Reset()
130 Вызывает ThreadStatesMap.Shrink()
131 Вызывает SpecIdToTimerIdMap.Reset()
132 Вызывает SpecIdToTimerIdMap.Shrink()
133 Вызывает ScopeNameToTimerIdMap.Reset()
134 Вызывает ScopeNameToTimerIdMap.Shrink()
```

<a id="sym-985777"></a>

## TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd::__anon8423397d0102

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 95 · function

```
TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd::__anon8423397d0102(const FTimerInfo& A, const FTimerInfo& B)
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — []
95 Возвращает A.Count > B.Count
```

<a id="sym-985778"></a>

## TraceServices::FCpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 139 · function

```
bool TraceServices::FCpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 139–306

```
141 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FCpuProfilerAnalyzer"))
143 Объявляет — const auto& EventData = Context.EventData;
145 Выбор ветви — switch (RouteId)
148   Ветка RouteId_EventSpec
150     Вызывает OnEventSpec(Context)
151     Выходит из ближайшего цикла или switch — break;
154   Ветка RouteId_EndThread
156     Объявляет — const uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
157     Вызывает CPUPROFILER_FILTER_BY_THREAD(ThreadId, break)
158     Объявляет — FThreadState& ThreadState = GetOrAddThreadState(ThreadId);
160     Если (ThreadState.LastCycle == ~0ull)
163       Выходит из ближайшего цикла или switch — break;
167     Объявляет — FAnalysisSessionEditScope _(Session);
168     Вызывает DispatchRemainingPendingEvents(ThreadState)
171     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle", ThreadState.LastCycle);
172     Если (Cycle != 0)
174       Вызывает ensure(Cycle >= ThreadState.LastCycle)
175       Объявляет — double Timestamp = Context.EventTime.AsSeconds(Cycle);
176       Объявляет — FAnalysisSessionEditScope _(Session);
177       Вызывает Session.UpdateDurationSeconds(Timestamp)
178       Вызывает EndOpenEvents(ThreadState, Timestamp)
181     Вызывает check(ThreadState.PendingEvents.Num() == 0)
182     Вызывает check(ThreadState.ScopeStack.Num() == 0)
184     Записывает в ThreadState.LastCycle значение ~0ull
185     Выходит из ближайшего цикла или switch — break;
188   Ветка RouteId_EventBatchV3
189   Ветка RouteId_EventBatchV2
191     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
192     Вызывает CPUPROFILER_FILTER_BY_THREAD(ThreadId, break)
193     Объявляет — FThreadState& ThreadState = GetOrAddThreadState(ThreadId);
195     Если (ThreadState.LastCycle == ~0ull)
198       Выходит из ближайшего цикла или switch — break;
201     Объявляет — TArrayView<const uint8> DataView = Context.EventData.GetArrayView<uint8>("Data");
202     Объявляет — const uint32 BufferSize = DataView.Num();
203     Объявляет — const uint8* BufferPtr = DataView.GetData();
205     Вызывает ProcessBufferV2(Context.EventTime, ThreadState, BufferPtr, BufferSize, RouteId == RouteId_EventBatchV3 ? 3 : 2)
206     Если (ThreadState.LastCycle != 0)
208       Объявляет — double Timestamp = Context.EventTime.AsSeconds(ThreadState.LastCycle);
210       Объявляет — FAnalysisSessionEditScope _(Session);
211       Вызывает Session.UpdateDurationSeconds(Timestamp)
214     Обновляет TotalEventSize операцией += с BufferSize
215     Выходит из ближайшего цикла или switch — break;
218   Ветка RouteId_EventBatch
219   Ветка RouteId_EndCapture
221     Объявляет — const uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
222     Вызывает CPUPROFILER_FILTER_BY_THREAD(ThreadId, break)
223     Объявляет — FThreadState& ThreadState = GetOrAddThreadState(ThreadId);
225     Если (ThreadState.LastCycle == ~0ull)
228       Выходит из ближайшего цикла или switch — break;
231     Объявляет — TArrayView<const uint8> DataView = FTraceAnalyzerUtils::LegacyAttachmentArray("Data", Context);
232     Объявляет — const uint32 BufferSize = DataView.Num();
233     Объявляет — const uint8* BufferPtr = DataView.GetData();
235     Вызывает ProcessBuffer(Context.EventTime, ThreadState, BufferPtr, BufferSize)
237     Если (RouteId == RouteId_EndCapture)
239       Объявляет — FAnalysisSessionEditScope _(Session);
240       Вызывает DispatchRemainingPendingEvents(ThreadState)
241       Если (ThreadState.LastCycle != 0)
243         Объявляет — double Timestamp = Context.EventTime.AsSeconds(ThreadState.LastCycle);
244         Вызывает Session.UpdateDurationSeconds(Timestamp)
245         Вызывает EndOpenEvents(ThreadState, Timestamp)
247       Записывает в ThreadState.LastCycle значение ~0ull
249     Иначе
249       Если (ThreadState.LastCycle != 0)
251         Объявляет — double Timestamp = Context.EventTime.AsSeconds(ThreadState.LastCycle);
252         Объявляет — FAnalysisSessionEditScope _(Session);
253         Вызывает Session.UpdateDurationSeconds(Timestamp)
256     Обновляет TotalEventSize операцией += с BufferSize
257     Выходит из ближайшего цикла или switch — break;
260   Ветка RouteId_CpuScope
261     Если (Style == EStyle::EnterScope)
263       Вызывает OnCpuScopeEnter(Context)
265     Иначе
267       Вызывает OnCpuScopeLeave(Context)
269     Выходит из ближайшего цикла или switch — break;
271   Ветка RouteId_MetadataSpec
272     Вызывает OnMetadataSpec(Context)
273     Выходит из ближайшего цикла или switch — break;
275   Ветка RouteId_Metadata
277     Объявляет — uint32 MetadataId = Context.EventData.GetValue<uint32>("Id");
278     Объявляет — uint32 SpecId = Context.EventData.GetValue<uint32>("SpecId");
279     Объявляет — TArray<uint8> Metadata(EventData.GetArrayView<uint8>("Metadata"));
281     Объявляет — uint32 TimerId = GetOrAddTimer(SpecId);
283     Если (ensure(Metadata.Num() > 0))
286       Объявляет — const uint32* FoundMetadataTimerId = MetadataIdToTimerIdMap.Find(MetadataId);
287       Если (FoundMetadataTimerId == nullptr)
289         Объявляет — FAnalysisSessionEditScope _(Session);
290         Записывает в TimerId значение EditableTimingProfilerProvider.AddMetadata(TimerId, MoveTemp(Metadata))
291         Вызывает MetadataIdToTimerIdMap.Add(MetadataId, TimerId)
293       Иначе
296         Объявляет — FAnalysisSessionEditScope _(Session);
297         Вызывает EditableTimingProfilerProvider.SetMetadata(*FoundMetadataTimerId, MoveTemp(Metadata), TimerId)
300     Выходит из ближайшего цикла или switch — break;
305 Возвращает true
```

<a id="sym-985779"></a>

## TraceServices::FCpuProfilerAnalyzer::ProcessBuffer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 310 · function

```
void TraceServices::FCpuProfilerAnalyzer::ProcessBuffer(const FEventTime & EventTime,FThreadState & ThreadState,const uint8 * BufferPtr,uint32 BufferSize)
```

AST · строки 310–395

```
312 Объявляет — FAnalysisSessionEditScope _(Session);
314 Объявляет — uint64 LastCycle = ThreadState.LastCycle;
316 Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] ProcessBuffer %llu (%.9f)\n"), ThreadState.ThreadId, LastCycle, EventTime.AsSeconds(LastCycle))
318 Вызывает check(EventTime.GetTimestamp() == 0)
319 Объявляет — const uint64 BaseCycle = EventTime.AsCycle64();
321 Объявляет — int32 RemainingPending = ThreadState.PendingEvents.Num();
322 Объявляет — const FPendingEvent* PendingCursor = ThreadState.PendingEvents.GetData();
324 Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
325 Цикл с условием — while (BufferPtr < BufferEnd)
327   Объявляет — uint64 DecodedCycle = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
328   Объявляет — uint64 ActualCycle = (DecodedCycle >> 1);
332   Если (ActualCycle < LastCycle)
334     Обновляет ActualCycle операцией += с LastCycle
339   Если (ActualCycle < BaseCycle)
341     Обновляет ActualCycle операцией += с BaseCycle
345   Вызывает DispatchPendingEvents(LastCycle, ActualCycle, ThreadState, PendingCursor, RemainingPending, (DecodedCycle & 1ull) != 0)
347   Объявляет — double ActualTime = EventTime.AsSeconds(ActualCycle);
349   Если (DecodedCycle & 1ull)
351     Объявляет — uint32 SpecId = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
352     Объявляет — uint32 TimerId = GetOrAddTimer(SpecId);
354     Объявляет — FEventScopeState& ScopeState = ThreadState.ScopeStack.AddDefaulted_GetRef();
355     Записывает в ScopeState.StartCycle значение ActualCycle
356     Записывает в ScopeState.EventTypeId значение TimerId
358     Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u]  B=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
359     Объявляет — FTimingProfilerEvent Event;
360     Записывает в Event.TimerIndex значение TimerId
361     Вызывает ThreadState.Timeline->AppendBeginEvent(ActualTime, Event)
362     Вызывает CPUPROFILER_DEBUG_BEGIN_EVENT(ActualTime, Event)
364   Иначе
368     Если (ThreadState.ScopeStack.Num() > 0)
370       Вызывает ThreadState.ScopeStack.Pop()
371       Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u]  E=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
372       Вызывает ThreadState.Timeline->AppendEndEvent(ActualTime)
373       Вызывает CPUPROFILER_DEBUG_END_EVENT(ActualTime)
377   Вызывает check(ActualCycle > 0)
378   Записывает в LastCycle значение ActualCycle
380 Вызывает check(BufferPtr == BufferEnd)
382 Если (RemainingPending == 0)
385   Вызывает ThreadState.PendingEvents.Reset()
387 Иначе
389   Объявляет — const int32 NumEventsToRemove = ThreadState.PendingEvents.Num() - RemainingPending;
390   Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] MetaEvents: %d added, %d still pending\n"), ThreadState.ThreadId, NumEventsToRemove, RemainingPending)
391   Вызывает ThreadState.PendingEvents.RemoveAt(0, NumEventsToRemove)
394 Записывает в ThreadState.LastCycle значение LastCycle
```

<a id="sym-985780"></a>

## TraceServices::FCpuProfilerAnalyzer::ProcessBufferV2

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 399 · function

```
void TraceServices::FCpuProfilerAnalyzer::ProcessBufferV2(const FEventTime & EventTime,FThreadState & ThreadState,const uint8 * BufferPtr,uint32 BufferSize,int32 Version)
```

AST · строки 399–635

```
401 Объявляет — FAnalysisSessionEditScope _(Session);
403 Объявляет — uint64 LastCycle = ThreadState.LastCycle;
405 Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] ProcessBuffer %llu (%.9f)\n"), ThreadState.ThreadId, LastCycle, EventTime.AsSeconds(LastCycle))
407 Вызывает check(EventTime.GetTimestamp() == 0)
408 Объявляет — const uint64 BaseCycle = EventTime.AsCycle64();
410 Объявляет — int32 RemainingPending = ThreadState.PendingEvents.Num();
411 Объявляет — const FPendingEvent* PendingCursor = ThreadState.PendingEvents.GetData();
413 Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
414 Цикл с условием — while (BufferPtr < BufferEnd)
416   Объявляет — uint64 DecodedCycle = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
417   Объявляет — uint64 ActualCycle = (DecodedCycle >> 2);
421   Если (ActualCycle < LastCycle)
423     Обновляет ActualCycle операцией += с LastCycle
428   Если (ActualCycle < BaseCycle)
430     Обновляет ActualCycle операцией += с BaseCycle
434   Вызывает DispatchPendingEvents(LastCycle, ActualCycle, ThreadState, PendingCursor, RemainingPending, (DecodedCycle & 1ull) != 0)
436   Объявляет — double ActualTime = EventTime.AsSeconds(ActualCycle);
438   Если (DecodedCycle & 2ull)
440     Объявляет — constexpr uint32 CoroutineSpecId = (1u << 31u) - 1u;
441     Объявляет — constexpr uint32 CoroutineUnknownSpecId = (1u << 31u) - 2u;
443     Если (DecodedCycle & 1ull)
445       Объявляет — uint64 CoroutineId = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
446       Объявляет — uint32 TimerScopeDepth = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
450       Если (CoroutineTimerId == ~0u)
452         Записывает в CoroutineTimerId значение AddCpuTimer(CoroutineSpecId, TEXT("Coroutine"))
455       Объявляет — TArray<uint8> CborData;
457       Вызывает CborData.Reserve(256)
458       Объявляет — FMemoryWriter MemoryWriter(CborData, false, true);
459       Объявляет — FCborWriter CborWriter(&MemoryWriter, ECborEndianness::StandardCompliant);
460       Вызывает CborWriter.WriteContainerStart(ECborCode::Map, 2)
461       Вызывает CborWriter.WriteValue("Id", 2)
462       Вызывает CborWriter.WriteValue(CoroutineId)
463       Вызывает CborWriter.WriteValue("C", 1)
464       Вызывает CborWriter.WriteValue(false)
466       Объявляет — uint32 MetadataTimerId = EditableTimingProfilerProvider.AddMetadata(CoroutineTimerId, MoveTemp(CborData));
468       Объявляет — FEventScopeState& ScopeState = ThreadState.ScopeStack.AddDefaulted_GetRef();
469       Записывает в ScopeState.StartCycle значение ActualCycle
470       Записывает в ScopeState.EventTypeId значение MetadataTimerId
472       Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] *B=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
473       Объявляет — FTimingProfilerEvent Event;
474       Записывает в Event.TimerIndex значение MetadataTimerId
475       Вызывает ThreadState.Timeline->AppendBeginEvent(ActualTime, Event)
476       Вызывает CPUPROFILER_DEBUG_BEGIN_EVENT(ActualTime, Event)
481       Если (CoroutineUnknownTimerId == ~0u)
483         Записывает в CoroutineUnknownTimerId значение AddCpuTimer(CoroutineUnknownSpecId, TEXT("<unknown>"))
487       Цикл — for (uint32 i = 0; i < TimerScopeDepth; ++i)
489         Объявляет — FEventScopeState& ScopeState = ThreadState.ScopeStack.AddDefaulted_GetRef();
490         Записывает в ScopeState.StartCycle значение ActualCycle
491         Записывает в ScopeState.EventTypeId значение CoroutineUnknownTimerId
493         Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] +B=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
494         Объявляет — FTimingProfilerEvent Event;
495         Записывает в Event.TimerIndex значение CoroutineUnknownTimerId
496         Вызывает ThreadState.Timeline->AppendBeginEvent(ActualTime, Event)
497         Вызывает CPUPROFILER_DEBUG_BEGIN_EVENT(ActualTime, Event)
501     Иначе
503       Объявляет — uint32 TimerScopeDepth = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
505       Если (TimerScopeDepth != 0)
510         Цикл — for (uint32 i = 0; i < TimerScopeDepth; ++i)
514           Если (ThreadState.ScopeStack.Num() > 0)
516             Вызывает ThreadState.ScopeStack.Pop()
517             Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] +E=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
518             Вызывает ThreadState.Timeline->AppendEndEvent(ActualTime)
519             Вызывает CPUPROFILER_DEBUG_END_EVENT(ActualTime)
524         Если (ThreadState.ScopeStack.Num() > 0)
526           Объявляет — uint32 MetadataTimerId = ThreadState.ScopeStack.Top().EventTypeId;
527           Объявляет — TArrayView<uint8> Metadata = EditableTimingProfilerProvider.GetEditableMetadata(MetadataTimerId);
528           Если (ensure(Metadata.Num() > 0))
531             Записывает в Metadata.GetData()[Metadata.Num() - 1] значение (uint8)(ECborCode::Prim | ECborCode::True)
540       Если (ThreadState.ScopeStack.Num() > 0)
542         Вызывает ThreadState.ScopeStack.Pop()
543         Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] *E=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
544         Вызывает ThreadState.Timeline->AppendEndEvent(ActualTime)
545         Вызывает CPUPROFILER_DEBUG_END_EVENT(ActualTime)
550   Иначе
552     Если (DecodedCycle & 1ull)
554       Объявляет — uint32 SpecId = IntCastChecked<uint32>(FTraceAnalyzerUtils::Decode7bit(BufferPtr));
556       Объявляет — uint32 TimerId = 0;
557       Если (Version == 3)
559         Если (SpecId & 1u)
562           Объявляет — uint32 MetadataId = SpecId >> 1;
563           Объявляет — uint32* TimerIdPtr = MetadataIdToTimerIdMap.Find(MetadataId);
564           Если (TimerIdPtr == nullptr)
566             Объявляет — constexpr uint32 MetadataUnknownSpecId = (1u << 31u) - 3u;
567             Если (MetadataUnknownTimerId == ~0u)
569               Записывает в MetadataUnknownTimerId значение AddCpuTimer(MetadataUnknownSpecId, TEXT("<unknown>"))
573             Записывает в TimerId значение EditableTimingProfilerProvider.AddMetadata(MetadataUnknownTimerId, TArray<uint8>())
574             Вызывает MetadataIdToTimerIdMap.Add(MetadataId, TimerId)
576           Иначе
578             Записывает в TimerId значение *TimerIdPtr
581         Иначе
584           Записывает в SpecId значение SpecId >> 1
585           Записывает в TimerId значение GetOrAddTimer(SpecId)
588       Иначе
590         Записывает в TimerId значение GetOrAddTimer(SpecId)
593       Объявляет — FEventScopeState& ScopeState = ThreadState.ScopeStack.AddDefaulted_GetRef();
594       Записывает в ScopeState.StartCycle значение ActualCycle
595       Записывает в ScopeState.EventTypeId значение TimerId
597       Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u]  B=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
598       Объявляет — FTimingProfilerEvent Event;
599       Записывает в Event.TimerIndex значение TimerId
600       Вызывает ThreadState.Timeline->AppendBeginEvent(ActualTime, Event)
601       Вызывает CPUPROFILER_DEBUG_BEGIN_EVENT(ActualTime, Event)
603     Иначе
607       Если (ThreadState.ScopeStack.Num() > 0)
609         Вызывает ThreadState.ScopeStack.Pop()
610         Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u]  E=%llu (%.9f)\n"), ThreadState.ThreadId, ActualCycle, ActualTime)
611         Вызывает ThreadState.Timeline->AppendEndEvent(ActualTime)
612         Вызывает CPUPROFILER_DEBUG_END_EVENT(ActualTime)
617   Вызывает check(ActualCycle > 0)
618   Записывает в LastCycle значение ActualCycle
620 Вызывает check(BufferPtr == BufferEnd)
622 Если (RemainingPending == 0)
625   Вызывает ThreadState.PendingEvents.Reset()
627 Иначе
629   Объявляет — const int32 NumEventsToRemove = ThreadState.PendingEvents.Num() - RemainingPending;
630   Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] MetaEvents: %d added, %d still pending\n"), ThreadState.ThreadId, NumEventsToRemove, RemainingPending)
631   Вызывает ThreadState.PendingEvents.RemoveAt(0, NumEventsToRemove)
634 Записывает в ThreadState.LastCycle значение LastCycle
```

<a id="sym-985781"></a>

## TraceServices::FCpuProfilerAnalyzer::DispatchPendingEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 639 · function

```
void TraceServices::FCpuProfilerAnalyzer::DispatchPendingEvents(uint64 & LastCycle,uint64 CurrentCycle,FThreadState & ThreadState,const FPendingEvent * & PendingCursor,int32 & RemainingPending,bool bIsBeginEvent)
```

AST · строки 639–705

```
647 Если (ThreadState.bShouldIgnorePendingEvents)
649   Обновляет PendingCursor операцией += с RemainingPending
650   Записывает в RemainingPending значение 0
651   Завершает вызов без значения
654 Цикл — for (; RemainingPending > 0; RemainingPending--, PendingCursor++)
656   Объявляет — bool bEnter = true;
657   Объявляет — uint64 PendingCycle = PendingCursor->Cycle;
658   Если (int64(PendingCycle) < 0)
660     Записывает в PendingCycle значение ~PendingCycle
661     Записывает в bEnter значение false
664   Если ((PendingCycle > CurrentCycle) || (PendingCycle == CurrentCycle && !bIsBeginEvent))
667     Выходит из ближайшего цикла или switch — break;
670   Если (PendingCycle < LastCycle)
676     Записывает в ThreadState.bShouldIgnorePendingEvents значение true
677     Обновляет PendingCursor операцией += с RemainingPending
678     Записывает в RemainingPending значение 0
679     Вызывает UE_LOGF(LogTraceServices, Error, "[CpuProfiler] Detected non-monotonically increasing timestamp. Further CPU timing events with metadata are ignored on thread %u.", ThreadState.ThreadId)
680     Выходит из ближайшего цикла или switch — break;
684   Записывает в LastCycle значение PendingCycle
686   Объявляет — double PendingTime = PendingCursor->Time;
688   Если (bEnter)
690     Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] >B=%llu (%.9f)\n"), ThreadState.ThreadId, PendingCycle, PendingTime)
691     Объявляет — FTimingProfilerEvent Event;
692     Записывает в Event.TimerIndex значение PendingCursor->TimerId
693     Вызывает ThreadState.Timeline->AppendBeginEvent(PendingTime, Event)
694     Вызывает CPUPROFILER_DEBUG_BEGIN_EVENT(PendingTime, Event)
696   Иначе
698     Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] >E=%llu (%.9f)\n"), ThreadState.ThreadId, PendingCycle, PendingTime)
699     Вызывает ThreadState.Timeline->AppendEndEvent(PendingTime)
700     Вызывает CPUPROFILER_DEBUG_END_EVENT(PendingTime)
704 Записывает в ThreadState.LastCycle значение LastCycle
```

<a id="sym-985782"></a>

## TraceServices::FCpuProfilerAnalyzer::DispatchRemainingPendingEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 709 · function

```
void TraceServices::FCpuProfilerAnalyzer::DispatchRemainingPendingEvents(FThreadState & ThreadState)
```

AST · строки 709–720

```
711 Объявляет — int32 RemainingPending = ThreadState.PendingEvents.Num();
712 Если (RemainingPending > 0)
714   Объявляет — uint64 LastCycle = ThreadState.LastCycle;
715   Объявляет — const FPendingEvent* PendingCursor = ThreadState.PendingEvents.GetData();
716   Вызывает DispatchPendingEvents(LastCycle, ~0ull, ThreadState, PendingCursor, RemainingPending, true)
717   Вызывает check(RemainingPending == 0)
718   Вызывает ThreadState.PendingEvents.Reset()
```

<a id="sym-985783"></a>

## TraceServices::FCpuProfilerAnalyzer::EndOpenEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 724 · function

```
void TraceServices::FCpuProfilerAnalyzer::EndOpenEvents(FThreadState & ThreadState,double Timestamp)
```

AST · строки 724–733

```
726 Цикл с условием — while (ThreadState.ScopeStack.Num())
728   Вызывает ThreadState.ScopeStack.Pop()
729   Вызывает CPUPROFILER_DEBUG_LOGF(TEXT("[%u] ~E=%llu (%.9f)\n"), ThreadState.ThreadId, ThreadState.LastCycle, Timestamp)
730   Вызывает ThreadState.Timeline->AppendEndEvent(Timestamp)
731   Вызывает CPUPROFILER_DEBUG_END_EVENT(Timestamp)
```

<a id="sym-985784"></a>

## TraceServices::FCpuProfilerAnalyzer::OnCpuScopeEnter

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 737 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnCpuScopeEnter(const FOnEventContext & Context)
```

AST · строки 737–795

```
739 Если (Context.EventTime.GetTimestamp() == 0)
741   Завершает вызов без значения
744 Объявляет — uint32 ThreadId = Context.ThreadInfo.GetId();
745 Вызывает CPUPROFILER_FILTER_BY_THREAD(ThreadId, return)
746 Объявляет — FThreadState& ThreadState = GetOrAddThreadState(ThreadId);
748 Если (ThreadState.bShouldIgnorePendingEvents)
750   Завершает вызов без значения
753 Объявляет — uint32 SpecId = Context.EventData.GetTypeInfo().GetId();
754 Записывает в SpecId значение ~SpecId
756 Объявляет — uint32 TimerId;
757 Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
759   Записывает в TimerId значение *FoundTimerIdBySpecId
761 Иначе
763   Вызывает CPUPROFILER_LOG_API_L2(TEXT("[CpuProfiler] OnCpuScopeEnter with a new timer"))
764   Объявляет — FString ScopeName;
765   Обновляет ScopeName операцией += с Context.EventData.GetTypeInfo().GetName()
766   Записывает в TimerId значение DefineUniqueTimer(SpecId, *ScopeName, nullptr, 0)
769 Объявляет — TArray<uint8> CborData;
770 Вызывает Context.EventData.SerializeToCbor(CborData)
771 Если (ensure(CborData.Num() > 0))
773   Объявляет — FAnalysisSessionEditScope _(Session);
774   Записывает в TimerId значение EditableTimingProfilerProvider.AddMetadata(TimerId, MoveTemp(CborData))
777 Объявляет — uint64 Cycle = Context.EventTime.AsCycle64();
778 Объявляет — double Time = Context.EventTime.AsSeconds();
780 Если (ensure(Cycle >= ThreadState.LastCycle))
782   Вызывает check(ThreadState.LastPendingEventTime <= Time)
783   Записывает в ThreadState.LastPendingEventTime значение Time
784   Вызывает ThreadState.PendingEvents.Add({ Cycle, Time, TimerId })
786 Иначе
792   Записывает в ThreadState.bShouldIgnorePendingEvents значение true
793   Вызывает UE_LOGF(LogTraceServices, Error, "[CpuProfiler] Detected scope enter event non-monotonically increasing timestamp. Further CPU timing events with metadata are ignored on thread %u.", ThreadState.ThreadId)
```

<a id="sym-985785"></a>

## TraceServices::FCpuProfilerAnalyzer::OnCpuScopeLeave

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 799 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnCpuScopeLeave(const FOnEventContext & Context)
```

AST · строки 799–833

```
801 Если (Context.EventTime.GetTimestamp() == 0)
803   Завершает вызов без значения
806 Объявляет — uint32 ThreadId = Context.ThreadInfo.GetId();
807 Вызывает CPUPROFILER_FILTER_BY_THREAD(ThreadId, return)
808 Объявляет — FThreadState& ThreadState = GetOrAddThreadState(ThreadId);
810 Если (ThreadState.bShouldIgnorePendingEvents)
812   Завершает вызов без значения
815 Объявляет — uint64 Cycle = Context.EventTime.AsCycle64();
816 Объявляет — double Time = Context.EventTime.AsSeconds();
818 Если (ensure(Cycle >= ThreadState.LastCycle))
820   Вызывает check(ThreadState.LastPendingEventTime <= Time)
821   Записывает в ThreadState.LastPendingEventTime значение Time
822   Вызывает ThreadState.PendingEvents.Add({ ~Cycle, Time, 0 })
824 Иначе
830   Записывает в ThreadState.bShouldIgnorePendingEvents значение true
831   Вызывает UE_LOGF(LogTraceServices, Error, "[CpuProfiler] Detected scope leave event with non-monotonically increasing timestamp. Further CPU timing events with metadata are ignored on thread %u.", ThreadState.ThreadId)
```

<a id="sym-985786"></a>

## TraceServices::FCpuProfilerAnalyzer::OnEventSpec

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 837 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnEventSpec(const FOnEventContext & Context)
```

AST · строки 837–888

```
839 Объявляет — const auto& EventData = Context.EventData;
841 Объявляет — uint32 SpecId = EventData.GetValue<uint32>("Id");
843 Объявляет — const TCHAR* TimerName = nullptr;
844 Объявляет — FString Name;
845 Если (EventData.GetString("Name", Name))
847   Записывает в TimerName значение *Name
849 Иначе
851   Объявляет — uint8 CharSize = EventData.GetValue<uint8>("CharSize");
852   Если (CharSize == sizeof(ANSICHAR))
854     Объявляет — const ANSICHAR* AnsiName = reinterpret_cast<const ANSICHAR*>(EventData.GetAttachment());
855     Записывает в Name значение StringCast<TCHAR>(AnsiName).Get()
856     Записывает в TimerName значение *Name
858   Иначе
858     Если (CharSize == 0 || CharSize == sizeof(TCHAR))
860       Записывает в TimerName значение reinterpret_cast<const TCHAR*>(EventData.GetAttachment())
862     Иначе
864       Записывает в Name значение FString::Printf(TEXT("<invalid %u>"), SpecId)
865       Записывает в TimerName значение *Name
869 Если (TimerName[0] == 0)
871   Записывает в Name значение FString::Printf(TEXT("<noname %u>"), SpecId)
872   Записывает в TimerName значение *Name
875 Объявляет — FString File;
876 Объявляет — uint32 Line = 0;
877 Если (EventData.GetString("File", File) && !File.IsEmpty())
879   Записывает в Line значение EventData.GetValue<uint32>("Line")
881 Объявляет — const TCHAR* FileName = !File.IsEmpty() ? *File : nullptr;
883 Вызывает CPUPROFILER_LOG_API_L2(TEXT("[CpuProfiler] EventSpec Id=%u Name=\"%ls\" File=\"%ls\" Line=%u"), SpecId, TimerName, FileName ? FileName : TEXT("N/A"), Line)
886 Объявляет — const TCHAR* StoredTimerName = Session.StoreString(TimerName);
887 Вызывает DefineMergedTimer(SpecId, StoredTimerName, FileName, Line)
```

<a id="sym-985787"></a>

## TraceServices::FCpuProfilerAnalyzer::OnMetadataSpec

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 892 · function

```
void TraceServices::FCpuProfilerAnalyzer::OnMetadataSpec(const FOnEventContext & Context)
```

AST · строки 892–1024

```
894 Объявляет — const auto& EventData = Context.EventData;
896 Объявляет — uint32 SpecId = EventData.GetValue<uint32>("Id");
898 Объявляет — FString Name, NameFormat;
899 Вызывает EventData.GetString("Name", Name)
900 Вызывает EventData.GetString("NameFormat", NameFormat)
901 Объявляет — TArrayView<const uint8> FieldNames = EventData.GetArrayView<uint8>("FieldNames");
903 Вызывает CPUPROFILER_LOG_API_L2(TEXT("[CpuProfiler] MetadataSpec Id=%u Name=\"%ls\" NameFormat=\"%ls\" Fields[]={%u bytes}"), SpecId, *Name, *NameFormat, FieldNames.Num())
906 Если (Name.Compare(NameFormat) == 0)
908   Вызывает Name.Empty()
911 Объявляет — int Index = 0;
912 Цикл с условием — while (Index < NameFormat.Len() && Index < Name.Len())
914   Если (Name[Index] != NameFormat[Index])
916     Выходит из ближайшего цикла или switch — break;
919   Операция — ++Index
922 Если (Index > 1)
924   Вызывает NameFormat.MidInline(Index)
927 Если (Name.IsEmpty())
929   Объявляет — const FString Separators = TEXT("% (=");
930   Записывает в Index значение 0
931   Объявляет — bool bIsInFormatSpecifier = false;
932   Цикл с условием — while (Index < NameFormat.Len())
934     Объявляет — int32 SpecIndex = -1;
935     Если (Separators.FindChar(NameFormat[Index], SpecIndex))
937       Записывает в Name значение NameFormat.Left(Index)
938       Вызывает NameFormat.MidInline(Index)
939       Выходит из ближайшего цикла или switch — break;
942     Операция — ++Index
945   Если (Name.IsEmpty())
947     Если (!NameFormat.IsEmpty())
949       Записывает в Name значение NameFormat
950       Вызывает NameFormat.Empty()
952     Иначе
954       Записывает в Name значение Session.StoreString(TEXT("Unknown"))
959 Объявляет — FMetadataSpec Spec;
960 Если (!NameFormat.IsEmpty())
962   Записывает в Spec.Format значение Session.StoreString(NameFormat)
965 Если (FieldNames.Num() > 0)
967   Объявляет — FMemoryReaderView MemoryReader(FieldNames);
968   Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
969   Объявляет — FCborContext CborContext;
971   Цикл с условием — while (CborReader.ReadNext(CborContext))
973     Если (CborContext.MajorType() == ECborCode::TextString)
975       Объявляет — FString Field = CborContext.AsString();
976       Вызывает Spec.FieldNames.Add(Session.StoreString(Field))
981 Объявляет — uint32 TimerId;
982 Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
984   Записывает в TimerId значение *FoundTimerIdBySpecId
986   Объявляет — FAnalysisSessionEditScope _(Session);
987   Вызывает SetTimerName(SpecId, TimerId, *Name)
989 Иначе
991   Вызывает CPUPROFILER_LOG_API_L2(TEXT("[CpuProfiler] MetadataSpec with a new timer"))
992   Записывает в TimerId значение DefineUniqueTimer(SpecId, *Name, nullptr, 0)
995 Если (Spec.FieldNames.Num() > 0 || Spec.Format != nullptr)
997   Объявляет — FAnalysisSessionEditScope _(Session);
999   Объявляет — uint32 MetadataSpecId = EditableTimingProfilerProvider.AddMetadataSpec(MoveTemp(Spec));
1001   Объявляет — const ITimingProfilerProvider* TimingProfilerProvider = EditableTimingProfilerProvider.GetReadProvider();
1002   Если (TimingProfilerProvider)
1004     Объявляет — const ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1005     Объявляет — const FTimingProfilerTimer* PreviousTimer = TimerReader.GetTimer(TimerId);
1006     Если (PreviousTimer && PreviousTimer->HasValidMetadataSpecId())
1008       Записывает в TimerId значение AddCpuTimer(SpecId, *Name, PreviousTimer->File, PreviousTimer->Line)
1010       Если (++NumTimerWarnings < NumMaxWarnings)
1012         Объявляет — const FMetadataSpec* PreviousMetadataSpec = TimingProfilerProvider->GetMetadataSpec(PreviousTimer->MetadataSpecId);
1013         Вызывает check(PreviousMetadataSpec)
1014         Вызывает UE_LOGF(LogTraceServices, Warning, "[CpuProfiler] MetadataSpec -- de-duplicated timer for SpecId %u -- old: %u (%ls) metadata=\"%ls\" (%d fields) --> new: %u (%ls) metadata=\"%ls\" (%d fields) !!!", SpecId, PreviousTimer->Id, PreviousTimer->Name, PreviousMetadataSpec->Format, PreviousMetadataSpec->FieldNames.Num(), TimerId, *Name, Spec.Format, Spec.FieldNames.Num())
1022   Вызывает EditableTimingProfilerProvider.SetMetadataSpec(TimerId, MetadataSpecId)
```

<a id="sym-985788"></a>

## TraceServices::FCpuProfilerAnalyzer::GetOrAddTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1028 · function

```
uint32 TraceServices::FCpuProfilerAnalyzer::GetOrAddTimer(uint32 SpecId)
```

AST · строки 1028–1040

```
1030 Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
1032   Возвращает *FoundTimerIdBySpecId
1038 Объявляет — FAnalysisSessionEditScope _(Session);
1039 Возвращает AddCpuTimer(SpecId, *FString::Printf(TEXT("<unknown %u>"), SpecId))
```

<a id="sym-985789"></a>

## TraceServices::FCpuProfilerAnalyzer::AddCpuTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1044 · function

```
uint32 TraceServices::FCpuProfilerAnalyzer::AddCpuTimer(uint32 SpecId,const TCHAR * TimerName,const TCHAR * File,uint32 Line)
```

AST · строки 1044–1057

```
1046 Вызывает Session.WriteAccessCheck()
1049 Объявляет — uint32 TimerId = EditableTimingProfilerProvider.AddCpuTimer(TimerName, File, Line);
1052 Вызывает SpecIdToTimerIdMap.Add(SpecId, TimerId)
1054 Вызывает CPUPROFILER_LOG_API_L3(TEXT("[CpuProfiler] --> AddCpuTimer(SpecId=%u, Name=\"%ls\") --> TimerId=%u"), SpecId, TimerName, TimerId)
1056 Возвращает TimerId
```

<a id="sym-985790"></a>

## TraceServices::FCpuProfilerAnalyzer::DefineMergedTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1061 · function

```
uint32 TraceServices::FCpuProfilerAnalyzer::DefineMergedTimer(uint32 SpecId,const TCHAR * StoredTimerName,const TCHAR * File,uint32 Line)
```

AST · строки 1061–1114

```
1069 Объявляет — uint32 TimerId;
1072 Объявляет — FTimerInfo* FoundTimerIdByName = ScopeNameToTimerIdMap.Find((uint64)StoredTimerName);
1073 Если (FoundTimerIdByName)
1076   Операция — ++(FoundTimerIdByName->Count)
1079   Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
1082     Записывает в TimerId значение *FoundTimerIdBySpecId
1085     Объявляет — FAnalysisSessionEditScope _(Session);
1086     Вызывает SetTimerName(SpecId, TimerId, StoredTimerName)
1087     Вызывает EditableTimingProfilerProvider.SetTimerLocation(TimerId, File, Line)
1093   Иначе
1096     Записывает в TimerId значение FoundTimerIdByName->Id
1099     Вызывает SpecIdToTimerIdMap.Add(SpecId, TimerId)
1102   Возвращает TimerId
1104 Иначе
1107   Записывает в TimerId значение DefineUniqueTimer(SpecId, StoredTimerName, File, Line)
1110   Вызывает ScopeNameToTimerIdMap.Add((uint64)StoredTimerName, { TimerId, 1 })
1113 Возвращает TimerId
```

<a id="sym-985791"></a>

## TraceServices::FCpuProfilerAnalyzer::DefineUniqueTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1118 · function

```
uint32 TraceServices::FCpuProfilerAnalyzer::DefineUniqueTimer(uint32 SpecId,const TCHAR * TimerName,const TCHAR * File,uint32 Line)
```

AST · строки 1118–1141

```
1120 Объявляет — uint32 TimerId;
1123 Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
1126   Записывает в TimerId значение *FoundTimerIdBySpecId
1129   Объявляет — FAnalysisSessionEditScope _(Session);
1130   Вызывает SetTimerName(SpecId, TimerId, TimerName)
1131   Вызывает EditableTimingProfilerProvider.SetTimerLocation(TimerId, File, Line)
1133 Иначе
1136   Объявляет — FAnalysisSessionEditScope _(Session);
1137   Записывает в TimerId значение AddCpuTimer(SpecId, TimerName, File, Line)
1140 Возвращает TimerId
```

<a id="sym-985792"></a>

## TraceServices::FCpuProfilerAnalyzer::GetTimerName

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1145 · function

```
const TCHAR * TraceServices::FCpuProfilerAnalyzer::GetTimerName(uint32 TimerId) const
```

AST · строки 1145–1158

```
1147 Объявляет — const ITimingProfilerProvider* TimingProfilerProvider = EditableTimingProfilerProvider.GetReadProvider();
1148 Если (TimingProfilerProvider)
1150   Объявляет — const ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider->GetTimerReader();
1151   Объявляет — const FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerId);
1152   Если (Timer)
1154     Возвращает Timer->Name
1157 Возвращает nullptr
```

<a id="sym-985793"></a>

## TraceServices::FCpuProfilerAnalyzer::SetTimerName

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1162 · function

```
void TraceServices::FCpuProfilerAnalyzer::SetTimerName(uint32 SpecId,uint32 TimerId,const TCHAR * TimerName)
```

AST · строки 1162–1182

```
1164 Ветка препроцессора — #if CPUPROFILER_DETECT_TIMER_NAME_CHANGE
1165   Объявляет — const TCHAR* PrevTimerName = GetTimerName(TimerId);
1168 Вызывает Session.WriteAccessCheck()
1169 Вызывает EditableTimingProfilerProvider.SetTimerName(TimerId, TimerName)
1171 Ветка препроцессора — #if CPUPROFILER_DETECT_TIMER_NAME_CHANGE
1172   Объявляет — const TCHAR* NewTimerName = GetTimerName(TimerId);
1173   Если (PrevTimerName != nullptr && PrevTimerName != NewTimerName && PrevTimerName[0] != TEXT('<'))
1175     Вызывает UE_LOGF(LogTraceServices, Warning, "[CpuProfiler] --> SetTimerName(SpecId=%u, TimerId=%u, Name=\"%ls\") : name was \"%ls\" !!!", SpecId, TimerId, TimerName, PrevTimerName)
1177   Иначе
1179     Вызывает CPUPROFILER_LOG_API_L2(TEXT("[CpuProfiler] --> SetTimerName(SpecId=%u, TimerId=%u, Name=\"%ls\""), SpecId, TimerId, TimerName)
```

<a id="sym-985794"></a>

## TraceServices::FCpuProfilerAnalyzer::GetOrAddThreadState

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.cpp, строка 1186 · function

```
FCpuProfilerAnalyzer::FThreadState & TraceServices::FCpuProfilerAnalyzer::GetOrAddThreadState(uint32 ThreadId)
```

Границы Ctags · строки 1186–1203

```
1188 Объявляет — FThreadState* ThreadState = ThreadStatesMap.FindRef(ThreadId);
1189 Если (!ThreadState)
1191   Объявляет — FAnalysisSessionEditScope _(Session);
1193   Записывает в ThreadState значение new FThreadState()
1194   Записывает в ThreadState->ThreadId значение ThreadId
1195   Записывает в ThreadState->Timeline значение &EditableTimingProfilerProvider.GetCpuThreadEditableTimeline(ThreadId)
1196   Вызывает ThreadStatesMap.Add(ThreadId, ThreadState)
1200   Вызывает EditableThreadProvider.AddThread(ThreadId, nullptr, TPri_Normal)
1202 Возвращает *ThreadState
```

<a id="sym-985795"></a>

## TraceServices::FCpuProfilerAnalyzer::FCpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 27 · prototype

```
TraceServices::FCpuProfilerAnalyzer::FCpuProfilerAnalyzer(IAnalysisSession & Session,IEditableTimingProfilerProvider & InEditableTimingProfilerProvider,IEditableThreadProvider & InEditableThreadProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985773)

<a id="sym-985796"></a>

## TraceServices::FCpuProfilerAnalyzer::~FCpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 28 · prototype

```
TraceServices::FCpuProfilerAnalyzer::~FCpuProfilerAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985774)

<a id="sym-985797"></a>

## TraceServices::FCpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 29 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985775)

<a id="sym-985798"></a>

## TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 30 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985776)

<a id="sym-985799"></a>

## TraceServices::FCpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 31 · prototype

```
bool TraceServices::FCpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985778)

<a id="sym-985800"></a>

## TraceServices::FCpuProfilerAnalyzer::ProcessBuffer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 78 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::ProcessBuffer(const FEventTime & EventTime,FThreadState & ThreadState,const uint8 * BufferPtr,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-0986.md#sym-985779)

<a id="sym-985801"></a>

## TraceServices::FCpuProfilerAnalyzer::ProcessBufferV2

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 79 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::ProcessBufferV2(const FEventTime & EventTime,FThreadState & ThreadState,const uint8 * BufferPtr,uint32 BufferSize,int32 Version)
```

[Разбор связанной реализации](symbols-0986.md#sym-985780)

<a id="sym-985802"></a>

## TraceServices::FCpuProfilerAnalyzer::DispatchPendingEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 80 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::DispatchPendingEvents(uint64 & LastCycle,uint64 CurrentCycle,FThreadState & ThreadState,const FPendingEvent * & PendingCursor,int32 & RemainingPending,bool bIsBeginEvent)
```

[Разбор связанной реализации](symbols-0986.md#sym-985781)

<a id="sym-985803"></a>

## TraceServices::FCpuProfilerAnalyzer::DispatchRemainingPendingEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 81 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::DispatchRemainingPendingEvents(FThreadState & ThreadState)
```

[Разбор связанной реализации](symbols-0986.md#sym-985782)

<a id="sym-985804"></a>

## TraceServices::FCpuProfilerAnalyzer::EndOpenEvents

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 82 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::EndOpenEvents(FThreadState & ThreadState,double Timestamp)
```

[Разбор связанной реализации](symbols-0986.md#sym-985783)

<a id="sym-985805"></a>

## TraceServices::FCpuProfilerAnalyzer::OnCpuScopeEnter

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 83 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnCpuScopeEnter(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985784)

<a id="sym-985806"></a>

## TraceServices::FCpuProfilerAnalyzer::OnCpuScopeLeave

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 84 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnCpuScopeLeave(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985785)

<a id="sym-985807"></a>

## TraceServices::FCpuProfilerAnalyzer::OnEventSpec

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 85 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnEventSpec(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985786)

<a id="sym-985808"></a>

## TraceServices::FCpuProfilerAnalyzer::OnMetadataSpec

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 86 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::OnMetadataSpec(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985787)

<a id="sym-985809"></a>

## TraceServices::FCpuProfilerAnalyzer::GetOrAddTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 88 · prototype

```
uint32 TraceServices::FCpuProfilerAnalyzer::GetOrAddTimer(uint32 SpecId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985788)

<a id="sym-985810"></a>

## TraceServices::FCpuProfilerAnalyzer::AddCpuTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 89 · prototype

```
uint32 TraceServices::FCpuProfilerAnalyzer::AddCpuTimer(uint32 SpecId,const TCHAR * TimerName,const TCHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-0986.md#sym-985789)

<a id="sym-985811"></a>

## TraceServices::FCpuProfilerAnalyzer::DefineMergedTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 90 · prototype

```
uint32 TraceServices::FCpuProfilerAnalyzer::DefineMergedTimer(uint32 SpecId,const TCHAR * TimerName,const TCHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-0986.md#sym-985790)

<a id="sym-985812"></a>

## TraceServices::FCpuProfilerAnalyzer::DefineUniqueTimer

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 91 · prototype

```
uint32 TraceServices::FCpuProfilerAnalyzer::DefineUniqueTimer(uint32 SpecId,const TCHAR * TimerName,const TCHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-0986.md#sym-985791)

<a id="sym-985813"></a>

## TraceServices::FCpuProfilerAnalyzer::GetTimerName

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 92 · prototype

```
const TCHAR * TraceServices::FCpuProfilerAnalyzer::GetTimerName(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985792)

<a id="sym-985814"></a>

## TraceServices::FCpuProfilerAnalyzer::SetTimerName

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 93 · prototype

```
void TraceServices::FCpuProfilerAnalyzer::SetTimerName(uint32 SpecId,uint32 TimerId,const TCHAR * TimerName)
```

[Разбор связанной реализации](symbols-0986.md#sym-985793)

<a id="sym-985815"></a>

## TraceServices::FCpuProfilerAnalyzer::GetOrAddThreadState

Source/Developer/TraceServices/Private/Analyzers/CpuProfilerTraceAnalysis.h, строка 95 · prototype

```
FThreadState & TraceServices::FCpuProfilerAnalyzer::GetOrAddThreadState(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985794)

<a id="sym-985816"></a>

## TraceServices::FCsvProfilerAnalyzer::FCsvProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 15 · function

```
TraceServices::FCsvProfilerAnalyzer::FCsvProfilerAnalyzer(IAnalysisSession & InSession,FCsvProfilerProvider & InCsvProfilerProvider,IEditableCounterProvider & InEditableCounterProvider,const IFrameProvider & InFrameProvider,const IThreadProvider & InThreadProvider)
```

AST · строки 15–22

```
16 Инициализирует — : Session(InSession) , CsvProfilerProvider(InCsvProfilerProvider) , EditableCounterProvider(InEditableCounterProvider) , FrameProvider(InFrameProvider) , ThreadProvider(InThreadProvider)
21 Пустое тело функции.
```

<a id="sym-985817"></a>

## TraceServices::FCsvProfilerAnalyzer::~FCsvProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 24 · function

```
TraceServices::FCsvProfilerAnalyzer::~FCsvProfilerAnalyzer()
```

Передаёт управление OnAnalysisEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает OnAnalysisEnd()
```

<a id="sym-985818"></a>

## TraceServices::FCsvProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 29 · function

```
void TraceServices::FCsvProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 29–46

```
31 Объявляет — auto& Builder = Context.InterfaceBuilder;
33 Вызывает Builder.RouteEvent(RouteId_RegisterCategory, "CsvProfiler", "RegisterCategory")
34 Вызывает Builder.RouteEvent(RouteId_DefineInlineStat, "CsvProfiler", "DefineInlineStat")
35 Вызывает Builder.RouteEvent(RouteId_DefineDeclaredStat, "CsvProfiler", "DefineDeclaredStat")
36 Вызывает Builder.RouteEvent(RouteId_BeginStat, "CsvProfiler", "BeginStat")
37 Вызывает Builder.RouteEvent(RouteId_EndStat, "CsvProfiler", "EndStat")
38 Вызывает Builder.RouteEvent(RouteId_BeginExclusiveStat, "CsvProfiler", "BeginExclusiveStat")
39 Вызывает Builder.RouteEvent(RouteId_EndExclusiveStat, "CsvProfiler", "EndExclusiveStat")
40 Вызывает Builder.RouteEvent(RouteId_CustomStatInt, "CsvProfiler", "CustomStatInt")
41 Вызывает Builder.RouteEvent(RouteId_CustomStatFloat, "CsvProfiler", "CustomStatFloat")
42 Вызывает Builder.RouteEvent(RouteId_Event, "CsvProfiler", "Event")
43 Вызывает Builder.RouteEvent(RouteId_Metadata, "CsvProfiler", "Metadata")
44 Вызывает Builder.RouteEvent(RouteId_BeginCapture, "CsvProfiler", "BeginCapture")
45 Вызывает Builder.RouteEvent(RouteId_EndCapture, "CsvProfiler", "EndCapture")
```

<a id="sym-985819"></a>

## TraceServices::FCsvProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 48 · function

```
void TraceServices::FCsvProfilerAnalyzer::OnAnalysisEnd()
```

AST · строки 48–68

```
50 Перебор — for (FStatSeriesInstance* StatSeriesInstance : StatSeriesInstanceArray)
52   Операция — delete StatSeriesInstance
54 Вызывает StatSeriesInstanceArray.Empty()
55 Перебор — for (FStatSeriesDefinition* StatSeriesDefinition : StatSeriesDefinitionArray)
57   Операция — delete StatSeriesDefinition
59 Вызывает StatSeriesDefinitionArray.Empty()
60 Вызывает StatSeriesMap.Empty()
61 Вызывает StatSeriesStringMap.Empty()
62 Перебор — for (auto& KV : ThreadStatesMap)
64   Объявляет — FThreadState* ThreadState = KV.Value;
65   Операция — delete ThreadState
67 Вызывает ThreadStatesMap.Empty()
```

<a id="sym-985820"></a>

## TraceServices::FCsvProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 70 · function

```
bool TraceServices::FCsvProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 70–176

```
72 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FCsvProfilerAnalyzer"))
74 Объявляет — FAnalysisSessionEditScope _(Session);
76 Объявляет — const auto& EventData = Context.EventData;
77 Выбор ветви — switch (RouteId)
79   Ветка RouteId_RegisterCategory
81     Объявляет — int32 CategoryIndex = EventData.GetValue<int32>("Index");
82     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
83     Вызывает CategoryMap.Add(CategoryIndex, Session.StoreString(*Name))
83     Операция — ;
84     Выходит из ближайшего цикла или switch — break;
86   Ветка RouteId_DefineInlineStat
88     Объявляет — uint64 StatId = EventData.GetValue<uint64>("StatId");
89     Объявляет — int32 CategoryIndex = EventData.GetValue<int32>("CategoryIndex");
90     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Name", Context);
91     Вызывает DefineStatSeries(StatId, *Name, CategoryIndex, true)
92     Выходит из ближайшего цикла или switch — break;
94   Ветка RouteId_DefineDeclaredStat
96     Объявляет — uint64 StatId = EventData.GetValue<uint64>("StatId");
97     Объявляет — int32 CategoryIndex = EventData.GetValue<int32>("CategoryIndex");
98     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
99     Вызывает DefineStatSeries(StatId, *Name, CategoryIndex, false)
100     Выходит из ближайшего цикла или switch — break;
102   Ветка RouteId_BeginStat
104     Вызывает HandleMarkerEvent(Context, false, true)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_EndStat
109     Вызывает HandleMarkerEvent(Context, false, false)
110     Выходит из ближайшего цикла или switch — break;
112   Ветка RouteId_BeginExclusiveStat
114     Вызывает HandleMarkerEvent(Context, true, true)
115     Выходит из ближайшего цикла или switch — break;
117   Ветка RouteId_EndExclusiveStat
119     Вызывает HandleMarkerEvent(Context, true, false)
120     Выходит из ближайшего цикла или switch — break;
122   Ветка RouteId_CustomStatInt
124     Вызывает HandleCustomStatEvent(Context, false)
125     Выходит из ближайшего цикла или switch — break;
127   Ветка RouteId_CustomStatFloat
129     Вызывает HandleCustomStatEvent(Context, true)
130     Выходит из ближайшего цикла или switch — break;
132   Ветка RouteId_Event
134     Вызывает HandleEventEvent(Context)
135     Выходит из ближайшего цикла или switch — break;
137   Ветка RouteId_Metadata
139     Объявляет — FString Key, Value;
140     Если (EventData.GetString("Key", Key))
142       Вызывает EventData.GetString("Value", Value)
144     Иначе
146       Записывает в Key значение reinterpret_cast<const TCHAR*>(EventData.GetAttachment())
147       Записывает в Value значение reinterpret_cast<const TCHAR*>(EventData.GetAttachment() + EventData.GetValue<uint16>("ValueOffset"))
149     Вызывает CsvProfilerProvider.SetMetadata(Session.StoreString(*Key), Session.StoreString(*Value))
150     Выходит из ближайшего цикла или switch — break;
152   Ветка RouteId_BeginCapture
154     Записывает в RenderThreadId значение FTraceAnalyzerUtils::GetThreadIdField(Context, "RenderThreadId")
155     Записывает в RHIThreadId значение FTraceAnalyzerUtils::GetThreadIdField(Context, "RHIThreadId")
156     Объявляет — uint32 CaptureStartFrame = FrameProvider.GetFrameNumberForTimestamp(TraceFrameType_Game, Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle")));
157     Записывает в bEnableCounts значение EventData.GetValue<bool>("EnableCounts")
158     Объявляет — FString FileName = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("FileName", Context);
159     Объявляет — const TCHAR* StoredFileName = Session.StoreString(*FileName);
160     Вызывает CsvProfilerProvider.StartCapture(StoredFileName, CaptureStartFrame)
161     Выходит из ближайшего цикла или switch — break;
163   Ветка RouteId_EndCapture
165     Объявляет — uint32 CaptureEndFrame = FrameProvider.GetFrameNumberForTimestamp(TraceFrameType_Game, Context.EventTime.AsSeconds(EventData.GetValue<uint64>("Cycle")));
166     Перебор — for (FStatSeriesInstance* StatSeries : StatSeriesInstanceArray)
168       Вызывает FlushAtEndOfCapture(*StatSeries, CaptureEndFrame)
171     Вызывает CsvProfilerProvider.EndCapture(CaptureEndFrame)
175 Возвращает true
```

<a id="sym-985821"></a>

## TraceServices::FCsvProfilerAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 178 · function

```
FCsvProfilerAnalyzer::FThreadState & TraceServices::FCsvProfilerAnalyzer::GetThreadState(uint32 ThreadId)
```

Границы Ctags · строки 178–193

```
180 Объявляет — FThreadState** FindIt = ThreadStatesMap.Find(ThreadId);
181 Если (FindIt)
183   Возвращает **FindIt
185 Объявляет — FThreadState* ThreadState = new FThreadState();
186 Если (ThreadId == RenderThreadId || ThreadId == RHIThreadId)
188   Записывает в ThreadState->FrameType значение TraceFrameType_Rendering
190 Записывает в ThreadState->ThreadName значение ThreadId == RenderThreadId ? TEXT("RenderThread") : ThreadProvider.GetThreadName(ThreadId)
191 Вызывает ThreadStatesMap.Add(ThreadId, ThreadState)
192 Возвращает *ThreadState
```

<a id="sym-985822"></a>

## TraceServices::FCsvProfilerAnalyzer::CreateStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 195 · function

```
FCsvProfilerAnalyzer::FStatSeriesDefinition * TraceServices::FCsvProfilerAnalyzer::CreateStatSeries(const TCHAR * Name,int32 CategoryIndex)
```

AST · строки 195–203

```
197 Объявляет — FStatSeriesDefinition* StatSeries = new FStatSeriesDefinition();
198 Записывает в StatSeries->Name значение Session.StoreString(Name)
199 Записывает в StatSeries->CategoryIndex значение CategoryIndex
200 Записывает в StatSeries->ColumnIndex значение StatSeriesDefinitionArray.Num()
201 Вызывает StatSeriesDefinitionArray.Add(StatSeries)
202 Возвращает StatSeries
```

<a id="sym-985823"></a>

## TraceServices::FCsvProfilerAnalyzer::DefineStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 205 · function

```
void TraceServices::FCsvProfilerAnalyzer::DefineStatSeries(uint64 StatId,const TCHAR * Name,int32 CategoryIndex,bool bIsInline)
```

AST · строки 205–227

```
207 Объявляет — FStatSeriesDefinition** FindIt = StatSeriesMap.Find(StatId);
208 Если (bIsInline && !FindIt)
210   Объявляет — TTuple<int32, FString> Key = TTuple<int32, FString>(CategoryIndex, Name);
211   Записывает в FindIt значение StatSeriesStringMap.Find(Key)
212   Если (FindIt)
214     Вызывает StatSeriesMap.Add(StatId, *FindIt)
217 Если (!FindIt)
219   Объявляет — FStatSeriesDefinition* StatSeries = CreateStatSeries(Name, CategoryIndex);
220   Вызывает StatSeriesMap.Add(StatId, StatSeries)
221   Если (bIsInline)
223     Объявляет — TTuple<int32, FString> Key = TTuple<int32, FString>(CategoryIndex, Name);
224     Вызывает StatSeriesStringMap.Add(Key, StatSeries)
```

<a id="sym-985824"></a>

## TraceServices::FCsvProfilerAnalyzer::GetStatSeriesName

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 229 · function

```
const TCHAR * TraceServices::FCsvProfilerAnalyzer::GetStatSeriesName(const FStatSeriesDefinition * Definition,ECsvStatSeriesType Type,FThreadState & ThreadState,bool bIsCount)
```

AST · строки 229–257

```
231 Объявляет — FString Name = Definition->Name;
232 Если (Type == CsvStatSeriesType_Timer || bIsCount)
235   Записывает в Name значение ThreadState.ThreadName + TEXT("/") + Name
238 Если (Definition->CategoryIndex > 0)
241   Записывает в Name значение FString(CategoryMap[Definition->CategoryIndex]) + TEXT("/") + Name
244 Если (bIsCount)
247   Записывает в Name значение TEXT("COUNTS/") + Name
250 Если (Name.IsEmpty())
252   Вызывает UE_LOGF(LogTraceServices, Warning, "Invalid counter name for CSV column %d.", Definition->ColumnIndex)
253   Записывает в Name значение FString::Printf(TEXT("<noname CSV column %d>"), Definition->ColumnIndex)
256 Возвращает Session.StoreString(*Name)
```

<a id="sym-985825"></a>

## TraceServices::FCsvProfilerAnalyzer::GetStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 259 · function

```
FCsvProfilerAnalyzer::FStatSeriesInstance & TraceServices::FCsvProfilerAnalyzer::GetStatSeries(uint64 StatId,ECsvStatSeriesType Type,FThreadState & ThreadState)
```

Границы Ctags · строки 259–296

```
261 Объявляет — FStatSeriesDefinition* Definition;
262 Объявляет — FStatSeriesDefinition** FindIt = StatSeriesMap.Find(StatId);
263 Если (!FindIt)
265   Записывает в Definition значение CreateStatSeries(*FString::Printf(TEXT("[unknown%d]"), UndefinedStatSeriesCount++), 0)
266   Вызывает StatSeriesMap.Add(StatId, Definition)
268 Иначе
270   Записывает в Definition значение *FindIt
273 Если (ThreadState.StatSeries.Num() <= Definition->ColumnIndex)
275   Вызывает ThreadState.StatSeries.AddZeroed(Definition->ColumnIndex + 1 - ThreadState.StatSeries.Num())
277 Объявляет — FStatSeriesInstance* Instance = ThreadState.StatSeries[Definition->ColumnIndex];
278 Если (Instance)
280   Возвращает *Instance
283 Записывает в Instance значение new FStatSeriesInstance()
284 Вызывает StatSeriesInstanceArray.Add(Instance)
285 Записывает в ThreadState.StatSeries[Definition->ColumnIndex] значение Instance
286 Объявляет — const TCHAR* StatSeriesName = GetStatSeriesName(Definition, Type, ThreadState, false);
287 Записывает в Instance->ProviderHandle значение CsvProfilerProvider.AddSeries(StatSeriesName, Type)
288 Записывает в Instance->ProviderCountHandle значение CsvProfilerProvider.AddSeries(GetStatSeriesName(Definition, Type, ThreadState, true), CsvStatSeriesType_CustomStatInt)
289 Записывает в Instance->Counter значение EditableCounterProvider.CreateEditableCounter()
290 Вызывает Instance->Counter->SetName(StatSeriesName)
291 Вызывает Instance->Counter->SetIsFloatingPoint(Type != CsvStatSeriesType_CustomStatInt)
292 Записывает в Instance->Type значение Type
293 Записывает в Instance->FrameType значение ThreadState.FrameType
295 Возвращает *Instance
```

<a id="sym-985826"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleMarkerEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 298 · function

```
void TraceServices::FCsvProfilerAnalyzer::HandleMarkerEvent(const FOnEventContext & Context,bool bIsExclusive,bool bIsBegin)
```

AST · строки 298–309

```
300 Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
301 Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
302 Объявляет — uint64 StatId = Context.EventData.GetValue<uint64>("StatId");
303 Объявляет — FTimingMarker Marker;
304 Записывает в Marker.StatId значение StatId
305 Записывает в Marker.bIsBegin значение bIsBegin
306 Записывает в Marker.bIsExclusive значение bIsExclusive
307 Записывает в Marker.Cycle значение Context.EventData.GetValue<uint64>("Cycle")
308 Вызывает HandleMarker(Context, ThreadState, Marker)
```

<a id="sym-985827"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleMarker

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 311 · function

```
void TraceServices::FCsvProfilerAnalyzer::HandleMarker(const FOnEventContext & Context,FThreadState & ThreadState,const FTimingMarker & Marker)
```

AST · строки 311–398

```
314 Объявляет — bool bInsertExtraMarker = false;
315 Объявляет — FTimingMarker InsertedMarker;
316 Если (Marker.bIsExclusive & !Marker.bIsExclusiveInsertedMarker)
318   Если (Marker.bIsBegin)
320     Если (ThreadState.ExclusiveMarkerStack.Num() > 0)
323       Записывает в InsertedMarker значение ThreadState.ExclusiveMarkerStack.Last()
324       Записывает в InsertedMarker.bIsBegin значение false
325       Записывает в InsertedMarker.bIsExclusiveInsertedMarker значение true
326       Записывает в InsertedMarker.Cycle значение Marker.Cycle
328       Записывает в bInsertExtraMarker значение true
330     Вызывает ThreadState.ExclusiveMarkerStack.Add(Marker)
332   Иначе
334     Если (ThreadState.ExclusiveMarkerStack.Num() > 0)
336       Вызывает ThreadState.ExclusiveMarkerStack.Pop(EAllowShrinking::No)
337       Если (ThreadState.ExclusiveMarkerStack.Num() > 0)
340         Записывает в InsertedMarker значение ThreadState.ExclusiveMarkerStack.Last()
341         Записывает в InsertedMarker.bIsBegin значение true
342         Записывает в InsertedMarker.bIsExclusiveInsertedMarker значение true
343         Записывает в InsertedMarker.Cycle значение Marker.Cycle
345         Записывает в bInsertExtraMarker значение true
350 Если (bInsertExtraMarker)
352   Вызывает HandleMarker(Context, ThreadState, InsertedMarker)
355 Объявляет — double Timestamp = Context.EventTime.AsSeconds(Marker.Cycle);
356 Объявляет — uint32 FrameNumber = FrameProvider.GetFrameNumberForTimestamp(ThreadState.FrameType, Timestamp);
357 Если (Marker.bIsBegin)
359   Вызывает ThreadState.MarkerStack.Push(Marker)
361 Иначе
364   Если (ThreadState.MarkerStack.Num() > 0)
367     Объявляет — bool bFoundStart = false;
368     Объявляет — FTimingMarker StartMarker;
370     Цикл — for (int j = ThreadState.MarkerStack.Num() - 1; j >= 0; j--)
372       Если (ThreadState.MarkerStack[j].StatId == Marker.StatId)
374         Записывает в StartMarker значение ThreadState.MarkerStack[j]
375         Вызывает ThreadState.MarkerStack.RemoveAt(j, EAllowShrinking::No)
376         Записывает в bFoundStart значение true
377         Выходит из ближайшего цикла или switch — break;
384     Если (bFoundStart)
386       Вызывает check(Marker.StatId == StartMarker.StatId)
387       Вызывает check(Marker.Cycle >= StartMarker.Cycle)
388       Если (Marker.Cycle > StartMarker.Cycle)
390         Объявляет — const FEventTime& EventTime = Context.EventTime;
391         Объявляет — double Elapsed = EventTime.AsSeconds(Marker.Cycle) - EventTime.AsSeconds(StartMarker.Cycle);
392         Объявляет — FStatSeriesInstance& StatSeries = GetStatSeries(Marker.StatId, CsvStatSeriesType_Timer, ThreadState);
393         Вызывает SetTimerValue(StatSeries, FrameNumber, Elapsed * 1000.0, !Marker.bIsExclusiveInsertedMarker)
```

<a id="sym-985828"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleCustomStatEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 400 · function

```
void TraceServices::FCsvProfilerAnalyzer::HandleCustomStatEvent(const FOnEventContext & Context,bool bIsFloat)
```

AST · строки 400–417

```
402 Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
403 Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
404 Объявляет — FStatSeriesInstance& StatSeries = GetStatSeries(Context.EventData.GetValue<uint64>("StatId"), bIsFloat ? CsvStatSeriesType_CustomStatFloat : CsvStatSeriesType_CustomStatInt, ThreadState);
405 Объявляет — ECsvOpType OpType = static_cast<ECsvOpType>(Context.EventData.GetValue<uint8>("OpType"));
406 Объявляет — uint32 FrameNumber = FrameProvider.GetFrameNumberForTimestamp(ThreadState.FrameType, Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("Cycle")));
407 Если (bIsFloat)
409   Объявляет — float Value = Context.EventData.GetValue<float>("Value");
410   Вызывает SetCustomStatValue(StatSeries, FrameNumber, OpType, Value)
412 Иначе
414   Объявляет — int32 Value = Context.EventData.GetValue<int32>("Value");
415   Вызывает SetCustomStatValue(StatSeries, FrameNumber, OpType, Value)
```

<a id="sym-985829"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleEventEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 419 · function

```
void TraceServices::FCsvProfilerAnalyzer::HandleEventEvent(const FOnEventContext & Context)
```

AST · строки 419–432

```
421 Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
422 Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
423 Объявляет — uint64 Cycle = Context.EventData.GetValue<uint64>("Cycle");
424 Объявляет — uint32 FrameNumber = FrameProvider.GetFrameNumberForTimestamp(ThreadState.FrameType, Context.EventTime.AsSeconds(Cycle));
425 Объявляет — FString EventText = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Text", Context);
426 Объявляет — int32 CategoryIndex = Context.EventData.GetValue<int32>("CategoryIndex");
427 Если (CategoryIndex > 0)
429   Записывает в EventText значение FString(CategoryMap[CategoryIndex]) + TEXT("/") + EventText
431 Вызывает CsvProfilerProvider.AddEvent(FrameNumber, Session.StoreString(*EventText))
```

<a id="sym-985830"></a>

## TraceServices::FCsvProfilerAnalyzer::Flush

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 434 · function

```
void TraceServices::FCsvProfilerAnalyzer::Flush(FStatSeriesInstance & StatSeries)
```

AST · строки 434–466

```
436 Объявляет — double CounterTimestamp;
437 Если (StatSeries.CurrentFrame == 0)
439   Объявляет — const FFrame* Frame = FrameProvider.GetFrame(StatSeries.FrameType, 0);
440   Вызывает check(Frame)
441   Записывает в CounterTimestamp значение Frame->StartTime
443 Иначе
445   Объявляет — const FFrame* Frame = FrameProvider.GetFrame(StatSeries.FrameType, StatSeries.CurrentFrame - 1);
446   Объявляет — const FFrame* NextFrame = FrameProvider.GetFrame(StatSeries.FrameType, StatSeries.CurrentFrame);
447   Вызывает check(NextFrame)
448   Записывает в CounterTimestamp значение Frame->EndTime
450 Если (StatSeries.Type == CsvStatSeriesType_CustomStatInt)
452   Вызывает CsvProfilerProvider.SetValue(StatSeries.ProviderHandle, StatSeries.CurrentFrame, StatSeries.CurrentValue.Value.AsInt)
453   Вызывает StatSeries.Counter->SetValue(CounterTimestamp, StatSeries.CurrentValue.Value.AsInt)
455 Иначе
457   Вызывает CsvProfilerProvider.SetValue(StatSeries.ProviderHandle, StatSeries.CurrentFrame, StatSeries.CurrentValue.Value.AsDouble)
458   Вызывает StatSeries.Counter->SetValue(CounterTimestamp, StatSeries.CurrentValue.Value.AsDouble)
460 Если (bEnableCounts)
462   Вызывает CsvProfilerProvider.SetValue(StatSeries.ProviderCountHandle, StatSeries.CurrentFrame, StatSeries.CurrentCount)
464 Записывает в StatSeries.CurrentValue значение FStatSeriesValue()
465 Записывает в StatSeries.CurrentCount значение 0
```

<a id="sym-985831"></a>

## TraceServices::FCsvProfilerAnalyzer::FlushIfNewFrame

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 468 · function

```
void TraceServices::FCsvProfilerAnalyzer::FlushIfNewFrame(FStatSeriesInstance & StatSeries,uint32 FrameNumber)
```

AST · строки 468–476

```
470 Если (FrameNumber != StatSeries.CurrentFrame && StatSeries.CurrentValue.bIsValid)
472   Вызывает check(FrameNumber > StatSeries.CurrentFrame)
473   Вызывает Flush(StatSeries)
475 Записывает в StatSeries.CurrentFrame значение FrameNumber
```

<a id="sym-985832"></a>

## TraceServices::FCsvProfilerAnalyzer::FlushAtEndOfCapture

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 478 · function

```
void TraceServices::FCsvProfilerAnalyzer::FlushAtEndOfCapture(FStatSeriesInstance & StatSeries,uint32 CaptureEndFrame)
```

AST · строки 478–484

```
480 Если (StatSeries.CurrentValue.bIsValid && StatSeries.CurrentFrame < CaptureEndFrame)
482   Вызывает Flush(StatSeries)
```

<a id="sym-985833"></a>

## TraceServices::FCsvProfilerAnalyzer::SetTimerValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 486 · function

```
void TraceServices::FCsvProfilerAnalyzer::SetTimerValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,double ElapsedTime,bool bCount)
```

AST · строки 486–497

```
488 Вызывает FlushIfNewFrame(StatSeries, FrameNumber)
490 Обновляет StatSeries.CurrentValue.Value.AsDouble операцией += с ElapsedTime
491 Записывает в StatSeries.CurrentValue.bIsValid значение true
492 Если (bCount)
494   Операция — ++StatSeries.CurrentCount
```

<a id="sym-985834"></a>

## TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 499 · function

```
void TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,ECsvOpType OpType,int32 Value)
```

AST · строки 499–526

```
501 Вызывает FlushIfNewFrame(StatSeries, FrameNumber)
503 Если (!StatSeries.CurrentValue.bIsValid)
506   Записывает в OpType значение CsvOpType_Set
509 Выбор ветви — switch (OpType)
511   Ветка CsvOpType_Set
512     Записывает в StatSeries.CurrentValue.Value.AsInt значение Value
513     Выходит из ближайшего цикла или switch — break;
514   Ветка CsvOpType_Min
515     Записывает в StatSeries.CurrentValue.Value.AsInt значение FMath::Min(int64(Value), StatSeries.CurrentValue.Value.AsInt)
516     Выходит из ближайшего цикла или switch — break;
517   Ветка CsvOpType_Max
518     Записывает в StatSeries.CurrentValue.Value.AsInt значение FMath::Max(int64(Value), StatSeries.CurrentValue.Value.AsInt)
519     Выходит из ближайшего цикла или switch — break;
520   Ветка CsvOpType_Accumulate
521     Обновляет StatSeries.CurrentValue.Value.AsInt операцией += с Value
522     Выходит из ближайшего цикла или switch — break;
524 Записывает в StatSeries.CurrentValue.bIsValid значение true
525 Операция — ++StatSeries.CurrentCount
```

<a id="sym-985835"></a>

## TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.cpp, строка 528 · function

```
void TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,ECsvOpType OpType,float Value)
```

AST · строки 528–555

```
530 Вызывает FlushIfNewFrame(StatSeries, FrameNumber)
532 Если (!StatSeries.CurrentValue.bIsValid)
535   Записывает в OpType значение CsvOpType_Set
538 Выбор ветви — switch (OpType)
540   Ветка CsvOpType_Set
541     Записывает в StatSeries.CurrentValue.Value.AsDouble значение Value
542     Выходит из ближайшего цикла или switch — break;
543   Ветка CsvOpType_Min
544     Записывает в StatSeries.CurrentValue.Value.AsDouble значение FMath::Min(double(Value), StatSeries.CurrentValue.Value.AsDouble)
545     Выходит из ближайшего цикла или switch — break;
546   Ветка CsvOpType_Max
547     Записывает в StatSeries.CurrentValue.Value.AsDouble значение FMath::Max(double(Value), StatSeries.CurrentValue.Value.AsDouble)
548     Выходит из ближайшего цикла или switch — break;
549   Ветка CsvOpType_Accumulate
550     Обновляет StatSeries.CurrentValue.Value.AsDouble операцией += с Value
551     Выходит из ближайшего цикла или switch — break;
553 Записывает в StatSeries.CurrentValue.bIsValid значение true
554 Операция — ++StatSeries.CurrentCount
```

<a id="sym-985836"></a>

## TraceServices::FCsvProfilerAnalyzer::FCsvProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 23 · prototype

```
TraceServices::FCsvProfilerAnalyzer::FCsvProfilerAnalyzer(IAnalysisSession & Session,FCsvProfilerProvider & CsvProfilerProvider,IEditableCounterProvider & EditableCounterProvider,const IFrameProvider & FrameProvider,const IThreadProvider & ThreadProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985816)

<a id="sym-985837"></a>

## TraceServices::FCsvProfilerAnalyzer::~FCsvProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 24 · prototype

```
TraceServices::FCsvProfilerAnalyzer::~FCsvProfilerAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985817)

<a id="sym-985838"></a>

## TraceServices::FCsvProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 25 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985818)

<a id="sym-985839"></a>

## TraceServices::FCsvProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 26 · prototype

```
bool TraceServices::FCsvProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985820)

<a id="sym-985840"></a>

## TraceServices::FCsvProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 27 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985819)

<a id="sym-985841"></a>

## TraceServices::FCsvProfilerAnalyzer::FStatSeriesValue::FStatSeriesValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 69 · function

```
TraceServices::FCsvProfilerAnalyzer::FStatSeriesValue::FStatSeriesValue()
```

Выполняет присваивание Value.AsInt из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в Value.AsInt значение 0
```

<a id="sym-985842"></a>

## TraceServices::FCsvProfilerAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 115 · prototype

```
FThreadState & TraceServices::FCsvProfilerAnalyzer::GetThreadState(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985821)

<a id="sym-985843"></a>

## TraceServices::FCsvProfilerAnalyzer::CreateStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 116 · prototype

```
FStatSeriesDefinition * TraceServices::FCsvProfilerAnalyzer::CreateStatSeries(const TCHAR * Name,int32 CategoryIndex)
```

[Разбор связанной реализации](symbols-0986.md#sym-985822)

<a id="sym-985844"></a>

## TraceServices::FCsvProfilerAnalyzer::DefineStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 117 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::DefineStatSeries(uint64 StatId,const TCHAR * Name,int32 CategoryIndex,bool bIsInline)
```

[Разбор связанной реализации](symbols-0986.md#sym-985823)

<a id="sym-985845"></a>

## TraceServices::FCsvProfilerAnalyzer::GetStatSeriesName

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 118 · prototype

```
const TCHAR * TraceServices::FCsvProfilerAnalyzer::GetStatSeriesName(const FStatSeriesDefinition * Definition,ECsvStatSeriesType Type,FThreadState & ThreadState,bool bIsCount)
```

[Разбор связанной реализации](symbols-0986.md#sym-985824)

<a id="sym-985846"></a>

## TraceServices::FCsvProfilerAnalyzer::GetStatSeries

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 119 · prototype

```
FStatSeriesInstance & TraceServices::FCsvProfilerAnalyzer::GetStatSeries(uint64 StatId,ECsvStatSeriesType Type,FThreadState & ThreadState)
```

[Разбор связанной реализации](symbols-0986.md#sym-985825)

<a id="sym-985847"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleMarkerEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 120 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::HandleMarkerEvent(const FOnEventContext & Context,bool bIsExclusive,bool bIsBegin)
```

[Разбор связанной реализации](symbols-0986.md#sym-985826)

<a id="sym-985848"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleMarker

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 121 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::HandleMarker(const FOnEventContext & Context,FThreadState & ThreadState,const FTimingMarker & Marker)
```

[Разбор связанной реализации](symbols-0986.md#sym-985827)

<a id="sym-985849"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleCustomStatEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 122 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::HandleCustomStatEvent(const FOnEventContext & Context,bool bIsFloat)
```

[Разбор связанной реализации](symbols-0986.md#sym-985828)

<a id="sym-985850"></a>

## TraceServices::FCsvProfilerAnalyzer::HandleEventEvent

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 123 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::HandleEventEvent(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985829)

<a id="sym-985851"></a>

## TraceServices::FCsvProfilerAnalyzer::Flush

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 124 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::Flush(FStatSeriesInstance & StatSeries)
```

[Разбор связанной реализации](symbols-0986.md#sym-985830)

<a id="sym-985852"></a>

## TraceServices::FCsvProfilerAnalyzer::FlushIfNewFrame

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 125 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::FlushIfNewFrame(FStatSeriesInstance & StatSeries,uint32 FrameNumber)
```

[Разбор связанной реализации](symbols-0986.md#sym-985831)

<a id="sym-985853"></a>

## TraceServices::FCsvProfilerAnalyzer::FlushAtEndOfCapture

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 126 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::FlushAtEndOfCapture(FStatSeriesInstance & StatSeries,uint32 CaptureEndFrame)
```

[Разбор связанной реализации](symbols-0986.md#sym-985832)

<a id="sym-985854"></a>

## TraceServices::FCsvProfilerAnalyzer::SetTimerValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 127 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::SetTimerValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,double ElapsedTime,bool bCount)
```

[Разбор связанной реализации](symbols-0986.md#sym-985833)

<a id="sym-985855"></a>

## TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 128 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,ECsvOpType OpType,int32 Value)
```

[Разбор связанной реализации](symbols-0986.md#sym-985834)

<a id="sym-985856"></a>

## TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue

Source/Developer/TraceServices/Private/Analyzers/CsvProfilerTraceAnalysis.h, строка 129 · prototype

```
void TraceServices::FCsvProfilerAnalyzer::SetCustomStatValue(FStatSeriesInstance & StatSeries,uint32 FrameNumber,ECsvOpType OpType,float Value)
```

[Разбор связанной реализации](symbols-0986.md#sym-985835)

<a id="sym-985857"></a>

## TraceServices::FDiagnosticsAnalyzer::FDiagnosticsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.cpp, строка 12 · function

```
TraceServices::FDiagnosticsAnalyzer::FDiagnosticsAnalyzer(IAnalysisSession & InSession,FDiagnosticsProvider * InProvider)
```

AST · строки 12–17

```
13 Инициализирует — : Session(InSession) , Provider(InProvider)
16 Вызывает check(Provider != nullptr)
```

<a id="sym-985858"></a>

## TraceServices::FDiagnosticsAnalyzer::~FDiagnosticsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.cpp, строка 19 · function

```
TraceServices::FDiagnosticsAnalyzer::~FDiagnosticsAnalyzer()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-985859"></a>

## TraceServices::FDiagnosticsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.cpp, строка 23 · function

```
void TraceServices::FDiagnosticsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 23–29

```
25 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
27 Вызывает Builder.RouteEvent(RouteId_Session, "Diagnostics", "Session")
28 Вызывает Builder.RouteEvent(RouteId_Session2, "Diagnostics", "Session2")
```

<a id="sym-985860"></a>

## TraceServices::FDiagnosticsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.cpp, строка 31 · function

```
bool TraceServices::FDiagnosticsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 31–110

```
33 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FDiagnosticsAnalyzer"))
35 Объявляет — const auto& EventData = Context.EventData;
37 Если (RouteId == RouteId_Session)
39   Объявляет — const uint8* Attachment = EventData.GetAttachment();
40   Если (Attachment == nullptr)
42     Возвращает false
45   Объявляет — FSessionInfo SessionInfo;
47   Объявляет — uint8 AppNameOffset = EventData.GetValue<uint8>("AppNameOffset");
48   Объявляет — uint8 CommandLineOffset = EventData.GetValue<uint8>("CommandLineOffset");
50   Записывает в SessionInfo.Platform значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, AppNameOffset)
52   Обновляет Attachment операцией += с AppNameOffset
53   Объявляет — int32 AppNameLength = CommandLineOffset - AppNameOffset;
54   Записывает в SessionInfo.AppName значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, AppNameLength)
56   Обновляет Attachment операцией += с AppNameLength
57   Объявляет — int32 CommandLineLength = EventData.GetAttachmentSize() - CommandLineOffset;
58   Записывает в SessionInfo.CommandLine значение FString::ConstructFromPtrSize((const ANSICHAR*)Attachment, CommandLineLength)
60   Записывает в SessionInfo.ConfigurationType значение (EBuildConfiguration)EventData.GetValue<uint8>("ConfigurationType")
62   Записывает в SessionInfo.TargetType значение (EBuildTargetType)EventData.GetValue<uint8>("TargetType")
64   Объявляет — FAnalysisSessionEditScope _(Session);
66   Если (Provider)
68     Вызывает Provider->SetSessionInfo(SessionInfo)
71   Вызывает Session.AddMetadata(FName("Platform"), SessionInfo.Platform)
72   Вызывает Session.AddMetadata(FName("AppName"), SessionInfo.AppName)
73   Вызывает Session.AddMetadata(FName("CommandLine"), SessionInfo.CommandLine)
74   Вызывает UpdateSessionMetadata(EventData)
76   Возвращает false
79 Если (RouteId == RouteId_Session2)
81   Объявляет — FSessionInfo SessionInfo;
83   Вызывает EventData.GetString("Platform", SessionInfo.Platform)
84   Вызывает EventData.GetString("AppName", SessionInfo.AppName)
85   Вызывает EventData.GetString("ProjectName", SessionInfo.ProjectName)
86   Вызывает EventData.GetString("EngineVersion", SessionInfo.EngineVersion)
87   Вызывает EventData.GetString("BuildVersion", SessionInfo.BuildVersion)
88   Вызывает EventData.GetString("Branch", SessionInfo.Branch)
89   Вызывает EventData.GetString("CommandLine", SessionInfo.CommandLine)
90   Вызывает EventData.GetString("VFSPaths", SessionInfo.VFSPaths)
91   Записывает в SessionInfo.Changelist значение EventData.GetValue<uint32>("Changelist", 0)
92   Записывает в SessionInfo.ConfigurationType значение (EBuildConfiguration)EventData.GetValue<uint8>("ConfigurationType")
93   Записывает в SessionInfo.TargetType значение (EBuildTargetType)EventData.GetValue<uint8>("TargetType")
95   Объявляет — TArrayView<const uint32> Data = EventData.GetArrayView<uint32>("InstanceId");
96   Если (Data.Num() > 0)
98     Вызывает check(Data.Num() == 4)
99     Записывает в SessionInfo.InstanceId значение FGuid(Data[0], Data[1], Data[2], Data[3])
102   Объявляет — FAnalysisSessionEditScope _(Session);
103   Вызывает Provider->SetSessionInfo(SessionInfo)
104   Вызывает UpdateSessionMetadata(EventData)
106   Возвращает false
109 Возвращает true
```

<a id="sym-985861"></a>

## TraceServices::FDiagnosticsAnalyzer::UpdateSessionMetadata

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.cpp, строка 112 · function

```
void TraceServices::FDiagnosticsAnalyzer::UpdateSessionMetadata(const UE::Trace::IAnalyzer::FEventData & EventData)
```

AST · строки 112–150

```
114 Объявляет — const UE::Trace::IAnalyzer::FEventTypeInfo& TypeInfo = EventData.GetTypeInfo();
115 Объявляет — const uint32 FieldCount = TypeInfo.GetFieldCount();
116 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
118   Объявляет — const UE::Trace::IAnalyzer::FEventFieldInfo* FieldInfo = TypeInfo.GetFieldInfo(FieldIndex);
119   Если (!FieldInfo)
121     Переходит к следующей итерации — continue;
123   Выбор ветви — switch (FieldInfo->GetType())
125     Ветка UE::Trace::IAnalyzer::FEventFieldInfo::EType::Integer
127       Объявляет — FName FieldName(FieldInfo->GetName());
128       Объявляет — int64 Value = EventData.GetValue<int64>(FieldInfo->GetName());
129       Вызывает Session.AddMetadata(FieldName, Value)
130       Выходит из ближайшего цикла или switch — break;
132     Ветка UE::Trace::IAnalyzer::FEventFieldInfo::EType::Float
134       Объявляет — FName FieldName(FieldInfo->GetName());
135       Объявляет — double Value = EventData.GetValue<double>(FieldInfo->GetName());
136       Вызывает Session.AddMetadata(FieldName, Value)
137       Выходит из ближайшего цикла или switch — break;
139     Ветка UE::Trace::IAnalyzer::FEventFieldInfo::EType::AnsiString
140     Ветка UE::Trace::IAnalyzer::FEventFieldInfo::EType::WideString
142       Объявляет — FName FieldName(FieldInfo->GetName());
143       Объявляет — FString Value;
144       Вызывает EventData.GetString(FieldInfo->GetName(), Value)
145       Вызывает Session.AddMetadata(FieldName, Value)
146       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-985862"></a>

## TraceServices::FDiagnosticsAnalyzer::FDiagnosticsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.h, строка 19 · prototype

```
TraceServices::FDiagnosticsAnalyzer::FDiagnosticsAnalyzer(IAnalysisSession & Session,FDiagnosticsProvider * InProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985857)

<a id="sym-985863"></a>

## TraceServices::FDiagnosticsAnalyzer::~FDiagnosticsAnalyzer

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.h, строка 20 · prototype

```
TraceServices::FDiagnosticsAnalyzer::~FDiagnosticsAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985858)

<a id="sym-985864"></a>

## TraceServices::FDiagnosticsAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.h, строка 22 · prototype

```
void TraceServices::FDiagnosticsAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985859)

<a id="sym-985865"></a>

## TraceServices::FDiagnosticsAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.h, строка 23 · prototype

```
bool TraceServices::FDiagnosticsAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985860)

<a id="sym-985866"></a>

## TraceServices::FDiagnosticsAnalyzer::UpdateSessionMetadata

Source/Developer/TraceServices/Private/Analyzers/DiagnosticsAnalysis.h, строка 26 · prototype

```
void TraceServices::FDiagnosticsAnalyzer::UpdateSessionMetadata(const UE::Trace::IAnalyzer::FEventData & EventData)
```

[Разбор связанной реализации](symbols-0986.md#sym-985861)

<a id="sym-985867"></a>

## TraceServices::FGpuProfilerAnalyzer::FGpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 26 · function

```
TraceServices::FGpuProfilerAnalyzer::FGpuProfilerAnalyzer(FAnalysisSession & InSession,FTimingProfilerProvider & InTimingProfilerProvider,IEditableCounterProvider & InEditableCounterProvider)
```

AST · строки 26–31

```
27 Инициализирует — : Session(InSession) , TimingProfilerProvider(InTimingProfilerProvider) , EditableCounterProvider(InEditableCounterProvider)
30 Пустое тело функции.
```

<a id="sym-985868"></a>

## TraceServices::FGpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 35 · function

```
void TraceServices::FGpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 35–51

```
37 Объявляет — auto& Builder = Context.InterfaceBuilder;
39 Вызывает Builder.RouteEvent(RouteId_Init, "GpuProfiler", "Init")
40 Вызывает Builder.RouteEvent(RouteId_QueueSpec, "GpuProfiler", "QueueSpec")
41 Вызывает Builder.RouteEvent(RouteId_EventFrameBoundary, "GpuProfiler", "EventFrameBoundary")
42 Вызывает Builder.RouteEvent(RouteId_EventBreadcrumbSpec, "GpuProfiler", "EventBreadcrumbSpec")
43 Вызывает Builder.RouteEvent(RouteId_EventBeginBreadcrumb, "GpuProfiler", "EventBeginBreadcrumb")
44 Вызывает Builder.RouteEvent(RouteId_EventEndBreadcrumb, "GpuProfiler", "EventEndBreadcrumb")
45 Вызывает Builder.RouteEvent(RouteId_EventBeginWork, "GpuProfiler", "EventBeginWork")
46 Вызывает Builder.RouteEvent(RouteId_EventEndWork, "GpuProfiler", "EventEndWork")
47 Вызывает Builder.RouteEvent(RouteId_EventWait, "GpuProfiler", "EventWait")
48 Вызывает Builder.RouteEvent(RouteId_EventStats, "GpuProfiler", "EventStats")
49 Вызывает Builder.RouteEvent(RouteId_SignalFence, "GpuProfiler", "SignalFence")
50 Вызывает Builder.RouteEvent(RouteId_WaitFence, "GpuProfiler", "WaitFence")
```

<a id="sym-985869"></a>

## TraceServices::FGpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 55 · function

```
void TraceServices::FGpuProfilerAnalyzer::OnAnalysisEnd()
```

AST · строки 55–87

```
57 Если (ErrorData.NumInterleavedEvents > 0)
59   Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Number of interleaved events: %u, max error %f", ErrorData.NumInterleavedEvents, ErrorData.InterleavedEventsMaxDelta)
62 Если (ErrorData.NumInterleavedAndReversedEvents > 0)
64   Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Number of interleaved and reversed events: %u, max error %f", ErrorData.NumInterleavedAndReversedEvents, ErrorData.InterleavedAndReversedEventsMaxDelta)
67 Если (ErrorData.NumMismatchedEvents > 0)
69   Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Number of mismatched events: %u", ErrorData.NumMismatchedEvents)
72 Если (ErrorData.NumNegativeDurationEvents > 0)
74   Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Number of negative duration events: %u, max error %f", ErrorData.NumNegativeDurationEvents, ErrorData.NegativeDurationEventsMaxDelta)
77 Если (ErrorData.NumTimerWarnings > 0)
79   Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Number of timer/metadata warnings: %u", ErrorData.NumTimerWarnings)
82 Если (Queues.Num() > 0 || TimerMap.Num() > 0)
84   Вызывает UE_LOGF(LogTraceServices, Log, "[GpuProfiler] Analysis completed (%u queues, %d timers, %d breadcrumb specs, %d breadcrumb names).", Queues.Num(), TimerMap.Num(), SpecIdToTimerIdMap.Num(), BreadcrumbMap.Num())
```

<a id="sym-985870"></a>

## TraceServices::FGpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 91 · function

```
bool TraceServices::FGpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST с фрагментами · строки 91–355

```
93 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FGpuProfilerAnalyzer"))
95 Объявляет — const auto& EventData = Context.EventData;
97 Выбор ветви — switch (RouteId)
100   Ветка RouteId_Init
102     Записывает в Version значение (uint32)EventData.GetValue<uint8>("Version")
103     Вызывает GPUPROFILER_LOG_API_L1("[GpuProfiler] Init Version=%u", Version)
104     Выходит из ближайшего цикла или switch — break;
107   Ветка RouteId_QueueSpec
109     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
111     Объявляет — const uint8 GPU = (QueueId >> 8) & 0xFF;
112     Объявляет — const uint8 Index = (QueueId >> 16) & 0xFF;
113     Объявляет — const uint8 Type = QueueId & 0xFF;
115     Объявляет — FString Name;
116     Вызывает EventData.GetString("TypeString", Name)
118     Вызывает GPUPROFILER_LOG_API_L2("[GpuProfiler] QueueSpec QueueId=%u, GPU=%u, Index=%u, Type=%d \"%ls\"", QueueId, (uint32)GPU, (uint32)Index, (uint32)Type, *Name)
120     Объявляет — const TCHAR* PersistentName = Session.StoreString(Name);
123     Объявляет — FAnalysisSessionEditScope _(Session);
124     Вызывает TimingProfilerProvider.AddGpuQueue(QueueId, GPU, Index, Type, PersistentName)
127     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
128     Вызывает InitCountersDesc(Queue, GPU, Index, *Name)
129     Выходит из ближайшего цикла или switch — break;
132   Ветка RouteId_EventFrameBoundary
134     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
135     Объявляет — const uint32 FrameNumber = EventData.GetValue<uint32>("FrameNumber");
137     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventFrameBoundary QueueId=%u, FrameNumber=%u", QueueId, FrameNumber)
139     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
140     Записывает в Queue.FrameNumber значение FrameNumber
142     Если (Queue.LastTime > 0)
144       Объявляет — FAnalysisSessionEditScope _(Session);
145       Вызывает Queue.NumDrawsCounter->SetValue(Queue.LastTime, (int64)Queue.NumDraws)
146       Вызывает Queue.NumPrimitivesCounter->SetValue(Queue.LastTime, (int64)Queue.NumPrimitives)
149     Записывает в Queue.NumDraws значение 0
150     Записывает в Queue.NumPrimitives значение 0
151     Записывает в Queue.LastTime значение 0
152     Выходит из ближайшего цикла или switch — break;
155   Ветка RouteId_EventBreadcrumbSpec
157     Вызывает OnEventBreadcrumbSpec(Context)
158     Выходит из ближайшего цикла или switch — break;
161   Ветка RouteId_EventBeginBreadcrumb
163     Объявляет — const uint32 SpecId = EventData.GetValue<uint32>("SpecId");
164     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
165     Объявляет — const uint64 GPUTimestampTOP = EventData.GetValue<uint64>("GPUTimestampTOP");
167     Если (GPUTimestampTOP == 0)
169       Выходит из ближайшего цикла или switch — break;
171     Объявляет — const double Time = Context.EventTime.AsSeconds(GPUTimestampTOP);
172     Объявляет — TArray<uint8> Metadata(EventData.GetArrayView<uint8>("Metadata"));
174     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventBeginBreadcrumb QueueId=%u, Time=%f, SpecId=%u", QueueId, Time, SpecId)
176     Объявляет — uint32 TimerId = GetOrAddTimer(SpecId, TEXT("<unknown>"));
178     Если (Metadata.Num() > 0)
180       Объявляет — FAnalysisSessionEditScope _(Session);
181       Записывает в TimerId значение TimingProfilerProvider.AddMetadata(TimerId, MoveTemp(Metadata))
183     Ветка препроцессора — #if 0 // for debugging only
184       Операция — else { FAnalysisSessionEditScope _(Session)
187       Объявляет — const ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider.GetTimerReader();
188       Объявляет — const FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerId);
189       Вызывает check(Timer)
190       Если (Timer->HasValidMetadataSpecId())
192         Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Empty metadata for a timing event while its timer %u (%ls) has valid metadata spec id (%u) !!!", TimerId, Timer->Name, Timer->MetadataSpecId)
194       Фрагмент с неоднозначным синтаксисом — }
197     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
198     Вызывает BeginEvent(Queue, 0, Time, TimerId)
199     Выходит из ближайшего цикла или switch — break;
202   Ветка RouteId_EventEndBreadcrumb
204     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
205     Объявляет — const uint64 GPUTimestampBOP = EventData.GetValue<uint64>("GPUTimestampBOP");
207     Если (GPUTimestampBOP == 0)
209       Выходит из ближайшего цикла или switch — break;
211     Объявляет — const double Time = Context.EventTime.AsSeconds(GPUTimestampBOP);
213     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventEndBreadcrumb QueueId=%u, Time=%f", QueueId, Time)
215     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
216     Вызывает EndEvent(Queue, 0, Time, InvalidTimerId)
217     Выходит из ближайшего цикла или switch — break;
220   Ветка RouteId_EventBeginWork
222     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
223     Объявляет — const uint64 GPUTimestampTOP = EventData.GetValue<uint64>("GPUTimestampTOP");
224     Объявляет — double Time = Context.EventTime.AsSeconds(GPUTimestampTOP);
227     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventBeginWork QueueId=%u, GPUTimestampTOP=%f", QueueId, Time)
229     Если (GpuWorkTimerId == InvalidTimerId)
231       Объявляет — const FString GpuWorkTimerName(TEXT("GpuWork"));
232       Записывает в GpuWorkTimerId значение GetOrAddTimer(~0u, GpuWorkTimerName)
235     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
236     Объявляет — TArray<uint8> CborData;
238     Вызывает CborData.Reserve(256)
239     Объявляет — FMemoryWriter MemoryWriter(CborData, false, true);
240     Объявляет — FCborWriter CborWriter(&MemoryWriter, ECborEndianness::StandardCompliant);
241     Вызывает CborWriter.WriteContainerStart(ECborCode::Map, 1)
242     Вызывает CborWriter.WriteValue("Frame", 5)
243     Вызывает CborWriter.WriteValue((int64)Queue.FrameNumber)
245     Объявляет — uint32 MetadataTimerId;
247     Объявляет — FAnalysisSessionEditScope _(Session);
248     Записывает в MetadataTimerId значение TimingProfilerProvider.AddMetadata(GpuWorkTimerId, MoveTemp(CborData))
251     Вызывает BeginEvent(Queue, 1, Time, MetadataTimerId)
252     Выходит из ближайшего цикла или switch — break;
255   Ветка RouteId_EventEndWork
257     Объявляет — uint32 QueueId = EventData.GetValue<uint32>("QueueId");
258     Объявляет — const uint64 GPUTimestampBOP = EventData.GetValue<uint64>("GPUTimestampBOP");
259     Объявляет — const double Time = Context.EventTime.AsSeconds(GPUTimestampBOP);
261     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventEndWork QueueId=%u, GPUTimestampBOP=%f", QueueId, Time)
263     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
264     Вызывает EndEvent(Queue, 1, Time, GpuWorkTimerId)
265     Выходит из ближайшего цикла или switch — break;
268   Ветка RouteId_EventWait
270     Объявляет — uint32 QueueId = EventData.GetValue<uint32>("QueueId");
271     Объявляет — const uint64 StartTimestamp = EventData.GetValue<uint64>("StartTime");
272     Объявляет — const double StartTime = Context.EventTime.AsSeconds(StartTimestamp);
274     Объявляет — const uint64 EndTimestamp = EventData.GetValue<uint64>("EndTime");
275     Объявляет — const double EndTime = Context.EventTime.AsSeconds(EndTimestamp);
277     Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] EventWait QueueId=%u, StartTime=%f, EndTime=%f", QueueId, StartTime, EndTime)
279     Если (GpuWaitTimerId == InvalidTimerId)
281       Объявляет — const FString GpuWaitTimerName(TEXT("GpuWait"));
282       Записывает в GpuWaitTimerId значение GetOrAddTimer(~0u, GpuWaitTimerName)
285     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
286     Объявляет — TArray<uint8> CborData;
288     Вызывает CborData.Reserve(256)
289     Объявляет — FMemoryWriter MemoryWriter(CborData, false, true);
290     Объявляет — FCborWriter CborWriter(&MemoryWriter, ECborEndianness::StandardCompliant);
291     Вызывает CborWriter.WriteContainerStart(ECborCode::Map, 1)
292     Вызывает CborWriter.WriteValue("Frame", 5)
293     Вызывает CborWriter.WriteValue((int64)Queue.FrameNumber)
295     Объявляет — uint32 MetadataTimerId;
297     Объявляет — FAnalysisSessionEditScope _(Session);
298     Записывает в MetadataTimerId значение TimingProfilerProvider.AddMetadata(GpuWaitTimerId, MoveTemp(CborData))
301     Вызывает BeginEvent(Queue, 1, StartTime, MetadataTimerId)
302     Вызывает EndEvent(Queue, 1, EndTime, GpuWaitTimerId)
303     Выходит из ближайшего цикла или switch — break;
306   Ветка RouteId_EventStats
308     Объявляет — const uint32 QueueId = EventData.GetValue<uint32>("QueueId");
309     Объявляет — const uint32 NumDraws = EventData.GetValue<uint32>("NumDraws");
310     Объявляет — const uint32 NumPrimitives = EventData.GetValue<uint32>("NumPrimitives");
312     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
314     Обновляет Queue.NumDraws операцией += с NumDraws
315     Обновляет Queue.NumPrimitives операцией += с NumPrimitives
316     Выходит из ближайшего цикла или switch — break;
319   Ветка RouteId_SignalFence
321     Объявляет — uint32 QueueId = EventData.GetValue<uint32>("QueueId");
322     Объявляет — uint64 Timestamp = EventData.GetValue<uint64>("CPUTimestamp");
323     Объявляет — uint64 Value = EventData.GetValue<uint64>("Value");
323     Операция — ;
325     Объявляет — FQueue& Queue = GetOrAddQueue(QueueId);
326     Объявляет — FGpuSignalFence Fence;
327     Записывает в Fence.Timestamp значение Context.EventTime.AsSeconds(Timestamp)
328     Записывает в Fence.Value значение Value
330     Объявляет — FAnalysisSessionEditScope _(Session);
331     Вызывает TimingProfilerProvider.AddGpuSignalFence(QueueId, Fence)
332     Выходит из ближайшего цикла или switch — break;
335   Ветка RouteId_WaitFence
337     Объявляет — uint32 QueueId = EventData.GetValue<uint32>("QueueId");
338     Объявляет — uint64 Timestamp = EventData.GetValue<uint64>("CPUTimestamp");
339     Объявляет — uint32 QueueToWaitForId = EventData.GetValue<uint32>("QueueToWaitForId");
340     Объявляет — uint64 Value = EventData.GetValue<uint64>("Value");
340     Операция — ;
342     Объявляет — FGpuWaitFence Fence;
343     Записывает в Fence.Timestamp значение Context.EventTime.AsSeconds(Timestamp)
344     Записывает в Fence.Value значение Value
345     Записывает в Fence.QueueToWaitForId значение QueueToWaitForId
347     Объявляет — FAnalysisSessionEditScope _(Session);
348     Вызывает TimingProfilerProvider.AddGpuWaitFence(QueueId, Fence)
349     Выходит из ближайшего цикла или switch — break;
354 Возвращает true
```

<a id="sym-985871"></a>

## TraceServices::FGpuProfilerAnalyzer::GetOrAddQueue

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 359 · function

```
FGpuProfilerAnalyzer::FQueue & TraceServices::FGpuProfilerAnalyzer::GetOrAddQueue(uint32 QueueId)
```

Границы Ctags · строки 359–371

```
361 Объявляет — FQueue* FoundQueue = Queues.Find(QueueId);
362 Если (FoundQueue)
364   Возвращает *FoundQueue
367 Объявляет — FQueue& NewQueue = Queues.Add(QueueId);
368 Записывает в NewQueue.Id значение QueueId
369 Вызывает InitCounters(NewQueue)
370 Возвращает NewQueue
```

<a id="sym-985872"></a>

## TraceServices::FGpuProfilerAnalyzer::BeginEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 375 · function

```
void TraceServices::FGpuProfilerAnalyzer::BeginEvent(FQueue & Queue,int32 StackIndex,double BeginEventTime,uint32 BeginEventTimerId)
```

AST · строки 375–407

```
377 Вызывает Queue.Stack[StackIndex].Push({ BeginEventTime, BeginEventTimerId })
378 Записывает в Queue.LastTime значение BeginEventTime
380 Объявляет — FAnalysisSessionEditScope _(Session);
381 Объявляет — IEditableTimeline<FTimingProfilerEvent>* Timeline = (StackIndex == 1) ? TimingProfilerProvider.GetGpuQueueWorkEditableTimeline(Queue.Id) : TimingProfilerProvider.GetGpuQueueEditableTimeline(Queue.Id);
384 Если (ensure(Timeline))
386   Объявляет — FTimingProfilerEvent Event;
387   Записывает в Event.TimerIndex значение BeginEventTimerId
388   Объявляет — const double LastTimestamp = Timeline->GetLastTimestamp();
389   Если (BeginEventTime < LastTimestamp)
391     Операция — ++ErrorData.NumInterleavedEvents
392     Записывает в ErrorData.InterleavedEventsMaxDelta значение FMath::Max(ErrorData.InterleavedEventsMaxDelta, LastTimestamp - BeginEventTime)
393     Если (++ErrorData.NumWarnings < ErrorData.NumMaxWarnings)
395       Объявляет — uint32 OriginalBeginEventTimerId = TimingProfilerProvider.GetOriginalTimerIdFromMetadata(BeginEventTimerId);
396       Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s BEGIN %d \"%ls\" : Time %f < %f (last) !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", int32(BeginEventTimerId), GetTimerName(OriginalBeginEventTimerId), BeginEventTime, LastTimestamp)
402     Записывает в BeginEventTime значение LastTimestamp
404   Вызывает Timeline->AppendBeginEvent(BeginEventTime, Event)
405   Вызывает Session.UpdateDurationSeconds(BeginEventTime)
```

<a id="sym-985873"></a>

## TraceServices::FGpuProfilerAnalyzer::EndEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 411 · function

```
void TraceServices::FGpuProfilerAnalyzer::EndEvent(FQueue & Queue,int32 StackIndex,double EndEventTime,uint32 EndEventTimerId)
```

AST · строки 411–498

```
413 Записывает в Queue.LastTime значение EndEventTime
415 Если (Queue.Stack[StackIndex].IsEmpty())
417   Завершает вызов без значения
419 Объявляет — FOpenEvent BeginEvent = Queue.Stack[StackIndex].Pop(EAllowShrinking::No);
420 Объявляет — uint32 BeginEventTimerId;
422 Объявляет — FAnalysisSessionReadScope _(Session);
423 Записывает в BeginEventTimerId значение TimingProfilerProvider.GetOriginalTimerIdFromMetadata(BeginEvent.TimerId)
425 Если (EndEventTimerId != InvalidTimerId && EndEventTimerId != BeginEventTimerId)
428   Операция — ++ErrorData.NumMismatchedEvents
429   Если (++ErrorData.NumWarnings < ErrorData.NumMaxWarnings)
431     Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s END %d \"%ls\" (%f) != BEGIN %d \"%ls\" (%f) !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", int32(EndEventTimerId), GetTimerName(EndEventTimerId), EndEventTime, int32(BeginEvent.TimerId), GetTimerName(BeginEventTimerId), BeginEvent.Time)
438 Если (BeginEvent.Time > EndEventTime)
440   Операция — ++ErrorData.NumNegativeDurationEvents
441   Записывает в ErrorData.NegativeDurationEventsMaxDelta значение FMath::Max(ErrorData.NegativeDurationEventsMaxDelta, BeginEvent.Time - EndEventTime)
442   Если (++ErrorData.NumWarnings < ErrorData.NumMaxWarnings)
444     Если (EndEventTimerId == InvalidTimerId)
446       Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s END : Time %f < %f (BEGIN %d \"%ls\") !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", EndEventTime, BeginEvent.Time, int32(BeginEvent.TimerId), GetTimerName(BeginEventTimerId))
452     Иначе
454       Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s END %d \"%ls\" : Time %f < %f (BEGIN %d \"%ls\") !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", int32(EndEventTimerId), GetTimerName(EndEventTimerId), EndEventTime, BeginEvent.Time, int32(BeginEvent.TimerId), GetTimerName(BeginEventTimerId))
464 Объявляет — FAnalysisSessionEditScope _(Session);
465 Объявляет — IEditableTimeline<FTimingProfilerEvent>* Timeline = (StackIndex == 1) ? TimingProfilerProvider.GetGpuQueueWorkEditableTimeline(Queue.Id) : TimingProfilerProvider.GetGpuQueueEditableTimeline(Queue.Id);
468 Если (ensure(Timeline))
470   Объявляет — const double LastTimestamp = Timeline->GetLastTimestamp();
471   Если (EndEventTime < LastTimestamp)
473     Операция — ++ErrorData.NumInterleavedAndReversedEvents
474     Записывает в ErrorData.InterleavedAndReversedEventsMaxDelta значение FMath::Max(ErrorData.InterleavedAndReversedEventsMaxDelta, LastTimestamp - EndEventTime)
475     Если (++ErrorData.NumWarnings < ErrorData.NumMaxWarnings)
477       Если (EndEventTimerId == InvalidTimerId)
479         Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s END : Time %f < %f (last) !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", EndEventTime, LastTimestamp)
484       Иначе
486         Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] Queue %u %s END %d \"%ls\" : Time %f < %f (last) !!!", Queue.Id, StackIndex == 1 ? "WORK" : "BREADCRUMB", int32(EndEventTimerId), GetTimerName(EndEventTimerId), EndEventTime, LastTimestamp)
493     Записывает в EndEventTime значение LastTimestamp
495   Вызывает Timeline->AppendEndEvent(EndEventTime)
496   Вызывает Session.UpdateDurationSeconds(EndEventTime)
```

<a id="sym-985874"></a>

## TraceServices::FGpuProfilerAnalyzer::OnEventBreadcrumbSpec

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 502 · function

```
void TraceServices::FGpuProfilerAnalyzer::OnEventBreadcrumbSpec(const FOnEventContext & Context)
```

AST · строки 502–628

```
504 Объявляет — const auto& EventData = Context.EventData;
506 Объявляет — uint32 SpecId = EventData.GetValue<uint32>("SpecId");
508 Объявляет — FString Name, NameFormat;
509 Вызывает EventData.GetString("StaticName", Name)
510 Вызывает EventData.GetString("NameFormat", NameFormat)
511 Объявляет — TArrayView<const uint8> FieldNames = EventData.GetArrayView<uint8>("FieldNames");
513 Вызывает GPUPROFILER_LOG_API_L2("[GpuProfiler] EventBreadcrumbSpec Id=%u Name=\"%ls\" NameFormat=\"%ls\" Fields[]={%u bytes}", SpecId, *Name, *NameFormat, FieldNames.Num())
516 Если (Name.Compare(NameFormat) == 0)
518   Вызывает Name.Empty()
521 Объявляет — int Index = 0;
522 Цикл с условием — while (Index < NameFormat.Len() && Index < Name.Len())
524   Если (Name[Index] != NameFormat[Index])
526     Выходит из ближайшего цикла или switch — break;
529   Операция — ++Index
532 Если (Index > 1)
534   Вызывает NameFormat.MidInline(Index)
537 Если (Name.IsEmpty())
539   Объявляет — const FString Separators = TEXT("% (=");
540   Записывает в Index значение 0
541   Объявляет — bool bIsInFormatSpecifier = false;
542   Цикл с условием — while (Index < NameFormat.Len())
544     Объявляет — int32 SpecIndex = -1;
545     Если (Separators.FindChar(NameFormat[Index], SpecIndex))
547       Записывает в Name значение NameFormat.Left(Index)
548       Вызывает NameFormat.MidInline(Index)
549       Выходит из ближайшего цикла или switch — break;
552     Операция — ++Index
555   Если (Name.IsEmpty())
557     Если (!NameFormat.IsEmpty())
559       Записывает в Name значение NameFormat
560       Вызывает NameFormat.Empty()
562     Иначе
564       Записывает в Name значение Session.StoreString(TEXT("Unknown"))
569 Объявляет — FMetadataSpec Spec;
570 Если (!NameFormat.IsEmpty())
572   Записывает в Spec.Format значение Session.StoreString(NameFormat)
575 Если (FieldNames.Num() > 0)
577   Объявляет — FMemoryReaderView MemoryReader(FieldNames);
578   Объявляет — FCborReader CborReader(&MemoryReader, ECborEndianness::StandardCompliant);
579   Объявляет — FCborContext CborContext;
581   Цикл с условием — while (CborReader.ReadNext(CborContext))
583     Если (CborContext.MajorType() == ECborCode::TextString)
585       Объявляет — FString Field = CborContext.AsString();
586       Вызывает Spec.FieldNames.Add(Session.StoreString(Field))
591 Объявляет — uint32 TimerId;
592 Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
594   Записывает в TimerId значение *FoundTimerIdBySpecId
595   Вызывает SetTimerName(SpecId, TimerId, Name)
597 Иначе
599   Вызывает GPUPROFILER_LOG_API_L2("[GpuProfiler] EventBreadcrumbSpec with a new timer (\"%ls\")", *Name)
600   Записывает в TimerId значение AddGpuTimer(SpecId, Name)
603 Если (Spec.FieldNames.Num() > 0 || Spec.Format != nullptr)
605   Объявляет — FAnalysisSessionEditScope _(Session);
607   Объявляет — uint32 MetadataSpecId = TimingProfilerProvider.AddMetadataSpec(MoveTemp(Spec));
609   Объявляет — const ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider.GetTimerReader();
610   Объявляет — const FTimingProfilerTimer* PreviousTimer = TimerReader.GetTimer(TimerId);
611   Если (PreviousTimer && PreviousTimer->HasValidMetadataSpecId())
613     Записывает в TimerId значение AddGpuTimer(SpecId, Name)
615     Если (++ErrorData.NumTimerWarnings < ErrorData.NumMaxWarnings)
617       Объявляет — const FMetadataSpec* PreviousMetadataSpec = TimingProfilerProvider.GetMetadataSpec(PreviousTimer->MetadataSpecId);
618       Вызывает check(PreviousMetadataSpec)
619       Вызывает UE_LOGF(LogTraceServices, Warning, "[GpuProfiler] EventBreadcrumbSpec -- de-duplicated timer for SpecId %u -- old: %u (%ls) metadata=\"%ls\" (%d fields) --> new: %u (%ls) metadata=\"%ls\" (%d fields) !!!", SpecId, PreviousTimer->Id, PreviousTimer->Name, PreviousMetadataSpec->Format, PreviousMetadataSpec->FieldNames.Num(), TimerId, *Name, Spec.Format, Spec.FieldNames.Num())
626   Вызывает TimingProfilerProvider.SetMetadataSpec(TimerId, MetadataSpecId)
```

<a id="sym-985875"></a>

## TraceServices::FGpuProfilerAnalyzer::GetOrAddTimer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 632 · function

```
uint32 TraceServices::FGpuProfilerAnalyzer::GetOrAddTimer(uint32 SpecId,const FString & Breadcrumb)
```

AST · строки 632–649

```
634 Если (SpecId != ~0u)
636   Если (const uint32* FoundTimerIdBySpecId = SpecIdToTimerIdMap.Find(SpecId))
638     Возвращает *FoundTimerIdBySpecId
648 Возвращает AddGpuTimer(SpecId, Breadcrumb)
```

<a id="sym-985876"></a>

## TraceServices::FGpuProfilerAnalyzer::AddGpuTimer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 652 · function

```
uint32 TraceServices::FGpuProfilerAnalyzer::AddGpuTimer(uint32 SpecId,const FString & Breadcrumb)
```

AST · строки 652–683

```
654 Объявляет — uint32 TimerId;
655 Объявляет — const TCHAR* TimerName = nullptr;
658 Объявляет — FAnalysisSessionEditScope _(Session);
659 Записывает в TimerId значение TimingProfilerProvider.AddGpuTimer(Breadcrumb)
660 Объявляет — const ITimingProfilerTimerReader& TimerReader = TimingProfilerProvider.GetTimerReader();
661 Объявляет — const FTimingProfilerTimer* Timer = TimerReader.GetTimer(TimerId);
662 Если (Timer)
664   Записывает в TimerName значение Timer->Name
668 Вызывает TimerMap.Add(TimerId, TimerName)
669 Вызывает BreadcrumbMap.Add(Breadcrumb, TimerId)
671 Если (SpecId != ~0u)
673   Вызывает SpecIdToTimerIdMap.Add(SpecId, TimerId)
675   Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] --> AddGpuTimer(SpecId=%u, Name=\"%ls\") --> TimerId=%u", SpecId, TimerName, TimerId)
677 Иначе
679   Вызывает GPUPROFILER_LOG_API_L3("[GpuProfiler] --> AddGpuTimer(Name=\"%ls\") --> TimerId=%u", TimerName, TimerId)
682 Возвращает TimerId
```

<a id="sym-985877"></a>

## TraceServices::FGpuProfilerAnalyzer::GetTimerName

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 687 · function

```
const TCHAR * TraceServices::FGpuProfilerAnalyzer::GetTimerName(uint32 TimerId) const
```

AST · строки 687–695

```
689 Если (TimerId == InvalidTimerId)
691   Возвращает TEXT("<invalid>")
693 Объявляет — const TCHAR* const* TimerNamePtr = TimerMap.Find(TimerId);
694 Возвращает TimerNamePtr ? *TimerNamePtr : TEXT("<unknown>")
```

<a id="sym-985878"></a>

## TraceServices::FGpuProfilerAnalyzer::SetTimerName

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 699 · function

```
void TraceServices::FGpuProfilerAnalyzer::SetTimerName(uint32 SpecId,uint32 TimerId,FStringView TimerName)
```

AST · строки 699–703

```
701 Объявляет — FAnalysisSessionEditScope _(Session);
702 Вызывает TimingProfilerProvider.SetTimerName(TimerId, TimerName)
```

<a id="sym-985879"></a>

## TraceServices::FGpuProfilerAnalyzer::InitCounters

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 707 · function

```
void TraceServices::FGpuProfilerAnalyzer::InitCounters(FQueue & FoundQueue)
```

AST · строки 707–714

```
709 Записывает в FoundQueue.NumDrawsCounter значение EditableCounterProvider.CreateEditableCounter()
710 Вызывает FoundQueue.NumDrawsCounter->SetIsFloatingPoint(false)
712 Записывает в FoundQueue.NumPrimitivesCounter значение EditableCounterProvider.CreateEditableCounter()
713 Вызывает FoundQueue.NumPrimitivesCounter->SetIsFloatingPoint(false)
```

<a id="sym-985880"></a>

## TraceServices::FGpuProfilerAnalyzer::InitCountersDesc

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.cpp, строка 718 · function

```
void TraceServices::FGpuProfilerAnalyzer::InitCountersDesc(FQueue & FoundQueue,uint8 Gpu,uint8 Index,const TCHAR * Name)
```

AST · строки 718–728

```
720 Объявляет — const FString DrawsCounterName = FString::Printf(TEXT("NumDraws_GPU%u_%s_%u"), Gpu, Name, Index);
721 Объявляет — const FString PrimitivesCounterName = FString::Printf(TEXT("NumPrimitives_GPU%u_%s_%u"), Gpu, Name, Index);
723 Вызывает FoundQueue.NumDrawsCounter->SetName(Session.StoreString(DrawsCounterName))
724 Вызывает FoundQueue.NumDrawsCounter->SetDescription(TEXT("The number of draw calls on the specified queue."))
726 Вызывает FoundQueue.NumPrimitivesCounter->SetName(Session.StoreString(PrimitivesCounterName))
727 Вызывает FoundQueue.NumPrimitivesCounter->SetDescription(TEXT("The number of primitives on the specified queue."))
```

<a id="sym-985881"></a>

## TraceServices::FGpuProfilerAnalyzer::FGpuProfilerAnalyzer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 79 · prototype

```
TraceServices::FGpuProfilerAnalyzer::FGpuProfilerAnalyzer(FAnalysisSession & Session,FTimingProfilerProvider & TimingProfilerProvider,IEditableCounterProvider & EditableCounterProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985867)

<a id="sym-985882"></a>

## TraceServices::FGpuProfilerAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 80 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985868)

<a id="sym-985883"></a>

## TraceServices::FGpuProfilerAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 81 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985869)

<a id="sym-985884"></a>

## TraceServices::FGpuProfilerAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 82 · prototype

```
bool TraceServices::FGpuProfilerAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985870)

<a id="sym-985885"></a>

## TraceServices::FGpuProfilerAnalyzer::GetOrAddQueue

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 85 · prototype

```
FQueue & TraceServices::FGpuProfilerAnalyzer::GetOrAddQueue(uint32 QueueId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985871)

<a id="sym-985886"></a>

## TraceServices::FGpuProfilerAnalyzer::BeginEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 86 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::BeginEvent(FQueue & Queue,int32 StackIndex,double Time,uint32 TimerId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985872)

<a id="sym-985887"></a>

## TraceServices::FGpuProfilerAnalyzer::EndEvent

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 87 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::EndEvent(FQueue & Queue,int32 StackIndex,double Time,uint32 TimerId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985873)

<a id="sym-985888"></a>

## TraceServices::FGpuProfilerAnalyzer::OnEventBreadcrumbSpec

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 88 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::OnEventBreadcrumbSpec(const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985874)

<a id="sym-985889"></a>

## TraceServices::FGpuProfilerAnalyzer::GetOrAddTimer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 90 · prototype

```
uint32 TraceServices::FGpuProfilerAnalyzer::GetOrAddTimer(uint32 SpecId,const FString & Breadcrumb)
```

[Разбор связанной реализации](symbols-0986.md#sym-985875)

<a id="sym-985890"></a>

## TraceServices::FGpuProfilerAnalyzer::AddGpuTimer

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 91 · prototype

```
uint32 TraceServices::FGpuProfilerAnalyzer::AddGpuTimer(uint32 SpecId,const FString & Breadcrumb)
```

[Разбор связанной реализации](symbols-0986.md#sym-985876)

<a id="sym-985891"></a>

## TraceServices::FGpuProfilerAnalyzer::GetTimerName

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 92 · prototype

```
const TCHAR * TraceServices::FGpuProfilerAnalyzer::GetTimerName(uint32 TimerId) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985877)

<a id="sym-985892"></a>

## TraceServices::FGpuProfilerAnalyzer::SetTimerName

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 93 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::SetTimerName(uint32 SpecId,uint32 TimerId,FStringView TimerName)
```

[Разбор связанной реализации](symbols-0986.md#sym-985878)

<a id="sym-985893"></a>

## TraceServices::FGpuProfilerAnalyzer::InitCounters

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 95 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::InitCounters(FQueue & FoundQueue)
```

[Разбор связанной реализации](symbols-0986.md#sym-985879)

<a id="sym-985894"></a>

## TraceServices::FGpuProfilerAnalyzer::InitCountersDesc

Source/Developer/TraceServices/Private/Analyzers/GpuProfilerTraceAnalysis.h, строка 96 · prototype

```
void TraceServices::FGpuProfilerAnalyzer::InitCountersDesc(FQueue & FoundQueue,uint8 Gpu,uint8 Index,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-0986.md#sym-985880)

<a id="sym-985895"></a>

## TraceServices::FKnownEventProcessor::FKnownEventProcessor

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 19 · function

```
TraceServices::FKnownEventProcessor::FKnownEventProcessor()
```

AST · строки 19–25

```
21 Вызывает KnownEvents.AddDefaulted((int)EKnownEvent::Count)
22 Вызывает KnownEventMap.AddDefaulted(MaxKnownEventId + 1)
24 Вызывает Reset()
```

<a id="sym-985896"></a>

## TraceServices::FKnownEventProcessor::~FKnownEventProcessor

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 29 · function

```
TraceServices::FKnownEventProcessor::~FKnownEventProcessor()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-985897"></a>

## TraceServices::FKnownEventProcessor::Reset

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 35 · function

```
void TraceServices::FKnownEventProcessor::Reset()
```

AST · строки 35–45

```
37 Записывает в KnownEvents[(int)EKnownEvent::Invalid].Id значение InvalidEventId
38 Записывает в KnownEvents[(int)EKnownEvent::Trace_NewEvent].Id значение 0
40 Цикл — for (uint32 EventId = 0; EventId <= MaxKnownEventId; ++EventId)
42   Записывает в KnownEventMap[EventId] значение EKnownEvent::Invalid
44 Записывает в KnownEventMap[0] значение EKnownEvent::Trace_NewEvent
```

<a id="sym-985898"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 49 · function

```
void TraceServices::FKnownEventProcessor::RegisterCallbacks()
```

AST · строки 49–158

```
51 Операция — using FOnEventContext = UE::Trace::IAnalyzer::FOnEventContext;
52 Операция — using FEventData = UE::Trace::IAnalyzer::FEventData;
57 Записывает в KnownEvents[(int)EKnownEvent::Misc_RegionBeginWithId].Callback значение [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("CycleAndId"); UpdateThreadTime(Context, Cycle); }
67 Записывает в KnownEvents[(int)EKnownEvent::CpuProfiler_EventBatchV3].Callback значение [this](const FOnEventContext& Context) { const FEventData& EventData = Context.EventData; TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data"); if (Data.GetData() != nullptr) { ProcessCpuEventBatchV2V3(Context, Data.GetData(), Data.Num(), 3); } }
78 Записывает в KnownEvents[(int)EKnownEvent::CpuProfiler_EventBatchV2].Callback значение [this](const FOnEventContext& Context) { const FEventData& EventData = Context.EventData; TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data"); if (Data.GetData() != nullptr) { ProcessCpuEventBatchV2V3(Context, Data.GetData(), Data.Num(), 2); } }
89 Записывает в KnownEvents[(int)EKnownEvent::CpuProfiler_EventBatch].Callback значение KnownEvents[(int)EKnownEvent::CpuProfiler_EndCapture].Callback = [this](const FOnEventContext& Context) { const FEventData& EventData = Context.EventData; TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data"); if (Data.GetData() != nullptr) { ProcessCpuEventBatchV1(Context, Data.GetData(), Data.Num()); } }
104 Записывает в KnownEvents[(int)EKnownEvent::GpuProfiler_EventBeginBreadcrumb].Callback значение KnownEvents[(int)EKnownEvent::GpuProfiler_EventBeginWork].Callback = [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("GPUTimestampTOP"); UpdateThreadTime(Context, Cycle); }
111 Записывает в KnownEvents[(int)EKnownEvent::GpuProfiler_EventEndBreadcrumb].Callback значение KnownEvents[(int)EKnownEvent::GpuProfiler_EventEndWork].Callback = [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("GPUTimestampBOP"); UpdateThreadTime(Context, Cycle); }
118 Записывает в KnownEvents[(int)EKnownEvent::GpuProfiler_EventWait].Callback значение [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("EndTime"); UpdateThreadTime(Context, Cycle); }
124 Записывает в KnownEvents[(int)EKnownEvent::GpuProfiler_SignalFence].Callback значение KnownEvents[(int)EKnownEvent::GpuProfiler_WaitFence].Callback = [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("CPUTimestamp"); UpdateThreadTime(Context, Cycle); }
135 Записывает в KnownEvents[(int)EKnownEvent::Misc_Bookmark].Callback значение KnownEvents[(int)EKnownEvent::Misc_ScreenshotHeader].Callback = KnownEvents[(int)EKnownEvent::Misc_RegionBegin].Callback = KnownEvents[(int)EKnownEvent::Misc_RegionEnd].Callback = KnownEvents[(int)EKnownEvent::Misc_RegionEndWithId].Callback = KnownEvents[(int)EKnownEvent::Misc_BeginFrame].Callback = KnownEvents[(int)EKnownEvent::Misc_EndFrame].Callback = KnownEvents[(int)EKnownEvent::Logging_LogMessage].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_BeginOpen].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_EndOpen].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_BeginRead].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_EndRead].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_BeginClose].Callback = KnownEvents[(int)EKnownEvent::PlatformFile_EndClose].Callback = KnownEvents[(int)EKnownEvent::CpuProfiler_EndThread].Callback = KnownEvents[(int)EKnownEvent::Memory_Marker].Callback = KnownEvents[(int)EKnownEvent::LLM_TagValue].Callback = KnownEvents[(int)EKnownEvent::SlateTrace_AddWidget].Callback = [this](const FOnEventContext& Context) { const uint64 Cycle = Context.EventData.GetValue<uint64>("Cycle"); UpdateThreadTime(Context, Cycle); }
```

<a id="sym-985899"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0102

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 59 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0102(const FOnEventContext& Context)
```

Лямбда AST · строки 59–62

```
58 Захват лямбды — [this]
60 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("CycleAndId");
61 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985900"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0202

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 69 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0202(const FOnEventContext& Context)
```

Лямбда AST · строки 69–76

```
68 Захват лямбды — [this]
70 Объявляет — const FEventData& EventData = Context.EventData;
71 Объявляет — TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data");
72 Если (Data.GetData() != nullptr)
74   Вызывает ProcessCpuEventBatchV2V3(Context, Data.GetData(), Data.Num(), 3)
```

<a id="sym-985901"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0302

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 80 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0302(const FOnEventContext& Context)
```

Лямбда AST · строки 80–87

```
79 Захват лямбды — [this]
81 Объявляет — const FEventData& EventData = Context.EventData;
82 Объявляет — TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data");
83 Если (Data.GetData() != nullptr)
85   Вызывает ProcessCpuEventBatchV2V3(Context, Data.GetData(), Data.Num(), 2)
```

<a id="sym-985902"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0402

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 92 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0402(const FOnEventContext& Context)
```

Лямбда AST · строки 92–99

```
91 Захват лямбды — [this]
93 Объявляет — const FEventData& EventData = Context.EventData;
94 Объявляет — TArrayView<const uint8> Data = EventData.GetArrayView<uint8>("Data");
95 Если (Data.GetData() != nullptr)
97   Вызывает ProcessCpuEventBatchV1(Context, Data.GetData(), Data.Num())
```

<a id="sym-985903"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0502

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 107 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0502(const FOnEventContext& Context)
```

Лямбда AST · строки 107–110

```
106 Захват лямбды — [this]
108 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("GPUTimestampTOP");
109 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985904"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0602

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 114 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0602(const FOnEventContext& Context)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this]
115 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("GPUTimestampBOP");
116 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985905"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0702

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 120 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0702(const FOnEventContext& Context)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this]
121 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("EndTime");
122 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985906"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0802

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 127 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0802(const FOnEventContext& Context)
```

Лямбда AST · строки 127–130

```
126 Захват лямбды — [this]
128 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("CPUTimestamp");
129 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985907"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0902

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 154 · function

```
TraceServices::FKnownEventProcessor::RegisterCallbacks::__anonc52dfb8e0902(const FOnEventContext& Context)
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [this]
155 Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("Cycle");
156 Вызывает UpdateThreadTime(Context, Cycle)
```

<a id="sym-985908"></a>

## TraceServices::FKnownEventProcessor::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 162 · function

```
void TraceServices::FKnownEventProcessor::OnAnalysisBegin(const UE::Trace::IAnalyzer::FOnAnalysisContext & Context)
```

AST · строки 162–166

```
164 Вызывает Reset()
165 Вызывает RegisterCallbacks()
```

<a id="sym-985909"></a>

## TraceServices::FKnownEventProcessor::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 170 · function

```
void TraceServices::FKnownEventProcessor::OnAnalysisEnd()
```

AST · строки 170–172

```
171 Пустое тело функции.
```

<a id="sym-985910"></a>

## TraceServices::FKnownEventProcessor::OnNewEvent

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 176 · function

```
void TraceServices::FKnownEventProcessor::OnNewEvent(const UE::Trace::IAnalyzer::FEventTypeInfo & TypeInfo)
```

AST с фрагментами · строки 176–342

```
178 Объявляет — const uint32 EventId = TypeInfo.GetId();
179 Если (!ensure(EventId <= MaxKnownEventId))
181   Завершает вызов без значения
184 Объявляет — const ANSICHAR* LoggerName = TypeInfo.GetLoggerName();
185 Вызывает check(LoggerName != nullptr)
187 Объявляет — const ANSICHAR* EventName = TypeInfo.GetName();
188 Вызывает check(EventName != nullptr)
190 Операция — #define BEGIN_KNOWN_LOGGER(_Name) \ if (FCStringAnsi::Strcmp(LoggerName, _Name) == 0) \ {
194 Операция — #define KNOWN_EVENT(_Name,_Id) \ if (FCStringAnsi::Strcmp(EventName, _Name) == 0) \ { \ KnownEvents[(int)EKnownEvent::_Id].Id = EventId; \ KnownEventMap[EventId] = EKnownEvent::_Id; \ return; \ }
202 Операция — #define END_KNOWN_LOGGER() \ return; \ }
206 Вызывает BEGIN_KNOWN_LOGGER("$Trace")
207 Вызывает KNOWN_EVENT("NewEvent", Trace_NewEvent)
214 Вызывает END_KNOWN_LOGGER()
226 Вызывает BEGIN_KNOWN_LOGGER("Misc")
231 Вызывает KNOWN_EVENT("Bookmark", Misc_Bookmark)
232 Вызывает KNOWN_EVENT("ScreenshotHeader", Misc_ScreenshotHeader)
233 Вызывает KNOWN_EVENT("RegionBegin", Misc_RegionBegin)
234 Вызывает KNOWN_EVENT("RegionBeginWithId", Misc_RegionBeginWithId)
235 Вызывает KNOWN_EVENT("RegionEnd", Misc_RegionEnd)
236 Вызывает KNOWN_EVENT("RegionEndWithId", Misc_RegionEndWithId)
241 Вызывает KNOWN_EVENT("BeginFrame", Misc_BeginFrame)
242 Вызывает KNOWN_EVENT("EndFrame", Misc_EndFrame)
243 Вызывает END_KNOWN_LOGGER()
245 Вызывает BEGIN_KNOWN_LOGGER("Logging")
248 Вызывает KNOWN_EVENT("LogMessage", Logging_LogMessage)
249 Вызывает END_KNOWN_LOGGER()
251 Вызывает BEGIN_KNOWN_LOGGER("PlatformFile")
252 Вызывает KNOWN_EVENT("BeginOpen", PlatformFile_BeginOpen)
253 Вызывает KNOWN_EVENT("EndOpen", PlatformFile_EndOpen)
254 Вызывает KNOWN_EVENT("BeginRead", PlatformFile_BeginRead)
255 Вызывает KNOWN_EVENT("EndRead", PlatformFile_EndRead)
256 Вызывает KNOWN_EVENT("BeginClose", PlatformFile_BeginClose)
257 Вызывает KNOWN_EVENT("EndClose", PlatformFile_EndClose)
258 Вызывает END_KNOWN_LOGGER()
265 Вызывает BEGIN_KNOWN_LOGGER("GpuProfiler")
273 Вызывает KNOWN_EVENT("EventBeginBreadcrumb", GpuProfiler_EventBeginBreadcrumb)
274 Вызывает KNOWN_EVENT("EventEndBreadcrumb", GpuProfiler_EventEndBreadcrumb)
275 Вызывает KNOWN_EVENT("EventBeginWork", GpuProfiler_EventBeginWork)
276 Вызывает KNOWN_EVENT("EventEndWork", GpuProfiler_EventEndWork)
277 Вызывает KNOWN_EVENT("EventWait", GpuProfiler_EventWait)
279 Вызывает KNOWN_EVENT("SignalFence", GpuProfiler_SignalFence)
280 Вызывает KNOWN_EVENT("WaitFence", GpuProfiler_WaitFence)
281 Вызывает END_KNOWN_LOGGER()
283 Вызывает BEGIN_KNOWN_LOGGER("CpuProfiler")
286 Вызывает KNOWN_EVENT("Metadata", CpuProfiler_Metadata)
287 Вызывает KNOWN_EVENT("EventBatchV3", CpuProfiler_EventBatchV3)
288 Вызывает KNOWN_EVENT("EventBatchV2", CpuProfiler_EventBatchV2)
289 Вызывает KNOWN_EVENT("EventBatch", CpuProfiler_EventBatch)
290 Вызывает KNOWN_EVENT("EndCapture", CpuProfiler_EndCapture)
291 Вызывает KNOWN_EVENT("EndThread", CpuProfiler_EndThread)
292 Вызывает END_KNOWN_LOGGER()
310 Вызывает BEGIN_KNOWN_LOGGER("Memory")
311 Вызывает KNOWN_EVENT("Marker", Memory_Marker)
312 Вызывает END_KNOWN_LOGGER()
314 Вызывает BEGIN_KNOWN_LOGGER("LLM")
315 Вызывает KNOWN_EVENT("TagValue", LLM_TagValue)
318 Вызывает END_KNOWN_LOGGER()
320 Вызывает BEGIN_KNOWN_LOGGER("SlateTrace")
321 Вызывает KNOWN_EVENT("AddWidget", SlateTrace_AddWidget)
322 Вызывает END_KNOWN_LOGGER()
324 Операция — #undef BEGIN_KNOWN_LOGGER
325 Операция — #undef KNOWN_EVENT
326 Операция — #undef END_KNOWN_LOGGER
328 Объявляет — const uint32 FieldCount = TypeInfo.GetFieldCount();
329 Цикл — for (uint32 FieldIndex = 0; FieldIndex < FieldCount; ++FieldIndex)
331   Объявляет — const UE::Trace::IAnalyzer::FEventFieldInfo& FieldInfo = *(TypeInfo.GetFieldInfo(FieldIndex));
332   Если (!FieldInfo.IsArray() && FieldInfo.GetType() == UE::Trace::IAnalyzer::FEventFieldInfo::EType::Integer && !FieldInfo.IsSigned() && FieldInfo.GetTypeSize() == 8 && FCStringAnsi::Strcmp(FieldInfo.GetName(), "Cycle") == 0)
338     Вызывает CycleEvents.Add(EventId)
339     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-985911"></a>

## TraceServices::FKnownEventProcessor::OnEvent

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 346 · function

```
void TraceServices::FKnownEventProcessor::OnEvent(uint32 EventId,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 346–367

```
348 Если (ensure(EventId <= MaxKnownEventId))
350   Объявляет — EKnownEvent KnownEvent = KnownEventMap[EventId];
351   Вызывает check((int)KnownEvent < (int)EKnownEvent::Count)
352   Объявляет — const FKnownEvent& Event = KnownEvents[(int)KnownEvent];
354   Если (Event.Callback)
356     Вызывает Event.Callback(Context)
357     Завершает вызов без значения
362 Если (CycleEvents.Contains(EventId))
364   Объявляет — const uint64 Cycle = Context.EventData.GetValue<uint64>("Cycle");
365   Вызывает OnUpdateThreadTime(Context.ThreadInfo.GetId(), Context, Cycle)
```

<a id="sym-985912"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 371 · function

```
void TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize)
```

AST · строки 371–390

```
376 Объявляет — constexpr uint32 Bias = 0x70000000;
377 Объявляет — uint32 ThreadId = Context.EventData.GetValue<uint32>("ThreadId", 0);
378 Обновляет ThreadId операцией |= с ThreadId ? Bias : Context.ThreadInfo.GetId()
380 Объявляет — FThreadInfo& Thread = GetOrAddThread(ThreadId);
382 Записывает в Thread.Cycle значение ProcessCpuEventBatchV1(Context, BufferPtr, BufferSize, Thread.Cycle)
384 Вызывает OnUpdateThreadTime(ThreadId, Context, Thread.Cycle)
386 Если (ThreadId != Context.ThreadInfo.GetId())
388   Вызывает OnUpdateThreadTime(Context.ThreadInfo.GetId(), Context, Thread.Cycle)
```

<a id="sym-985913"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 394 · function

```
uint64 TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,uint64 ThreadCycle)
```

AST · строки 394–413

```
396 Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
397 Цикл с условием — while (BufferPtr < BufferEnd)
399   Объявляет — uint64 DecodedCycle = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
400   Обновляет ThreadCycle операцией += с (DecodedCycle >> 1)
402   Если (DecodedCycle & 1ull)
404     Объявляет — uint32 SpecId = (uint32)FTraceAnalyzerUtils::Decode7bit(BufferPtr);
407 Если (!ensure(BufferPtr == BufferEnd))
412 Возвращает ThreadCycle
```

<a id="sym-985914"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 417 · function

```
void TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,int32 Version)
```

AST · строки 417–425

```
419 Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
420 Объявляет — FThreadInfo& Thread = GetOrAddThread(ThreadId);
422 Записывает в Thread.Cycle значение ProcessCpuEventBatchV2V3(Context, BufferPtr, BufferSize, Version, Thread.Cycle)
424 Вызывает OnUpdateThreadTime(ThreadId, Context, Thread.Cycle)
```

<a id="sym-985915"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 429 · function

```
uint64 TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,int32 Version,uint64 ThreadCycle)
```

AST · строки 429–499

```
431 Вызывает check(Context.EventTime.GetTimestamp() == 0)
432 Объявляет — const uint64 BaseCycle = Context.EventTime.AsCycle64();
434 Объявляет — const uint8* BufferEnd = BufferPtr + BufferSize;
435 Цикл с условием — while (BufferPtr < BufferEnd)
437   Объявляет — uint64 DecodedCycle = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
438   Объявляет — uint64 ActualCycle = (DecodedCycle >> 2);
441   Если (ActualCycle < ThreadCycle)
443     Обновляет ActualCycle операцией += с ThreadCycle
448   Если (ActualCycle < BaseCycle)
450     Обновляет ActualCycle операцией += с BaseCycle
453   Если (DecodedCycle & 2ull)
455     Если (DecodedCycle & 1ull)
457       Объявляет — uint64 CoroutineId = FTraceAnalyzerUtils::Decode7bit(BufferPtr);
458       Объявляет — uint32 TimerScopeDepth = (uint32)FTraceAnalyzerUtils::Decode7bit(BufferPtr);
460     Иначе
462       Объявляет — uint32 TimerScopeDepth = (uint32)FTraceAnalyzerUtils::Decode7bit(BufferPtr);
465   Иначе
467     Если (DecodedCycle & 1ull)
469       Объявляет — uint32 SpecId = (uint32)FTraceAnalyzerUtils::Decode7bit(BufferPtr);
470       Ветка препроцессора — #if 0
471         Если (Version == 3)
473           Если (SpecId & 1u)
475             Объявляет — uint32 MetadataId = SpecId >> 1;
477           Иначе
479             Записывает в SpecId значение SpecId >> 1
482         Иначе
490   Вызывает check(ActualCycle > 0)
491   Записывает в ThreadCycle значение ActualCycle
493 Если (!ensure(BufferPtr == BufferEnd))
498 Возвращает ThreadCycle
```

<a id="sym-985916"></a>

## TraceServices::FKnownEventProcessor::GetOrAddThread

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 503 · function

```
FKnownEventProcessor::FThreadInfo & TraceServices::FKnownEventProcessor::GetOrAddThread(uint32 ThreadId)
```

Границы Ctags · строки 503–511

```
505 Объявляет — FThreadInfo* FoundThread = ThreadMap.Find(ThreadId);
506 Если (FoundThread)
508   Возвращает *FoundThread
510 Возвращает ThreadMap.Add(ThreadId, { ThreadId })
```

<a id="sym-985917"></a>

## TraceServices::FKnownEventProcessor::UpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 515 · function

```
void TraceServices::FKnownEventProcessor::UpdateThreadTime(const UE::Trace::IAnalyzer::FOnEventContext & Context,uint64 Cycle)
```

AST · строки 515–522

```
517 Если (Cycle != 0)
519   Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
520   Вызывает OnUpdateThreadTime(ThreadId, Context, Cycle)
```

<a id="sym-985918"></a>

## TraceServices::FKnownEventProcessor::OnUpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.cpp, строка 526 · function

```
void TraceServices::FKnownEventProcessor::OnUpdateThreadTime(uint32 ThreadId,const UE::Trace::IAnalyzer::FOnEventContext & Context,uint64 Cycle)
```

AST · строки 526–532

```
528 Если (OnUpdateThreadTimeCallback)
530   Вызывает OnUpdateThreadTimeCallback(ThreadId, Context, Cycle)
```

<a id="sym-985919"></a>

## TraceServices::FKnownEventProcessor::FKnownEventProcessor

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 135 · prototype

```
TraceServices::FKnownEventProcessor::FKnownEventProcessor()
```

[Разбор связанной реализации](symbols-0986.md#sym-985895)

<a id="sym-985920"></a>

## TraceServices::FKnownEventProcessor::~FKnownEventProcessor

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 136 · prototype

```
TraceServices::FKnownEventProcessor::~FKnownEventProcessor()
```

[Разбор связанной реализации](symbols-0986.md#sym-985896)

<a id="sym-985921"></a>

## TraceServices::FKnownEventProcessor::Reset

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 138 · prototype

```
void TraceServices::FKnownEventProcessor::Reset()
```

[Разбор связанной реализации](symbols-0986.md#sym-985897)

<a id="sym-985922"></a>

## TraceServices::FKnownEventProcessor::SetOnUpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 140 · function

```
void TraceServices::FKnownEventProcessor::SetOnUpdateThreadTime(const FOnUpdateThreadTimeFunc & Callback)
```

Выполняет присваивание OnUpdateThreadTimeCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в OnUpdateThreadTimeCallback значение Callback
```

<a id="sym-985923"></a>

## TraceServices::FKnownEventProcessor::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 145 · prototype

```
void TraceServices::FKnownEventProcessor::OnAnalysisBegin(const UE::Trace::IAnalyzer::FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985908)

<a id="sym-985924"></a>

## TraceServices::FKnownEventProcessor::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 146 · prototype

```
void TraceServices::FKnownEventProcessor::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985909)

<a id="sym-985925"></a>

## TraceServices::FKnownEventProcessor::OnNewEvent

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 147 · prototype

```
void TraceServices::FKnownEventProcessor::OnNewEvent(const UE::Trace::IAnalyzer::FEventTypeInfo & TypeInfo)
```

[Разбор связанной реализации](symbols-0986.md#sym-985910)

<a id="sym-985926"></a>

## TraceServices::FKnownEventProcessor::OnEvent

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 148 · prototype

```
void TraceServices::FKnownEventProcessor::OnEvent(uint32 EventId,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985911)

<a id="sym-985927"></a>

## TraceServices::FKnownEventProcessor::IsKnownEvent

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 151 · function

```
bool TraceServices::FKnownEventProcessor::IsKnownEvent(uint32 EventId,EKnownEvent KnownEvent) const
```

AST · строки 151–154

```
153 Возвращает EventId == KnownEvents[(int)KnownEvent].Id
```

<a id="sym-985928"></a>

## TraceServices::FKnownEventProcessor::RegisterCallbacks

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 156 · prototype

```
void TraceServices::FKnownEventProcessor::RegisterCallbacks()
```

[Разбор связанной реализации](symbols-0986.md#sym-985898)

<a id="sym-985929"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 158 · prototype

```
void TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-0986.md#sym-985912)

<a id="sym-985930"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 159 · prototype

```
uint64 TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV1(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,uint64 ThreadCycle)
```

[Разбор связанной реализации](symbols-0986.md#sym-985913)

<a id="sym-985931"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 161 · prototype

```
void TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,int32 Version)
```

[Разбор связанной реализации](symbols-0986.md#sym-985914)

<a id="sym-985932"></a>

## TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 162 · prototype

```
uint64 TraceServices::FKnownEventProcessor::ProcessCpuEventBatchV2V3(const UE::Trace::IAnalyzer::FOnEventContext & Context,const uint8 * BufferPtr,uint32 BufferSize,int32 Version,uint64 ThreadCycle)
```

[Разбор связанной реализации](symbols-0986.md#sym-985915)

<a id="sym-985933"></a>

## TraceServices::FKnownEventProcessor::GetOrAddThread

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 164 · prototype

```
FThreadInfo & TraceServices::FKnownEventProcessor::GetOrAddThread(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985916)

<a id="sym-985934"></a>

## TraceServices::FKnownEventProcessor::UpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 166 · prototype

```
void TraceServices::FKnownEventProcessor::UpdateThreadTime(const UE::Trace::IAnalyzer::FOnEventContext & Context,uint64 Cycle)
```

[Разбор связанной реализации](symbols-0986.md#sym-985917)

<a id="sym-985935"></a>

## TraceServices::FKnownEventProcessor::OnUpdateThreadTime

Source/Developer/TraceServices/Private/Analyzers/KnownEventProcessor.h, строка 167 · prototype

```
void TraceServices::FKnownEventProcessor::OnUpdateThreadTime(uint32 ThreadId,const UE::Trace::IAnalyzer::FOnEventContext & Context,uint64 Cycle)
```

[Разбор связанной реализации](symbols-0986.md#sym-985918)

<a id="sym-985936"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FAsyncLoadingTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 60 · function

```
TraceServices::FAsyncLoadingTraceAnalyzer::FAsyncLoadingTraceAnalyzer(IAnalysisSession & InSession,FLoadTimeProfilerProvider & InLoadTimeProfilerProvider)
```

AST · строки 60–64

```
61 Инициализирует — : Session(InSession) , LoadTimeProfilerProvider(InLoadTimeProfilerProvider)
63 Пустое тело функции.
```

<a id="sym-985937"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::~FAsyncLoadingTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 66 · function

```
TraceServices::FAsyncLoadingTraceAnalyzer::~FAsyncLoadingTraceAnalyzer()
```

AST · строки 66–84

```
68 Перебор — for (const auto& KV : ThreadStatesMap)
70   Операция — delete KV.Value
72 Перебор — for (const auto& KV : ActiveAsyncPackagesMap)
74   Операция — delete KV.Value
76 Перебор — for (const auto& KV : ActiveRequestsMap)
78   Операция — delete KV.Value
80 Перебор — for (const auto& KV : ActiveLinkersMap)
82   Операция — delete KV.Value
```

<a id="sym-985938"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 86 · function

```
FAsyncLoadingTraceAnalyzer::FThreadState & TraceServices::FAsyncLoadingTraceAnalyzer::GetThreadState(uint32 ThreadId)
```

Границы Ctags · строки 86–97

```
88 Объявляет — FThreadState* ThreadState = ThreadStatesMap.FindRef(ThreadId);
89 Если (!ThreadState)
91   Записывает в ThreadState значение new FThreadState()
92   Вызывает ThreadStatesMap.Add(ThreadId, ThreadState)
93   Объявляет — FAnalysisSessionEditScope _(Session);
94   Записывает в ThreadState->CpuTimeline значение &LoadTimeProfilerProvider.EditCpuTimeline(ThreadId)
96 Возвращает *ThreadState
```

<a id="sym-985939"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::GetClassInfo

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 99 · function

```
const FClassInfo * TraceServices::FAsyncLoadingTraceAnalyzer::GetClassInfo(uint64 ClassPtr) const
```

AST · строки 99–110

```
101 Объявляет — const FClassInfo* const* ClassInfo = ClassInfosMap.Find(ClassPtr);
102 Если (ClassInfo)
104   Возвращает *ClassInfo
106 Иначе
108   Возвращает nullptr
```

<a id="sym-985940"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 112 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 112–151

```
114 Объявляет — auto& Builder = Context.InterfaceBuilder;
116 Вызывает Builder.RouteEvent(RouteId_StartAsyncLoading, "LoadTime", "StartAsyncLoading")
117 Вызывает Builder.RouteEvent(RouteId_SuspendAsyncLoading, "LoadTime", "SuspendAsyncLoading")
118 Вызывает Builder.RouteEvent(RouteId_ResumeAsyncLoading, "LoadTime", "ResumeAsyncLoading")
119 Вызывает Builder.RouteEvent(RouteId_PackageSummary, "LoadTime", "PackageSummary")
120 Вызывает Builder.RouteEvent(RouteId_BeginProcessSummary, "LoadTime", "BeginProcessSummary")
121 Вызывает Builder.RouteEvent(RouteId_EndProcessSummary, "LoadTime", "EndProcessSummary")
122 Вызывает Builder.RouteEvent(RouteId_BeginCreateExport, "LoadTime", "BeginCreateExport")
123 Вызывает Builder.RouteEvent(RouteId_EndCreateExport, "LoadTime", "EndCreateExport")
124 Вызывает Builder.RouteEvent(RouteId_BeginSerializeExport, "LoadTime", "BeginSerializeExport")
125 Вызывает Builder.RouteEvent(RouteId_EndSerializeExport, "LoadTime", "EndSerializeExport")
126 Вызывает Builder.RouteEvent(RouteId_BeginPostLoad, "LoadTime", "BeginPostLoad")
127 Вызывает Builder.RouteEvent(RouteId_EndPostLoad, "LoadTime", "EndPostLoad")
128 Вызывает Builder.RouteEvent(RouteId_BeginPostLoadObject, "LoadTime", "BeginPostLoadObject")
129 Вызывает Builder.RouteEvent(RouteId_EndPostLoadObject, "LoadTime", "EndPostLoadObject")
130 Вызывает Builder.RouteEvent(RouteId_NewAsyncPackage, "LoadTime", "NewAsyncPackage")
131 Вызывает Builder.RouteEvent(RouteId_DestroyAsyncPackage, "LoadTime", "DestroyAsyncPackage")
132 Вызывает Builder.RouteEvent(RouteId_NewLinker, "LoadTime", "NewLinker")
133 Вызывает Builder.RouteEvent(RouteId_DestroyLinker, "LoadTime", "DestroyLinker")
134 Вызывает Builder.RouteEvent(RouteId_BeginRequest, "LoadTime", "BeginRequest")
135 Вызывает Builder.RouteEvent(RouteId_EndRequest, "LoadTime", "EndRequest")
136 Вызывает Builder.RouteEvent(RouteId_BeginRequestGroup, "LoadTime", "BeginRequestGroup")
137 Вызывает Builder.RouteEvent(RouteId_EndRequestGroup, "LoadTime", "EndRequestGroup")
138 Вызывает Builder.RouteEvent(RouteId_AsyncPackageRequestAssociation, "LoadTime", "AsyncPackageRequestAssociation")
139 Вызывает Builder.RouteEvent(RouteId_AsyncPackageLinkerAssociation, "LoadTime", "AsyncPackageLinkerAssociation")
140 Вызывает Builder.RouteEvent(RouteId_AsyncPackageImportDependency, "LoadTime", "AsyncPackageImportDependency")
141 Вызывает Builder.RouteEvent(RouteId_ClassInfo, "LoadTime", "ClassInfo")
142 Вызывает Builder.RouteEvent(RouteId_BatchIssued, "IoDispatcher", "BatchIssued")
143 Вызывает Builder.RouteEvent(RouteId_BatchResolved, "IoDispatcher", "BatchResolved")
145 Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
146   Вызывает Builder.RouteEvent(RouteId_BeginObjectScope, "LoadTime", "BeginObjectScope")
147   Вызывает Builder.RouteEvent(RouteId_EndObjectScope, "LoadTime", "EndObjectScope")
148   Вызывает Builder.RouteEvent(RouteId_BeginPostLoadExport, "LoadTime", "BeginPostLoadExport")
149   Вызывает Builder.RouteEvent(RouteId_EndPostLoadExport, "LoadTime", "EndPostLoadExport")
```

<a id="sym-985941"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 153 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 153–173

```
155 Если (ErrorCount > 0)
157   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG(Error, TEXT("%llu errors, %llu warnings"), ErrorCount, WarningCount)
159 Иначе
159   Если (WarningCount > 0)
161     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG(Warning, TEXT("%llu errors, %llu warnings"), ErrorCount, WarningCount)
164 Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG(Log, TEXT("Analysis completed (%d threads, %d active async packages, %d active requests + %d fake requests, %d active linkers, %d active batches, %d exports, %d classes)."), ThreadStatesMap.Num(), ActiveAsyncPackagesMap.Num(), ActiveRequestsMap.Num(), FakeRequestsStack.Num(), ActiveLinkersMap.Num(), ActiveBatchesMap.Num(), ExportsMap.Num(), ClassInfosMap.Num())
```

<a id="sym-985942"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 175 · function

```
bool TraceServices::FAsyncLoadingTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST с фрагментами · строки 175–1102

```
177 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FAsyncLoadingTraceAnalyzer"))
179 Объявляет — const auto& EventData = Context.EventData;
180 Выбор ветви — switch (RouteId)
182   Ветка RouteId_StartAsyncLoading
184     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
185     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
186     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("StartAsyncLoading Time=%f"), Time)
187     Объявляет — FAnalysisSessionEditScope _(Session);
188     Вызывает Session.UpdateDurationSeconds(Time)
189     Выходит из ближайшего цикла или switch — break;
192   Ветка RouteId_SuspendAsyncLoading
194     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
195     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
196     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("SuspendAsyncLoading Time=%f"), Time)
197     Объявляет — FAnalysisSessionEditScope _(Session);
198     Вызывает Session.UpdateDurationSeconds(Time)
199     Выходит из ближайшего цикла или switch — break;
202   Ветка RouteId_ResumeAsyncLoading
204     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
205     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
206     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("ResumeAsyncLoading Time=%f"), Time)
207     Объявляет — FAnalysisSessionEditScope _(Session);
208     Вызывает Session.UpdateDurationSeconds(Time)
209     Выходит из ближайшего цикла или switch — break;
212   Ветка RouteId_PackageSummary
214     Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
215     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("PackageSummary AsyncPackage=%llu"), AsyncPackagePtr)
217     Объявляет — FAsyncPackageState* AsyncPackage = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
218     Если (!AsyncPackage)
220       Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
221         Если (AsyncPackagePtr == 0)
223           Записывает в AsyncPackagePtr значение EventData.GetValue<uint64>("Linker")
226       Объявляет — FLinkerLoadState* Linker = ActiveLinkersMap.FindRef(AsyncPackagePtr);
227       Если (Linker)
229         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("%llu (%p) is a Linker; Linker->AsyncPackage=%p"), AsyncPackagePtr, Linker, Linker->AsyncPackage)
230         Записывает в AsyncPackage значение Linker->AsyncPackage
233     Если (AsyncPackage)
235       Объявляет — FPackageInfo* PackageInfo = AsyncPackage->PackageInfo;
236       Если (PackageInfo)
238         Объявляет — FAnalysisSessionEditScope _(Session);
239         Объявляет — FString PackageName = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
240         Если (PackageName.Len())
242           Записывает в PackageInfo->Name значение Session.StoreString(*PackageName)
244         Объявляет — FPackageSummaryInfo& Summary = PackageInfo->Summary;
245         Записывает в Summary.TotalHeaderSize значение EventData.GetValue<uint32>("TotalHeaderSize")
246         Записывает в Summary.ImportCount значение EventData.GetValue<uint32>("ImportCount")
247         Записывает в Summary.ExportCount значение EventData.GetValue<uint32>("ExportCount")
248         Записывает в Summary.Priority значение EventData.GetValue<int32>("Priority", 0)
249         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("  TotalHeaderSize=%u ImportCount=%u ExportCount=%u Priority=%d"), Summary.TotalHeaderSize, Summary.ImportCount, Summary.ExportCount, Summary.Priority)
251       Иначе
253         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown PackageInfo!"))
256     Иначе
258       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
260     Выходит из ближайшего цикла или switch — break;
263   Ветка RouteId_BeginProcessSummary
265     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
266     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
267     Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
268     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginProcessSummary Time=%f AsyncPackage=%llu"), Time, AsyncPackagePtr)
270     Объявляет — FPackageInfo* PackageInfo = nullptr;
271     Объявляет — FAsyncPackageState* AsyncPackage = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
272     Если (AsyncPackage)
274       Записывает в PackageInfo значение AsyncPackage->PackageInfo
275       Если (!PackageInfo)
277         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown PackageInfo!"))
280     Иначе
282       Объявляет — FLinkerLoadState* Linker = ActiveLinkersMap.FindRef(AsyncPackagePtr);
283       Если (Linker)
285         Если (Linker->AsyncPackage)
287           Записывает в PackageInfo значение Linker->AsyncPackage->PackageInfo
288           Записывает в Linker->PackageInfo значение PackageInfo
289           Если (!PackageInfo)
291             Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown PackageInfo!"))
294         Иначе
297           Объявляет — FAnalysisSessionEditScope _(Session);
298           Записывает в PackageInfo значение &LoadTimeProfilerProvider.CreatePackage()
300           Объявляет — FAsyncPackageState* FakeAsyncPackageState = new FAsyncPackageState();
301           Записывает в FakeAsyncPackageState->PackageInfo значение PackageInfo
302           Записывает в FakeAsyncPackageState->Linker значение Linker
303           Записывает в Linker->PackageInfo значение PackageInfo
304           Записывает в Linker->AsyncPackage значение FakeAsyncPackageState
305           Записывает в Linker->bHasFakeAsyncPackageState значение true
306           Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("Linker %llu (%p) : set AsyncPackage = new (fake) FAsyncPackageState %p"), AsyncPackagePtr, Linker, FakeAsyncPackageState)
309       Иначе
311         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
315     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
316     Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
318     Объявляет — FAnalysisSessionEditScope _(Session);
319     Вызывает ThreadState.EnterScope(Time, PackageInfo)
320     Вызывает Session.UpdateDurationSeconds(Time)
321     Выходит из ближайшего цикла или switch — break;
324   Ветка RouteId_EndProcessSummary
326     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
327     Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
329     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
330     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
331     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndProcessSummary Time=%f"), Time)
333     Если (ThreadState.CpuScopeStackDepth <= 0)
335       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndProcessSummary without Begin event!"))
336       Выходит из ближайшего цикла или switch — break;
339     Если (ThreadState.GetCurrentScopeEventType() != LoadTimeProfilerObjectEventType_None)
341       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndProcessSummary does not match the Begin event type!"))
342       Выходит из ближайшего цикла или switch — break;
345     Объявляет — FAnalysisSessionEditScope _(Session);
346     Вызывает ThreadState.LeaveScope(Time)
347     Вызывает Session.UpdateDurationSeconds(Time)
348     Выходит из ближайшего цикла или switch — break;
351   Ветка RouteId_BeginCreateExport
353     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
354     Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
356     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
357     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
358     Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
359     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginCreateExport Time=%f AsyncPackage=%llu"), Time, AsyncPackagePtr)
361     Объявляет — FLinkerLoadState* Linker = nullptr;
362     Объявляет — FAsyncPackageState* AsyncPackage = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
363     Если (!AsyncPackage)
365       Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
366         Если (AsyncPackagePtr == 0)
368           Записывает в AsyncPackagePtr значение EventData.GetValue<uint64>("Linker")
371       Записывает в Linker значение ActiveLinkersMap.FindRef(AsyncPackagePtr)
372       Если (Linker)
374         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("%llu (%p) is a Linker; Linker->AsyncPackage=%p"), AsyncPackagePtr, Linker, Linker->AsyncPackage)
375         Записывает в AsyncPackage значение Linker->AsyncPackage
379     Объявляет — FAnalysisSessionEditScope _(Session);
380     Объявляет — FPackageExportInfo& Export = LoadTimeProfilerProvider.CreateExport();
381     Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
382       Записывает в Export.SerialSize значение EventData.GetValue<uint64>("SerialSize")
384     Если (AsyncPackage)
386       Объявляет — FPackageInfo* PackageInfo = AsyncPackage->PackageInfo;
387       Если (PackageInfo)
389         Вызывает PackageInfo->Exports.Add(&Export)
390         Записывает в Export.Package значение PackageInfo
392       Иначе
394         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
397     Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
398       Вложенное определение — else if (Linker)
414     Операция — else { UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
418     Вызывает ThreadState.EnterScope(Time, &Export, LoadTimeProfilerObjectEventType_Create)
419     Вызывает Session.UpdateDurationSeconds(Time)
420     Выходит из ближайшего цикла или switch — break;
423 Ветка RouteId_EndCreateExport
425   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
426   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
428   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
429   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
430   Объявляет — uint64 ObjectPtr = EventData.GetValue<uint64>("Object");
431   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndCreateExport Time=%f Object=%llu"), Time, ObjectPtr)
433   Если (ThreadState.CpuScopeStackDepth <= 0)
435     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndCreateExport without Begin event!"))
436     Выходит из ближайшего цикла или switch — break;
439   Если (ThreadState.GetCurrentScopeEventType() != LoadTimeProfilerObjectEventType_Create)
441     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndCreateExport does not match the Begin event type!"))
442     Выходит из ближайшего цикла или switch — break;
445   Объявляет — FAnalysisSessionEditScope _(Session);
446   Объявляет — FPackageExportInfo* Export = ThreadState.GetCurrentExportScope();
447   Если (Export)
449     Вызывает ExportsMap.Add(ObjectPtr, Export)
450     Объявляет — const FClassInfo* ObjectClass = GetClassInfo(EventData.GetValue<uint64>("Class"));
451     Записывает в Export->Class значение ObjectClass
453   Иначе
455     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown export scope!"))
457   Вызывает ThreadState.LeaveScope(Time)
458   Вызывает Session.UpdateDurationSeconds(Time)
459   Выходит из ближайшего цикла или switch — break;
462 Ветка RouteId_BeginSerializeExport
464   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
465   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
467   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
468   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
469   Объявляет — uint64 ObjectPtr = EventData.GetValue<uint64>("Object");
470   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginSerializeExport Time=%f Object=%llu"), Time, ObjectPtr)
472   Объявляет — FPackageExportInfo* Export = ExportsMap.FindRef(ObjectPtr);
474   Объявляет — FAnalysisSessionEditScope _(Session);
475   Если (Export)
477     Объявляет — uint64 SerialSize = EventData.GetValue<uint64>("SerialSize");
478     Если (SerialSize)
480       Записывает в Export->SerialSize значение SerialSize
482     Если (Export->Package)
484       Обновляет const_cast<FPackageInfo*>(Export->Package)->TotalExportsSerialSize операцией += с SerialSize
487   Иначе
489     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING_EX(TEXT("Unknown export Object!"))
491   Вызывает ThreadState.EnterScope(Time, Export, LoadTimeProfilerObjectEventType_Serialize)
492   Вызывает Session.UpdateDurationSeconds(Time)
493   Выходит из ближайшего цикла или switch — break;
496 Ветка RouteId_EndSerializeExport
498   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
499   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
501   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
502   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
503   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndSerializeExport Time=%f"), Time)
505   Если (ThreadState.CpuScopeStackDepth <= 0)
507     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndSerializeExport without Begin event!"))
508     Выходит из ближайшего цикла или switch — break;
511   Если (ThreadState.GetCurrentScopeEventType() != LoadTimeProfilerObjectEventType_Serialize)
513     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndSerializeExport does not match the Begin event type!"))
514     Выходит из ближайшего цикла или switch — break;
517   Объявляет — FAnalysisSessionEditScope _(Session);
518   Вызывает ThreadState.LeaveScope(Time)
519   Вызывает Session.UpdateDurationSeconds(Time)
520   Выходит из ближайшего цикла или switch — break;
523 Ветка RouteId_BeginPostLoad
525   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
526   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
528   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginPostLoad ThreadId=%u --> PostLoadScopeDepth=%lli"), ThreadId, ThreadState.PostLoadScopeDepth + 1)
530   Операция — ++ThreadState.PostLoadScopeDepth
531   Выходит из ближайшего цикла или switch — break;
534 Ветка RouteId_EndPostLoad
536   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
537   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
539   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndPostLoad ThreadId=%u --> PostLoadScopeDepth=%lli"), ThreadId, ThreadState.PostLoadScopeDepth - 1)
541   Если (ThreadState.PostLoadScopeDepth > 0)
543     Операция — --ThreadState.PostLoadScopeDepth
545   Иначе
547     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Invalid PostLoad scope!"))
549   Выходит из ближайшего цикла или switch — break;
552 Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
553   Ветка RouteId_BeginPostLoadExport
555 Ветка RouteId_BeginPostLoadObject
557   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
558   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
560   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
561   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
562   Объявляет — uint64 ObjectPtr = EventData.GetValue<uint64>("Object");
563   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginPostLoadObject ThreadId=%u Time=%f Object=%llu"), ThreadId, Time, ObjectPtr)
565   Если (RouteId == RouteId_BeginPostLoadObject && !ThreadState.PostLoadScopeDepth)
567     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING_EX(TEXT("Not in a PostLoad scope!"))
568     Выходит из ближайшего цикла или switch — break;
571   Объявляет — FPackageExportInfo* Export = ExportsMap.FindRef(ObjectPtr);
572   Если (!Export)
574     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING_EX(TEXT("Unknown export Object!"))
577   Объявляет — FAnalysisSessionEditScope _(Session);
578   Вызывает ThreadState.EnterScope(Time, Export, LoadTimeProfilerObjectEventType_PostLoad)
579   Вызывает Session.UpdateDurationSeconds(Time)
580   Выходит из ближайшего цикла или switch — break;
583 Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
584   Ветка RouteId_EndPostLoadExport
586 Ветка RouteId_EndPostLoadObject
588   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
589   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
591   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
592   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
593   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndPostLoadObject ThreadId=%u Time=%f"), ThreadId, Time)
595   Если (RouteId == RouteId_EndPostLoadObject && !ThreadState.PostLoadScopeDepth)
597     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING_EX(TEXT("Not in a PostLoad scope!"))
598     Выходит из ближайшего цикла или switch — break;
601   Если (ThreadState.CpuScopeStackDepth <= 0)
603     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndPostLoadObject without Begin event!"))
604     Выходит из ближайшего цикла или switch — break;
607   Если (ThreadState.GetCurrentScopeEventType() != LoadTimeProfilerObjectEventType_PostLoad)
609     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndPostLoadObject does not match the Begin event type!"))
610     Выходит из ближайшего цикла или switch — break;
613   Объявляет — FAnalysisSessionEditScope _(Session);
614   Вызывает ThreadState.LeaveScope(Time)
615   Вызывает Session.UpdateDurationSeconds(Time)
616   Выходит из ближайшего цикла или switch — break;
619 Ветка RouteId_BeginRequest
621   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
622   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
624   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
625   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
626   Объявляет — uint64 RequestId = EventData.GetValue<uint64>("RequestId");
627   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginRequest Time=%f RequestId=%llu"), Time, RequestId)
630   Объявляет — FAnalysisSessionEditScope _(Session);
631   Вызывает Session.UpdateDurationSeconds(Time)
634   Объявляет — FRequestState* RequestState = new FRequestState();
635   Записывает в RequestState->WallTimeStartCycle значение Cycle
636   Записывает в RequestState->WallTimeEndCycle значение 0
637   Записывает в RequestState->ThreadId значение ThreadId
639   Если (RequestId == 0)
641     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("new (fake) FRequestState %p"), RequestState)
642     Вызывает FakeRequestsStack.Push(RequestState)
644   Иначе
646     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("new FRequestState %p"), RequestState)
647     Вызывает ActiveRequestsMap.Add(RequestId, RequestState)
650   Объявляет — TSharedPtr<FRequestGroupState> RequestGroup = ThreadState.RequestGroupStack.Num() ? ThreadState.RequestGroupStack[0] : nullptr;
651   Если (!RequestGroup)
653     Записывает в RequestGroup значение MakeShared<FRequestGroupState>()
654     Записывает в RequestGroup->Name значение TEXT("[ungrouped]")
656   Вызывает RequestGroup->Requests.Add(RequestState)
657   Операция — ++RequestGroup->ActiveRequestsCount
658   Записывает в RequestState->Group значение RequestGroup
659   Выходит из ближайшего цикла или switch — break;
662 Ветка RouteId_EndRequest
664   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
665   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
666   Объявляет — uint64 RequestId = EventData.GetValue<uint64>("RequestId");
667   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndRequest Time=%f RequestId=%llu"), Time, RequestId)
670   Объявляет — FAnalysisSessionEditScope _(Session);
671   Вызывает Session.UpdateDurationSeconds(Time)
674   Объявляет — FRequestState* RequestState = nullptr;
675   Если (RequestId == 0)
677     Если (!FakeRequestsStack.IsEmpty())
679       Записывает в RequestState значение FakeRequestsStack.Pop()
682   Иначе
684     Вызывает ActiveRequestsMap.RemoveAndCopyValue(RequestId, RequestState)
686   Если (RequestState)
688     Записывает в RequestState->WallTimeEndCycle значение Cycle
689     Записывает в RequestState->Group->LatestEndCycle значение FMath::Max(RequestState->Group->LatestEndCycle, RequestState->WallTimeEndCycle)
690     Операция — --RequestState->Group->ActiveRequestsCount
691     Если (RequestState->Group->LoadRequest && RequestState->Group->ActiveRequestsCount == 0)
693       Объявляет — FAnalysisSessionEditScope _(Session);
694       Объявляет — double EndTime = Context.EventTime.AsSeconds(RequestState->Group->LatestEndCycle);
695       Записывает в RequestState->Group->LoadRequest->EndTime значение EndTime
696       Вызывает Session.UpdateDurationSeconds(EndTime)
699     Перебор — for (FAsyncPackageState* State : RequestState->AsyncPackages)
701       Если (State->Request == RequestState)
703         Записывает в State->Request значение nullptr
707     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("delete FRequestState %p"), RequestState)
708     Операция — delete RequestState
710   Иначе
712     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown Request!"))
714   Выходит из ближайшего цикла или switch — break;
717 Ветка RouteId_BeginRequestGroup
719   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
720   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
722   Объявляет — FString FormatString;
723   Объявляет — const uint8* FormatArgs;
724   Если (EventData.GetString("Format", FormatString))
726     Записывает в FormatArgs значение EventData.GetArrayView<uint8>("FormatArgs").GetData()
728   Иначе
730     Объявляет — const TCHAR* FormatStringPtr = reinterpret_cast<const TCHAR*>(EventData.GetAttachment());
731     Записывает в FormatArgs значение EventData.GetAttachment() + (FCString::Strlen(FormatStringPtr) + 1) * sizeof(TCHAR)
732     Записывает в FormatString значение FormatStringPtr
734   Вызывает FFormatArgsHelper::Format(FormatBuffer, FormatBufferSize - 1, TempBuffer, FormatBufferSize - 1, *FormatString, FormatArgs)
735   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginRequestGroup ThreadId=%u Name=\"%s\""), ThreadId, FormatBuffer)
737   Объявляет — TSharedRef<FRequestGroupState> GroupState = MakeShared<FRequestGroupState>();
739   Объявляет — FAnalysisSessionEditScope _(Session);
740   Записывает в GroupState->Name значение Session.StoreString(FormatBuffer)
741   Вызывает ThreadState.RequestGroupStack.Push(GroupState)
742   Выходит из ближайшего цикла или switch — break;
745 Ветка RouteId_EndRequestGroup
747   Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
748   Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
750   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndRequestGroup ThreadId=%u"), ThreadId)
752   Если (ThreadState.RequestGroupStack.Num())
754     Вызывает ThreadState.RequestGroupStack.Pop(EAllowShrinking::No)
756   Иначе
758     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Invalid request group!"))
760   Выходит из ближайшего цикла или switch — break;
763 Ветка RouteId_NewAsyncPackage
765   Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
766   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("NewAsyncPackage AsyncPackage=%llu"), AsyncPackagePtr)
767   Объявляет — FAsyncPackageState* AsyncPackageState = new FAsyncPackageState();
768   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("new FAsyncPackageState %p"), AsyncPackageState)
770   Объявляет — FAnalysisSessionEditScope _(Session);
771   Записывает в AsyncPackageState->PackageInfo значение &LoadTimeProfilerProvider.CreatePackage()
772   Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
773     Если (EventData.GetAttachmentSize())
775       Объявляет — const TCHAR* PackageName = reinterpret_cast<const TCHAR*>(EventData.GetAttachment());
776       Записывает в AsyncPackageState->PackageInfo->Name значение Session.StoreString(PackageName)
780   Вызывает ActiveAsyncPackagesMap.Add(AsyncPackagePtr, AsyncPackageState)
781   Выходит из ближайшего цикла или switch — break;
784 Ветка RouteId_DestroyAsyncPackage
786   Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
787   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("DestroyAsyncPackage AsyncPackage=%llu"), AsyncPackagePtr)
788   Объявляет — FAsyncPackageState* AsyncPackageState;
789   Если (ActiveAsyncPackagesMap.RemoveAndCopyValue(AsyncPackagePtr, AsyncPackageState))
791     Если (AsyncPackageState->Linker)
793       Записывает в AsyncPackageState->Linker->AsyncPackage значение nullptr
794       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("Linker (%p) : reset AsyncPackage"), AsyncPackageState->Linker)
797     Если (AsyncPackageState->Request)
799       Вызывает AsyncPackageState->Request->AsyncPackages.RemoveSingleSwap(AsyncPackageState)
800       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("Request (%p) : remove AsyncPackage"), AsyncPackageState->Request)
803     Перебор — for (FAsyncPackageState* ImportedAsyncPackage : AsyncPackageState->ImportedAsyncPackages)
805       Вызывает ImportedAsyncPackage->ImportedByAsyncPackages.Remove(AsyncPackageState)
806       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("Imported AsyncPackage (%p) : remove ImportedBy AsyncPackage"), ImportedAsyncPackage)
809     Перебор — for (FAsyncPackageState* ImportedByAsyncPackage : AsyncPackageState->ImportedByAsyncPackages)
811       Вызывает ImportedByAsyncPackage->ImportedAsyncPackages.Remove(AsyncPackageState)
812       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("ImportedBy AsyncPackage (%p) : remove Imported AsyncPackage"), ImportedByAsyncPackage)
815     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("delete FAsyncPackageState %p"), AsyncPackageState)
816     Операция — delete AsyncPackageState
818   Иначе
820     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
822   Выходит из ближайшего цикла или switch — break;
825 Ветка RouteId_NewLinker
827   Объявляет — uint64 LinkerPtr = EventData.GetValue<uint64>("Linker");
828   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("NewLinker Linker=%llu"), LinkerPtr)
829   Объявляет — FLinkerLoadState* LinkerState = new FLinkerLoadState();
830   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("new FLinkerLoadState %p"), LinkerState)
831   Вызывает ActiveLinkersMap.Add(LinkerPtr, LinkerState)
832   Выходит из ближайшего цикла или switch — break;
835 Ветка RouteId_DestroyLinker
837   Объявляет — uint64 LinkerPtr = EventData.GetValue<uint64>("Linker");
838   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("DestroyLinker Linker=%llu"), LinkerPtr)
839   Объявляет — FLinkerLoadState* LinkerState;
840   Если (ActiveLinkersMap.RemoveAndCopyValue(LinkerPtr, LinkerState))
842     Объявляет — FAsyncPackageState* AsyncPackageState = LinkerState->AsyncPackage;
843     Если (AsyncPackageState)
845       Записывает в AsyncPackageState->Linker значение nullptr
846       Если (LinkerState->bHasFakeAsyncPackageState)
848         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("delete (fake) FAsyncPackageState %p"), AsyncPackageState)
849         Вызывает ensure(AsyncPackageState->ImportedAsyncPackages.IsEmpty())
850         Вызывает ensure(AsyncPackageState->ImportedByAsyncPackages.IsEmpty())
851         Операция — delete AsyncPackageState
854     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("delete FLinkerLoadState %p"), LinkerState)
855     Операция — delete LinkerState
857   Иначе
859     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown Linker!"))
861   Выходит из ближайшего цикла или switch — break;
864 Ветка RouteId_AsyncPackageImportDependency
866   Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
867   Объявляет — uint64 ImportedAsyncPackagePtr = EventData.GetValue<uint64>("ImportedAsyncPackage");
868   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("AsyncPackageImportDependency AsyncPackage=%llu ImportedAsyncPackage=%llu"), AsyncPackagePtr, ImportedAsyncPackagePtr)
870   Объявляет — FAsyncPackageState* AsyncPackage = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
871   Объявляет — FAsyncPackageState* ImportedAsyncPackage = nullptr;
872   Если (AsyncPackage)
874     Записывает в ImportedAsyncPackage значение ActiveAsyncPackagesMap.FindRef(ImportedAsyncPackagePtr)
876   Иначе
878     Объявляет — FLinkerLoadState* LinkerState = ActiveLinkersMap.FindRef(AsyncPackagePtr);
879     Если (LinkerState)
881       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("%llu (%p) is a Linker; Linker->AsyncPackage=%p"), AsyncPackagePtr, LinkerState, LinkerState->AsyncPackage)
882       Записывает в AsyncPackage значение LinkerState->AsyncPackage
884       Объявляет — FLinkerLoadState* ImportedLinkerState = ActiveLinkersMap.FindRef(ImportedAsyncPackagePtr);
885       Если (ImportedLinkerState)
887         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("%llu (%p) is a Linker; ImportedLinker->AsyncPackage=%p"), ImportedAsyncPackagePtr, ImportedLinkerState, ImportedLinkerState->AsyncPackage)
888         Записывает в ImportedAsyncPackage значение ImportedLinkerState->AsyncPackage
892   Если (AsyncPackage && ImportedAsyncPackage)
894     Если (!AsyncPackage->ImportedAsyncPackages.Contains(ImportedAsyncPackage))
896       Вызывает AsyncPackage->ImportedAsyncPackages.Add(ImportedAsyncPackage)
897       Вызывает ImportedAsyncPackage->ImportedByAsyncPackages.Add(AsyncPackage)
898       Объявляет — FAnalysisSessionEditScope _(Session);
899       Вызывает AsyncPackage->PackageInfo->ImportedPackages.Add(ImportedAsyncPackage->PackageInfo)
900       Если (AsyncPackage->Request)
902         Вызывает PackageRequestAssociation(Context, ImportedAsyncPackage, AsyncPackage->Request)
906   Выходит из ближайшего цикла или switch — break;
909 Ветка RouteId_AsyncPackageRequestAssociation
911   Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
912   Объявляет — uint64 RequestId = EventData.GetValue<uint64>("RequestId");
913   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("AsyncPackageRequestAssociation AsyncPackage=%llu RequestId=%llu"), AsyncPackagePtr, RequestId)
915   Объявляет — FAsyncPackageState* AsyncPackageState = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
916   Если (!AsyncPackageState)
918     Объявляет — FLinkerLoadState* Linker = ActiveLinkersMap.FindRef(AsyncPackagePtr);
919     Если (Linker)
921       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("%llu (%p) is a Linker; Linker->AsyncPackage=%p"), AsyncPackagePtr, Linker, Linker->AsyncPackage)
922       Записывает в AsyncPackageState значение Linker->AsyncPackage
925   Если (!AsyncPackageState)
927     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
928     Выходит из ближайшего цикла или switch — break;
931   Объявляет — FRequestState* RequestState = nullptr;
932   Если (RequestId == 0)
934     Если (!FakeRequestsStack.IsEmpty())
936       Записывает в RequestState значение FakeRequestsStack.Top()
939   Иначе
941     Записывает в RequestState значение ActiveRequestsMap.FindRef(RequestId)
943   Если (!RequestState)
945     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown Request!"))
946     Выходит из ближайшего цикла или switch — break;
949   Объявляет — FAnalysisSessionEditScope _(Session);
950   Вызывает PackageRequestAssociation(Context, AsyncPackageState, RequestState)
951   Выходит из ближайшего цикла или switch — break;
954 Ветка RouteId_AsyncPackageLinkerAssociation
956   Объявляет — uint64 AsyncPackagePtr = EventData.GetValue<uint64>("AsyncPackage");
957   Объявляет — uint64 LinkerPtr = EventData.GetValue<uint64>("Linker");
958   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("AsyncPackageLinkerAssociation AsyncPackage=%llu Linker=%llu"), AsyncPackagePtr, LinkerPtr)
960   Объявляет — FAsyncPackageState* AsyncPackageState = ActiveAsyncPackagesMap.FindRef(AsyncPackagePtr);
961   Если (!AsyncPackageState)
963     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown AsyncPackage!"))
964     Выходит из ближайшего цикла или switch — break;
967   Объявляет — FLinkerLoadState* LinkerState = ActiveLinkersMap.FindRef(LinkerPtr);
968   Если (!LinkerState)
970     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown Linker!"))
971     Выходит из ближайшего цикла или switch — break;
974   Если (LinkerState->PackageInfo)
976     Объявляет — FAnalysisSessionEditScope _(Session);
977     Записывает в AsyncPackageState->PackageInfo->Name значение LinkerState->PackageInfo->Name
978     Записывает в AsyncPackageState->PackageInfo->Summary значение LinkerState->PackageInfo->Summary
980   Записывает в LinkerState->AsyncPackage значение AsyncPackageState
981   Записывает в AsyncPackageState->Linker значение LinkerState
982   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("AsyncPackage %llu (%p) <-> Linker %llu (%p)"), AsyncPackagePtr, AsyncPackageState, LinkerPtr, LinkerState)
983   Выходит из ближайшего цикла или switch — break;
986 Ветка RouteId_ClassInfo
988   Объявляет — FAnalysisSessionEditScope _(Session);
989   Объявляет — uint64 ClassPtr = EventData.GetValue<uint64>("Class");
990   Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
991   Объявляет — const FClassInfo& ClassInfo = LoadTimeProfilerProvider.AddClassInfo(*Name);
992   Вызывает ClassInfosMap.Add(ClassPtr, &ClassInfo)
993   Выходит из ближайшего цикла или switch — break;
996 Ветка RouteId_BatchIssued
998   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
999   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
1000   Объявляет — uint64 BatchId = EventData.GetValue<uint64>("BatchId");
1002   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("IoDispatcher.BatchIssued Time=%f BatchId=%llu"), Time, BatchId)
1004   Объявляет — uint64 BatchHandle;
1006   Объявляет — FAnalysisSessionEditScope _(Session);
1007   Записывает в BatchHandle значение LoadTimeProfilerProvider.BeginIoDispatcherBatch(BatchId, Time)
1008   Вызывает Session.UpdateDurationSeconds(Time)
1010   Вызывает ActiveBatchesMap.Add(BatchId, BatchHandle)
1011   Выходит из ближайшего цикла или switch — break;
1014 Ветка RouteId_BatchResolved
1016   Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
1017   Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
1018   Объявляет — uint64 BatchId = EventData.GetValue<uint64>("BatchId");
1019   Объявляет — uint64 TotalSize = EventData.GetValue<uint64>("TotalSize");
1021   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("IoDispatcher.BatchResolved Time=%f BatchId=%llu TotalSize=%llu"), Time, BatchId, TotalSize)
1023   Объявляет — uint64* FindBatchHandle = ActiveBatchesMap.Find(BatchId);
1024   Если (FindBatchHandle)
1026     Объявляет — FAnalysisSessionEditScope _(Session);
1027     Вызывает LoadTimeProfilerProvider.EndIoDispatcherBatch(*FindBatchHandle, Time, TotalSize)
1028     Вызывает Session.UpdateDurationSeconds(Time)
1030   Иначе
1032     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING(TEXT("Unknown Batch!"))
1034   Выходит из ближайшего цикла или switch — break;
1037 Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
1038   Ветка RouteId_BeginObjectScope
1040     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
1041     Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
1043     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
1044     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
1046     Объявляет — uint64 ObjectPtr = EventData.GetValue<uint64>("Object");
1047     Объявляет — ELoadTimeProfilerObjectEventType EventType = static_cast<ELoadTimeProfilerObjectEventType>(EventData.GetValue<uint8>("EventType"));
1049     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("BeginObjectScope Time=%f Object=%llu EventType=%u"), Time, ObjectPtr, uint32(EventType))
1051     Объявляет — FPackageExportInfo* Export = ExportsMap.FindRef(ObjectPtr);
1052     Если (!Export)
1054       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_WARNING_EX(TEXT("Unknown export Object!"))
1057     Ветка препроцессора — #if 0 // debug
1058       Записывает в EventType значение static_cast<ELoadTimeProfilerObjectEventType>(99)
1061     Объявляет — FAnalysisSessionEditScope _(Session);
1062     Вызывает ThreadState.EnterScope(Time, Export, EventType)
1063     Вызывает Session.UpdateDurationSeconds(Time)
1064     Выходит из ближайшего цикла или switch — break;
1068 Ветка препроцессора — #if UE_LOAD_TIME_TRACE_ANALYSIS_BACKWARD_COMPATIBILITY
1069   Ветка RouteId_EndObjectScope
1071     Объявляет — uint32 ThreadId = FTraceAnalyzerUtils::GetThreadIdField(Context);
1072     Объявляет — FThreadState& ThreadState = GetThreadState(ThreadId);
1074     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
1075     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
1077     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG1(TEXT("EndObjectScope Time=%f"), Time)
1079     Если (ThreadState.CpuScopeStackDepth <= 0)
1081       Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndObjectScope without Begin event!"))
1082       Выходит из ближайшего цикла или switch — break;
1085     Ветка препроцессора — #if 0 // debug
1086       Если (ThreadState.GetCurrentExportScopeEventType() != static_cast<ELoadTimeProfilerObjectEventType>(99))
1088         Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_ERROR(TEXT("EndObjectScope does not match the Begin event type!"))
1089         Выходит из ближайшего цикла или switch — break;
1093     Объявляет — FAnalysisSessionEditScope _(Session);
1094     Вызывает ThreadState.LeaveScope(Time)
1095     Вызывает Session.UpdateDurationSeconds(Time)
1096     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-985943"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1104 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope(double Time,const FPackageInfo * PackageInfo)
```

Границы Ctags · строки 1104–1112

```
1106 Объявляет — FScopeStackEntry& StackEntry = CpuScopeStack[CpuScopeStackDepth++];
1107 Записывает в StackEntry.Event.Export значение nullptr
1108 Записывает в StackEntry.Event.Package значение PackageInfo
1109 Записывает в StackEntry.Event.EventType значение LoadTimeProfilerObjectEventType_None
1110 Записывает в CurrentEvent значение StackEntry.Event
1111 Вызывает CpuTimeline->AppendBeginEvent(Time, StackEntry.Event)
```

<a id="sym-985944"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1114 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope(double Time,const FPackageExportInfo * ExportInfo,ELoadTimeProfilerObjectEventType EventType)
```

Границы Ctags · строки 1114–1122

```
1116 Объявляет — FScopeStackEntry& StackEntry = CpuScopeStack[CpuScopeStackDepth++];
1117 Записывает в StackEntry.Event.Export значение ExportInfo
1118 Записывает в StackEntry.Event.Package значение ExportInfo ? ExportInfo->Package : nullptr
1119 Записывает в StackEntry.Event.EventType значение EventType
1120 Записывает в CurrentEvent значение StackEntry.Event
1121 Вызывает CpuTimeline->AppendBeginEvent(Time, StackEntry.Event)
```

<a id="sym-985945"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::LeaveScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1124 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::LeaveScope(double Time)
```

Границы Ctags · строки 1124–1137

```
1126 Вызывает check(CpuScopeStackDepth > 0)
1127 Объявляет — FScopeStackEntry& StackEntry = CpuScopeStack[--CpuScopeStackDepth];
1128 Вызывает CpuTimeline->AppendEndEvent(Time)
1129 Если (CpuScopeStackDepth > 0)
1131   Записывает в CurrentEvent значение CpuScopeStack[CpuScopeStackDepth - 1].Event
1133 Иначе
1135   Записывает в CurrentEvent значение FLoadTimeProfilerCpuEvent()
```

<a id="sym-985946"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentScopeEventType

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1139 · function

```
ELoadTimeProfilerObjectEventType TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentScopeEventType()
```

Границы Ctags · строки 1139–1150

```
1141 Если (CpuScopeStackDepth > 0)
1143   Объявляет — FScopeStackEntry& StackEntry = CpuScopeStack[CpuScopeStackDepth - 1];
1144   Возвращает StackEntry.Event.EventType
1146 Иначе
1148   Возвращает LoadTimeProfilerObjectEventType_None
```

<a id="sym-985947"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentExportScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1152 · function

```
FPackageExportInfo * TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentExportScope()
```

Границы Ctags · строки 1152–1163

```
1154 Если (CpuScopeStackDepth > 0)
1156   Объявляет — FScopeStackEntry& StackEntry = CpuScopeStack[CpuScopeStackDepth - 1];
1157   Возвращает const_cast<FPackageExportInfo*>(StackEntry.Event.Export)
1159 Иначе
1161   Возвращает nullptr
```

<a id="sym-985948"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::PackageRequestAssociation

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.cpp, строка 1165 · function

```
void TraceServices::FAsyncLoadingTraceAnalyzer::PackageRequestAssociation(const FOnEventContext & Context,FAsyncPackageState * AsyncPackageState,FRequestState * RequestState)
```

AST · строки 1165–1193

```
1167 Если (!AsyncPackageState->Request)
1169   Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("PackageRequestAssociation(AsyncPackageState=%p, RequestState=%p)"), AsyncPackageState, RequestState)
1170   Вызывает RequestState->AsyncPackages.Add(AsyncPackageState)
1171   Записывает в AsyncPackageState->Request значение RequestState
1172   Объявляет — FLoadRequest* LoadRequest = RequestState->Group->LoadRequest;
1173   Если (!LoadRequest)
1175     Записывает в LoadRequest значение &LoadTimeProfilerProvider.CreateRequest()
1176     Записывает в LoadRequest->StartTime значение Context.EventTime.AsSeconds(RequestState->WallTimeStartCycle)
1177     Записывает в LoadRequest->EndTime значение std::numeric_limits<double>::infinity()
1178     Записывает в LoadRequest->Name значение Session.StoreString(*RequestState->Group->Name)
1179     Записывает в LoadRequest->ThreadId значение RequestState->ThreadId
1180     Записывает в RequestState->Group->LoadRequest значение LoadRequest
1181     Вызывает UE_LOAD_TIME_TRACE_ANALYSIS_LOG2(TEXT("Provider.CreateRequest \"%s\""), LoadRequest->Name)
1183   Если (AsyncPackageState->PackageInfo)
1185     Вызывает LoadRequest->Packages.Add(AsyncPackageState->PackageInfo)
1186     Записывает в AsyncPackageState->PackageInfo->RequestId значение LoadRequest->Id
1188   Перебор — for (FAsyncPackageState* ImportedAsyncPackage : AsyncPackageState->ImportedAsyncPackages)
1190     Вызывает PackageRequestAssociation(Context, ImportedAsyncPackage, RequestState)
```

<a id="sym-985949"></a>

## TraceServices::operator !=

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 15 · function

```
bool TraceServices::operator !=(const FLoadTimeProfilerCpuEvent & Lhs,const FLoadTimeProfilerCpuEvent & Rhs)
```

AST · строки 15–20

```
17 Возвращает Lhs.Package != Rhs.Package || Lhs.Export != Rhs.Export || Lhs.EventType != Rhs.EventType
```

<a id="sym-985950"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FAsyncLoadingTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 25 · prototype

```
TraceServices::FAsyncLoadingTraceAnalyzer::FAsyncLoadingTraceAnalyzer(IAnalysisSession & Session,FLoadTimeProfilerProvider & LoadTimeProfilerProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985936)

<a id="sym-985951"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::~FAsyncLoadingTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 26 · prototype

```
TraceServices::FAsyncLoadingTraceAnalyzer::~FAsyncLoadingTraceAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985937)

<a id="sym-985952"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 28 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985940)

<a id="sym-985953"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 29 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985941)

<a id="sym-985954"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 30 · prototype

```
bool TraceServices::FAsyncLoadingTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985942)

<a id="sym-985955"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 87 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope(double Time,const FPackageInfo * PackageInfo)
```

[Разбор связанной реализации](symbols-0986.md#sym-985943)

<a id="sym-985956"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 88 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::EnterScope(double Time,const FPackageExportInfo * ExportInfo,ELoadTimeProfilerObjectEventType EventType)
```

[Разбор связанной реализации](symbols-0986.md#sym-985944)

<a id="sym-985957"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::LeaveScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 89 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::LeaveScope(double Time)
```

[Разбор связанной реализации](symbols-0986.md#sym-985945)

<a id="sym-985958"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentScopeEventType

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 90 · prototype

```
ELoadTimeProfilerObjectEventType TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentScopeEventType()
```

[Разбор связанной реализации](symbols-0986.md#sym-985946)

<a id="sym-985959"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentExportScope

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 91 · prototype

```
FPackageExportInfo * TraceServices::FAsyncLoadingTraceAnalyzer::FThreadState::GetCurrentExportScope()
```

[Разбор связанной реализации](symbols-0986.md#sym-985947)

<a id="sym-985960"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::PackageRequestAssociation

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 94 · prototype

```
void TraceServices::FAsyncLoadingTraceAnalyzer::PackageRequestAssociation(const FOnEventContext & Context,FAsyncPackageState * AsyncPackageState,FRequestState * RequestState)
```

[Разбор связанной реализации](symbols-0986.md#sym-985948)

<a id="sym-985961"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::GetThreadState

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 95 · prototype

```
FThreadState & TraceServices::FAsyncLoadingTraceAnalyzer::GetThreadState(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-0986.md#sym-985938)

<a id="sym-985962"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::GetClassInfo

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 96 · prototype

```
const FClassInfo * TraceServices::FAsyncLoadingTraceAnalyzer::GetClassInfo(uint64 ClassPtr) const
```

[Разбор связанной реализации](symbols-0986.md#sym-985939)

<a id="sym-985963"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::Matches

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 155 · function

```
bool TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::Matches(uint64 A,uint64 B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 155–158

```
157 Возвращает A == B
```

<a id="sym-985964"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::GetKeyHash

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 160 · function

```
uint32 TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::GetKeyHash(uint64 Key)
```

AST · строки 160–163

```
162 Возвращает PointerHash((const void*)Key)
```

<a id="sym-985965"></a>

## TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::GetSetKey

Source/Developer/TraceServices/Private/Analyzers/LoadTimeTraceAnalysis.h, строка 165 · function

```
KeyInitType TraceServices::FAsyncLoadingTraceAnalyzer::FPointerMapKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 165–168

```
167 Возвращает Element.Key
```

<a id="sym-985966"></a>

## TraceServices::FLogTraceAnalyzer::FLogTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.cpp, строка 14 · function

```
TraceServices::FLogTraceAnalyzer::FLogTraceAnalyzer(IAnalysisSession & InSession,FLogProvider & InLogProvider)
```

AST · строки 14–19

```
15 Инициализирует — : Session(InSession) , LogProvider(InLogProvider)
17 Пустое тело функции.
```

<a id="sym-985967"></a>

## TraceServices::FLogTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.cpp, строка 21 · function

```
void TraceServices::FLogTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 21–28

```
23 Объявляет — auto& Builder = Context.InterfaceBuilder;
25 Вызывает Builder.RouteEvent(RouteId_LogCategory, "Logging", "LogCategory")
26 Вызывает Builder.RouteEvent(RouteId_LogMessageSpec, "Logging", "LogMessageSpec")
27 Вызывает Builder.RouteEvent(RouteId_LogMessage, "Logging", "LogMessage")
```

<a id="sym-985968"></a>

## TraceServices::FLogTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.cpp, строка 30 · function

```
void TraceServices::FLogTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 30–51

```
32 Объявляет — FAnalysisSessionEditScope _(Session);
34 Объявляет — const uint64 InsertCount = LogProvider.GetInsertCount();
35 Если (InsertCount > 0)
37   Вызывает UE_LOGF(LogTraceServices, Warning, "[Logs] Number of inserts (out of order messages): %llu", InsertCount)
40 Объявляет — const uint64 UnknownSpecTotalCount = LogProvider.GetUnknownSpecTotalCount();
41 Если (UnknownSpecTotalCount > 0)
43   Вызывает UE_LOGF(LogTraceServices, Warning, "[Logs] Number of log messages received with unknown spec (LogPoint): %llu (%llu still unresolved)", UnknownSpecTotalCount, LogProvider.GetUnresolvedSpecCount())
47 Вызывает UE_LOGF(LogTraceServices, Log, "[Logs] Analysis completed (%llu messages, %llu specs, %llu categories).", LogProvider.GetMessageCount(), LogProvider.GetMessageSpecCount(), LogProvider.GetCategoryCount())
```

<a id="sym-985969"></a>

## TraceServices::FLogTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.cpp, строка 53 · function

```
bool TraceServices::FLogTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 53–128

```
55 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FLogTraceAnalyzer"))
57 Объявляет — const auto& EventData = Context.EventData;
58 Выбор ветви — switch (RouteId)
60   Ветка RouteId_LogCategory
62     Объявляет — uint64 CategoryPointer = EventData.GetValue<uint64>("CategoryPointer");
63     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
64     Объявляет — const TCHAR* CategoryName = Session.StoreString(*Name);
65     Объявляет — ELogVerbosity::Type CategoryDefaultVerbosity = static_cast<ELogVerbosity::Type>(EventData.GetValue<uint8>("DefaultVerbosity"));
67     Объявляет — FAnalysisSessionEditScope _(Session);
68     Объявляет — FLogCategoryInfo& Category = LogProvider.GetCategory(CategoryPointer);
69     Записывает в Category.Name значение CategoryName
70     Записывает в Category.DefaultVerbosity значение CategoryDefaultVerbosity
72     Выходит из ближайшего цикла или switch — break;
74   Ветка RouteId_LogMessageSpec
76     Объявляет — uint64 LogPoint = EventData.GetValue<uint64>("LogPoint");
78     Объявляет — uint64 CategoryPointer = EventData.GetValue<uint64>("CategoryPointer");
80     Объявляет — int32 Line = EventData.GetValue<int32>("Line");
81     Объявляет — ELogVerbosity::Type Verbosity = static_cast<ELogVerbosity::Type>(EventData.GetValue<uint8>("Verbosity"));
83     Объявляет — const TCHAR* File = nullptr;
84     Объявляет — const TCHAR* FormatString = nullptr;
85     Объявляет — FString Str;
86     Если (EventData.GetString("FileName", Str))
88       Записывает в File значение Session.StoreString(*Str)
89       Если (EventData.GetString("FormatString", Str))
91         Записывает в FormatString значение Session.StoreString(*Str)
94     Иначе
96       Объявляет — const ANSICHAR* AnsiFile = reinterpret_cast<const ANSICHAR*>(EventData.GetAttachment());
97       Если (AnsiFile)
99         Записывает в File значение Session.StoreString(ANSI_TO_TCHAR(AnsiFile))
100         Записывает в FormatString значение Session.StoreString(reinterpret_cast<const TCHAR*>(EventData.GetAttachment() + TCString<ANSICHAR>::Strlen(AnsiFile) + 1))
104     Объявляет — FAnalysisSessionEditScope _(Session);
105     Объявляет — FLogMessageSpec& Spec = LogProvider.GetMessageSpec(LogPoint);
106     Записывает в Spec.Category значение &LogProvider.GetCategory(CategoryPointer)
107     Записывает в Spec.Line значение Line
108     Записывает в Spec.Verbosity значение Verbosity
109     Записывает в Spec.File значение File
110     Записывает в Spec.FormatString значение FormatString
111     Вызывает LogProvider.UpdateMessageSpec(LogPoint)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка RouteId_LogMessage
116     Объявляет — uint64 LogPoint = EventData.GetValue<uint64>("LogPoint");
117     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
118     Объявляет — double Time = Context.EventTime.AsSeconds(Cycle);
119     Объявляет — TArrayView<const uint8> FormatArgsView = FTraceAnalyzerUtils::LegacyAttachmentArray("FormatArgs", Context);
121     Объявляет — FAnalysisSessionEditScope _(Session);
122     Вызывает LogProvider.AppendMessage(LogPoint, Time, FormatArgsView)
123     Выходит из ближайшего цикла или switch — break;
127 Возвращает true
```

<a id="sym-985970"></a>

## TraceServices::FLogTraceAnalyzer::FLogTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.h, строка 17 · prototype

```
TraceServices::FLogTraceAnalyzer::FLogTraceAnalyzer(IAnalysisSession & Session,FLogProvider & LogProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985966)

<a id="sym-985971"></a>

## TraceServices::FLogTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.h, строка 18 · prototype

```
void TraceServices::FLogTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985967)

<a id="sym-985972"></a>

## TraceServices::FLogTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.h, строка 19 · prototype

```
void TraceServices::FLogTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985968)

<a id="sym-985973"></a>

## TraceServices::FLogTraceAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/LogTraceAnalysis.h, строка 20 · prototype

```
bool TraceServices::FLogTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985969)

<a id="sym-985974"></a>

## TraceServices::FMemoryAnalyzer::FMemoryAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.cpp, строка 12 · function

```
TraceServices::FMemoryAnalyzer::FMemoryAnalyzer(IAnalysisSession & InSession,FMemoryProvider * InProvider)
```

AST · строки 12–17

```
13 Инициализирует — : Session(InSession) , Provider(InProvider)
16 Вызывает check(Provider != nullptr)
```

<a id="sym-985975"></a>

## TraceServices::FMemoryAnalyzer::~FMemoryAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.cpp, строка 19 · function

```
TraceServices::FMemoryAnalyzer::~FMemoryAnalyzer()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-985976"></a>

## TraceServices::FMemoryAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.cpp, строка 23 · function

```
void TraceServices::FMemoryAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 23–31

```
25 Объявляет — auto& Builder = Context.InterfaceBuilder;
27 Вызывает Builder.RouteEvent(RouteId_TagsSpec, "LLM", "TagsSpec")
28 Вызывает Builder.RouteEvent(RouteId_TrackerSpec, "LLM", "TrackerSpec")
29 Вызывает Builder.RouteEvent(RouteId_TagSetSpec, "LLM", "TagSetSpec")
30 Вызывает Builder.RouteEvent(RouteId_TagValue, "LLM", "TagValue")
```

<a id="sym-985977"></a>

## TraceServices::FMemoryAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.cpp, строка 33 · function

```
void TraceServices::FMemoryAnalyzer::OnAnalysisEnd()
```

AST · строки 33–40

```
35 Если (Provider)
37   Объявляет — FProviderEditScopeLock _(*Provider);
38   Вызывает Provider->OnAnalysisCompleted()
```

<a id="sym-985978"></a>

## TraceServices::FMemoryAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.cpp, строка 42 · function

```
bool TraceServices::FMemoryAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 42–139

```
44 Если (!Provider)
46   Возвращает false
49 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FMemoryAnalyzer"))
51 Объявляет — const auto& EventData = Context.EventData;
52 Выбор ветви — switch (RouteId)
54   Ветка RouteId_TagsSpec
56     Объявляет — const int64 TagId = EventData.GetValue<int64>("TagId");
57     Объявляет — const int64 ParentId = EventData.GetValue<int64>("ParentId");
58     Объявляет — const uint8 TagSetId = EventData.GetValue<uint8>("TagSetId");
59     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<TCHAR>("Name", Context);
61     Объявляет — FProviderEditScopeLock _(*Provider);
62     Вызывает Provider->AddTagSpec(TagId, Name, ParentId, (FMemoryTagSetId)TagSetId)
64     Выходит из ближайшего цикла или switch — break;
65   Ветка RouteId_TrackerSpec
67     Объявляет — uint8 TrackerId = EventData.GetValue<uint8>("TrackerId");
68     Объявляет — FString Name = FTraceAnalyzerUtils::LegacyAttachmentString<ANSICHAR>("Name", Context);
70     Объявляет — FProviderEditScopeLock _(*Provider);
71     Вызывает Provider->AddTrackerSpec((FMemoryTrackerId)TrackerId, Name)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка RouteId_TagSetSpec
76     Объявляет — const uint8 TagSetId = EventData.GetValue<uint8>("TagSetId");
77     Объявляет — FString Name;
78     Вызывает EventData.GetString("Name", Name)
80     Объявляет — FProviderEditScopeLock _(*Provider);
81     Вызывает Provider->AddTagSetSpec((FMemoryTagSetId)TagSetId, Name)
83     Выходит из ближайшего цикла или switch — break;
84   Ветка RouteId_TagValue
86     Объявляет — const uint8 TrackerId = EventData.GetValue<uint8>("TrackerId");
87     Объявляет — const uint64 Cycle = EventData.GetValue<uint64>("Cycle");
88     Объявляет — const double Time = Context.EventTime.AsSeconds(Cycle);
89     Объявляет — const TArrayReader<int64>& Tags = EventData.GetArray<int64>("Tags");
90     Объявляет — const TArrayReader<int64>& Samples = EventData.GetArray<int64>("Values");
92     Объявляет — const uint32 TagsCount = Tags.Num();
93     Объявляет — const int64* TagsData = Tags.GetData();
95     Объявляет — TArray<int64> TagsCopy;
96     Если (TagsData == nullptr)
99       Объявляет — const TArrayReader<uint32>& Tags32 = EventData.GetArray<uint32>("Tags");
100       Вызывает check(Tags32.Num() == TagsCount)
101       Объявляет — const uint32* TagsData32 = Tags32.GetData();
102       Если (!TagsData32)
104         Выходит из ближайшего цикла или switch — break;
106       Вызывает TagsCopy.Reserve(TagsCount)
107       Цикл — for (uint32 TagIndex = 0; TagIndex < TagsCount; ++TagIndex)
109         Вызывает TagsCopy.Push(TagsData32[TagIndex])
111       Записывает в TagsData значение TagsCopy.GetData()
114     Вызывает check(Samples.Num() == TagsCount)
115     Объявляет — const int64* SamplesData = Samples.GetData();
116     Вызывает check(SamplesData != nullptr)
117     Объявляет — TArray<FMemoryTagSample> Values;
118     Вызывает Values.Reserve(TagsCount)
119     Цикл — for (uint32 TagIndex = 0; TagIndex < TagsCount; ++TagIndex)
121       Вызывает Values.Push(FMemoryTagSample{ SamplesData[TagIndex] })
124     Операция — Sample++
127     Объявляет — FProviderEditScopeLock _(*Provider);
128     Вызывает Provider->AddTagSnapshot(TrackerId, Time, TagsData, Values.GetData(), TagsCount)
132     Объявляет — FAnalysisSessionEditScope _(Session);
133     Вызывает Session.UpdateDurationSeconds(Time)
136     Выходит из ближайшего цикла или switch — break;
138 Возвращает true
```

<a id="sym-985979"></a>

## TraceServices::FMemoryAnalyzer::FMemoryAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.h, строка 20 · prototype

```
TraceServices::FMemoryAnalyzer::FMemoryAnalyzer(IAnalysisSession & Session,FMemoryProvider * InProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985974)

<a id="sym-985980"></a>

## TraceServices::FMemoryAnalyzer::~FMemoryAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.h, строка 21 · prototype

```
TraceServices::FMemoryAnalyzer::~FMemoryAnalyzer()
```

[Разбор связанной реализации](symbols-0986.md#sym-985975)

<a id="sym-985981"></a>

## TraceServices::FMemoryAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.h, строка 22 · prototype

```
void TraceServices::FMemoryAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985976)

<a id="sym-985982"></a>

## TraceServices::FMemoryAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.h, строка 23 · prototype

```
void TraceServices::FMemoryAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985977)

<a id="sym-985983"></a>

## TraceServices::FMemoryAnalyzer::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MemoryAnalysis.h, строка 24 · prototype

```
bool TraceServices::FMemoryAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985978)

<a id="sym-985984"></a>

## TraceServices::WriteData

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 20 · prototype

```
void TraceServices::WriteData(ArrayType & OutData,const UE::Trace::IAnalyzer::FEventData & EventData,uint16 MetadataTypeId,const FMetadataProvider * MetadataProvider,IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0986.md#sym-985991)

<a id="sym-985985"></a>

## TraceServices::FMetadataAnalysis::FMetadataAnalysis

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 24 · function

```
TraceServices::FMetadataAnalysis::FMetadataAnalysis(IAnalysisSession & InSession,FMetadataProvider * InProvider)
```

AST · строки 24–28

```
25 Инициализирует — : Session(InSession) , MetadataProvider(InProvider)
27 Пустое тело функции.
```

<a id="sym-985986"></a>

## TraceServices::FMetadataAnalysis::~FMetadataAnalysis

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 32 · function

```
TraceServices::FMetadataAnalysis::~FMetadataAnalysis()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-985987"></a>

## TraceServices::FMetadataAnalysis::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 38 · function

```
void TraceServices::FMetadataAnalysis::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 38–49

```
40 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
43 Вызывает Builder.RouteEvent(RouteId_ClearScope, "MetadataStack", "ClearScope", true)
44 Вызывает Builder.RouteEvent(RouteId_SaveStack, "MetadataStack", "SaveStack")
45 Вызывает Builder.RouteEvent(RouteId_RestoreStack, "MetadataStack", "RestoreStack", true)
48 Вызывает Builder.RouteLoggerEvents(RouteId_Metascope, "Metadata", true)
```

<a id="sym-985988"></a>

## TraceServices::FMetadataAnalysis::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 53 · function

```
void TraceServices::FMetadataAnalysis::OnAnalysisEnd()
```

AST · строки 53–57

```
55 Объявляет — FProviderEditScopeLock _(*MetadataProvider);
56 Вызывает MetadataProvider->OnAnalysisCompleted()
```

<a id="sym-985989"></a>

## TraceServices::FMetadataAnalysis::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 61 · function

```
bool TraceServices::FMetadataAnalysis::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 61–134

```
63 Объявляет — FProviderEditScopeLock _(*MetadataProvider);
64 Выбор ветви — switch (RouteId)
66   Ветка RouteId_ClearScope
68     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
69     Если (Style == EStyle::EnterScope)
71       Вызывает MetadataProvider->BeginClearStackScope(ThreadId)
73     Иначе
73       Если (ensure(Style == EStyle::LeaveScope))
75         Вызывает MetadataProvider->EndClearStackScope(ThreadId)
78     Выходит из ближайшего цикла или switch — break;
80   Ветка RouteId_SaveStack
82     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
83     Объявляет — const uint32 RuntimeId = Context.EventData.GetValue<uint32>("Id");
84     Вызывает MetadataProvider->SaveStack(ThreadId, RuntimeId)
86     Выходит из ближайшего цикла или switch — break;
88   Ветка RouteId_RestoreStack
90     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
91     Если (Style == EStyle::EnterScope)
93       Объявляет — const uint32 RuntimeId = Context.EventData.GetValue<uint32>("Id");
94       Вызывает MetadataProvider->BeginRestoreSavedStackScope(ThreadId, RuntimeId)
96     Иначе
96       Если (ensure(Style == EStyle::LeaveScope))
98         Вызывает MetadataProvider->EndRestoreSavedStackScope(ThreadId)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка RouteId_Metascope
105     Объявляет — const FEventData& EventData = Context.EventData;
106     Объявляет — const FEventTypeInfo& EventInfo = Context.EventData.GetTypeInfo();
110     Объявляет — const uint16 MetadataTypeId = GetOrRegisterType(EventInfo);
112     Объявляет — const uint32 ThreadId = Context.ThreadInfo.GetId();
115     Если (Style == EStyle::EnterScope)
117       Объявляет — TArray<uint8, TInlineAllocator<32>> Data;
118       Вызывает WriteData(Data, EventData, MetadataTypeId, MetadataProvider, Session)
120       Вызывает MetadataProvider->PushScopedMetadata(ThreadId, MetadataTypeId, Data.GetData(), Data.Num())
122     Иначе
122       Если (ensure(Style == EStyle::LeaveScope))
124         Вызывает MetadataProvider->PopScopedMetadata(ThreadId, MetadataTypeId)
127     Выходит из ближайшего цикла или switch — break;
129   Ветка default
130     Вызывает checkf(false, TEXT("Invalid route."))
131     Выходит из ближайшего цикла или switch — break;
133 Возвращает true
```

<a id="sym-985990"></a>

## TraceServices::FMetadataAnalysis::GetOrRegisterType

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 138 · function

```
uint16 TraceServices::FMetadataAnalysis::GetOrRegisterType(const FEventTypeInfo & EventInfo)
```

AST · строки 138–219

```
140 Если (const uint16* CachedTypeId = EncounteredMetadataTypes.Find(EventInfo.GetId()))
142   Возвращает *CachedTypeId
145 Объявляет — uint16 MetadataTypeId = 0;
146 Объявляет — FMetadataSchema Schema(static_cast<uint8>(EventInfo.GetFieldCount()));
147 Объявляет — FMetadataSchema::FBuilder Builder = Schema.Builder();
148 Цикл — for (uint32 FieldIdx = 0; FieldIdx < EventInfo.GetFieldCount(); ++FieldIdx)
150   Объявляет — const FEventFieldInfo* FieldInfo = EventInfo.GetFieldInfo(FieldIdx);
151   Объявляет — const TCHAR* Name = Session.StoreString(ANSI_TO_TCHAR(FieldInfo->GetName()));
152   Объявляет — const uint8 Size = FieldInfo->GetSize();
154   Выбор ветви — switch (FieldInfo->GetType())
156     Ветка FEventFieldInfo::EType::Integer
158       Если (FieldInfo->IsSigned())
160         Объявляет — constexpr auto FieldType = FMetadataSchema::EFieldType::SignedInteger;
161         Если (Size == 1)
161           Вызывает Builder.AddField<int8>(Name, FieldType)
162         Иначе
162           Если (Size == 2)
162             Вызывает Builder.AddField<int16>(Name, FieldType)
163           Иначе
163             Если (Size == 4)
163               Вызывает Builder.AddField<int32>(Name, FieldType)
164             Иначе
164               Если (Size == 8)
164                 Вызывает Builder.AddField<int64>(Name, FieldType)
165               Иначе
165                 Вызывает checkNoEntry()
167       Иначе
169         Объявляет — constexpr auto FieldType = FMetadataSchema::EFieldType::Integer;
170         Если (Size == 1)
170           Вызывает Builder.AddField<uint8>(Name, FieldType)
171         Иначе
171           Если (Size == 2)
171             Вызывает Builder.AddField<uint16>(Name, FieldType)
172           Иначе
172             Если (Size == 4)
172               Вызывает Builder.AddField<uint32>(Name, FieldType)
173             Иначе
173               Если (Size == 8)
173                 Вызывает Builder.AddField<uint64>(Name, FieldType)
174               Иначе
174                 Вызывает checkNoEntry()
177       Выходит из ближайшего цикла или switch — break;
179     Ветка FEventFieldInfo::EType::Float
181       Объявляет — constexpr auto FieldType = FMetadataSchema::EFieldType::FloatingPoint;
182       Если (Size == 4)
182         Вызывает Builder.AddField<float>(Name, FieldType)
183       Иначе
183         Если (Size == 8)
183           Вызывает Builder.AddField<double>(Name, FieldType)
185       Выходит из ближайшего цикла или switch — break;
187     Ветка FEventFieldInfo::EType::WideString
188     Ветка FEventFieldInfo::EType::AnsiString
192       Объявляет — constexpr auto FieldType = FMetadataSchema::EFieldType::WideStringPtr;
193       Вызывает Builder.AddField<TCHAR*>(Name, FieldType)
195       Выходит из ближайшего цикла или switch — break;
197     Ветка FEventFieldInfo::EType::Reference8
198     Ветка FEventFieldInfo::EType::Reference16
199     Ветка FEventFieldInfo::EType::Reference32
200     Ветка FEventFieldInfo::EType::Reference64
202       Объявляет — constexpr auto FieldType = FMetadataSchema::EFieldType::Reference;
203       Если (Size == 1)
203         Вызывает Builder.AddField<UE::Trace::FEventRef8>(Name, FieldType)
204       Иначе
204         Если (Size == 2)
204           Вызывает Builder.AddField<UE::Trace::FEventRef16>(Name, FieldType)
205         Иначе
205           Если (Size == 4)
205             Вызывает Builder.AddField<UE::Trace::FEventRef32>(Name, FieldType)
206           Иначе
206             Если (Size == 8)
206               Вызывает Builder.AddField<UE::Trace::FEventRef64>(Name, FieldType)
207             Иначе
207               Вызывает checkNoEntry()
209       Выходит из ближайшего цикла или switch — break;
211     Ветка default
212       Выходит из ближайшего цикла или switch — break;
215 Вызывает Builder.Finish()
216 Записывает в MetadataTypeId значение MetadataProvider->RegisterMetadataType(ANSI_TO_TCHAR(EventInfo.GetName()), Schema)
217 Вызывает EncounteredMetadataTypes.Emplace(EventInfo.GetId(), MetadataTypeId)
218 Возвращает MetadataTypeId
```

<a id="sym-985991"></a>

## TraceServices::WriteData

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.cpp, строка 224 · function

```
void TraceServices::WriteData(ArrayType & OutData,const UE::Trace::IAnalyzer::FEventData & EventData,uint16 MetadataTypeId,const FMetadataProvider * MetadataProvider,IAnalysisSession & Session)
```

AST · строки 224–302

```
226 Объявляет — using namespace UE::Trace;
227 Объявляет — const IAnalyzer::FEventTypeInfo& EventInfo = EventData.GetTypeInfo();
228 Объявляет — const FMetadataSchema* Schema = MetadataProvider->GetRegisteredMetadataSchema(MetadataTypeId);
229 Вызывает check(Schema)
230 Объявляет — FMetadataSchema::FWriter Writer = Schema->Writer();
232 Цикл — for (uint32 FieldIdx = 0; FieldIdx < EventInfo.GetFieldCount(); ++FieldIdx)
234   Объявляет — const IAnalyzer::FEventFieldInfo* FieldInfo = EventInfo.GetFieldInfo(FieldIdx);
235   Выбор ветви — switch (FieldInfo->GetType())
237     Ветка IAnalyzer::FEventFieldInfo::EType::Reference8
238     Ветка IAnalyzer::FEventFieldInfo::EType::Reference16
239     Ветка IAnalyzer::FEventFieldInfo::EType::Reference32
240     Ветка IAnalyzer::FEventFieldInfo::EType::Reference64
242       Выбор ветви — switch (FieldInfo->GetSize())
244         Ветка 1
246           Объявляет — auto RefValue = EventData.GetReferenceValue<uint8>(FieldIdx);
247           Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), &RefValue, sizeof(UE::Trace::FEventRef8), OutData)
249           Выходит из ближайшего цикла или switch — break;
250         Ветка 2
252           Объявляет — auto RefValue = EventData.GetReferenceValue<uint16>(FieldIdx);
253           Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), &RefValue, sizeof(UE::Trace::FEventRef16), OutData)
255           Выходит из ближайшего цикла или switch — break;
256         Ветка 4
258           Объявляет — auto RefValue = EventData.GetReferenceValue<uint32>(FieldIdx);
259           Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), &RefValue, sizeof(UE::Trace::FEventRef32), OutData)
261           Выходит из ближайшего цикла или switch — break;
262         Ветка 8
264           Объявляет — auto RefValue = EventData.GetReferenceValue<uint64>(FieldIdx);
265           Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), &RefValue, sizeof(UE::Trace::FEventRef64), OutData)
267           Выходит из ближайшего цикла или switch — break;
268         Ветка default
269           Вызывает checkNoEntry()
272       Выходит из ближайшего цикла или switch — break;
274     Ветка IAnalyzer::FEventFieldInfo::EType::WideString
276       Объявляет — FWideStringView View;
277       Вызывает EventData.GetString(FieldInfo->GetName(), View)
278       Объявляет — const TCHAR* Str = Session.StoreString(View);
279       Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), Str, sizeof(TCHAR*), OutData)
281       Выходит из ближайшего цикла или switch — break;
283     Ветка IAnalyzer::FEventFieldInfo::EType::AnsiString
285       Объявляет — FString String;
286       Вызывает EventData.GetString(FieldInfo->GetName(), String)
287       Объявляет — const TCHAR* Str = Session.StoreString(String);
288       Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), Str, sizeof(TCHAR*), OutData)
290       Выходит из ближайшего цикла или switch — break;
292     Ветка default
294       Объявляет — const IAnalyzer::FEventFieldHandle FieldHandle = EventInfo.GetFieldHandleUnchecked(FieldIdx);
295       Объявляет — const void* Value = EventData.GetValueRaw(FieldHandle);
296       Объявляет — const uint8 Size = FieldInfo->GetSize();
297       Вызывает Writer.WriteField(static_cast<uint8>(FieldIdx), Value, Size, OutData)
299       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-985992"></a>

## TraceServices::FMetadataAnalysis::FMetadataAnalysis

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.h, строка 17 · prototype

```
TraceServices::FMetadataAnalysis::FMetadataAnalysis(IAnalysisSession & Session,FMetadataProvider * InProvider)
```

[Разбор связанной реализации](symbols-0986.md#sym-985985)

<a id="sym-985993"></a>

## TraceServices::FMetadataAnalysis::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.h, строка 20 · prototype

```
void TraceServices::FMetadataAnalysis::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985987)

<a id="sym-985994"></a>

## TraceServices::FMetadataAnalysis::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.h, строка 21 · prototype

```
void TraceServices::FMetadataAnalysis::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0986.md#sym-985988)

<a id="sym-985995"></a>

## TraceServices::FMetadataAnalysis::OnEvent

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.h, строка 22 · prototype

```
bool TraceServices::FMetadataAnalysis::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0986.md#sym-985989)

<a id="sym-985996"></a>

## TraceServices::FMetadataAnalysis::GetOrRegisterType

Source/Developer/TraceServices/Private/Analyzers/MetadataAnalysis.h, строка 25 · prototype

```
uint16 TraceServices::FMetadataAnalysis::GetOrRegisterType(const FEventTypeInfo & EventInfo)
```

[Разбор связанной реализации](symbols-0986.md#sym-985990)

<a id="sym-985997"></a>

## TraceServices::FMiscTraceAnalyzer::FMiscTraceAnalyzer

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 23 · function

```
TraceServices::FMiscTraceAnalyzer::FMiscTraceAnalyzer(IAnalysisSession & InSession,FThreadProvider & InThreadProvider,FLogProvider & InLogProvider,FFrameProvider & InFrameProvider,FChannelProvider & InChannelProvider,FScreenshotProvider & InScreenshotProvider,FRegionProvider & InRegionProvider)
```

AST · строки 23–44

```
30 Инициализирует — : Session(InSession) , ThreadProvider(InThreadProvider) , LogProvider(InLogProvider) , FrameProvider(InFrameProvider) , ChannelProvider(InChannelProvider) , ScreenshotProvider(InScreenshotProvider) , RegionProvider(InRegionProvider)
40 Объявляет — FAnalysisSessionEditScope _(Session);
41 Записывает в ScreenshotLogCategoryId значение LogProvider.RegisterCategory()
42 Объявляет — FLogCategoryInfo& ScreenshotLogCategory = LogProvider.GetCategory(ScreenshotLogCategoryId);
43 Записывает в ScreenshotLogCategory.Name значение TEXT("Screenshot")
```

<a id="sym-985998"></a>

## TraceServices::FMiscTraceAnalyzer::OnAnalysisBegin

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 46 · function

```
void TraceServices::FMiscTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 46–78

```
48 Объявляет — auto& Builder = Context.InterfaceBuilder;
51 Вызывает Builder.RouteEvent(RouteId_RegisterGameThread, "Misc", "RegisterGameThread")
52 Вызывает Builder.RouteEvent(RouteId_CreateThread, "Misc", "CreateThread")
53 Вызывает Builder.RouteEvent(RouteId_SetThreadGroup, "Misc", "SetThreadGroup")
54 Вызывает Builder.RouteEvent(RouteId_BeginThreadGroupScope, "Misc", "BeginThreadGroupScope")
55 Вызывает Builder.RouteEvent(RouteId_EndThreadGroupScope, "Misc", "EndThreadGroupScope")
58 Вызывает Builder.RouteEvent(RouteId_BeginFrame, "Misc", "BeginFrame")
59 Вызывает Builder.RouteEvent(RouteId_EndFrame, "Misc", "EndFrame")
60 Вызывает Builder.RouteEvent(RouteId_BeginGameFrame, "Misc", "BeginGameFrame")
61 Вызывает Builder.RouteEvent(RouteId_EndGameFrame, "Misc", "EndGameFrame")
62 Вызывает Builder.RouteEvent(RouteId_BeginRenderFrame, "Misc", "BeginRenderFrame")
63 Вызывает Builder.RouteEvent(RouteId_EndRenderFrame, "Misc", "EndRenderFrame")
66 Вызывает Builder.RouteEvent(RouteId_ChannelAnnounce, "Trace", "ChannelAnnounce")
67 Вызывает Builder.RouteEvent(RouteId_ChannelToggle, "Trace", "ChannelToggle")
70 Вызывает Builder.RouteEvent(RouteId_ScreenshotHeader, "Misc", "ScreenshotHeader")
71 Вызывает Builder.RouteEvent(RouteId_ScreenshotChunk, "Misc", "ScreenshotChunk")
74 Вызывает Builder.RouteEvent(RouteId_RegionBegin, "Misc", "RegionBegin")
75 Вызывает Builder.RouteEvent(RouteId_RegionBeginWithId, "Misc", "RegionBeginWithId")
76 Вызывает Builder.RouteEvent(RouteId_RegionEnd, "Misc", "RegionEnd")
77 Вызывает Builder.RouteEvent(RouteId_RegionEndWithId, "Misc", "RegionEndWithId")
```

<a id="sym-985999"></a>

## TraceServices::FMiscTraceAnalyzer::OnAnalysisEnd

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 80 · function

```
void TraceServices::FMiscTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 80–84

```
82 Объявляет — FProviderEditScopeLock RegionProviderScopedLock(static_cast<IEditableProvider&>(RegionProvider));
83 Вызывает RegionProvider.OnAnalysisSessionEnded()
```

<a id="sym-986000"></a>

## TraceServices::FMiscTraceAnalyzer::OnThreadInfo

Source/Developer/TraceServices/Private/Analyzers/MiscTraceAnalysis.cpp, строка 86 · function

```
void TraceServices::FMiscTraceAnalyzer::OnThreadInfo(const FThreadInfo & ThreadInfo)
```

AST · строки 86–103

```
88 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FMiscTraceAnalyzer"))
90 Объявляет — uint32 ThreadId = ThreadInfo.GetId();
91 Объявляет — FString Name = ThreadInfo.GetName();
93 Объявляет — FAnalysisSessionEditScope _(Session);
95 Вызывает ThreadProvider.AddThread(ThreadId, *Name, EThreadPriority(ThreadInfo.GetSortHint()))
97 Объявляет — const ANSICHAR* GroupNameA = ThreadInfo.GetGroupName();
98 Если (*GroupNameA)
100   Объявляет — const TCHAR* GroupName = Session.StoreString(ANSI_TO_TCHAR(GroupNameA));
101   Вызывает ThreadProvider.SetThreadGroup(ThreadId, GroupName)
```

