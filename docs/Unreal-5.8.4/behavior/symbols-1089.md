# Записи 1088001–1089000

[По модулям](README.md) · [Предыдущий том](symbols-1088.md) · [Следующий том](symbols-1090.md)

<a id="sym-1088001"></a>

## UE::Sequencer::FSequencerTrackFilter_StickySelection::OnPreFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_StickySelection.h, строка 49 · prototype

```
void UE::Sequencer::FSequencerTrackFilter_StickySelection::OnPreFilter()
```

[Разбор связанной реализации](symbols-1088.md#sym-1087993)

<a id="sym-1088002"></a>

## UE::Sequencer::FSequencerTrackFilter_StickySelection::Evaluate

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_StickySelection.h, строка 50 · prototype

```
FFilterResult UE::Sequencer::FSequencerTrackFilter_StickySelection::Evaluate(FSequencerTrackFilterType InItem) const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087994)

<a id="sym-1088003"></a>

## UE::Sequencer::FSequencerTrackFilter_StickySelection::GetSequencerSelection

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_StickySelection.h, строка 74 · prototype

```
TSharedPtr<FSequencerSelection> UE::Sequencer::FSequencerTrackFilter_StickySelection::GetSequencerSelection() const
```

[Разбор связанной реализации](symbols-1088.md#sym-1087995)

Комментарий исходника

```
@return Sequencer's active selection.
```

<a id="sym-1088004"></a>

## UE::Sequencer::FSequencerTrackFilter_StickySelection::OnSelectionChanged

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_StickySelection.h, строка 77 · prototype

```
void UE::Sequencer::FSequencerTrackFilter_StickySelection::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-1088.md#sym-1087996)

Комментарий исходника

```
Invoked when the Sequencer selection changes.
```

<a id="sym-1088005"></a>

## FSequencerTrackFilter_Text::FSequencerTrackFilter_Text

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 39 · function

```
FSequencerTrackFilter_Text::FSequencerTrackFilter_Text(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 39–90

```
40 Инициализирует — : FSequencerTrackFilter(InFilterInterface, nullptr) , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex)
43 Записывает в IsActiveEvent значение FIsActiveEvent::CreateLambda([this]() { return !GetRawFilterText().IsEmpty(); })
49 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Filters>(InFilterInterface))
50 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Name>(InFilterInterface))
51 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_TrackClass>(InFilterInterface))
52 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_ObjectClass>(InFilterInterface))
53 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Condition>(InFilterInterface))
54 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_ConditionClass>(InFilterInterface))
55 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_ConditionFunc>(InFilterInterface))
56 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_ConditionPasses>(InFilterInterface))
57 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Keyed>(InFilterInterface))
58 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Selected>(InFilterInterface))
59 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Unbound>(InFilterInterface))
60 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Group>(InFilterInterface))
61 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Level>(InFilterInterface))
62 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Modified>(InFilterInterface))
63 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Time>(InFilterInterface))
64 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Locked>(InFilterInterface))
65 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Deactivated>(InFilterInterface))
66 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Muted>(InFilterInterface))
67 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Soloed>(InFilterInterface))
68 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_Tag>(InFilterInterface))
69 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_BindingName>(InFilterInterface))
70 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_BindingType>(InFilterInterface))
71 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_CustomBinding>(InFilterInterface))
72 Вызывает TextFilterExpressionContexts.Add(MakeShared<FSequencerTextFilterExpression_EmptyBinding>(InFilterInterface))
75 Цикл — for (TObjectIterator<USequencerTrackFilterTextExpressionExtension> ExtensionIt(RF_NoFlags); ExtensionIt; ++ExtensionIt)
77   Объявляет — const USequencerTrackFilterTextExpressionExtension* const PotentialExtension = *ExtensionIt;
78   Если (PotentialExtension && PotentialExtension->HasAnyFlags(RF_ClassDefaultObject) && !PotentialExtension->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
82     Объявляет — TArray<TSharedRef<FSequencerTextFilterExpressionContext>> ExtendedTextExpressions;
83     Вызывает PotentialExtension->AddTrackFilterTextExpressionExtensions(static_cast<ISequencerTrackFilters&>(FilterInterface), ExtendedTextExpressions)
85     Вызывает TextFilterExpressionContexts.Append(ExtendedTextExpressions)
89 Вызывает VerifyNoDuplicateKeys()
```

<a id="sym-1088006"></a>

## FSequencerTrackFilter_Text::FSequencerTrackFilter_Text::__anon5b7a386a0102

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 44 · function

```
FSequencerTrackFilter_Text::FSequencerTrackFilter_Text::__anon5b7a386a0102()
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [this]
45 Возвращает !GetRawFilterText().IsEmpty()
```

<a id="sym-1088007"></a>

## FSequencerTrackFilter_Text::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 92 · function

```
FText FSequencerTrackFilter_Text::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Text", "Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("SequencerTrackFilter_Text", "Text")
```

<a id="sym-1088008"></a>

## FSequencerTrackFilter_Text::GetToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 97 · function

```
FText FSequencerTrackFilter_Text::GetToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackListFilter_Text", "Show only assets that match the input text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает LOCTEXT("SequencerTrackListFilter_Text", "Show only assets that match the input text")
```

<a id="sym-1088009"></a>

## FSequencerTrackFilter_Text::GetName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 102 · function

```
FString FSequencerTrackFilter_Text::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает StaticName()
```

<a id="sym-1088010"></a>

## FSequencerTrackFilter_Text::PassesFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 107 · function

```
bool FSequencerTrackFilter_Text::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 107–124

```
109 Перебор — for (const TSharedRef<FSequencerTextFilterExpressionContext>& TextFilterExpressionContext : TextFilterExpressionContexts)
111   Вызывает TextFilterExpressionContext->SetFilterItem(InItem)
113   Объявляет — const bool bPassedFilter = TextFilterExpressionEvaluator.TestTextFilter(*TextFilterExpressionContext);
115   Вызывает TextFilterExpressionContext->SetFilterItem(nullptr)
117   Если (!bPassedFilter)
119     Возвращает false
123 Возвращает true
```

<a id="sym-1088011"></a>

## FSequencerTrackFilter_Text::IsActive

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 126 · function

```
bool FSequencerTrackFilter_Text::IsActive() const
```

AST · строки 126–129

```
128 Возвращает !GetRawFilterText().IsEmpty()
```

<a id="sym-1088012"></a>

## FSequencerTrackFilter_Text::GetRawFilterText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 131 · function

```
FText FSequencerTrackFilter_Text::GetRawFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-1088013"></a>

## FSequencerTrackFilter_Text::GetFilterErrorText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 136 · function

```
FText FSequencerTrackFilter_Text::GetFilterErrorText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-1088014"></a>

## FSequencerTrackFilter_Text::SetRawFilterText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 141 · function

```
void FSequencerTrackFilter_Text::SetRawFilterText(const FText & InFilterText)
```

AST · строки 141–147

```
143 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
145   Вызывает BroadcastChangedEvent()
```

<a id="sym-1088015"></a>

## FSequencerTrackFilter_Text::GetTextFilterExpressionEvaluator

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 149 · function

```
const FTextFilterExpressionEvaluator & FSequencerTrackFilter_Text::GetTextFilterExpressionEvaluator() const
```

Границы Ctags · строки 149–152

```
151 Возвращает TextFilterExpressionEvaluator
```

<a id="sym-1088016"></a>

## FSequencerTrackFilter_Text::GetTextFilterExpressionContexts

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 154 · function

```
const TArray<TSharedRef<FSequencerTextFilterExpressionContext>> & FSequencerTrackFilter_Text::GetTextFilterExpressionContexts() const
```

Границы Ctags · строки 154–157

```
156 Возвращает TextFilterExpressionContexts
```

<a id="sym-1088017"></a>

## FSequencerTrackFilter_Text::DoesTextFilterStringContainExpressionPair

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 159 · function

```
bool FSequencerTrackFilter_Text::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

AST · строки 159–203

```
161 Объявляет — const TArray<FExpressionToken>& ExpressionTokens = TextFilterExpressionEvaluator.GetFilterExpressionTokens();
162 Объявляет — const int32 ExpressionCount = ExpressionTokens.Num();
165 Если (ExpressionTokens.Num() < 3)
167   Возвращает false
170 Объявляет — const TSet<FName> Keys = InExpression.GetKeys();
171 Объявляет — const ESequencerTextFilterValueType ValueType = InExpression.GetValueType();
172 Объявляет — const TArray<FSequencerTextFilterKeyword> ValueKeywords = InExpression.GetValueKeywords();
174 Цикл — for (int32 Index = 0; Index < ExpressionCount - 2; ++Index)
177   Объявляет — const FExpressionToken& KeyToken = ExpressionTokens[Index];
178   Объявляет — const FString KeyTokenString = KeyToken.Context.GetString();
180   Если (IsTokenKey(KeyToken, Keys))
183     Объявляет — const int32 OperatorIndex = Index + 1;
184     Объявляет — const FExpressionToken& OperatorToken = ExpressionTokens[OperatorIndex];
185     Объявляет — const FString OperatorTokenString = OperatorToken.Context.GetString();
187     Если (IsTokenOperator(OperatorToken, ValueType))
190       Объявляет — const int32 ValueIndex = Index + 2;
191       Объявляет — const FExpressionToken& ValueToken = ExpressionTokens[ValueIndex];
192       Объявляет — const FString ValueTokenString = ValueToken.Context.GetString();
194       Если (IsTokenValueValid(ValueToken, ValueType))
196         Возвращает true
202 Возвращает false
```

<a id="sym-1088018"></a>

## FSequencerTrackFilter_Text::IsTokenKey

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 205 · function

```
bool FSequencerTrackFilter_Text::IsTokenKey(const FExpressionToken & InToken,const TSet<FName> & InKeys)
```

AST · строки 205–218

```
207 Объявляет — const FString KeyTokenString = InToken.Context.GetString();
209 Перебор — for (const FName& Key : InKeys)
211   Если (KeyTokenString.Equals(Key.ToString(), ESearchCase::IgnoreCase))
213     Возвращает true
217 Возвращает false
```

<a id="sym-1088019"></a>

## FSequencerTrackFilter_Text::IsTokenOperator

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 220 · function

```
bool FSequencerTrackFilter_Text::IsTokenOperator(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

AST · строки 220–234

```
222 Если (InValueType == ESequencerTextFilterValueType::String)
224   Возвращает InToken.Node.Cast<TextFilterExpressionParser::FEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FNotEqual>()
228 Возвращает InToken.Node.Cast<TextFilterExpressionParser::FEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FNotEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FLess>() || InToken.Node.Cast<TextFilterExpressionParser::FLessOrEqual>() || InToken.Node.Cast<TextFilterExpressionParser::FGreater>() || InToken.Node.Cast<TextFilterExpressionParser::FGreaterOrEqual>()
```

<a id="sym-1088020"></a>

## FSequencerTrackFilter_Text::IsTokenValueValid

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 236 · function

```
bool FSequencerTrackFilter_Text::IsTokenValueValid(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

AST · строки 236–246

```
238 Если (!InToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
240   Возвращает false
245 Возвращает true
```

<a id="sym-1088021"></a>

## FSequencerTrackFilter_Text::VerifyNoDuplicateKeys

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.cpp, строка 248 · function

```
void FSequencerTrackFilter_Text::VerifyNoDuplicateKeys() const
```

AST · строки 248–262

```
250 Объявляет — TSet<FName> SeenKeys;
252 Перебор — for (const TSharedRef<FSequencerTextFilterExpressionContext>& TextExpression : TextFilterExpressionContexts)
254   Объявляет — const TSet<FName> TextExpressionKeys = TextExpression->GetKeys();
255   Перебор — for (const FName Key : TextExpressionKeys)
257     Вызывает ensureMsgf(!SeenKeys.Contains(Key), TEXT("Sequencer text expression filter key already exists: %s"), *Key.ToString())
260   Вызывает SeenKeys.Append(TextExpressionKeys)
```

<a id="sym-1088022"></a>

## FSequencerTrackFilter_Text::StaticName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 11 · function

```
FString FSequencerTrackFilter_Text::StaticName()
```

Возвращает результат TEXT с аргументами "Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–11

```
11 Возвращает TEXT("Text")
```

<a id="sym-1088023"></a>

## FSequencerTrackFilter_Text::FSequencerTrackFilter_Text

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 13 · prototype

```
FSequencerTrackFilter_Text::FSequencerTrackFilter_Text(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088005)

<a id="sym-1088024"></a>

## FSequencerTrackFilter_Text::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 16 · prototype

```
FText FSequencerTrackFilter_Text::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088007)

Комментарий исходника

```
~ Begin FFilterBase
```

<a id="sym-1088025"></a>

## FSequencerTrackFilter_Text::GetToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 17 · prototype

```
FText FSequencerTrackFilter_Text::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088008)

<a id="sym-1088026"></a>

## FSequencerTrackFilter_Text::GetName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 21 · prototype

```
FString FSequencerTrackFilter_Text::GetName() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088009)

Комментарий исходника

```
~ Begin IFilter
```

<a id="sym-1088027"></a>

## FSequencerTrackFilter_Text::PassesFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 22 · prototype

```
bool FSequencerTrackFilter_Text::PassesFilter(FSequencerTrackFilterType InItem) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088010)

<a id="sym-1088028"></a>

## FSequencerTrackFilter_Text::IsActive

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 25 · prototype

```
bool FSequencerTrackFilter_Text::IsActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088011)

<a id="sym-1088029"></a>

## FSequencerTrackFilter_Text::GetRawFilterText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 27 · prototype

```
FText FSequencerTrackFilter_Text::GetRawFilterText() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088012)

<a id="sym-1088030"></a>

## FSequencerTrackFilter_Text::SetRawFilterText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 28 · prototype

```
void FSequencerTrackFilter_Text::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088014)

<a id="sym-1088031"></a>

## FSequencerTrackFilter_Text::GetFilterErrorText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 30 · prototype

```
FText FSequencerTrackFilter_Text::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088013)

<a id="sym-1088032"></a>

## FSequencerTrackFilter_Text::GetTextFilterExpressionEvaluator

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 32 · prototype

```
const FTextFilterExpressionEvaluator & FSequencerTrackFilter_Text::GetTextFilterExpressionEvaluator() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088015)

<a id="sym-1088033"></a>

## FSequencerTrackFilter_Text::GetTextFilterExpressionContexts

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 33 · prototype

```
const TArray<TSharedRef<FSequencerTextFilterExpressionContext>> & FSequencerTrackFilter_Text::GetTextFilterExpressionContexts() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088016)

<a id="sym-1088034"></a>

## FSequencerTrackFilter_Text::DoesTextFilterStringContainExpressionPair

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 35 · prototype

```
bool FSequencerTrackFilter_Text::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088017)

<a id="sym-1088035"></a>

## FSequencerTrackFilter_Text::IsTokenKey

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 38 · prototype

```
bool FSequencerTrackFilter_Text::IsTokenKey(const FExpressionToken & InToken,const TSet<FName> & InKeys)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088018)

<a id="sym-1088036"></a>

## FSequencerTrackFilter_Text::IsTokenOperator

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 39 · prototype

```
bool FSequencerTrackFilter_Text::IsTokenOperator(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088019)

<a id="sym-1088037"></a>

## FSequencerTrackFilter_Text::IsTokenValueValid

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 40 · prototype

```
bool FSequencerTrackFilter_Text::IsTokenValueValid(const FExpressionToken & InToken,const ESequencerTextFilterValueType InValueType)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088020)

<a id="sym-1088038"></a>

## FSequencerTrackFilter_Text::VerifyNoDuplicateKeys

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Text.h, строка 42 · prototype

```
void FSequencerTrackFilter_Text::VerifyNoDuplicateKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088021)

<a id="sym-1088039"></a>

## FSequencerTrackFilter_TimeWarp::FSequencerTrackFilter_TimeWarp

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 18 · function

```
FSequencerTrackFilter_TimeWarp::FSequencerTrackFilter_TimeWarp(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 18–21

```
19 Инициализирует — : FSequencerTrackFilter(InFilterInterface, MoveTemp(InCategory))
20 Пустое тело функции.
```

<a id="sym-1088040"></a>

## FSequencerTrackFilter_TimeWarp::ShouldUpdateOnTrackValueChanged

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 23 · function

```
bool FSequencerTrackFilter_TimeWarp::ShouldUpdateOnTrackValueChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1088041"></a>

## FSequencerTrackFilter_TimeWarp::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 28 · function

```
FText FSequencerTrackFilter_TimeWarp::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_TimeWarpToolTip", "Show only Time Warp tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("SequencerTrackFilter_TimeWarpToolTip", "Show only Time Warp tracks")
```

<a id="sym-1088042"></a>

## FSequencerTrackFilter_TimeWarp::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 33 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_TimeWarp::GetToggleCommand() const
```

AST · строки 33–36

```
35 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_TimeWarp
```

<a id="sym-1088043"></a>

## FSequencerTrackFilter_TimeWarp::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 38 · function

```
FText FSequencerTrackFilter_TimeWarp::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "FSequencerTrackFilter_TimeWarp", "Time Warp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("FSequencerTrackFilter_TimeWarp", "Time Warp")
```

<a id="sym-1088044"></a>

## FSequencerTrackFilter_TimeWarp::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 43 · function

```
FSlateIcon FSequencerTrackFilter_TimeWarp::GetIcon() const
```

AST · строки 43–46

```
45 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.TimeWarp"))
```

<a id="sym-1088045"></a>

## FSequencerTrackFilter_TimeWarp::GetName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 48 · function

```
FString FSequencerTrackFilter_TimeWarp::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает StaticName()
```

<a id="sym-1088046"></a>

## FSequencerTrackFilter_TimeWarp::PassesFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_TimeWarp.cpp, строка 53 · function

```
bool FSequencerTrackFilter_TimeWarp::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 53–76

```
55 Если (const TViewModelPtr<ISectionOwnerExtension> SectionOwner = InItem->FindAncestorOfType<ISectionOwnerExtension>(true))
57   Перебор — for (const TViewModelPtr<FSectionModel>& SectionModel : SectionOwner->GetSectionModels().IterateSubList<FSectionModel>())
59     Объявляет — UMovieSceneSection* Section = SectionModel->GetSection();
60     Если (!Section)
62       Переходит к следующей итерации — continue;
65     Если (FMovieSceneTimeWarpVariant* Variant = Section->GetTimeWarp())
67       Если (Variant->GetType() == EMovieSceneTimeWarpType::Custom)
69         Возвращает true
75 Возвращает false
```

<a id="sym-1088047"></a>

## FSequencerTrackFilter_Unbound::FSequencerTrackFilter_Unbound

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 13 · function

```
FSequencerTrackFilter_Unbound::FSequencerTrackFilter_Unbound(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTrackFilter(InFilterInterface, MoveTemp(InCategory))
15 Пустое тело функции.
```

<a id="sym-1088048"></a>

## FSequencerTrackFilter_Unbound::ShouldUpdateOnTrackValueChanged

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 18 · function

```
bool FSequencerTrackFilter_Unbound::ShouldUpdateOnTrackValueChanged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–21

```
20 Возвращает true
```

<a id="sym-1088049"></a>

## FSequencerTrackFilter_Unbound::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 23 · function

```
FText FSequencerTrackFilter_Unbound::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_UnboundToolTip", "Show only Unbound tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("SequencerTrackFilter_UnboundToolTip", "Show only Unbound tracks")
```

<a id="sym-1088050"></a>

## FSequencerTrackFilter_Unbound::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 28 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Unbound::GetToggleCommand() const
```

AST · строки 28–31

```
30 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Unbound
```

<a id="sym-1088051"></a>

## FSequencerTrackFilter_Unbound::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 33 · function

```
FText FSequencerTrackFilter_Unbound::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Unbound", "Unbound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("SequencerTrackFilter_Unbound", "Unbound")
```

<a id="sym-1088052"></a>

## FSequencerTrackFilter_Unbound::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 38 · function

```
FSlateIcon FSequencerTrackFilter_Unbound::GetIcon() const
```

AST · строки 38–41

```
40 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("BTEditor.Graph.BTNode.Decorator.DoesPathExist.Icon"))
```

<a id="sym-1088053"></a>

## FSequencerTrackFilter_Unbound::GetName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 43 · function

```
FString FSequencerTrackFilter_Unbound::GetName() const
```

Возвращает результат StaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает StaticName()
```

<a id="sym-1088054"></a>

## FSequencerTrackFilter_Unbound::PassesFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilter_Unbound.cpp, строка 48 · function

```
bool FSequencerTrackFilter_Unbound::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 48–77

```
50 Объявляет — bool bPassed = false;
52 Если (const TViewModelPtr<FObjectBindingModel> ObjectBindingModel = InItem->FindAncestorOfType<FObjectBindingModel>(true))
54   Если (const TViewModelPtr<FSequenceModel> SequenceModel = InItem->FindAncestorOfType<FSequenceModel>())
56     Объявляет — const TArrayView<TWeakObjectPtr<>> BoundObjects = FilterInterface.GetSequencer().FindBoundObjects(ObjectBindingModel->GetObjectGuid(), SequenceModel->GetSequenceID());
58     Объявляет — bool bAnyValidBinding = false;
60     Перебор — for (const TWeakObjectPtr<>& WeakObj : BoundObjects)
62       Если (WeakObj.IsValid())
64         Записывает в bAnyValidBinding значение true
65         Выходит из ближайшего цикла или switch — break;
69     Если (!bAnyValidBinding)
71       Записывает в bPassed значение true
76 Возвращает bPassed
```

<a id="sym-1088055"></a>

## FSequencerTrackFilter_Audio::FSequencerTrackFilter_Audio

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 15 · function

```
FSequencerTrackFilter_Audio::FSequencerTrackFilter_Audio(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 15–18

```
16 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneAudioTrack>(InFilterInterface, InCategory)
17 Пустое тело функции.
```

<a id="sym-1088056"></a>

## FSequencerTrackFilter_Audio::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 20 · function

```
FText FSequencerTrackFilter_Audio::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Audio", "Audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("SequencerTrackFilter_Audio", "Audio")
```

<a id="sym-1088057"></a>

## FSequencerTrackFilter_Audio::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 25 · function

```
FSlateIcon FSequencerTrackFilter_Audio::GetIcon() const
```

AST · строки 25–28

```
27 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Audio"))
```

<a id="sym-1088058"></a>

## FSequencerTrackFilter_Audio::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 30 · function

```
FText FSequencerTrackFilter_Audio::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_AudioToolTip", "Show only Audio tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("SequencerTrackFilter_AudioToolTip", "Show only Audio tracks")
```

<a id="sym-1088059"></a>

## FSequencerTrackFilter_Audio::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 35 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Audio::GetToggleCommand() const
```

AST · строки 35–38

```
37 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Audio
```

<a id="sym-1088060"></a>

## FSequencerTrackFilter_Audio::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 40 · function

```
bool FSequencerTrackFilter_Audio::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 40–43

```
42 Возвращает IsSequenceTrackSupported<UMovieSceneAudioTrack>(InSequence)
```

<a id="sym-1088061"></a>

## FSequencerTrackFilter_Event::FSequencerTrackFilter_Event

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 48 · function

```
FSequencerTrackFilter_Event::FSequencerTrackFilter_Event(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 48–51

```
49 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneEventTrack>(InFilterInterface, InCategory)
50 Пустое тело функции.
```

<a id="sym-1088062"></a>

## FSequencerTrackFilter_Event::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 53 · function

```
FText FSequencerTrackFilter_Event::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Event", "Event". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("SequencerTrackFilter_Event", "Event")
```

<a id="sym-1088063"></a>

## FSequencerTrackFilter_Event::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 58 · function

```
FSlateIcon FSequencerTrackFilter_Event::GetIcon() const
```

AST · строки 58–61

```
60 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Event"))
```

<a id="sym-1088064"></a>

## FSequencerTrackFilter_Event::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 63 · function

```
FText FSequencerTrackFilter_Event::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_EventToolTip", "Show only Event tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает LOCTEXT("SequencerTrackFilter_EventToolTip", "Show only Event tracks")
```

<a id="sym-1088065"></a>

## FSequencerTrackFilter_Event::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 68 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Event::GetToggleCommand() const
```

AST · строки 68–71

```
70 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Event
```

<a id="sym-1088066"></a>

## FSequencerTrackFilter_Event::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 73 · function

```
bool FSequencerTrackFilter_Event::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 73–76

```
75 Возвращает IsSequenceTrackSupported<UMovieSceneEventTrack>(InSequence)
```

<a id="sym-1088067"></a>

## FSequencerTrackFilter_LevelVisibility::FSequencerTrackFilter_LevelVisibility

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 81 · function

```
FSequencerTrackFilter_LevelVisibility::FSequencerTrackFilter_LevelVisibility(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 81–84

```
82 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneLevelVisibilityTrack>(InFilterInterface, InCategory)
83 Пустое тело функции.
```

<a id="sym-1088068"></a>

## FSequencerTrackFilter_LevelVisibility::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 86 · function

```
FText FSequencerTrackFilter_LevelVisibility::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_LevelVisibility", "Level Visibility". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LOCTEXT("SequencerTrackFilter_LevelVisibility", "Level Visibility")
```

<a id="sym-1088069"></a>

## FSequencerTrackFilter_LevelVisibility::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 91 · function

```
FSlateIcon FSequencerTrackFilter_LevelVisibility::GetIcon() const
```

AST · строки 91–94

```
93 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.LevelVisibility"))
```

<a id="sym-1088070"></a>

## FSequencerTrackFilter_LevelVisibility::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 96 · function

```
FText FSequencerTrackFilter_LevelVisibility::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_LevelVisibilityToolTip", "Show only Level Visibility tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LOCTEXT("SequencerTrackFilter_LevelVisibilityToolTip", "Show only Level Visibility tracks")
```

<a id="sym-1088071"></a>

## FSequencerTrackFilter_LevelVisibility::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 101 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_LevelVisibility::GetToggleCommand() const
```

AST · строки 101–104

```
103 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_LevelVisibility
```

<a id="sym-1088072"></a>

## FSequencerTrackFilter_LevelVisibility::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 106 · function

```
bool FSequencerTrackFilter_LevelVisibility::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 106–109

```
108 Возвращает IsSequenceTrackSupported<UMovieSceneLevelVisibilityTrack>(InSequence)
```

<a id="sym-1088073"></a>

## FSequencerTrackFilter_Particle::FSequencerTrackFilter_Particle

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 114 · function

```
FSequencerTrackFilter_Particle::FSequencerTrackFilter_Particle(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 114–117

```
115 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneParticleTrack>(InFilterInterface, InCategory)
116 Пустое тело функции.
```

<a id="sym-1088074"></a>

## FSequencerTrackFilter_Particle::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 119 · function

```
FText FSequencerTrackFilter_Particle::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Particle", "Particle System". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает LOCTEXT("SequencerTrackFilter_Particle", "Particle System")
```

<a id="sym-1088075"></a>

## FSequencerTrackFilter_Particle::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 124 · function

```
FSlateIcon FSequencerTrackFilter_Particle::GetIcon() const
```

AST · строки 124–127

```
126 Возвращает FSlateIconFinder::FindIconForClass(UParticleSystem::StaticClass())
```

<a id="sym-1088076"></a>

## FSequencerTrackFilter_Particle::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 129 · function

```
FText FSequencerTrackFilter_Particle::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_ParticleToolTip", "Show only Particle System tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает LOCTEXT("SequencerTrackFilter_ParticleToolTip", "Show only Particle System tracks")
```

<a id="sym-1088077"></a>

## FSequencerTrackFilter_Particle::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 134 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Particle::GetToggleCommand() const
```

AST · строки 134–137

```
136 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Particle
```

<a id="sym-1088078"></a>

## FSequencerTrackFilter_Particle::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 139 · function

```
bool FSequencerTrackFilter_Particle::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 139–142

```
141 Возвращает IsSequenceTrackSupported<UMovieSceneParticleTrack>(InSequence)
```

<a id="sym-1088079"></a>

## FSequencerTrackFilter_CinematicShot::FSequencerTrackFilter_CinematicShot

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 147 · function

```
FSequencerTrackFilter_CinematicShot::FSequencerTrackFilter_CinematicShot(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 147–150

```
148 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneCinematicShotTrack>(InFilterInterface, InCategory)
149 Пустое тело функции.
```

<a id="sym-1088080"></a>

## FSequencerTrackFilter_CinematicShot::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 152 · function

```
FText FSequencerTrackFilter_CinematicShot::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_CinematicShot", "Shot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает LOCTEXT("SequencerTrackFilter_CinematicShot", "Shot")
```

<a id="sym-1088081"></a>

## FSequencerTrackFilter_CinematicShot::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 157 · function

```
FSlateIcon FSequencerTrackFilter_CinematicShot::GetIcon() const
```

AST · строки 157–160

```
159 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.CinematicShot"))
```

<a id="sym-1088082"></a>

## FSequencerTrackFilter_CinematicShot::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 162 · function

```
FText FSequencerTrackFilter_CinematicShot::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_CinematicShotToolTip", "Show only Shot tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает LOCTEXT("SequencerTrackFilter_CinematicShotToolTip", "Show only Shot tracks")
```

<a id="sym-1088083"></a>

## FSequencerTrackFilter_CinematicShot::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 167 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_CinematicShot::GetToggleCommand() const
```

AST · строки 167–170

```
169 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_CinematicShot
```

<a id="sym-1088084"></a>

## FSequencerTrackFilter_CinematicShot::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 172 · function

```
bool FSequencerTrackFilter_CinematicShot::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 172–175

```
174 Возвращает IsSequenceTrackSupported<UMovieSceneCinematicShotTrack>(InSequence)
```

<a id="sym-1088085"></a>

## FSequencerTrackFilter_Subsequence::FSequencerTrackFilter_Subsequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 180 · function

```
FSequencerTrackFilter_Subsequence::FSequencerTrackFilter_Subsequence(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 180–183

```
181 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneSubTrack>(InFilterInterface, InCategory)
182 Пустое тело функции.
```

<a id="sym-1088086"></a>

## FSequencerTrackFilter_Subsequence::PassesFilter

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 185 · function

```
bool FSequencerTrackFilter_Subsequence::PassesFilter(FSequencerTrackFilterType InItem) const
```

AST · строки 185–192

```
187 Объявляет — FSequencerFilterData& FilterData = GetFilterInterface().GetFilterData();
188 Объявляет — const UMovieSceneTrack* const TrackObject = FilterData.ResolveMovieSceneTrackObject(InItem);
189 Возвращает TrackObject && TrackObject->IsA(UMovieSceneSubTrack::StaticClass()) && !TrackObject->IsA(UMovieSceneCinematicShotTrack::StaticClass())
```

<a id="sym-1088087"></a>

## FSequencerTrackFilter_Subsequence::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 194 · function

```
FText FSequencerTrackFilter_Subsequence::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Subsequence", "Subsequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает LOCTEXT("SequencerTrackFilter_Subsequence", "Subsequence")
```

<a id="sym-1088088"></a>

## FSequencerTrackFilter_Subsequence::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 199 · function

```
FSlateIcon FSequencerTrackFilter_Subsequence::GetIcon() const
```

AST · строки 199–202

```
201 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Sub"))
```

<a id="sym-1088089"></a>

## FSequencerTrackFilter_Subsequence::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 204 · function

```
FText FSequencerTrackFilter_Subsequence::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_SubsequenceToolTip", "Show only Subsequence tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает LOCTEXT("SequencerTrackFilter_SubsequenceToolTip", "Show only Subsequence tracks")
```

<a id="sym-1088090"></a>

## FSequencerTrackFilter_Subsequence::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 209 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Subsequence::GetToggleCommand() const
```

AST · строки 209–212

```
211 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Subsequence
```

<a id="sym-1088091"></a>

## FSequencerTrackFilter_Subsequence::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 214 · function

```
bool FSequencerTrackFilter_Subsequence::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 214–217

```
216 Возвращает IsSequenceTrackSupported<UMovieSceneSubTrack>(InSequence)
```

<a id="sym-1088092"></a>

## FSequencerTrackFilter_SkeletalMesh::FSequencerTrackFilter_SkeletalMesh

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 222 · function

```
FSequencerTrackFilter_SkeletalMesh::FSequencerTrackFilter_SkeletalMesh(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 222–225

```
223 Инициализирует — : FSequencerTrackFilter_ComponentType<USkeletalMeshComponent>(InFilterInterface, InCategory)
224 Пустое тело функции.
```

<a id="sym-1088093"></a>

## FSequencerTrackFilter_SkeletalMesh::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 227 · function

```
FText FSequencerTrackFilter_SkeletalMesh::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_SkeletalMesh", "Skeletal Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает LOCTEXT("SequencerTrackFilter_SkeletalMesh", "Skeletal Mesh")
```

<a id="sym-1088094"></a>

## FSequencerTrackFilter_SkeletalMesh::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 232 · function

```
FSlateIcon FSequencerTrackFilter_SkeletalMesh::GetIcon() const
```

AST · строки 232–235

```
234 Возвращает FSlateIconFinder::FindIconForClass(USkeletalMeshComponent::StaticClass())
```

<a id="sym-1088095"></a>

## FSequencerTrackFilter_SkeletalMesh::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 237 · function

```
FText FSequencerTrackFilter_SkeletalMesh::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_SkeletalMeshToolTip", "Show only Skeletal Mesh tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает LOCTEXT("SequencerTrackFilter_SkeletalMeshToolTip", "Show only Skeletal Mesh tracks")
```

<a id="sym-1088096"></a>

## FSequencerTrackFilter_SkeletalMesh::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 242 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_SkeletalMesh::GetToggleCommand() const
```

AST · строки 242–245

```
244 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_SkeletalMesh
```

<a id="sym-1088097"></a>

## FSequencerTrackFilter_SkeletalMesh::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 247 · function

```
bool FSequencerTrackFilter_SkeletalMesh::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 247–250

```
249 Возвращает IsSequenceTrackSupported<USkeletalMeshComponent>(InSequence)
```

<a id="sym-1088098"></a>

## FSequencerTrackFilter_Camera::FSequencerTrackFilter_Camera

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 255 · function

```
FSequencerTrackFilter_Camera::FSequencerTrackFilter_Camera(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 255–258

```
256 Инициализирует — : FSequencerTrackFilter_ComponentType<UCameraComponent>(InFilterInterface, InCategory)
257 Пустое тело функции.
```

<a id="sym-1088099"></a>

## FSequencerTrackFilter_Camera::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 260 · function

```
FText FSequencerTrackFilter_Camera::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Camera", "Camera". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает LOCTEXT("SequencerTrackFilter_Camera", "Camera")
```

<a id="sym-1088100"></a>

## FSequencerTrackFilter_Camera::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 265 · function

```
FSlateIcon FSequencerTrackFilter_Camera::GetIcon() const
```

AST · строки 265–268

```
267 Возвращает FSlateIconFinder::FindIconForClass(UCameraComponent::StaticClass())
```

<a id="sym-1088101"></a>

## FSequencerTrackFilter_Camera::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 270 · function

```
FText FSequencerTrackFilter_Camera::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_CameraToolTip", "Show only Camera tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает LOCTEXT("SequencerTrackFilter_CameraToolTip", "Show only Camera tracks")
```

<a id="sym-1088102"></a>

## FSequencerTrackFilter_Camera::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 275 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Camera::GetToggleCommand() const
```

AST · строки 275–278

```
277 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Camera
```

<a id="sym-1088103"></a>

## FSequencerTrackFilter_Camera::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 280 · function

```
bool FSequencerTrackFilter_Camera::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 280–283

```
282 Возвращает IsSequenceTrackSupported<UCameraComponent>(InSequence)
```

<a id="sym-1088104"></a>

## FSequencerTrackFilter_Light::FSequencerTrackFilter_Light

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 288 · function

```
FSequencerTrackFilter_Light::FSequencerTrackFilter_Light(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 288–291

```
289 Инициализирует — : FSequencerTrackFilter_ComponentType<ULightComponentBase>(InFilterInterface, InCategory)
290 Пустое тело функции.
```

<a id="sym-1088105"></a>

## FSequencerTrackFilter_Light::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 293 · function

```
FText FSequencerTrackFilter_Light::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Light", "Light". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает LOCTEXT("SequencerTrackFilter_Light", "Light")
```

<a id="sym-1088106"></a>

## FSequencerTrackFilter_Light::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 298 · function

```
FSlateIcon FSequencerTrackFilter_Light::GetIcon() const
```

AST · строки 298–301

```
300 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("ClassIcon.Light"))
```

<a id="sym-1088107"></a>

## FSequencerTrackFilter_Light::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 303 · function

```
FText FSequencerTrackFilter_Light::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_LightToolTip", "Show only Light tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает LOCTEXT("SequencerTrackFilter_LightToolTip", "Show only Light tracks")
```

<a id="sym-1088108"></a>

## FSequencerTrackFilter_Light::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 308 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Light::GetToggleCommand() const
```

AST · строки 308–311

```
310 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Light
```

<a id="sym-1088109"></a>

## FSequencerTrackFilter_Light::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 313 · function

```
bool FSequencerTrackFilter_Light::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 313–316

```
315 Возвращает IsSequenceTrackSupported<UCameraComponent>(InSequence)
```

<a id="sym-1088110"></a>

## FSequencerTrackFilter_CameraCut::FSequencerTrackFilter_CameraCut

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 321 · function

```
FSequencerTrackFilter_CameraCut::FSequencerTrackFilter_CameraCut(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 321–324

```
322 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneCameraCutTrack>(InFilterInterface, InCategory)
323 Пустое тело функции.
```

<a id="sym-1088111"></a>

## FSequencerTrackFilter_CameraCut::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 326 · function

```
FText FSequencerTrackFilter_CameraCut::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_CameraCut", "Camera Cut". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает LOCTEXT("SequencerTrackFilter_CameraCut", "Camera Cut")
```

<a id="sym-1088112"></a>

## FSequencerTrackFilter_CameraCut::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 331 · function

```
FSlateIcon FSequencerTrackFilter_CameraCut::GetIcon() const
```

AST · строки 331–334

```
333 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.CameraCut"))
```

<a id="sym-1088113"></a>

## FSequencerTrackFilter_CameraCut::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 336 · function

```
FText FSequencerTrackFilter_CameraCut::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_CameraCutToolTip", "Show only Camera Cut tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает LOCTEXT("SequencerTrackFilter_CameraCutToolTip", "Show only Camera Cut tracks")
```

<a id="sym-1088114"></a>

## FSequencerTrackFilter_CameraCut::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 341 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_CameraCut::GetToggleCommand() const
```

AST · строки 341–344

```
343 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_CameraCut
```

<a id="sym-1088115"></a>

## FSequencerTrackFilter_CameraCut::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 346 · function

```
bool FSequencerTrackFilter_CameraCut::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 346–349

```
348 Возвращает IsSequenceTrackSupported<UMovieSceneCameraCutTrack>(InSequence)
```

<a id="sym-1088116"></a>

## FSequencerTrackFilter_Fade::FSequencerTrackFilter_Fade

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 354 · function

```
FSequencerTrackFilter_Fade::FSequencerTrackFilter_Fade(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 354–357

```
355 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneFadeTrack>(InFilterInterface, InCategory)
356 Пустое тело функции.
```

<a id="sym-1088117"></a>

## FSequencerTrackFilter_Fade::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 359 · function

```
FText FSequencerTrackFilter_Fade::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Fade", "Fade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает LOCTEXT("SequencerTrackFilter_Fade", "Fade")
```

<a id="sym-1088118"></a>

## FSequencerTrackFilter_Fade::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 364 · function

```
FSlateIcon FSequencerTrackFilter_Fade::GetIcon() const
```

AST · строки 364–367

```
366 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Fade"))
```

<a id="sym-1088119"></a>

## FSequencerTrackFilter_Fade::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 369 · function

```
FText FSequencerTrackFilter_Fade::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_FadeToolTip", "Show only Fade tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает LOCTEXT("SequencerTrackFilter_FadeToolTip", "Show only Fade tracks")
```

<a id="sym-1088120"></a>

## FSequencerTrackFilter_Fade::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 374 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Fade::GetToggleCommand() const
```

AST · строки 374–377

```
376 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Fade
```

<a id="sym-1088121"></a>

## FSequencerTrackFilter_Fade::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 379 · function

```
bool FSequencerTrackFilter_Fade::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 379–382

```
381 Возвращает IsSequenceTrackSupported<UMovieSceneCameraCutTrack>(InSequence)
```

<a id="sym-1088122"></a>

## FSequencerTrackFilter_DataLayer::FSequencerTrackFilter_DataLayer

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 387 · function

```
FSequencerTrackFilter_DataLayer::FSequencerTrackFilter_DataLayer(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 387–390

```
388 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneDataLayerTrack>(InFilterInterface, InCategory)
389 Пустое тело функции.
```

<a id="sym-1088123"></a>

## FSequencerTrackFilter_DataLayer::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 392 · function

```
FText FSequencerTrackFilter_DataLayer::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_DataLayer", "Data Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает LOCTEXT("SequencerTrackFilter_DataLayer", "Data Layer")
```

<a id="sym-1088124"></a>

## FSequencerTrackFilter_DataLayer::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 397 · function

```
FSlateIcon FSequencerTrackFilter_DataLayer::GetIcon() const
```

AST · строки 397–400

```
399 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.DataLayer"))
```

<a id="sym-1088125"></a>

## FSequencerTrackFilter_DataLayer::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 402 · function

```
FText FSequencerTrackFilter_DataLayer::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_DataLayerToolTip", "Show only Data Layer tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает LOCTEXT("SequencerTrackFilter_DataLayerToolTip", "Show only Data Layer tracks")
```

<a id="sym-1088126"></a>

## FSequencerTrackFilter_DataLayer::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 407 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_DataLayer::GetToggleCommand() const
```

AST · строки 407–410

```
409 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_DataLayer
```

<a id="sym-1088127"></a>

## FSequencerTrackFilter_DataLayer::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 412 · function

```
bool FSequencerTrackFilter_DataLayer::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 412–415

```
414 Возвращает IsSequenceTrackSupported<UMovieSceneDataLayerTrack>(InSequence)
```

<a id="sym-1088128"></a>

## FSequencerTrackFilter_TimeDilation::FSequencerTrackFilter_TimeDilation

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 420 · function

```
FSequencerTrackFilter_TimeDilation::FSequencerTrackFilter_TimeDilation(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 420–423

```
421 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneSlomoTrack>(InFilterInterface, InCategory)
422 Пустое тело функции.
```

<a id="sym-1088129"></a>

## FSequencerTrackFilter_TimeDilation::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 425 · function

```
FText FSequencerTrackFilter_TimeDilation::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_TimeDilation", "Time Dilation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает LOCTEXT("SequencerTrackFilter_TimeDilation", "Time Dilation")
```

<a id="sym-1088130"></a>

## FSequencerTrackFilter_TimeDilation::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 430 · function

```
FSlateIcon FSequencerTrackFilter_TimeDilation::GetIcon() const
```

AST · строки 430–433

```
432 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Sequencer.Tracks.Slomo"))
```

<a id="sym-1088131"></a>

## FSequencerTrackFilter_TimeDilation::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 435 · function

```
FText FSequencerTrackFilter_TimeDilation::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_TimeDilationToolTip", "Show only Time Dilation tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает LOCTEXT("SequencerTrackFilter_TimeDilationToolTip", "Show only Time Dilation tracks")
```

<a id="sym-1088132"></a>

## FSequencerTrackFilter_TimeDilation::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 440 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_TimeDilation::GetToggleCommand() const
```

AST · строки 440–443

```
442 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_TimeDilation
```

<a id="sym-1088133"></a>

## FSequencerTrackFilter_TimeDilation::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 445 · function

```
bool FSequencerTrackFilter_TimeDilation::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

AST · строки 445–448

```
447 Возвращает IsSequenceTrackSupported<UMovieSceneDataLayerTrack>(InSequence)
```

<a id="sym-1088134"></a>

## FSequencerTrackFilter_Folder::FSequencerTrackFilter_Folder

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 453 · function

```
FSequencerTrackFilter_Folder::FSequencerTrackFilter_Folder(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 453–456

```
454 Инициализирует — : FSequencerTrackFilter_ModelType<UE::Sequencer::FFolderModel>(InFilterInterface, InCategory)
455 Пустое тело функции.
```

<a id="sym-1088135"></a>

## FSequencerTrackFilter_Folder::GetDisplayName

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 458 · function

```
FText FSequencerTrackFilter_Folder::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_Folder", "Folder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–461

```
460 Возвращает LOCTEXT("SequencerTrackFilter_Folder", "Folder")
```

<a id="sym-1088136"></a>

## FSequencerTrackFilter_Folder::GetIcon

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 463 · function

```
FSlateIcon FSequencerTrackFilter_Folder::GetIcon() const
```

AST · строки 463–466

```
465 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("ContentBrowser.AssetTreeFolderClosed"))
```

<a id="sym-1088137"></a>

## FSequencerTrackFilter_Folder::GetDefaultToolTipText

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 468 · function

```
FText FSequencerTrackFilter_Folder::GetDefaultToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_FolderToolTip", "Show only Folder tracks". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 468–471

```
470 Возвращает LOCTEXT("SequencerTrackFilter_FolderToolTip", "Show only Folder tracks")
```

<a id="sym-1088138"></a>

## FSequencerTrackFilter_Folder::GetToggleCommand

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 473 · function

```
TSharedPtr<FUICommandInfo> FSequencerTrackFilter_Folder::GetToggleCommand() const
```

AST · строки 473–476

```
475 Возвращает FSequencerTrackFilterCommands::Get().ToggleFilter_Folder
```

<a id="sym-1088139"></a>

## FSequencerTrackFilter_Folder::SupportsSequence

Source/Editor/Sequencer/Private/Filters/Filters/SequencerTrackFilters.cpp, строка 478 · function

```
bool FSequencerTrackFilter_Folder::SupportsSequence(UMovieSceneSequence * const InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–481

```
480 Возвращает true
```

<a id="sym-1088140"></a>

## UE::Sequencer::FFilterAreaCommandBinder::FFilterAreaCommandBinder

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 13 · function

```
UE::Sequencer::FFilterAreaCommandBinder::FFilterAreaCommandBinder(FName InFilterAreaConfigId,TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FLinkedFilterViewModel> & InLinkedFilterModel)
```

AST · строки 13–22

```
16 Инициализирует — : FilterAreaConfigId(InFilterAreaConfigId) , WeakSequencer(MoveTemp(InWeakSequencer)) , LinkedFilterModel(InLinkedFilterModel)
20 Вызывает BindCommands()
21 Вызывает LinkedFilterModel->OnFilterModeChanged().AddRaw(this, &FFilterAreaCommandBinder::OnFilterModeChanged)
```

<a id="sym-1088141"></a>

## UE::Sequencer::FFilterAreaCommandBinder::~FFilterAreaCommandBinder

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 24 · function

```
UE::Sequencer::FFilterAreaCommandBinder::~FFilterAreaCommandBinder()
```

AST · строки 24–29

```
27 Вызывает UnbindCommands()
28 Вызывает LinkedFilterModel->OnFilterModeChanged().RemoveAll(this)
```

<a id="sym-1088142"></a>

## UE::Sequencer::FFilterAreaCommandBinder::SetFilterBarVisible

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 31 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::SetFilterBarVisible(bool bIsVisible)
```

AST · строки 31–41

```
33 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
34 Объявляет — USequencerSettings* Settings = SequencerPin ? SequencerPin->GetSequencerSettings() : nullptr;
35 Если (Settings)
37   Объявляет — constexpr bool bSaveConfig = false;
38   Вызывает Settings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig).SetIsFilterBarVisible(bIsVisible)
39   Вызывает Settings->SaveConfig()
```

<a id="sym-1088143"></a>

## UE::Sequencer::FFilterAreaCommandBinder::IsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 43 · function

```
bool UE::Sequencer::FFilterAreaCommandBinder::IsFilterBarVisible() const
```

AST · строки 43–50

```
45 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
46 Объявляет — USequencerSettings* Settings = SequencerPin ? SequencerPin->GetSequencerSettings() : nullptr;
48 Объявляет — constexpr bool bSaveConfig = false;
49 Возвращает Settings && Settings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig).IsFilterBarVisible()
```

<a id="sym-1088144"></a>

## UE::Sequencer::FFilterAreaCommandBinder::SetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 52 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::SetPreserveFiltersOnUnlink(bool bValue)
```

AST · строки 52–62

```
54 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
55 Объявляет — USequencerSettings* Settings = SequencerPin ? SequencerPin->GetSequencerSettings() : nullptr;
56 Если (Settings)
58   Объявляет — constexpr bool bSaveConfig = false;
59   Вызывает Settings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig).SetPreserveFiltersOnUnlink(bValue)
60   Вызывает Settings->SaveConfig()
```

<a id="sym-1088145"></a>

## UE::Sequencer::FFilterAreaCommandBinder::GetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 64 · function

```
bool UE::Sequencer::FFilterAreaCommandBinder::GetPreserveFiltersOnUnlink() const
```

AST · строки 64–71

```
66 Объявляет — const TSharedPtr<FSequencer> SequencerPin = WeakSequencer.Pin();
67 Объявляет — USequencerSettings* Settings = SequencerPin ? SequencerPin->GetSequencerSettings() : nullptr;
69 Объявляет — constexpr bool bSaveConfig = false;
70 Возвращает Settings && Settings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig).GetPreserveFiltersOnUnlink()
```

<a id="sym-1088146"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 73 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::BindCommands()
```

AST · строки 73–99

```
75 Объявляет — FSequencerTrackFilterCommands& FilterCommands = FSequencerTrackFilterCommands::Get();
77 Вызывает RootCommandList->MapAction( FSequencerTrackFilterCommands::Get().ToggleLinkedFiltering , FExecuteAction::CreateLambda([WeakViewModel = LinkedFilterModel.ToWeakPtr()] { ToggleLinkedFiltering(WeakViewModel); }), FCanExecuteAction::CreateLambda([]{ return true; }), FIsActionChecked::CreateLambda([WeakViewModel = LinkedFilterModel.ToWeakPtr()] { return IsLinkedFilteringActionChecked(WeakViewModel); }) )
84 Вызывает RootCommandList->MapAction( FilterCommands.ToggleFilterBarVisibility, FExecuteAction::CreateRaw(this, &FFilterAreaCommandBinder::ToggleFilterBarVisibility), FCanExecuteAction::CreateLambda([]{ return true; }), FIsActionChecked::CreateRaw(this, &FFilterAreaCommandBinder::IsFilterBarVisible) )
91 Вызывает RootCommandList->MapAction( FilterCommands.TogglePreserveFiltersOnUnlink, FExecuteAction::CreateRaw(this, &FFilterAreaCommandBinder::TogglePreserveFiltersOnUnlink), FCanExecuteAction::CreateLambda([]{ return true; }), FIsActionChecked::CreateRaw(this, &FFilterAreaCommandBinder::GetPreserveFiltersOnUnlink) )
98 Вызывает RebindActiveFilterBarCommands()
```

<a id="sym-1088147"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330102

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 79 · function

```
UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330102
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [WeakViewModel = LinkedFilterModel.ToWeakPtr()]
79 Вызывает ToggleLinkedFiltering(WeakViewModel)
```

<a id="sym-1088148"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330202

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 80 · function

```
UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330202
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает true
```

<a id="sym-1088149"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330302

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 81 · function

```
UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330302
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [WeakViewModel = LinkedFilterModel.ToWeakPtr()]
81 Возвращает IsLinkedFilteringActionChecked(WeakViewModel)
```

<a id="sym-1088150"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330402

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 87 · function

```
UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330402
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Возвращает true
```

<a id="sym-1088151"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330502

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 94 · function

```
UE::Sequencer::FFilterAreaCommandBinder::BindCommands::__anon4a9644330502
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает true
```

<a id="sym-1088152"></a>

## UE::Sequencer::FFilterAreaCommandBinder::UnbindCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 101 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::UnbindCommands()
```

AST · строки 101–107

```
103 Объявляет — FSequencerTrackFilterCommands& FilterCommands = FSequencerTrackFilterCommands::Get();
104 Вызывает RootCommandList->UnmapAction(FilterCommands.ToggleLinkedFiltering)
105 Вызывает RootCommandList->UnmapAction(FilterCommands.ToggleFilterBarVisibility)
106 Вызывает RootCommandList->UnmapAction(FilterCommands.TogglePreserveFiltersOnUnlink)
```

<a id="sym-1088153"></a>

## UE::Sequencer::FFilterAreaCommandBinder::RebindActiveFilterBarCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.cpp, строка 109 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::RebindActiveFilterBarCommands()
```

AST · строки 109–116

```
111 Вызывает ensure(ActiveFilterBarCommandList.GetSharedReferenceCount() <= 1)
112 Записывает в ActiveFilterBarCommandList значение MakeShared<FUICommandList>(*LinkedFilterModel->GetActiveFilterBarImpl()->GetCommandList())
115 Вызывает RootCommandList->Append(ActiveFilterBarCommandList.ToSharedRef())
```

<a id="sym-1088154"></a>

## UE::Sequencer::FFilterAreaCommandBinder::FFilterAreaCommandBinder

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 24 · prototype

```
UE::Sequencer::FFilterAreaCommandBinder::FFilterAreaCommandBinder(FName InFilterAreaConfigId,TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FLinkedFilterViewModel> & InLinkedFilterModel)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088140)

<a id="sym-1088155"></a>

## UE::Sequencer::FFilterAreaCommandBinder::~FFilterAreaCommandBinder

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 27 · prototype

```
UE::Sequencer::FFilterAreaCommandBinder::~FFilterAreaCommandBinder()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088141)

<a id="sym-1088156"></a>

## UE::Sequencer::FFilterAreaCommandBinder::SetFilterBarVisible

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 30 · prototype

```
void UE::Sequencer::FFilterAreaCommandBinder::SetFilterBarVisible(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088142)

Комментарий исходника

```
Sets whether the filter bar pills should be visible.
```

<a id="sym-1088157"></a>

## UE::Sequencer::FFilterAreaCommandBinder::IsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 32 · prototype

```
bool UE::Sequencer::FFilterAreaCommandBinder::IsFilterBarVisible() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088143)

Комментарий исходника

```
@return Whether the filter bar pills should be visible
```

<a id="sym-1088158"></a>

## UE::Sequencer::FFilterAreaCommandBinder::ToggleFilterBarVisibility

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 34 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::ToggleFilterBarVisibility()
```

AST · строки 34–34

```
34 Вызывает SetFilterBarVisible(!IsFilterBarVisible())
```

<a id="sym-1088159"></a>

## UE::Sequencer::FFilterAreaCommandBinder::SetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 37 · prototype

```
void UE::Sequencer::FFilterAreaCommandBinder::SetPreserveFiltersOnUnlink(bool bValue)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088144)

Комментарий исходника

```
Sets whether the linked filter state is copied into the unlinked filter bar state when switching into unlinked filter state.
```

<a id="sym-1088160"></a>

## UE::Sequencer::FFilterAreaCommandBinder::GetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 39 · prototype

```
bool UE::Sequencer::FFilterAreaCommandBinder::GetPreserveFiltersOnUnlink() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088145)

Комментарий исходника

```
@return Whether the linked filter state is copied into the unlinked filter bar state when switching into unlinked filter state.
```

<a id="sym-1088161"></a>

## UE::Sequencer::FFilterAreaCommandBinder::TogglePreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 41 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::TogglePreserveFiltersOnUnlink()
```

AST · строки 41–41

```
41 Вызывает SetPreserveFiltersOnUnlink(!GetPreserveFiltersOnUnlink())
```

<a id="sym-1088162"></a>

## UE::Sequencer::FFilterAreaCommandBinder::GetFilterAreaCommandList

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 44 · function

```
const TSharedRef<FUICommandList> & UE::Sequencer::FFilterAreaCommandBinder::GetFilterAreaCommandList() const
```

Границы Ctags · строки 44–44

```
44 Возвращает RootCommandList
```

<a id="sym-1088163"></a>

## UE::Sequencer::FFilterAreaCommandBinder::BindCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 61 · prototype

```
void UE::Sequencer::FFilterAreaCommandBinder::BindCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088146)

<a id="sym-1088164"></a>

## UE::Sequencer::FFilterAreaCommandBinder::UnbindCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 62 · prototype

```
void UE::Sequencer::FFilterAreaCommandBinder::UnbindCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088152)

<a id="sym-1088165"></a>

## UE::Sequencer::FFilterAreaCommandBinder::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 65 · function

```
void UE::Sequencer::FFilterAreaCommandBinder::OnFilterModeChanged()
```

Передаёт управление RebindActiveFilterBarCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает RebindActiveFilterBarCommands()
```

<a id="sym-1088166"></a>

## UE::Sequencer::FFilterAreaCommandBinder::RebindActiveFilterBarCommands

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterAreaCommandBinder.h, строка 67 · prototype

```
void UE::Sequencer::FFilterAreaCommandBinder::RebindActiveFilterBarCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088153)

Комментарий исходника

```
Rebinds the actions mapped in ActiveFilterBarCommandList to the active filter bar.
```

<a id="sym-1088167"></a>

## UE::Sequencer::ConfigDetail::ApplyConfig

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.cpp, строка 12 · function

```
void UE::Sequencer::ConfigDetail::ApplyConfig(FName InFilterAreaConfigId,const TWeakPtr<FSequencer> & InWeakSequencer,const TSharedRef<ILinkedFilterViewModel> & InLinkedFilterViewModel)
```

AST · строки 12–23

```
16 Объявляет — const TSharedPtr<FSequencer> Sequencer = InWeakSequencer.Pin();
17 Объявляет — USequencerSettings* Settings = Sequencer ? Sequencer->GetSequencerSettings() : nullptr;
18 Объявляет — FSequencerFilterAreaConfig* Config = Settings ? Settings->FindTrackFilterArea(InFilterAreaConfigId) : nullptr;
19 Если (Config)
21   Вызывает InLinkedFilterViewModel->SetFilterMode(Config->IsLinkedFiltering() ? ELinkedFilterMode::Linked : ELinkedFilterMode::Instanced)
```

<a id="sym-1088168"></a>

## UE::Sequencer::FFilterModeConfigManager::FFilterModeConfigManager

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.cpp, строка 26 · function

```
UE::Sequencer::FFilterModeConfigManager::FFilterModeConfigManager(FName InFilterAreaConfigId,TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<ILinkedFilterViewModel> & InLinkedFilterViewModel)
```

AST · строки 26–35

```
29 Инициализирует — : FilterAreaConfigId(InFilterAreaConfigId) , WeakSequencer(MoveTemp(InWeakSequencer)) , LinkingModel(InLinkedFilterViewModel)
33 Вызывает ConfigDetail::ApplyConfig(FilterAreaConfigId, WeakSequencer, LinkingModel)
34 Вызывает LinkingModel->OnFilterModeChanged().AddRaw(this, &FFilterModeConfigManager::OnFilterModeChanged)
```

<a id="sym-1088169"></a>

## UE::Sequencer::FFilterModeConfigManager::~FFilterModeConfigManager

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.cpp, строка 37 · function

```
UE::Sequencer::FFilterModeConfigManager::~FFilterModeConfigManager()
```

AST · строки 37–40

```
39 Вызывает LinkingModel->OnFilterModeChanged().RemoveAll(this)
```

<a id="sym-1088170"></a>

## UE::Sequencer::FFilterModeConfigManager::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.cpp, строка 42 · function

```
void UE::Sequencer::FFilterModeConfigManager::OnFilterModeChanged() const
```

AST · строки 42–55

```
44 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
45 Объявляет — USequencerSettings* Settings = Sequencer ? Sequencer->GetSequencerSettings() : nullptr;
46 Если (!Settings)
48   Завершает вызов без значения
51 Объявляет — constexpr bool bSaveConfig = false;
52 Объявляет — FSequencerFilterAreaConfig& Config = Settings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig);
53 Вызывает Config.SetIsLinkedFiltering(LinkingModel->GetFilterMode() == ELinkedFilterMode::Linked)
54 Вызывает Settings->SaveConfig()
```

<a id="sym-1088171"></a>

## UE::Sequencer::FFilterModeConfigManager::FFilterModeConfigManager

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.h, строка 19 · prototype

```
UE::Sequencer::FFilterModeConfigManager::FFilterModeConfigManager(FName InFilterAreaConfigId,TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<ILinkedFilterViewModel> & InLinkedFilterViewModel)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088168)

<a id="sym-1088172"></a>

## UE::Sequencer::FFilterModeConfigManager::~FFilterModeConfigManager

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.h, строка 22 · prototype

```
UE::Sequencer::FFilterModeConfigManager::~FFilterModeConfigManager()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088169)

<a id="sym-1088173"></a>

## UE::Sequencer::FFilterModeConfigManager::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Features/FilterModeConfigManager.h, строка 35 · prototype

```
void UE::Sequencer::FFilterModeConfigManager::OnFilterModeChanged() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088170)

Комментарий исходника

```
Saves the filter mode to config.
```

<a id="sym-1088174"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::FLinkedFilterStatePreserver

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.cpp, строка 11 · function

```
UE::Sequencer::FLinkedFilterStatePreserver::FLinkedFilterStatePreserver(const TSharedRef<FLinkedFilterViewModel> & LinkingModel,FName FilterAreaConfigId,const TWeakPtr<FSequencer> & WeakSequencer)
```

AST · строки 11–21

```
16 Инициализирует — : LinkingModel(LinkingModel) , FilterAreaConfigId(FilterAreaConfigId) , WeakSequencer(WeakSequencer)
20 Вызывает LinkingModel->OnFilterModeChanged().AddRaw(this, &FLinkedFilterStatePreserver::OnFilterModeChanged)
```

<a id="sym-1088175"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::~FLinkedFilterStatePreserver

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.cpp, строка 23 · function

```
UE::Sequencer::FLinkedFilterStatePreserver::~FLinkedFilterStatePreserver()
```

AST · строки 23–26

```
25 Вызывает LinkingModel->OnFilterModeChanged().RemoveAll(this)
```

<a id="sym-1088176"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.cpp, строка 28 · function

```
void UE::Sequencer::FLinkedFilterStatePreserver::OnFilterModeChanged()
```

AST · строки 28–45

```
30 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
31 Объявляет — USequencerSettings* Settings = Sequencer ? Sequencer->GetSequencerSettings() : nullptr;
32 Если (!Settings)
34   Завершает вызов без значения
37 Объявляет — FSequencerFilterAreaConfig& Config = Settings->FindOrAddTrackFilterArea(FilterAreaConfigId);
38 Объявляет — const bool bShouldCopyLinkedToUnlinked = LinkingModel->GetFilterMode() == ELinkedFilterMode::Instanced && Config.GetPreserveFiltersOnUnlink();
39 Если (bShouldCopyLinkedToUnlinked)
41   Объявляет — const TSharedRef<FSequencerFilterBar> Source = LinkingModel->GetLinkedFilterBarImpl();
42   Объявляет — const TSharedRef<FSequencerFilterBar> Target = LinkingModel->GetInstancedFilterBarImpl();
43   Вызывает Target->CopyFiltersFrom(*Source)
```

<a id="sym-1088177"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::FLinkedFilterStatePreserver

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.h, строка 19 · prototype

```
UE::Sequencer::FLinkedFilterStatePreserver::FLinkedFilterStatePreserver(const TSharedRef<FLinkedFilterViewModel> & InLinkingModel,FName InFilterAreaConfigId,const TWeakPtr<FSequencer> & InWeakSequencer)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088174)

<a id="sym-1088178"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::~FLinkedFilterStatePreserver

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.h, строка 22 · prototype

```
UE::Sequencer::FLinkedFilterStatePreserver::~FLinkedFilterStatePreserver()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088175)

<a id="sym-1088179"></a>

## UE::Sequencer::FLinkedFilterStatePreserver::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Features/LinkedFilterStatePreserver.h, строка 34 · prototype

```
void UE::Sequencer::FLinkedFilterStatePreserver::OnFilterModeChanged()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088176)

<a id="sym-1088180"></a>

## UE::Sequencer::FFilterAreaManager::FFilterAreaManager

Source/Editor/Sequencer/Private/Filters/Linking/FilterAreaManager.cpp, строка 10 · function

```
UE::Sequencer::FFilterAreaManager::FFilterAreaManager(FName InFilterAreaConfigId,const TWeakPtr<FSequencer> & InWeakSequencer,const TSharedRef<FLinkedFilterViewModel> & InFilterModel)
```

AST · строки 10–21

```
15 Инициализирует — : FilterModel(InFilterModel) , CommandBinder(InFilterAreaConfigId, InWeakSequencer, FilterModel) , LinkedToUnlinkedCopier(FilterModel, InFilterAreaConfigId, InWeakSequencer) , FilterModeConfigManager(InFilterAreaConfigId, InWeakSequencer, FilterModel)
20 Вызывает FilterModel->GetInstancedFilterBar()->RequestFilterUpdate()
```

<a id="sym-1088181"></a>

## UE::Sequencer::FFilterAreaManager::FFilterAreaManager

Source/Editor/Sequencer/Private/Filters/Linking/FilterAreaManager.h, строка 27 · prototype

```
UE::Sequencer::FFilterAreaManager::FFilterAreaManager(FName InFilterAreaConfigId,const TWeakPtr<FSequencer> & InWeakSequencer,const TSharedRef<FLinkedFilterViewModel> & InFilterModel)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088180)

<a id="sym-1088182"></a>

## UE::Sequencer::FFilterAreaManager::GetFilterModel

Source/Editor/Sequencer/Private/Filters/Linking/FilterAreaManager.h, строка 33 · function

```
const TSharedRef<FLinkedFilterViewModel> & UE::Sequencer::FFilterAreaManager::GetFilterModel() const
```

Границы Ctags · строки 33–33

```
33 Возвращает FilterModel
```

<a id="sym-1088183"></a>

## UE::Sequencer::FFilterAreaManager::GetFilterAreaCommandList

Source/Editor/Sequencer/Private/Filters/Linking/FilterAreaManager.h, строка 39 · function

```
const TSharedRef<FUICommandList> & UE::Sequencer::FFilterAreaManager::GetFilterAreaCommandList() const
```

Возвращает результат CommandBinder.GetFilterAreaCommandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–39

```
39 Возвращает CommandBinder.GetFilterAreaCommandList()
```

<a id="sym-1088184"></a>

## UE::Sequencer::ILinkedFilterFactoryViewModel::MakeFilteringModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterFactoryViewModel.h, строка 25 · prototype

```
TSharedRef<ILinkedFilterViewModel> UE::Sequencer::ILinkedFilterFactoryViewModel::MakeFilteringModel(const FMakeLinkedFilterViewModelArgs & InArgs)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088185"></a>

## UE::Sequencer::ILinkedFilterFactoryViewModel::~ILinkedFilterFactoryViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterFactoryViewModel.h, строка 27 · prototype

```
UE::Sequencer::ILinkedFilterFactoryViewModel::~ILinkedFilterFactoryViewModel()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1088186"></a>

## UE::Sequencer::ILinkedFilterViewModel::IsFilteredOut

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.cpp, строка 10 · function

```
bool UE::Sequencer::ILinkedFilterViewModel::IsFilteredOut(const TViewModelPtr<IOutlinerExtension> & InItem) const
```

AST · строки 10–13

```
12 Возвращает GetActiveFilterBar()->GetFilterData().IsFilteredOut(InItem)
```

<a id="sym-1088187"></a>

## UE::Sequencer::ILinkedFilterViewModel::SetFilterMode

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 36 · prototype

```
void UE::Sequencer::ILinkedFilterViewModel::SetFilterMode(ELinkedFilterMode InNewMode)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088188"></a>

## UE::Sequencer::ILinkedFilterViewModel::GetFilterMode

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 38 · prototype

```
ELinkedFilterMode UE::Sequencer::ILinkedFilterViewModel::GetFilterMode() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088189"></a>

## UE::Sequencer::ILinkedFilterViewModel::IsFilteredOut

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 41 · prototype

```
bool UE::Sequencer::ILinkedFilterViewModel::IsFilteredOut(const TViewModelPtr<IOutlinerExtension> & InItem) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088186)

Комментарий исходника

```
@return Whether InItem is filtered out by the active filter bar.
```

<a id="sym-1088190"></a>

## UE::Sequencer::ILinkedFilterViewModel::GetActiveFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 44 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::ILinkedFilterViewModel::GetActiveFilterBar() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088191"></a>

## UE::Sequencer::ILinkedFilterViewModel::GetLinkedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 46 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::ILinkedFilterViewModel::GetLinkedFilterBar() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088192"></a>

## UE::Sequencer::ILinkedFilterViewModel::GetInstancedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 48 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::ILinkedFilterViewModel::GetInstancedFilterBar() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088193"></a>

## UE::Sequencer::ILinkedFilterViewModel::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 51 · prototype

```
FSimpleMulticastDelegate & UE::Sequencer::ILinkedFilterViewModel::OnFilterModeChanged()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088194"></a>

## UE::Sequencer::ILinkedFilterViewModel::OnFilteredItemsChanged

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 54 · prototype

```
FSimpleMulticastDelegate & UE::Sequencer::ILinkedFilterViewModel::OnFilteredItemsChanged()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1088195"></a>

## UE::Sequencer::ILinkedFilterViewModel::~ILinkedFilterViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/ILinkedFilterViewModel.h, строка 56 · prototype

```
UE::Sequencer::ILinkedFilterViewModel::~ILinkedFilterViewModel()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1088196"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::FLinkedFilterFactoryViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.cpp, строка 11 · function

```
UE::Sequencer::FLinkedFilterFactoryViewModel::FLinkedFilterFactoryViewModel(FSequencer & InSequencer UE_LIFETIMEBOUND,const TSharedRef<FSequencerFilterBar> & InSharedFilterBar,const TSharedRef<FFilterEvaluator> InFilterEvaluator)
```

Границы Ctags · строки 11–19

```
19 Пустое тело функции.
```

<a id="sym-1088197"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.cpp, строка 21 · function

```
int32 UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount() const
```

AST · строки 21–27

```
23 Возвращает Algo::CountIf(FeatureUsers, [](const TWeakPtr<FLinkedFilterViewModel>& ViewModel) { return ViewModel.IsValid(); })
```

<a id="sym-1088198"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount::__anon86da7f680102

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.cpp, строка 24 · function

```
UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount::__anon86da7f680102(const TWeakPtr<FLinkedFilterViewModel>& ViewModel)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Возвращает ViewModel.IsValid()
```

<a id="sym-1088199"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModelImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.cpp, строка 29 · function

```
TSharedRef<FLinkedFilterViewModel> UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModelImpl(const FMakeLinkedFilterViewModelArgs & InArgs)
```

AST · строки 29–37

```
31 Объявляет — FFilterBarInitArgs InstancedFilterBarArgs(Sequencer, InArgs.ConfigSubIdentifier, InArgs.UnlinkedFilterFlags);
32 Записывает в InstancedFilterBarArgs.FilterAreaConfigId значение InArgs.FilterAreaConfigId
33 Объявляет — const TSharedRef<FSequencerFilterBar> InstancedFilterBar = FSequencerFilterBar::Make(InstancedFilterBarArgs);
34 Объявляет — const TSharedRef<FLinkedFilterViewModel> ViewModel = MakeShared<FLinkedFilterViewModel>(SharedFilterBar, InstancedFilterBar, FilterEvaluator);
35 Вызывает FeatureUsers.Emplace(ViewModel.ToWeakPtr())
36 Возвращает ViewModel
```

<a id="sym-1088200"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.cpp, строка 39 · function

```
TSharedRef<ILinkedFilterViewModel> UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModel(const FMakeLinkedFilterViewModelArgs & InArgs)
```

Возвращает результат MakeFilteringModelImpl с аргументами InArgs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает MakeFilteringModelImpl(InArgs)
```

<a id="sym-1088201"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::FLinkedFilterFactoryViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.h, строка 22 · prototype

```
UE::Sequencer::FLinkedFilterFactoryViewModel::FLinkedFilterFactoryViewModel(FSequencer & InSequencer UE_LIFETIMEBOUND,const TSharedRef<FSequencerFilterBar> & InSharedFilterBar,const TSharedRef<FFilterEvaluator> InFilterEvaluator)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088196)

<a id="sym-1088202"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.h, строка 34 · prototype

```
int32 UE::Sequencer::FLinkedFilterFactoryViewModel::GetFilterFeatureUseCount() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088197)

Комментарий исходника

```
@return The number of features using the linked filtering feature.

@note This is determined by looking at the number of valid TWeakPtr<FLinkedFilterViewModel>. 
It is assumed that if a pointer is valid, the system that created it is still using it.
```

<a id="sym-1088203"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModelImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.h, строка 37 · prototype

```
TSharedRef<FLinkedFilterViewModel> UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModelImpl(const FMakeLinkedFilterViewModelArgs & InArgs)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088199)

Комментарий исходника

```
@return View model that manages linked and instanced filter state for your UI.
```

<a id="sym-1088204"></a>

## UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterFactoryViewModel.h, строка 40 · prototype

```
TSharedRef<ILinkedFilterViewModel> UE::Sequencer::FLinkedFilterFactoryViewModel::MakeFilteringModel(const FMakeLinkedFilterViewModelArgs & InArgs)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088200)

Комментарий исходника

```
~ Begin ILinkedFilterFactoryViewModel
```

<a id="sym-1088205"></a>

## UE::Sequencer::FLinkedFilterViewModel::FLinkedFilterViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 10 · function

```
UE::Sequencer::FLinkedFilterViewModel::FLinkedFilterViewModel(const TSharedRef<FSequencerFilterBar> & InSharedFilterBar,const TSharedRef<FSequencerFilterBar> & InInstancedFilterBar,const TSharedRef<FFilterEvaluator> InFilterEvaluator)
```

AST · строки 10–21

```
15 Инициализирует — : LinkedFilterBar(InSharedFilterBar) , InstancedFilterBar(InInstancedFilterBar) , FilterEvaluator(InFilterEvaluator) , ActiveFilterBarUsage(GetActiveFilterBarImpl(), FilterEvaluator)
20 Вызывает FilterEvaluator->OnFilterBarFiltered().AddRaw(this, &FLinkedFilterViewModel::OnFilterBarFiltered)
```

<a id="sym-1088206"></a>

## UE::Sequencer::FLinkedFilterViewModel::~FLinkedFilterViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 23 · function

```
UE::Sequencer::FLinkedFilterViewModel::~FLinkedFilterViewModel()
```

AST · строки 23–26

```
25 Вызывает FilterEvaluator->OnFilterBarFiltered().RemoveAll(this)
```

<a id="sym-1088207"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 28 · function

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBarImpl() const
```

AST · строки 28–37

```
30 Операция — static_assert(static_cast<int32>(ELinkedFilterMode::Count) == 2, "Update this switch");
31 Выбор ветви — switch (FilterMode)
33   Ветка ELinkedFilterMode::Linked
33     Возвращает LinkedFilterBar
34   Ветка ELinkedFilterMode::Instanced
34     Возвращает InstancedFilterBar
35   Ветка default
35     Вызывает checkNoEntry()
35     Возвращает LinkedFilterBar
```

<a id="sym-1088208"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 39 · function

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBarImpl() const
```

AST · строки 39–42

```
41 Возвращает LinkedFilterBar
```

<a id="sym-1088209"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 44 · function

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBarImpl() const
```

AST · строки 44–47

```
46 Возвращает InstancedFilterBar
```

<a id="sym-1088210"></a>

## UE::Sequencer::FLinkedFilterViewModel::SetFilterMode

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 49 · function

```
void UE::Sequencer::FLinkedFilterViewModel::SetFilterMode(ELinkedFilterMode InNewMode)
```

AST · строки 49–60

```
51 Если (InNewMode != FilterMode)
53   Записывает в FilterMode значение InNewMode
55   Объявляет — const TSharedRef<FSequencerFilterBar> NewActiveFilterBar = GetActiveFilterBarImpl();
56   Записывает в ActiveFilterBarUsage значение FScopedFilterBarUsage(NewActiveFilterBar, FilterEvaluator)
57   Вызывает OnFilterModeChangedDelegate.Broadcast()
58   Вызывает OnFilteredItemsChangedDelegate.Broadcast()
```

<a id="sym-1088211"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 62 · function

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBar() const
```

Возвращает результат GetActiveFilterBarImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GetActiveFilterBarImpl()
```

<a id="sym-1088212"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 67 · function

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBar() const
```

AST · строки 67–70

```
69 Возвращает LinkedFilterBar
```

<a id="sym-1088213"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 72 · function

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBar() const
```

AST · строки 72–75

```
74 Возвращает InstancedFilterBar
```

<a id="sym-1088214"></a>

## UE::Sequencer::FLinkedFilterViewModel::OnFilterBarFiltered

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.cpp, строка 77 · function

```
void UE::Sequencer::FLinkedFilterViewModel::OnFilterBarFiltered(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

AST · строки 77–83

```
79 Если (InFilterBar == GetActiveFilterBarImpl())
81   Вызывает OnFilteredItemsChangedDelegate.Broadcast()
```

<a id="sym-1088215"></a>

## UE::Sequencer::FLinkedFilterViewModel::FLinkedFilterViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 20 · prototype

```
UE::Sequencer::FLinkedFilterViewModel::FLinkedFilterViewModel(const TSharedRef<FSequencerFilterBar> & InSharedFilterBar,const TSharedRef<FSequencerFilterBar> & InInstancedFilterBar,const TSharedRef<FFilterEvaluator> InFilterEvaluator)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088205)

<a id="sym-1088216"></a>

## UE::Sequencer::FLinkedFilterViewModel::~FLinkedFilterViewModel

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 25 · prototype

```
UE::Sequencer::FLinkedFilterViewModel::~FLinkedFilterViewModel()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088206)

<a id="sym-1088217"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 27 · prototype

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBarImpl() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088207)

<a id="sym-1088218"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 28 · prototype

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBarImpl() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088208)

<a id="sym-1088219"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBarImpl

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 29 · prototype

```
TSharedRef<FSequencerFilterBar> UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBarImpl() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088209)

<a id="sym-1088220"></a>

## UE::Sequencer::FLinkedFilterViewModel::SetFilterMode

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 32 · prototype

```
void UE::Sequencer::FLinkedFilterViewModel::SetFilterMode(ELinkedFilterMode InNewMode)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088210)

Комментарий исходника

```
~ Begin ILinkedFilterViewModel
```

<a id="sym-1088221"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetFilterMode

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 33 · function

```
ELinkedFilterMode UE::Sequencer::FLinkedFilterViewModel::GetFilterMode() const
```

AST · строки 33–33

```
33 Возвращает FilterMode
```

<a id="sym-1088222"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 34 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetActiveFilterBar() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088211)

<a id="sym-1088223"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 35 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetLinkedFilterBar() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088212)

<a id="sym-1088224"></a>

## UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBar

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 36 · prototype

```
TSharedRef<ISequencerTrackFilters> UE::Sequencer::FLinkedFilterViewModel::GetInstancedFilterBar() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088213)

<a id="sym-1088225"></a>

## UE::Sequencer::FLinkedFilterViewModel::OnFilterModeChanged

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 37 · function

```
FSimpleMulticastDelegate & UE::Sequencer::FLinkedFilterViewModel::OnFilterModeChanged()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnFilterModeChangedDelegate
```

<a id="sym-1088226"></a>

## UE::Sequencer::FLinkedFilterViewModel::OnFilteredItemsChanged

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 38 · function

```
FSimpleMulticastDelegate & UE::Sequencer::FLinkedFilterViewModel::OnFilteredItemsChanged()
```

Границы Ctags · строки 38–38

```
38 Возвращает OnFilteredItemsChangedDelegate
```

<a id="sym-1088227"></a>

## UE::Sequencer::FLinkedFilterViewModel::OnFilterBarFiltered

Source/Editor/Sequencer/Private/Filters/Linking/Mode/LinkedFilterViewModel.h, строка 61 · prototype

```
void UE::Sequencer::FLinkedFilterViewModel::OnFilterBarFiltered(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088214)

<a id="sym-1088228"></a>

## UE::Sequencer::FMakeLinkedFilterViewModelArgs::FMakeLinkedFilterViewModelArgs

Source/Editor/Sequencer/Private/Filters/Linking/Mode/MakeLinkedFilterViewModelArgs.h, строка 39 · function

```
UE::Sequencer::FMakeLinkedFilterViewModelArgs::FMakeLinkedFilterViewModelArgs(FString InConfigSubIdentifier,EFilterFlags InFilterFlags=EFilterFlags::None)
```

AST · строки 39–42

```
40 Инициализирует — : ConfigSubIdentifier(MoveTemp(InConfigSubIdentifier)) , UnlinkedFilterFlags(InFilterFlags)
42 Пустое тело функции.
```

<a id="sym-1088229"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContext.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPopulateFilterBarMenu,UToolMenu *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateFilterBarMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1088230"></a>

## USequencerFilterBarContext::Init

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContext.h, строка 19 · function

```
void USequencerFilterBarContext::Init(const TWeakPtr<FSequencerFilterBar> & InFilterBarWeak)
```

Выполняет присваивание WeakFilterBar из InFilterBarWeak. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в WeakFilterBar значение InFilterBarWeak
```

<a id="sym-1088231"></a>

## USequencerFilterBarContext::GetFilterBar

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContext.h, строка 24 · function

```
TSharedPtr<FSequencerFilterBar> USequencerFilterBarContext::GetFilterBar() const
```

AST · строки 24–27

```
26 Возвращает WeakFilterBar.IsValid() ? WeakFilterBar.Pin() : nullptr
```

<a id="sym-1088232"></a>

## FSequencerFilterBarContextMenu::CreateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 14 · function

```
TSharedRef<SWidget> FSequencerFilterBarContextMenu::CreateMenu(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

AST · строки 14–35

```
16 Объявляет — const FName FilterMenuName = TEXT("Sequencer.FilterBarContextMenu");
17 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
19   Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
20   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>()) { Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu); } }))
29 Объявляет — USequencerFilterBarContext* const ContextObject = NewObject<USequencerFilterBarContext>();
30 Вызывает ContextObject->Init(InFilterBar)
31 Записывает в ContextObject->OnPopulateFilterBarMenu значение FOnPopulateFilterBarMenu::CreateRaw(this, &FSequencerFilterBarContextMenu::PopulateMenu)
33 Объявляет — const FToolMenuContext MenuContext(InFilterBar->GetCommandList(), nullptr, ContextObject);
34 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-1088233"></a>

## FSequencerFilterBarContextMenu::CreateMenu::__anone9bf4e0f0102

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 21 · function

```
FSequencerFilterBarContextMenu::CreateMenu::__anone9bf4e0f0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 21–26

```
20 Захват лямбды — [this]
22 Если (USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>())
24   Вызывает Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu)
```

<a id="sym-1088234"></a>

## FSequencerFilterBarContextMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 37 · function

```
void FSequencerFilterBarContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 37–55

```
39 Если (!InMenu)
41   Завершает вызов без значения
44 Объявляет — USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>();
45 Если (!Context)
47   Завершает вызов без значения
50 Записывает в WeakFilterBar значение Context->GetFilterBar()
52 Объявляет — UToolMenu& MenuRef = *InMenu;
54 Вызывает PopulateOptionsSection(MenuRef)
```

<a id="sym-1088235"></a>

## FSequencerFilterBarContextMenu::PopulateOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 57 · function

```
void FSequencerFilterBarContextMenu::PopulateOptionsSection(UToolMenu & InMenu)
```

AST · строки 57–89

```
59 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
60 Если (!FilterBar.IsValid())
62   Завершает вызов без значения
65 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
67 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("Options") , LOCTEXT("OptionsHeading", "Filter Bar Options"));
70 Вызывает Section.AddMenuEntry(TrackFilterCommands.ToggleFilterBarVisibility)
72 Вызывает Section.AddSeparator(NAME_Name)
73 Вызывает Section.AddMenuEntry( TEXT("SaveCurrentFilterSetAsCustomTextFilter"), LOCTEXT("SaveCurrentFilterSetAsCustomTextFilter", "Save Current as New Filter"), LOCTEXT("SaveCurrentFilterSetAsCustomTextFilterTooltip", "Saves the enabled and active set of common filters as a custom text filter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SaveAs")), FUIAction(FExecuteAction::CreateLambda([WeakFilterBar = FilterBar.ToWeakPtr()]() { if (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin()) { UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(FilterBarPin.ToSharedRef()); } })) )
86 Вызывает Section.AddSeparator(NAME_Name)
88 Вызывает PopulateFilterBulkOptionsSection(InMenu)
```

<a id="sym-1088236"></a>

## FSequencerFilterBarContextMenu::PopulateOptionsSection::__anone9bf4e0f0202

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 79 · function

```
FSequencerFilterBarContextMenu::PopulateOptionsSection::__anone9bf4e0f0202()
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [WeakFilterBar = FilterBar.ToWeakPtr()]
80 Если (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin())
82   Вызывает UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(FilterBarPin.ToSharedRef())
```

<a id="sym-1088237"></a>

## FSequencerFilterBarContextMenu::PopulateFilterBulkOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 91 · function

```
void FSequencerFilterBarContextMenu::PopulateFilterBulkOptionsSection(UToolMenu & InMenu)
```

AST · строки 91–123

```
93 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
95 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterBulkOptions") , LOCTEXT("BulkOptionsContextHeading", "Filter Bulk Options"));
98 Вызывает Section.AddMenuEntry(TEXT("ActivateAllFilters"), LOCTEXT("ActivateAllFilters", "Activate All Filters"), LOCTEXT("ActivateAllFiltersTooltip", "Activates all enabled filters."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")), FUIAction(FExecuteAction::CreateRaw(this, &FSequencerFilterBarContextMenu::OnActivateAllFilters, true)))
104 Вызывает Section.AddMenuEntry(TEXT("DeactivateAllFilters"), LOCTEXT("DeactivateAllFilters", "Deactivate All Filters"), LOCTEXT("DeactivateAllFiltersTooltip", "Deactivates all enabled filters."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")), FUIAction(FExecuteAction::CreateRaw(this, &FSequencerFilterBarContextMenu::OnActivateAllFilters, false)))
110 Вызывает Section.AddSeparator(NAME_None)
112 Вызывает Section.AddMenuEntry(TrackFilterCommands.ResetFilters , TrackFilterCommands.ResetFilters->GetLabel() , TrackFilterCommands.ResetFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
117 Вызывает Section.AddSeparator(NAME_None)
119 Вызывает Section.AddMenuEntry(TrackFilterCommands.ToggleMuteFilters , TrackFilterCommands.ToggleMuteFilters->GetLabel() , TrackFilterCommands.ToggleMuteFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Denied")))
```

<a id="sym-1088238"></a>

## FSequencerFilterBarContextMenu::OnActivateAllFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.cpp, строка 125 · function

```
void FSequencerFilterBarContextMenu::OnActivateAllFilters(const bool bInActivate)
```

AST · строки 125–134

```
127 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
128 Если (!FilterBar.IsValid())
130   Завершает вызов без значения
133 Вызывает FilterBar->ActivateAllEnabledFilters(bInActivate, {})
```

<a id="sym-1088239"></a>

## FSequencerFilterBarContextMenu::CreateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.h, строка 14 · prototype

```
TSharedRef<SWidget> FSequencerFilterBarContextMenu::CreateMenu(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088232)

<a id="sym-1088240"></a>

## FSequencerFilterBarContextMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.h, строка 17 · prototype

```
void FSequencerFilterBarContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088234)

<a id="sym-1088241"></a>

## FSequencerFilterBarContextMenu::PopulateOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.h, строка 19 · prototype

```
void FSequencerFilterBarContextMenu::PopulateOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088235)

<a id="sym-1088242"></a>

## FSequencerFilterBarContextMenu::PopulateFilterBulkOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.h, строка 20 · prototype

```
void FSequencerFilterBarContextMenu::PopulateFilterBulkOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088237)

<a id="sym-1088243"></a>

## FSequencerFilterBarContextMenu::OnActivateAllFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterBarContextMenu.h, строка 22 · prototype

```
void FSequencerFilterBarContextMenu::OnActivateAllFilters(const bool bInActivate)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088238)

<a id="sym-1088244"></a>

## USequencerFilterMenuContext::Init

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterMenuContext.h, строка 16 · function

```
void USequencerFilterMenuContext::Init(const TWeakPtr<FSequencerTrackFilter> & InFilter)
```

Выполняет присваивание WeakFilter из InFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в WeakFilter значение InFilter
```

<a id="sym-1088245"></a>

## USequencerFilterMenuContext::GetFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerFilterMenuContext.h, строка 21 · function

```
TSharedPtr<FSequencerTrackFilter> USequencerFilterMenuContext::GetFilter() const
```

Возвращает результат WeakFilter.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает WeakFilter.Pin()
```

<a id="sym-1088246"></a>

## USequencerMenuContext::Init

Source/Editor/Sequencer/Private/Filters/Menus/SequencerMenuContext.h, строка 17 · function

```
void USequencerMenuContext::Init(const TWeakPtr<FSequencer> & InWeakSequencer)
```

Выполняет присваивание WeakSequencer из InWeakSequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в WeakSequencer значение InWeakSequencer
```

<a id="sym-1088247"></a>

## USequencerMenuContext::GetSequencer

Source/Editor/Sequencer/Private/Filters/Menus/SequencerMenuContext.h, строка 22 · function

```
TSharedPtr<FSequencer> USequencerMenuContext::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает WeakSequencer.Pin()
```

<a id="sym-1088248"></a>

## FSequencerTrackFilterContextMenu::CreateMenuWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 16 · function

```
TSharedRef<SWidget> FSequencerTrackFilterContextMenu::CreateMenuWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 16–42

```
18 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
19 Вызывает check(ToolMenus)
21 Объявляет — const FName FilterMenuName = TEXT("Sequencer.TrackFilterContextMenu");
22 Если (!ToolMenus->IsMenuRegistered(FilterMenuName))
24   Объявляет — UToolMenu* const Menu = ToolMenus->RegisterMenu(FilterMenuName);
25   Вызывает Menu->AddDynamicSection(TEXT("PopulateMenu"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (USequencerFilterMenuContext* const Context = InMenu->FindContext<USequencerFilterMenuContext>()) { Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu); } }))
34 Объявляет — const TSharedPtr<FUICommandList> CommandList = InFilter->GetFilterInterface().GetCommandList();
36 Объявляет — USequencerFilterMenuContext* const ContextObject = NewObject<USequencerFilterMenuContext>();
37 Вызывает ContextObject->Init(InFilter)
38 Записывает в ContextObject->OnPopulateFilterBarMenu значение FOnPopulateFilterBarMenu::CreateSP(this, &FSequencerTrackFilterContextMenu::PopulateMenu)
40 Объявляет — const FToolMenuContext MenuContext(CommandList, nullptr, ContextObject);
41 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-1088249"></a>

## FSequencerTrackFilterContextMenu::CreateMenuWidget::__anon330ffb6f0102

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 26 · function

```
FSequencerTrackFilterContextMenu::CreateMenuWidget::__anon330ffb6f0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 26–31

```
25 Захват лямбды — [this]
27 Если (USequencerFilterMenuContext* const Context = InMenu->FindContext<USequencerFilterMenuContext>())
29   Вызывает Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu)
```

<a id="sym-1088250"></a>

## FSequencerTrackFilterContextMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 44 · function

```
void FSequencerTrackFilterContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 44–64

```
46 Если (!InMenu)
48   Завершает вызов без значения
51 Объявляет — USequencerFilterMenuContext* const Context = InMenu->FindContext<USequencerFilterMenuContext>();
52 Если (!Context)
54   Завершает вызов без значения
57 Записывает в WeakFilter значение Context->GetFilter()
59 Объявляет — UToolMenu& MenuRef = *InMenu;
61 Вызывает PopulateFilterOptionsSection(MenuRef)
62 Вызывает PopulateCustomFilterOptionsSection(MenuRef)
63 Вызывает PopulateBulkOptionsSection(MenuRef)
```

<a id="sym-1088251"></a>

## FSequencerTrackFilterContextMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 66 · function

```
void FSequencerTrackFilterContextMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 66–90

```
68 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
69 Если (!Filter.IsValid())
71   Завершает вызов без значения
74 Объявляет — const FText FilterName = GetFilterDisplayName();
76 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterOptions") , LOCTEXT("FilterOptionsContextHeading", "Filter Options"));
79 Вызывает Section.AddMenuEntry(TEXT("ActivateOnlyThisFilter"), FText::Format(LOCTEXT("ActivateOnlyThisFilter", "Activate Only: {0}"), FilterName), LOCTEXT("ActivateOnlyThisFilterTooltip", "Activate only this filter from the list."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterContextMenu::OnActivateWithFilterException)))
85 Вызывает Section.AddMenuEntry(TEXT("DisableFilter"), FText::Format(LOCTEXT("DisableFilter", "Remove: {0}"), FilterName), LOCTEXT("DisableFilterTooltip", "Disable this filter and remove it from the list. It can be added again in the filters menu."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterContextMenu::OnDisableFilter)))
```

<a id="sym-1088252"></a>

## FSequencerTrackFilterContextMenu::PopulateCustomFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 92 · function

```
void FSequencerTrackFilterContextMenu::PopulateCustomFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 92–115

```
94 Объявляет — const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FSequencerTrackFilter_CustomText>(GetFilter());
96 Если (!CustomTextFilter.IsValid() || !CustomTextFilter->IsCustomTextFilter())
98   Завершает вызов без значения
101 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("CustomFilterOptions") , LOCTEXT("CustomFilterOptionsContextHeading", "Custom Filter Options"));
104 Вызывает Section.AddMenuEntry(TEXT("EditCustomTextFilter"), FText::Format(LOCTEXT("EditCustomTextFilter", "Edit: {0}"), CustomTextFilter->GetDisplayName()), LOCTEXT("EditCustomTextFilterTooltip", "Edit this custom text filter saved to config."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Edit")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterContextMenu::OnEditFilter)))
110 Вызывает Section.AddMenuEntry(TEXT("DeleteCustomTextFilter"), FText::Format(LOCTEXT("DeleteCustomTextFilter", "Delete: {0}"), CustomTextFilter->GetDisplayName()), LOCTEXT("DeleteCustomTextFilterTooltip", "Delete this custom text filter from config.\n\nCAUTION: This cannot be undone!"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Delete")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterContextMenu::OnDeleteFilter)))
```

<a id="sym-1088253"></a>

## FSequencerTrackFilterContextMenu::PopulateBulkOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 117 · function

```
void FSequencerTrackFilterContextMenu::PopulateBulkOptionsSection(UToolMenu & InMenu)
```

AST · строки 117–149

```
119 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
121 Объявляет — const FText FilterName = GetFilterDisplayName();
123 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterBulkOptions") , LOCTEXT("BulkOptionsContextHeading", "Filter Bulk Options"));
126 Вызывает Section.AddMenuEntry(TrackFilterCommands.ActivateAllFilters , TrackFilterCommands.ActivateAllFilters->GetLabel() , TrackFilterCommands.ActivateAllFilters->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")))
131 Вызывает Section.AddMenuEntry(TrackFilterCommands.DeactivateAllFilters , TrackFilterCommands.DeactivateAllFilters->GetLabel() , TrackFilterCommands.DeactivateAllFilters->GetDescription() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Minus")))
136 Вызывает Section.AddSeparator(NAME_None)
138 Вызывает Section.AddMenuEntry(TrackFilterCommands.ResetFilters , TrackFilterCommands.ResetFilters->GetLabel() , TrackFilterCommands.ResetFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
143 Вызывает Section.AddSeparator(NAME_None)
145 Вызывает Section.AddMenuEntry(TrackFilterCommands.ToggleMuteFilters , TrackFilterCommands.ToggleMuteFilters->GetLabel() , TrackFilterCommands.ToggleMuteFilters->GetDescription() , FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Denied")))
```

<a id="sym-1088254"></a>

## FSequencerTrackFilterContextMenu::GetFilterDisplayName

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 151 · function

```
FText FSequencerTrackFilterContextMenu::GetFilterDisplayName() const
```

AST · строки 151–160

```
153 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
154 Если (!Filter.IsValid())
156   Возвращает FText::GetEmpty()
159 Возвращает Filter.IsValid() ? Filter->GetDisplayName() : FText::GetEmpty()
```

<a id="sym-1088255"></a>

## FSequencerTrackFilterContextMenu::OnDisableFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 162 · function

```
void FSequencerTrackFilterContextMenu::OnDisableFilter()
```

AST · строки 162–172

```
164 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
165 Если (!Filter.IsValid())
167   Завершает вызов без значения
170 Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
171 Вызывает Filter->GetFilterInterface().SetFilterEnabledByDisplayName(FilterName, false)
```

<a id="sym-1088256"></a>

## FSequencerTrackFilterContextMenu::OnActivateWithFilterException

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 174 · function

```
void FSequencerTrackFilterContextMenu::OnActivateWithFilterException()
```

AST · строки 174–187

```
176 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
177 Если (!Filter.IsValid())
179   Завершает вызов без значения
182 Объявляет — ISequencerTrackFilters& FilterInterface = Filter->GetFilterInterface();
183 Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
185 Вызывает FilterInterface.ActivateAllEnabledFilters(false, { FilterName })
186 Вызывает FilterInterface.SetFilterActiveByDisplayName(FilterName, true)
```

<a id="sym-1088257"></a>

## FSequencerTrackFilterContextMenu::OnActivateAllFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 189 · function

```
void FSequencerTrackFilterContextMenu::OnActivateAllFilters(const bool bInActivate)
```

AST · строки 189–198

```
191 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
192 Если (!Filter.IsValid())
194   Завершает вызов без значения
197 Вызывает Filter->GetFilterInterface().ActivateAllEnabledFilters(bInActivate, {})
```

<a id="sym-1088258"></a>

## FSequencerTrackFilterContextMenu::OnEditFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 200 · function

```
void FSequencerTrackFilterContextMenu::OnEditFilter()
```

AST · строки 200–218

```
202 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
203 Если (!Filter.IsValid() || !Filter->IsCustomTextFilter())
205   Завершает вызов без значения
208 Объявляет — const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FSequencerTrackFilter_CustomText>(Filter);
209 Если (!CustomTextFilter.IsValid())
211   Завершает вызов без значения
214 Объявляет — ISequencerTrackFilters& FilterInterface = Filter->GetFilterInterface();
215 Объявляет — const TSharedRef<ISequencerTrackFilters> FilterBar = StaticCastSharedRef<ISequencerTrackFilters>(FilterInterface.AsShared());
217 Вызывает SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter(FilterBar, CustomTextFilter)
```

<a id="sym-1088259"></a>

## FSequencerTrackFilterContextMenu::OnDeleteFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 220 · function

```
void FSequencerTrackFilterContextMenu::OnDeleteFilter()
```

AST · строки 220–251

```
222 Объявляет — const TSharedPtr<FSequencerTrackFilter> Filter = GetFilter();
223 Если (!Filter.IsValid() || !Filter->IsCustomTextFilter())
225   Завершает вызов без значения
228 Объявляет — const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = StaticCastSharedPtr<FSequencerTrackFilter_CustomText>(Filter);
229 Если (!CustomTextFilter.IsValid())
231   Завершает вызов без значения
234 Объявляет — ISequencerTrackFilters& FilterInterface = Filter->GetFilterInterface();
235 Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
237 Вызывает FilterInterface.SetFilterActiveByDisplayName(FilterName, false)
238 Вызывает FilterInterface.RemoveCustomTextFilter(CustomTextFilter.ToSharedRef(), false)
240 Если (USequencerSettings* const SequencerSettings = FilterInterface.GetSequencer().GetSequencerSettings())
242   Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterInterface.GetIdentifier(), false);
244   Если (!Config.RemoveCustomTextFilter(FilterName))
246     Завершает вызов без значения
249   Вызывает SequencerSettings->SaveConfig()
```

<a id="sym-1088260"></a>

## FSequencerTrackFilterContextMenu::GetFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.cpp, строка 253 · function

```
const TSharedPtr<FSequencerTrackFilter> FSequencerTrackFilterContextMenu::GetFilter() const
```

AST · строки 253–256

```
255 Возвращает WeakFilter.IsValid() ? WeakFilter.Pin() : nullptr
```

<a id="sym-1088261"></a>

## FSequencerTrackFilterContextMenu::CreateMenuWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 14 · prototype

```
TSharedRef<SWidget> FSequencerTrackFilterContextMenu::CreateMenuWidget(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088248)

<a id="sym-1088262"></a>

## FSequencerTrackFilterContextMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 17 · prototype

```
void FSequencerTrackFilterContextMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088250)

<a id="sym-1088263"></a>

## FSequencerTrackFilterContextMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 19 · prototype

```
void FSequencerTrackFilterContextMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088251)

<a id="sym-1088264"></a>

## FSequencerTrackFilterContextMenu::PopulateCustomFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 20 · prototype

```
void FSequencerTrackFilterContextMenu::PopulateCustomFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088252)

<a id="sym-1088265"></a>

## FSequencerTrackFilterContextMenu::PopulateBulkOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 21 · prototype

```
void FSequencerTrackFilterContextMenu::PopulateBulkOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088253)

<a id="sym-1088266"></a>

## FSequencerTrackFilterContextMenu::GetFilterDisplayName

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 23 · prototype

```
FText FSequencerTrackFilterContextMenu::GetFilterDisplayName() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088254)

<a id="sym-1088267"></a>

## FSequencerTrackFilterContextMenu::OnDisableFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 25 · prototype

```
void FSequencerTrackFilterContextMenu::OnDisableFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088255)

<a id="sym-1088268"></a>

## FSequencerTrackFilterContextMenu::OnActivateWithFilterException

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 27 · prototype

```
void FSequencerTrackFilterContextMenu::OnActivateWithFilterException()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088256)

<a id="sym-1088269"></a>

## FSequencerTrackFilterContextMenu::OnActivateAllFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 29 · prototype

```
void FSequencerTrackFilterContextMenu::OnActivateAllFilters(const bool bInActivate)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088257)

<a id="sym-1088270"></a>

## FSequencerTrackFilterContextMenu::OnEditFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 31 · prototype

```
void FSequencerTrackFilterContextMenu::OnEditFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088258)

<a id="sym-1088271"></a>

## FSequencerTrackFilterContextMenu::OnDeleteFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 32 · prototype

```
void FSequencerTrackFilterContextMenu::OnDeleteFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088259)

<a id="sym-1088272"></a>

## FSequencerTrackFilterContextMenu::GetFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterContextMenu.h, строка 34 · prototype

```
const TSharedPtr<FSequencerTrackFilter> FSequencerTrackFilterContextMenu::GetFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088260)

<a id="sym-1088273"></a>

## FSequencerTrackFilterMenu::CreateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 23 · function

```
TSharedRef<SWidget> FSequencerTrackFilterMenu::CreateMenu(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

AST · строки 23–45

```
25 Объявляет — const FName FilterMenuName = TEXT("Sequencer.TrackFilterMenu");
26 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
28   Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
29   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение false
30   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* const InMenu) { if (USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>()) { Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu); } }))
39 Объявляет — USequencerFilterBarContext* const ContextObject = NewObject<USequencerFilterBarContext>();
40 Вызывает ContextObject->Init(InFilterBar)
41 Записывает в ContextObject->OnPopulateFilterBarMenu значение FOnPopulateFilterBarMenu::CreateSP(this, &FSequencerTrackFilterMenu::PopulateMenu)
43 Объявляет — const FToolMenuContext MenuContext(InFilterBar->GetCommandList(), nullptr, ContextObject);
44 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, MenuContext)
```

<a id="sym-1088274"></a>

## FSequencerTrackFilterMenu::CreateMenu::__anon6e6195aa0102

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 31 · function

```
FSequencerTrackFilterMenu::CreateMenu::__anon6e6195aa0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 31–36

```
30 Захват лямбды — [this]
32 Если (USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>())
34   Вызывает Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu)
```

<a id="sym-1088275"></a>

## FSequencerTrackFilterMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 47 · function

```
void FSequencerTrackFilterMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 47–68

```
49 Если (!InMenu)
51   Завершает вызов без значения
54 Объявляет — USequencerFilterBarContext* const Context = InMenu->FindContext<USequencerFilterBarContext>();
55 Если (!Context)
57   Завершает вызов без значения
60 Записывает в WeakFilterBar значение Context->GetFilterBar()
62 Объявляет — UToolMenu& Menu = *InMenu;
64 Вызывает PopulateFilterOptionsSection(Menu)
65 Вызывает PopulateCustomsSection(Menu)
66 Вызывает PopulateCommonFilterSections(Menu)
67 Вызывает PopulateOtherFilterSections(Menu)
```

<a id="sym-1088276"></a>

## FSequencerTrackFilterMenu::PopulateCustomsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 70 · function

```
void FSequencerTrackFilterMenu::PopulateCustomsSection(UToolMenu & InMenu)
```

AST · строки 70–87

```
72 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
73 Если (!FilterBar.IsValid())
75   Завершает вызов без значения
78 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("UserCreated"));
80 Вызывает Section.AddSubMenu(TEXT("CustomTextFilters"), LOCTEXT("CustomTextFilters_SubMenuLabel", "Custom Text Filters"), LOCTEXT("CustomTextFilters_SubMenuTooltip", "Custom Text Filters"), FNewToolMenuDelegate::CreateSP(this, &FSequencerTrackFilterMenu::FillCustomTextFiltersMenu), false, FSlateIcon(), false)
```

<a id="sym-1088277"></a>

## FSequencerTrackFilterMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 89 · function

```
void FSequencerTrackFilterMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 89–113

```
91 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
92 Если (!FilterBar.IsValid())
94   Завершает вызов без значения
97 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("FilterOptions"), LOCTEXT("FilterOptionsHeading", "Filters"));
99 Вызывает Section.AddMenuEntry(TEXT("ResetFilters"), LOCTEXT("FilterListResetFilters", "Reset Filters"), LOCTEXT("FilterListResetToolTip", "Resets current filter selection"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::ResetFilters), FCanExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::CanResetFilters) ))
108 Объявляет — const USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
109 Если (SequencerSettings && SequencerSettings->GetUseFilterSubmenusForCategories())
111   Вызывает Section.AddSeparator(NAME_None)
```

<a id="sym-1088278"></a>

## FSequencerTrackFilterMenu::PopulateCommonFilterSections

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 115 · function

```
void FSequencerTrackFilterMenu::PopulateCommonFilterSections(UToolMenu & InMenu)
```

AST · строки 115–158

```
117 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
118 Если (!FilterBar.IsValid())
120   Завершает вызов без значения
123 Объявляет — const USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
124 Если (!SequencerSettings)
126   Завершает вызов без значения
129 Если (SequencerSettings->GetUseFilterSubmenusForCategories())
131   Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("OtherFilters"), LOCTEXT("OtherFiltersHeading", "Other Filters"));
133   Перебор — for (const TSharedRef<FFilterCategory>& Category : FilterBar->GetFilterCategories())
135     Вызывает Section.AddSubMenu(*Category->Title.ToString(), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &FSequencerTrackFilterMenu::FillFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::OnFilterCategoryClicked, Category), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FSequencerTrackFilterMenu::GetFilterCategoryCheckedState, Category) ), EUserInterfaceActionType::ToggleButton, false, FSlateIcon(), false)
150 Иначе
152   Перебор — for (const TSharedRef<FFilterCategory>& Category : FilterBar->GetFilterCategories())
154     Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(*Category->Title.ToString(), Category->Title);
155     Вызывает FillFiltersMenuCategory(Section, Category)
```

<a id="sym-1088279"></a>

## FSequencerTrackFilterMenu::PopulateOtherFilterSections

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 160 · function

```
void FSequencerTrackFilterMenu::PopulateOtherFilterSections(UToolMenu & InMenu)
```

AST · строки 160–203

```
162 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
163 Если (!FilterBar.IsValid())
165   Завершает вызов без значения
168 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("OtherFilters"), LOCTEXT("OtherFiltersHeading", "Other Filters"));
170 Если (FilterBar->IsFilterSupported(FSequencerTrackFilter_Level::StaticName()))
172   Вызывает Section.AddSubMenu(TEXT("LevelFilters"), LOCTEXT("LevelFilters", "Level Filters"), LOCTEXT("LevelFiltersToolTip", "Filter tracks by level"), FNewToolMenuDelegate::CreateSP(this, &FSequencerTrackFilterMenu::FillLevelFilterMenu), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::ToggleAllLevelFilters), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FSequencerTrackFilterMenu::GetAllLevelsCheckState) ), EUserInterfaceActionType::ToggleButton, false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("ClassIcon.LevelInstance")), false)
187 Если (FilterBar->IsFilterSupported(FSequencerTrackFilter_Group::StaticName()))
189   Вызывает Section.AddSubMenu(TEXT("GroupFilters"), LOCTEXT("GroupFilters", "Group Filters"), LOCTEXT("GroupFiltersToolTip", "Filter tracks by group"), FNewToolMenuDelegate::CreateSP(this, &FSequencerTrackFilterMenu::FillGroupFilterMenu), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::ToggleAllGroupFilters), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &FSequencerTrackFilterMenu::GetAllGroupsCheckState) ), EUserInterfaceActionType::ToggleButton, false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.GroupActors")), false)
```

<a id="sym-1088280"></a>

## FSequencerTrackFilterMenu::FillLevelFilterMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 205 · function

```
void FSequencerTrackFilterMenu::FillLevelFilterMenu(UToolMenu * const InMenu)
```

AST · строки 205–240

```
207 Если (!InMenu)
209   Завершает вызов без значения
212 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
213 Если (!FilterBar.IsValid())
215   Завершает вызов без значения
218 Объявляет — FToolMenuSection& LevelsSection = InMenu->FindOrAddSection(TEXT("Levels"), LOCTEXT("LevelFilters", "Level Filters"));
220 Объявляет — const UWorld* const World = FilterBar->GetWorld();
221 Если (!World)
223   Завершает вызов без значения
226 Перебор — for (const ULevel* const Level : World->GetLevels())
228   Объявляет — const FString LevelName = FPackageName::GetShortName(Level->GetPackage()->GetName());
229   Вызывает LevelsSection.AddMenuEntry(*LevelName, FText::FromString(LevelName), FText::FromString(Level->GetPackage()->GetName()), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::OnTrackLevelFilterClicked, LevelName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSequencerTrackFilterMenu::IsLevelFilterActive, LevelName) ), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1088281"></a>

## FSequencerTrackFilterMenu::FillGroupFilterMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 242 · function

```
void FSequencerTrackFilterMenu::FillGroupFilterMenu(UToolMenu * const InMenu)
```

AST · строки 242–294

```
244 Если (!InMenu)
246   Завершает вызов без значения
249 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
250 Если (!FilterBar.IsValid())
252   Завершает вызов без значения
255 Объявляет — const ISequencer& Sequencer = FilterBar->GetSequencer();
257 Объявляет — FToolMenuSection& GroupFilterOptionsSection = InMenu->FindOrAddSection(TEXT("GroupFilterOptions") , FText(), FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
260 Вызывает GroupFilterOptionsSection.AddMenuEntry(TEXT("OpenGroupFilters"), LOCTEXT("OpenGroupFilters", "Open Group Filters..."), LOCTEXT("OpenGroupFiltersToolTip", "Opens the group filter dialog for managing groups"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.GroupActors")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::OpenNodeGroupsManager)))
266 Объявляет — const UMovieSceneSequence* const FocusedMovieSequence = Sequencer.GetRootMovieSceneSequence();
267 Если (!FocusedMovieSequence)
269   Завершает вызов без значения
272 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
273 Если (!FocusedMovieScene)
275   Завершает вызов без значения
278 Объявляет — FToolMenuSection& GroupsSection = InMenu->FindOrAddSection(TEXT("Groups"), LOCTEXT("GroupFilters", "Group Filters"));
280 Перебор — for (UMovieSceneNodeGroup* const NodeGroup : FocusedMovieScene->GetNodeGroups())
282   Объявляет — const FName GroupName = NodeGroup->GetName();
283   Вызывает GroupsSection.AddMenuEntry(GroupName, FText::FromName(GroupName), FText::FromName(GroupName), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::OnNodeGroupFilterClicked, NodeGroup), FCanExecuteAction::CreateLambda([FocusedMovieScene]() { return !FocusedMovieScene->IsReadOnly(); }), FIsActionChecked::CreateLambda([NodeGroup]() { return NodeGroup->GetEnableFilter(); }) ), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1088282"></a>

## FSequencerTrackFilterMenu::FillGroupFilterMenu::__anon6e6195aa0202

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 289 · function

```
FSequencerTrackFilterMenu::FillGroupFilterMenu::__anon6e6195aa0202()
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [FocusedMovieScene]
289 Возвращает !FocusedMovieScene->IsReadOnly()
```

<a id="sym-1088283"></a>

## FSequencerTrackFilterMenu::FillGroupFilterMenu::__anon6e6195aa0302

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 290 · function

```
FSequencerTrackFilterMenu::FillGroupFilterMenu::__anon6e6195aa0302()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [NodeGroup]
290 Возвращает NodeGroup->GetEnableFilter()
```

<a id="sym-1088284"></a>

## FSequencerTrackFilterMenu::FillCustomTextFiltersMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 296 · function

```
void FSequencerTrackFilterMenu::FillCustomTextFiltersMenu(UToolMenu * const InMenu)
```

AST · строки 296–366

```
298 Если (!InMenu)
300   Завершает вызов без значения
303 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
304 Если (!FilterBar.IsValid())
306   Завершает вызов без значения
309 Объявляет — FToolMenuSection& CustomTextOptionsSection = InMenu->FindOrAddSection(TEXT("CustomTextFilterOptions") , LOCTEXT("CustomTextFilterOptions", "Custom Text Filter Options") , FToolMenuInsert(NAME_None, EToolMenuInsertType::First));
313 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("TextExpressionHelp"), LOCTEXT("TextExpressionHelp", "Text Expression Help"), LOCTEXT("TextExpressionHelpToolTip", "Opens the help dialog for the advanced search syntax text expressions"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Help")), FUIAction(FExecuteAction::CreateLambda([WeakFilterBar = FilterBar.ToWeakPtr()] { if (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin()) { UE::Sequencer::OpenDialog_TextExpressionHelp(FilterBarPin.ToSharedRef()); } })) )
326 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("SaveCurrentAsNewTextFilter"), LOCTEXT("SaveCurrentAsNewTextFilter", "Save Current as New Filter"), LOCTEXT("SaveCurrentAsNewTextFilterToolTip", "Saves the enabled and active set of common filters as a custom text filter"), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("LevelEditor.SaveAs")), FUIAction(FExecuteAction::CreateLambda([WeakFilterBar = FilterBar.ToWeakPtr()] { if (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin()) { UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(FilterBarPin.ToSharedRef()); } })) )
339 Вызывает CustomTextOptionsSection.AddMenuEntry(TEXT("CreateNewTextFilter"), LOCTEXT("CreateNewTextFilter", "Create New Filter"), LOCTEXT("CreateNewTextFilterTooltip", "Create a new text filter"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("Icons.PlusCircle")), FUIAction(FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::CreateNewTextFilter)))
345 Объявляет — USequencerSettings* const SequencerSettings = FilterBar->GetSequencer().GetSequencerSettings();
346 Вызывает check(SequencerSettings)
348 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(FilterBar->GetIdentifier(), true);
350 Объявляет — const TArray<FCustomTextFilterData>& CustomTextFilterDatas = Config.GetCustomTextFilters();
351 Если (CustomTextFilterDatas.IsEmpty())
353   Завершает вызов без значения
356 Объявляет — FToolMenuSection& FiltersSection = InMenu->AddSection(TEXT("CustomTextFilters"), LOCTEXT("CustomTextFilters", "Custom Text Filters"));
358 Перебор — for (const FCustomTextFilterData& CustomTextFilterData : CustomTextFilterDatas)
360   Объявляет — const TSharedPtr<SWidget> MenuItem = ConstructCustomMenuItemWidget(CustomTextFilterData.FilterLabel , FSimpleDelegate::CreateSP(this, &FSequencerTrackFilterMenu::OnCustomTextFilterClicked, CustomTextFilterData.FilterLabel) , TAttribute<ECheckBoxState>::CreateSP(this, &FSequencerTrackFilterMenu::GetCustomTextFilerCheckState, CustomTextFilterData.FilterLabel) , FSimpleDelegate::CreateSP(this, &FSequencerTrackFilterMenu::OnEditCustomTextFilterClicked, CustomTextFilterData.FilterLabel));
364   Вызывает FiltersSection.AddEntry(FToolMenuEntry::InitWidget(*CustomTextFilterData.FilterLabel.ToString(), MenuItem.ToSharedRef(), FText::GetEmpty()))
```

<a id="sym-1088285"></a>

## FSequencerTrackFilterMenu::FillCustomTextFiltersMenu::__anon6e6195aa0402

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 318 · function

```
FSequencerTrackFilterMenu::FillCustomTextFiltersMenu::__anon6e6195aa0402
```

Лямбда AST · строки 318–323

```
317 Захват лямбды — [WeakFilterBar = FilterBar.ToWeakPtr()]
319 Если (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin())
321   Вызывает UE::Sequencer::OpenDialog_TextExpressionHelp(FilterBarPin.ToSharedRef())
```

<a id="sym-1088286"></a>

## FSequencerTrackFilterMenu::FillCustomTextFiltersMenu::__anon6e6195aa0502

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 331 · function

```
FSequencerTrackFilterMenu::FillCustomTextFiltersMenu::__anon6e6195aa0502
```

Лямбда AST · строки 331–336

```
330 Захват лямбды — [WeakFilterBar = FilterBar.ToWeakPtr()]
332 Если (const TSharedPtr<FSequencerFilterBar> FilterBarPin = WeakFilterBar.Pin())
334   Вызывает UE::Sequencer::OpenDialog_SaveCurrentFilterSetAsCustomTextFilter(FilterBarPin.ToSharedRef())
```

<a id="sym-1088287"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 368 · function

```
void FSequencerTrackFilterMenu::FillFiltersMenuCategory(FToolMenuSection & InOutSection,const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 368–407

```
370 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
371 Если (!FilterBar.IsValid())
373   Завершает вызов без значения
376 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : FilterBar->GetCommonFilters())
378   Если (Filter->GetCategory() != InMenuCategory)
380     Переходит к следующей итерации — continue;
383   Объявляет — const FText DisplayName = Filter->GetDisplayName();
385   Объявляет — FToolMenuEntry& NewMenuEntry = InOutSection.AddMenuEntry(*DisplayName.ToString(), DisplayName, Filter->GetToolTipText(), Filter->GetIcon(), FUIAction( FExecuteAction::CreateSP(this, &FSequencerTrackFilterMenu::OnFilterClicked, Filter), FCanExecuteAction::CreateLambda([this]() { return WeakFilterBar.IsValid() ? !WeakFilterBar.Pin()->AreFiltersMuted() : false; }), FIsActionChecked::CreateLambda([this, Filter]() { return WeakFilterBar.IsValid() ? WeakFilterBar.Pin()->IsFilterEnabled(Filter) : false; }) ), EUserInterfaceActionType::ToggleButton);
402   Если (const TSharedPtr<FUICommandInfo> ToggleCommand = Filter->GetToggleCommand())
404     Записывает в NewMenuEntry.InputBindingLabel значение ToggleCommand->GetInputText()
```

<a id="sym-1088288"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory::__anon6e6195aa0602

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 392 · function

```
FSequencerTrackFilterMenu::FillFiltersMenuCategory::__anon6e6195aa0602()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [this]
393 Возвращает WeakFilterBar.IsValid() ? !WeakFilterBar.Pin()->AreFiltersMuted() : false
```

<a id="sym-1088289"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory::__anon6e6195aa0702

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 396 · function

```
FSequencerTrackFilterMenu::FillFiltersMenuCategory::__anon6e6195aa0702()
```

Лямбда AST · строки 396–398

```
395 Захват лямбды — [this, Filter]
397 Возвращает WeakFilterBar.IsValid() ? WeakFilterBar.Pin()->IsFilterEnabled(Filter) : false
```

<a id="sym-1088290"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 409 · function

```
void FSequencerTrackFilterMenu::FillFiltersMenuCategory(UToolMenu * const InMenu,const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 409–415

```
411 Если (InMenu)
413   Вызывает FillFiltersMenuCategory(InMenu->AddSection(TEXT("Section")), InMenuCategory)
```

<a id="sym-1088291"></a>

## FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 417 · function

```
TSharedRef<SWidget> FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget(const TAttribute<FText> & InItemText,const FSimpleDelegate & OnItemClicked,const TAttribute<ECheckBoxState> & InIsChecked,const FSimpleDelegate OnEditItemClicked)
```

AST · строки 417–473

```
422 Возвращает SNew(SButton) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), TEXT("Menu.Button")) .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(InItemText) .OnClicked_Lambda([OnItemClicked]() { OnItemClicked.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(12.f, 0.f, 12.f, 0.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), TEXT("Menu.CheckBox")) .OnCheckStateChanged_Lambda([OnItemClicked](const ECheckBoxState InNewState) { OnItemClicked.ExecuteIfBound(); }) .IsChecked(InIsChecked) ] + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FStyleColors::White) .Text(InItemText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ContentPadding(0.f) .OnClicked_Lambda([OnEditItemClicked]() { OnEditItemClicked.ExecuteIfBound(); return FReply::Handled(); }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 12.f)) .Image(FAppStyle::GetBrush(TEXT("Icons.Edit"))) ] ] ]
```

<a id="sym-1088292"></a>

## FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0802

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 428 · function

```
FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0802()
```

Лямбда AST · строки 428–431

```
427 Захват лямбды — [OnItemClicked]
429 Вызывает OnItemClicked.ExecuteIfBound()
430 Возвращает FReply::Handled()
```

<a id="sym-1088293"></a>

## FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0902

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 441 · function

```
FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0902(const ECheckBoxState InNewState)
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — [OnItemClicked]
442 Вызывает OnItemClicked.ExecuteIfBound()
```

<a id="sym-1088294"></a>

## FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0a02

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 462 · function

```
FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget::__anon6e6195aa0a02()
```

Лямбда AST · строки 462–465

```
461 Захват лямбды — [OnEditItemClicked]
463 Вызывает OnEditItemClicked.ExecuteIfBound()
464 Возвращает FReply::Handled()
```

<a id="sym-1088295"></a>

## FSequencerTrackFilterMenu::OnFilterCategoryClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 475 · function

```
void FSequencerTrackFilterMenu::OnFilterCategoryClicked(const TSharedRef<FFilterCategory> InMenuCategory)
```

AST · строки 475–486

```
477 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
478 Если (!FilterBar.IsValid())
480   Завершает вызов без значения
483 Объявляет — const ECheckBoxState CategoryCheckState = GetFilterCategoryCheckedState(InMenuCategory);
484 Объявляет — const bool bIsCategoryEnabled = (CategoryCheckState == ECheckBoxState::Checked);
485 Вызывает FilterBar->ActivateCommonFilters(bIsCategoryEnabled, { InMenuCategory }, {})
```

<a id="sym-1088296"></a>

## FSequencerTrackFilterMenu::GetFilterCategoryCheckedState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 488 · function

```
ECheckBoxState FSequencerTrackFilterMenu::GetFilterCategoryCheckedState(const TSharedRef<FFilterCategory> InMenuCategory) const
```

AST · строки 488–505

```
490 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
491 Если (!FilterBar.IsValid())
493   Возвращает ECheckBoxState::Unchecked
496 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : FilterBar->GetCommonFilters())
498   Если (Filter->GetCategory() == InMenuCategory && !FilterBar->IsFilterEnabled(Filter))
500     Возвращает ECheckBoxState::Unchecked
504 Возвращает ECheckBoxState::Checked
```

<a id="sym-1088297"></a>

## FSequencerTrackFilterMenu::OnFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 507 · function

```
void FSequencerTrackFilterMenu::OnFilterClicked(const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 507–523

```
509 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
510 Если (!FilterBar.IsValid())
512   Завершает вызов без значения
515 Если (FilterBar->IsFilterEnabled(InFilter))
517   Вызывает FilterBar->SetFilterEnabled(InFilter, false, true)
519 Иначе
521   Вызывает FilterBar->SetFilterActive(InFilter, true, true)
```

<a id="sym-1088298"></a>

## FSequencerTrackFilterMenu::OnCustomTextFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 525 · function

```
void FSequencerTrackFilterMenu::OnCustomTextFilterClicked(const FText InFilterLabel)
```

AST · строки 525–549

```
527 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
528 Если (!FilterBar.IsValid())
530   Завершает вызов без значения
533 Объявляет — const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString());
534 Если (!CustomTextFilter.IsValid())
536   Завершает вызов без значения
539 Объявляет — const TSharedRef<FSequencerTrackFilter_CustomText> CustomTextFilterRef = CustomTextFilter.ToSharedRef();
541 Если (FilterBar->IsFilterEnabled(CustomTextFilterRef))
543   Вызывает FilterBar->SetFilterEnabled(CustomTextFilterRef, false, true)
545 Иначе
547   Вызывает FilterBar->SetFilterActive(CustomTextFilterRef, true, true)
```

<a id="sym-1088299"></a>

## FSequencerTrackFilterMenu::GetCustomTextFilerCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 551 · function

```
ECheckBoxState FSequencerTrackFilterMenu::GetCustomTextFilerCheckState(const FText InFilterLabel) const
```

AST · строки 551–565

```
553 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
554 Если (!FilterBar.IsValid())
556   Возвращает ECheckBoxState::Unchecked
559 Если (const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString()))
561   Возвращает FilterBar->IsFilterEnabled(CustomTextFilter.ToSharedRef()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
564 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1088300"></a>

## FSequencerTrackFilterMenu::OnEditCustomTextFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 567 · function

```
void FSequencerTrackFilterMenu::OnEditCustomTextFilterClicked(const FText InFilterLabel)
```

AST · строки 567–579

```
569 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
570 Если (!FilterBar.IsValid())
572   Завершает вызов без значения
575 Если (const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = FilterBar->FindCustomTextFilterByDisplayName(InFilterLabel.ToString()))
577   Вызывает SSequencerCustomTextFilterDialog::CreateWindow_EditCustomTextFilter(FilterBar.ToSharedRef(), CustomTextFilter)
```

<a id="sym-1088301"></a>

## FSequencerTrackFilterMenu::OnTrackLevelFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 581 · function

```
void FSequencerTrackFilterMenu::OnTrackLevelFilterClicked(const FString InLevelName)
```

AST · строки 581–591

```
583 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
584 Если (!FilterBar.IsValid())
586   Завершает вызов без значения
589 Объявляет — const bool bNewActiveState = !FilterBar->IsLevelFilterActive(InLevelName);
590 Вызывает FilterBar->ActivateLevelFilter(InLevelName, bNewActiveState)
```

<a id="sym-1088302"></a>

## FSequencerTrackFilterMenu::ToggleAllLevelFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 593 · function

```
void FSequencerTrackFilterMenu::ToggleAllLevelFilters()
```

AST · строки 593–612

```
595 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
596 Если (!FilterBar.IsValid())
598   Завершает вызов без значения
601 Объявляет — const ECheckBoxState AllState = GetAllLevelsCheckState();
602 Выбор ветви — switch (AllState)
604   Ветка ECheckBoxState::Checked
605     Вызывает FilterBar->EnableAllLevelFilters(false)
606     Выходит из ближайшего цикла или switch — break;
607   Ветка ECheckBoxState::Undetermined
608   Ветка ECheckBoxState::Unchecked
609     Вызывает FilterBar->EnableAllLevelFilters(true)
610     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1088303"></a>

## FSequencerTrackFilterMenu::GetAllLevelsCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 614 · function

```
ECheckBoxState FSequencerTrackFilterMenu::GetAllLevelsCheckState() const
```

AST · строки 614–628

```
616 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
617 Если (!FilterBar.IsValid())
619   Возвращает ECheckBoxState::Unchecked
622 Если (FilterBar->HasAllLevelFiltersActive())
624   Возвращает ECheckBoxState::Unchecked
627 Возвращает FilterBar->HasActiveLevelFilter() ? ECheckBoxState::Undetermined : ECheckBoxState::Checked
```

<a id="sym-1088304"></a>

## FSequencerTrackFilterMenu::OnNodeGroupFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 630 · function

```
void FSequencerTrackFilterMenu::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * const InNodeGroup)
```

AST · строки 630–636

```
632 Если (InNodeGroup)
634   Вызывает InNodeGroup->SetEnableFilter(!InNodeGroup->GetEnableFilter())
```

<a id="sym-1088305"></a>

## FSequencerTrackFilterMenu::ToggleAllGroupFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 638 · function

```
void FSequencerTrackFilterMenu::ToggleAllGroupFilters()
```

AST · строки 638–657

```
640 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
641 Если (!FilterBar.IsValid())
643   Завершает вызов без значения
646 Объявляет — const ECheckBoxState AllState = GetAllGroupsCheckState();
647 Выбор ветви — switch (AllState)
649   Ветка ECheckBoxState::Checked
650     Вызывает FilterBar->EnableAllGroupFilters(false)
651     Выходит из ближайшего цикла или switch — break;
652   Ветка ECheckBoxState::Undetermined
653   Ветка ECheckBoxState::Unchecked
654     Вызывает FilterBar->EnableAllGroupFilters(true)
655     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1088306"></a>

## FSequencerTrackFilterMenu::GetAllGroupsCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 659 · function

```
ECheckBoxState FSequencerTrackFilterMenu::GetAllGroupsCheckState() const
```

AST · строки 659–701

```
661 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
662 Если (!FilterBar.IsValid())
664   Возвращает ECheckBoxState::Unchecked
667 Объявляет — const UMovieSceneSequence* const RootSequence = FilterBar->GetSequencer().GetRootMovieSceneSequence();
668 Если (!RootSequence)
670   Возвращает ECheckBoxState::Unchecked
673 Объявляет — UMovieScene* const FocusedMovieScene = RootSequence->GetMovieScene();
674 Если (!FocusedMovieScene)
676   Возвращает ECheckBoxState::Unchecked
679 Объявляет — int32 ActiveFilterCount = 0;
681 Объявляет — const UMovieSceneNodeGroupCollection& Groups = FocusedMovieScene->GetNodeGroups();
682 Перебор — for (const UMovieSceneNodeGroup* const NodeGroup : Groups)
684   Если (NodeGroup->GetEnableFilter())
686     Операция — ++ActiveFilterCount
690 Если (ActiveFilterCount > 0)
692   Если (ActiveFilterCount == Groups.Num())
694     Возвращает ECheckBoxState::Checked
697   Возвращает ECheckBoxState::Undetermined
700 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1088307"></a>

## FSequencerTrackFilterMenu::CanResetFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 703 · function

```
bool FSequencerTrackFilterMenu::CanResetFilters() const
```

AST · строки 703–717

```
705 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
706 Если (!FilterBar.IsValid())
708   Возвращает false
711 Если (FilterBar->AreFiltersMuted())
713   Возвращает true
716 Возвращает FilterBar->CanResetFilters()
```

<a id="sym-1088308"></a>

## FSequencerTrackFilterMenu::ResetFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 719 · function

```
void FSequencerTrackFilterMenu::ResetFilters()
```

AST · строки 719–728

```
721 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
722 Если (!FilterBar.IsValid())
724   Завершает вызов без значения
727 Вызывает FilterBar->ResetFilters()
```

<a id="sym-1088309"></a>

## FSequencerTrackFilterMenu::IsLevelFilterActive

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 730 · function

```
bool FSequencerTrackFilterMenu::IsLevelFilterActive(const FString InLevelName) const
```

AST · строки 730–739

```
732 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
733 Если (!FilterBar.IsValid())
735   Возвращает false
738 Возвращает FilterBar->IsLevelFilterActive(InLevelName)
```

<a id="sym-1088310"></a>

## FSequencerTrackFilterMenu::OpenNodeGroupsManager

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 741 · function

```
void FSequencerTrackFilterMenu::OpenNodeGroupsManager()
```

AST · строки 741–757

```
743 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
744 Если (!FilterBar.IsValid())
746   Завершает вызов без значения
749 Объявляет — const FSequencer* Sequencer = static_cast<FSequencer*>(&FilterBar->GetSequencer());
750 Объявляет — const TSharedPtr<SSequencer> SequencerWidget = Sequencer->GetUnderlyingSequencerWidget();
751 Если (!SequencerWidget.IsValid())
753   Завершает вызов без значения
756 Вызывает SequencerWidget->OpenNodeGroupsManager()
```

<a id="sym-1088311"></a>

## FSequencerTrackFilterMenu::CreateNewTextFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.cpp, строка 759 · function

```
void FSequencerTrackFilterMenu::CreateNewTextFilter()
```

AST · строки 759–768

```
761 Объявляет — const TSharedPtr<FSequencerFilterBar> FilterBar = WeakFilterBar.Pin();
762 Если (!FilterBar.IsValid())
764   Завершает вызов без значения
767 Вызывает SSequencerCustomTextFilterDialog::CreateWindow_AddCustomTextFilter(FilterBar.ToSharedRef(), FCustomTextFilterData(), nullptr)
```

<a id="sym-1088312"></a>

## FSequencerTrackFilterMenu::CreateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 19 · prototype

```
TSharedRef<SWidget> FSequencerTrackFilterMenu::CreateMenu(const TSharedRef<FSequencerFilterBar> & InFilterBar)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088273)

<a id="sym-1088313"></a>

## FSequencerTrackFilterMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 22 · prototype

```
void FSequencerTrackFilterMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088275)

<a id="sym-1088314"></a>

## FSequencerTrackFilterMenu::PopulateCustomsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 24 · prototype

```
void FSequencerTrackFilterMenu::PopulateCustomsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088276)

<a id="sym-1088315"></a>

## FSequencerTrackFilterMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 25 · prototype

```
void FSequencerTrackFilterMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088277)

<a id="sym-1088316"></a>

## FSequencerTrackFilterMenu::PopulateCommonFilterSections

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 26 · prototype

```
void FSequencerTrackFilterMenu::PopulateCommonFilterSections(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088278)

<a id="sym-1088317"></a>

## FSequencerTrackFilterMenu::PopulateOtherFilterSections

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 27 · prototype

```
void FSequencerTrackFilterMenu::PopulateOtherFilterSections(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088279)

<a id="sym-1088318"></a>

## FSequencerTrackFilterMenu::FillLevelFilterMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 29 · prototype

```
void FSequencerTrackFilterMenu::FillLevelFilterMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088280)

<a id="sym-1088319"></a>

## FSequencerTrackFilterMenu::FillGroupFilterMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 30 · prototype

```
void FSequencerTrackFilterMenu::FillGroupFilterMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088281)

<a id="sym-1088320"></a>

## FSequencerTrackFilterMenu::FillCustomTextFiltersMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 32 · prototype

```
void FSequencerTrackFilterMenu::FillCustomTextFiltersMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088284)

<a id="sym-1088321"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 34 · prototype

```
void FSequencerTrackFilterMenu::FillFiltersMenuCategory(FToolMenuSection & InOutSection,const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088287)

<a id="sym-1088322"></a>

## FSequencerTrackFilterMenu::FillFiltersMenuCategory

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 35 · prototype

```
void FSequencerTrackFilterMenu::FillFiltersMenuCategory(UToolMenu * const InMenu,const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088290)

<a id="sym-1088323"></a>

## FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 37 · prototype

```
TSharedRef<SWidget> FSequencerTrackFilterMenu::ConstructCustomMenuItemWidget(const TAttribute<FText> & InItemText,const FSimpleDelegate & OnItemClicked,const TAttribute<ECheckBoxState> & InIsChecked,const FSimpleDelegate OnEditItemClicked)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088291)

<a id="sym-1088324"></a>

## FSequencerTrackFilterMenu::OnFilterCategoryClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 42 · prototype

```
void FSequencerTrackFilterMenu::OnFilterCategoryClicked(const TSharedRef<FFilterCategory> InMenuCategory)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088295)

<a id="sym-1088325"></a>

## FSequencerTrackFilterMenu::GetFilterCategoryCheckedState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 43 · prototype

```
ECheckBoxState FSequencerTrackFilterMenu::GetFilterCategoryCheckedState(const TSharedRef<FFilterCategory> InMenuCategory) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088296)

<a id="sym-1088326"></a>

## FSequencerTrackFilterMenu::OnFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 45 · prototype

```
void FSequencerTrackFilterMenu::OnFilterClicked(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088297)

<a id="sym-1088327"></a>

## FSequencerTrackFilterMenu::OnCustomTextFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 47 · prototype

```
void FSequencerTrackFilterMenu::OnCustomTextFilterClicked(const FText InFilterLabel)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088298)

<a id="sym-1088328"></a>

## FSequencerTrackFilterMenu::GetCustomTextFilerCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 48 · prototype

```
ECheckBoxState FSequencerTrackFilterMenu::GetCustomTextFilerCheckState(const FText InFilterLabel) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088299)

<a id="sym-1088329"></a>

## FSequencerTrackFilterMenu::OnEditCustomTextFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 49 · prototype

```
void FSequencerTrackFilterMenu::OnEditCustomTextFilterClicked(const FText InFilterLabel)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088300)

<a id="sym-1088330"></a>

## FSequencerTrackFilterMenu::OnTrackLevelFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 51 · prototype

```
void FSequencerTrackFilterMenu::OnTrackLevelFilterClicked(const FString InLevelName)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088301)

<a id="sym-1088331"></a>

## FSequencerTrackFilterMenu::OnNodeGroupFilterClicked

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 53 · prototype

```
void FSequencerTrackFilterMenu::OnNodeGroupFilterClicked(UMovieSceneNodeGroup * const InNodeGroup)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088304)

<a id="sym-1088332"></a>

## FSequencerTrackFilterMenu::ToggleAllLevelFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 55 · prototype

```
void FSequencerTrackFilterMenu::ToggleAllLevelFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088302)

<a id="sym-1088333"></a>

## FSequencerTrackFilterMenu::GetAllLevelsCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 56 · prototype

```
ECheckBoxState FSequencerTrackFilterMenu::GetAllLevelsCheckState() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088303)

<a id="sym-1088334"></a>

## FSequencerTrackFilterMenu::ToggleAllGroupFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 58 · prototype

```
void FSequencerTrackFilterMenu::ToggleAllGroupFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088305)

<a id="sym-1088335"></a>

## FSequencerTrackFilterMenu::GetAllGroupsCheckState

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 59 · prototype

```
ECheckBoxState FSequencerTrackFilterMenu::GetAllGroupsCheckState() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088306)

<a id="sym-1088336"></a>

## FSequencerTrackFilterMenu::CanResetFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 61 · prototype

```
bool FSequencerTrackFilterMenu::CanResetFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088307)

<a id="sym-1088337"></a>

## FSequencerTrackFilterMenu::ResetFilters

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 62 · prototype

```
void FSequencerTrackFilterMenu::ResetFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088308)

<a id="sym-1088338"></a>

## FSequencerTrackFilterMenu::IsLevelFilterActive

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 64 · prototype

```
bool FSequencerTrackFilterMenu::IsLevelFilterActive(const FString InLevelName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088309)

<a id="sym-1088339"></a>

## FSequencerTrackFilterMenu::OpenNodeGroupsManager

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 66 · prototype

```
void FSequencerTrackFilterMenu::OpenNodeGroupsManager()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088310)

<a id="sym-1088340"></a>

## FSequencerTrackFilterMenu::CreateNewTextFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerTrackFilterMenu.h, строка 68 · prototype

```
void FSequencerTrackFilterMenu::CreateNewTextFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088311)

<a id="sym-1088341"></a>

## UE::Sequencer::ViewOptionsDetail::AddFilterBarSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 25 · function

```
void UE::Sequencer::ViewOptionsDetail::AddFilterBarSection(UToolMenu & InMenu)
```

AST · строки 25–34

```
27 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
28 Объявляет — FToolMenuSection& FilterBarSection = InMenu.FindOrAddSection( TEXT("FilterBarVisibility") , LOCTEXT("FilterBarVisibilityHeading", "Filter Bar") );
32 Вызывает FilterBarSection.AddMenuEntry(TrackFilterCommands.ToggleFilterBarVisibility)
33 Вызывает FilterBarSection.AddMenuEntry(TrackFilterCommands.TogglePreserveFiltersOnUnlink)
```

<a id="sym-1088342"></a>

## UE::Sequencer::ViewOptionsDetail::CreateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 36 · function

```
TSharedRef<SWidget> UE::Sequencer::ViewOptionsDetail::CreateMenu(FName InMenuName,FOnPopulateFilterBarMenu InPopulateMenu,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 36–56

```
38 Если (!UToolMenus::Get()->IsMenuRegistered(InMenuName))
40   Объявляет — UToolMenu* const Menu = UToolMenus::Get()->RegisterMenu(InMenuName);
41   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение false
42   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (USequencerMenuContext* const Context = InMenu->FindContext<USequencerMenuContext>()) { Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu); } }))
51 Объявляет — USequencerMenuContext* ContextObject = NewObject<USequencerMenuContext>();
52 Записывает в ContextObject->OnPopulateFilterBarMenu значение InPopulateMenu
54 Объявляет — const FToolMenuContext MenuContext(InCommandList, nullptr, ContextObject);
55 Возвращает UToolMenus::Get()->GenerateWidget(InMenuName, MenuContext)
```

<a id="sym-1088343"></a>

## UE::Sequencer::ViewOptionsDetail::CreateMenu::__anon61de71360102

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 43 · function

```
UE::Sequencer::ViewOptionsDetail::CreateMenu::__anon61de71360102(UToolMenu* InMenu)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — []
44 Если (USequencerMenuContext* const Context = InMenu->FindContext<USequencerMenuContext>())
46   Вызывает Context->OnPopulateFilterBarMenu.ExecuteIfBound(InMenu)
```

<a id="sym-1088344"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForSequencer

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 59 · function

```
TSharedRef<SWidget> UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForSequencer(TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 59–68

```
63 Возвращает ViewOptionsDetail::CreateMenu( TEXT("Sequencer.ViewOptionsMenu"), FOnPopulateFilterBarMenu::CreateSP(this, &FSequencerViewOptionsMenu::PopulateForSequencer, MoveTemp(InWeakSequencer)), InCommandList )
```

<a id="sym-1088345"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForCurveEditor

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 70 · function

```
TSharedRef<SWidget> UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForCurveEditor(TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 70–79

```
74 Возвращает ViewOptionsDetail::CreateMenu( TEXT("Sequencer.ViewOptionsMenu.CurveEditor"), FOnPopulateFilterBarMenu::CreateSP(this, &FSequencerViewOptionsMenu::PopulateForCurveEditor, MoveTemp(InWeakSequencer)), InCommandList )
```

<a id="sym-1088346"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateForSequencer

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 81 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateForSequencer(UToolMenu * const InMenu,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 81–92

```
83 Объявляет — const TSharedPtr<FSequencer> Sequencer = InWeakSequencer.Pin();
84 Если (ensure(Sequencer))
86   Записывает в WeakSequencer значение Sequencer
88   Вызывает PopulateFiltersSection(*InMenu)
89   Вызывает PopulateSortAndOrganizeSection(*InMenu)
90   Вызывает PopulateFilterOptionsSection(*InMenu)
```

<a id="sym-1088347"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateForCurveEditor

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 94 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateForCurveEditor(UToolMenu * const InMenu,TWeakPtr<FSequencer> InWeakSequencer)
```

AST · строки 94–105

```
96 Объявляет — const TSharedPtr<FSequencer> Sequencer = InWeakSequencer.Pin();
97 Если (ensure(Sequencer))
99   Записывает в WeakSequencer значение Sequencer
101   Вызывает PopulateFiltersSection(*InMenu)
102   Вызывает PopulateCurveEditorOrganizeSection(*InMenu)
103   Вызывает ViewOptionsDetail::AddFilterBarSection(*InMenu)
```

<a id="sym-1088348"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 107 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateMenu(UToolMenu * const InMenu)
```

AST · строки 107–127

```
109 Если (!InMenu)
111   Завершает вызов без значения
114 Объявляет — USequencerMenuContext* const Context = InMenu->FindContext<USequencerMenuContext>();
115 Если (!Context)
117   Завершает вызов без значения
120 Записывает в WeakSequencer значение Context->GetSequencer()
122 Объявляет — UToolMenu& Menu = *InMenu;
124 Вызывает PopulateFiltersSection(Menu)
125 Вызывает PopulateSortAndOrganizeSection(Menu)
126 Вызывает PopulateFilterOptionsSection(Menu)
```

<a id="sym-1088349"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateFiltersSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 129 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateFiltersSection(UToolMenu & InMenu)
```

AST · строки 129–150

```
131 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
133 Объявляет — FToolMenuSection& HiddenTracksSection = InMenu.FindOrAddSection(TEXT("HiddenTracks"), LOCTEXT("HiddenTracksHeading", "Hidden Tracks"));
135 Вызывает HiddenTracksSection.AddMenuEntry(TrackFilterCommands.HideSelectedTracks)
136 Вызывает HiddenTracksSection.AddMenuEntry(TrackFilterCommands.ClearHiddenTracks)
138 Объявляет — FToolMenuSection& IsolateTracksSection = InMenu.FindOrAddSection(TEXT("IsolatedTracks"), LOCTEXT("IsolatedTracksHeading", "Isolated Tracks"));
140 Вызывает IsolateTracksSection.AddMenuEntry(TrackFilterCommands.IsolateSelectedTracks)
141 Вызывает IsolateTracksSection.AddMenuEntry(TrackFilterCommands.ClearIsolatedTracks)
143 Объявляет — FToolMenuSection& ShowTracksSection = InMenu.FindOrAddSection(TEXT("ShowTracks"), LOCTEXT("ShowTracksHeading", "Show Tracks"));
145 Вызывает ShowTracksSection.AddMenuEntry(TrackFilterCommands.ShowAllTracks)
146 Вызывает ShowTracksSection.AddSeparator(NAME_None)
147 Вызывает ShowTracksSection.AddMenuEntry(TrackFilterCommands.ShowLocationCategoryGroups)
148 Вызывает ShowTracksSection.AddMenuEntry(TrackFilterCommands.ShowRotationCategoryGroups)
149 Вызывает ShowTracksSection.AddMenuEntry(TrackFilterCommands.ShowScaleCategoryGroups)
```

<a id="sym-1088350"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateSortAndOrganizeSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 152 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateSortAndOrganizeSection(UToolMenu & InMenu)
```

AST · строки 152–171

```
154 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
155 Если (!Sequencer.IsValid())
157   Завершает вызов без значения
160 Объявляет — const TSharedPtr<FUICommandList> SequencerBindings = Sequencer->GetCommandBindings();
161 Объявляет — const FSequencerCommands& SequencerCommands = FSequencerCommands::Get();
163 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("OrganizeAndSort"), LOCTEXT("OrganizeAndSortHeader", "Organize and Sort"));
165 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ToggleAutoExpandNodesOnSelection, SequencerBindings)
166 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ToggleExpandCollapseNodes, SequencerBindings)
167 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ToggleExpandCollapseNodesAndDescendants, SequencerBindings)
168 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.ExpandAllNodes, SequencerBindings)
169 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.CollapseAllNodes, SequencerBindings)
170 Вызывает Section.AddMenuEntryWithCommandList(SequencerCommands.SortAllNodesAndDescendants, SequencerBindings)
```

<a id="sym-1088351"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 173 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

AST · строки 173–200

```
175 Объявляет — FToolMenuSection& OptionsSection = InMenu.FindOrAddSection(TEXT("FilterOptions"), LOCTEXT("FilterOptionsHeading", "Filter Options"));
177 Вызывает OptionsSection.AddMenuEntry(TEXT("FilterPinned"), LOCTEXT("FilterPinned", "Filter Pinned"), LOCTEXT("FilterPinnedToolTip", "Toggle inclusion of pinned items when filtering"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSequencerViewOptionsMenu::ToggleIncludePinnedInFilter), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FSequencerViewOptionsMenu::IsIncludePinnedInFilter) ), EUserInterfaceActionType::ToggleButton)
188 Вызывает OptionsSection.AddMenuEntry(TEXT("AutoExpandPassedFilterNodes"), LOCTEXT("AutoExpandPassedFilterNodes", "Auto Expand Filtered Items"), LOCTEXT("AutoExpandPassedFilterNodesToolTip", "Toggle expansion of items when a filter is passed"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FSequencerViewOptionsMenu::ToggleAutoExpandPassedFilterNodes), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FSequencerViewOptionsMenu::IsAutoExpandPassedFilterNodes) ), EUserInterfaceActionType::ToggleButton)
199 Вызывает ViewOptionsDetail::AddFilterBarSection(InMenu)
```

<a id="sym-1088352"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateCurveEditorOrganizeSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 202 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateCurveEditorOrganizeSection(UToolMenu & InMenu)
```

AST · строки 202–234

```
204 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("CurveEditor.OrganizeAndSort"), LOCTEXT("CurveEditor.OrganizeAndSortHeader", "Organize and Sort"));
206 Вызывает Section.AddMenuEntry(FSequencerCommands::Get().ToggleAutoExpandCurveEditorOnSelection)
208 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
209 Если (!Sequencer.IsValid())
211   Завершает вызов без значения
214 Объявляет — const FSequencerCurveEditorApp* const CurveEditorApp = FSequencerCurveEditorApp::Get(*Sequencer);
215 Если (!CurveEditorApp)
217   Завершает вызов без значения
220 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorApp->GetCurveEditor();
221 Если (!CurveEditor.IsValid())
223   Завершает вызов без значения
226 Объявляет — const TSharedPtr<FUICommandList> CurveEditorCommandList = CurveEditor->GetCommands();
227 Объявляет — const FCurveEditorCommands& CurveEditorCommands = FCurveEditorCommands::Get();
229 Вызывает Section.AddMenuEntryWithCommandList(CurveEditorCommands.ToggleExpandCollapseNodes, CurveEditorCommandList)
230 Вызывает Section.AddMenuEntryWithCommandList(CurveEditorCommands.ToggleExpandCollapseNodesAndDescendants, CurveEditorCommandList)
231 Вызывает Section.AddMenuEntryWithCommandList(CurveEditorCommands.ExpandAllNodes, CurveEditorCommandList)
232 Вызывает Section.AddMenuEntryWithCommandList(CurveEditorCommands.CollapseAllNodes, CurveEditorCommandList)
233 Вызывает Section.AddMenuEntryWithCommandList(CurveEditorCommands.SortAllNodes, CurveEditorCommandList)
```

<a id="sym-1088353"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::IsIncludePinnedInFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 236 · function

```
bool UE::Sequencer::FSequencerViewOptionsMenu::IsIncludePinnedInFilter() const
```

AST · строки 236–251

```
238 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
239 Если (!Sequencer.IsValid())
241   Возвращает false
244 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
245 Если (!SequencerSettings)
247   Возвращает false
250 Возвращает SequencerSettings->GetIncludePinnedInFilter()
```

<a id="sym-1088354"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::ToggleIncludePinnedInFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 253 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::ToggleIncludePinnedInFilter()
```

AST · строки 253–270

```
255 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
256 Если (!Sequencer.IsValid())
258   Завершает вызов без значения
261 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
262 Если (!SequencerSettings)
264   Завершает вызов без значения
267 Вызывает SequencerSettings->SetIncludePinnedInFilter(!SequencerSettings->GetIncludePinnedInFilter())
269 Вызывает Sequencer->GetFilterInterface()->RequestFilterUpdate()
```

<a id="sym-1088355"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::IsAutoExpandPassedFilterNodes

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 272 · function

```
bool UE::Sequencer::FSequencerViewOptionsMenu::IsAutoExpandPassedFilterNodes() const
```

AST · строки 272–287

```
274 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
275 Если (!Sequencer.IsValid())
277   Возвращает false
280 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
281 Если (!SequencerSettings)
283   Возвращает false
286 Возвращает SequencerSettings->GetAutoExpandNodesOnFilterPass()
```

<a id="sym-1088356"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::ToggleAutoExpandPassedFilterNodes

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 289 · function

```
void UE::Sequencer::FSequencerViewOptionsMenu::ToggleAutoExpandPassedFilterNodes()
```

AST · строки 289–306

```
291 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
292 Если (!Sequencer.IsValid())
294   Завершает вызов без значения
297 Объявляет — USequencerSettings* const SequencerSettings = Sequencer->GetSequencerSettings();
298 Если (!SequencerSettings)
300   Завершает вызов без значения
303 Вызывает SequencerSettings->SetAutoExpandNodesOnFilterPass(!SequencerSettings->GetAutoExpandNodesOnFilterPass())
305 Вызывает Sequencer->GetFilterInterface()->RequestFilterUpdate()
```

<a id="sym-1088357"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::GetSequencerWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.cpp, строка 308 · function

```
TSharedPtr<SSequencer> UE::Sequencer::FSequencerViewOptionsMenu::GetSequencerWidget() const
```

AST · строки 308–312

```
310 Объявляет — const TSharedPtr<FSequencer> Sequencer = WeakSequencer.Pin();
311 Возвращает Sequencer ? Sequencer->GetUnderlyingSequencerWidget().ToSharedPtr() : nullptr
```

<a id="sym-1088358"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForSequencer

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 21 · prototype

```
TSharedRef<SWidget> UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForSequencer(TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088344)

Комментарий исходника

```
Creates the view options menu for Sequencer's Outliner.
```

<a id="sym-1088359"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForCurveEditor

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 24 · prototype

```
TSharedRef<SWidget> UE::Sequencer::FSequencerViewOptionsMenu::CreateMenuForCurveEditor(TWeakPtr<FSequencer> InWeakSequencer,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088345)

Комментарий исходника

```
Creates the view options menu for Sequencer's Curve Editor.
```

<a id="sym-1088360"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateForSequencer

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 28 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateForSequencer(UToolMenu * const InMenu,TWeakPtr<FSequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088346)

<a id="sym-1088361"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateForCurveEditor

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 29 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateForCurveEditor(UToolMenu * const InMenu,TWeakPtr<FSequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088347)

<a id="sym-1088362"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateMenu

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 31 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateMenu(UToolMenu * const InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088348)

<a id="sym-1088363"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateFiltersSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 32 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateFiltersSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088349)

<a id="sym-1088364"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateSortAndOrganizeSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 33 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateSortAndOrganizeSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088350)

<a id="sym-1088365"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateFilterOptionsSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 34 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateFilterOptionsSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088351)

<a id="sym-1088366"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::PopulateCurveEditorOrganizeSection

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 36 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::PopulateCurveEditorOrganizeSection(UToolMenu & InMenu)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088352)

<a id="sym-1088367"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::IsIncludePinnedInFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 38 · prototype

```
bool UE::Sequencer::FSequencerViewOptionsMenu::IsIncludePinnedInFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088353)

<a id="sym-1088368"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::ToggleIncludePinnedInFilter

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 39 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::ToggleIncludePinnedInFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088354)

<a id="sym-1088369"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::IsAutoExpandPassedFilterNodes

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 41 · prototype

```
bool UE::Sequencer::FSequencerViewOptionsMenu::IsAutoExpandPassedFilterNodes() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088355)

<a id="sym-1088370"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::ToggleAutoExpandPassedFilterNodes

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 42 · prototype

```
void UE::Sequencer::FSequencerViewOptionsMenu::ToggleAutoExpandPassedFilterNodes()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088356)

<a id="sym-1088371"></a>

## UE::Sequencer::FSequencerViewOptionsMenu::GetSequencerWidget

Source/Editor/Sequencer/Private/Filters/Menus/SequencerViewOptionsMenu.h, строка 44 · prototype

```
TSharedPtr<SSequencer> UE::Sequencer::FSequencerViewOptionsMenu::GetSequencerWidget() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088357)

<a id="sym-1088372"></a>

## FSequencerFilterAreaConfig::SetIsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 5 · function

```
void FSequencerFilterAreaConfig::SetIsFilterBarVisible(bool bNewIsVisible)
```

Выполняет присваивание bIsFilterBarVisible из bNewIsVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5–8

```
7 Записывает в bIsFilterBarVisible значение bNewIsVisible
```

<a id="sym-1088373"></a>

## FSequencerFilterAreaConfig::IsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 10 · function

```
bool FSequencerFilterAreaConfig::IsFilterBarVisible() const
```

AST · строки 10–13

```
12 Возвращает bIsFilterBarVisible
```

<a id="sym-1088374"></a>

## FSequencerFilterAreaConfig::SetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 15 · function

```
void FSequencerFilterAreaConfig::SetPreserveFiltersOnUnlink(bool bValue)
```

Выполняет присваивание bPreserveFiltersOnUnlink из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в bPreserveFiltersOnUnlink значение bValue
```

<a id="sym-1088375"></a>

## FSequencerFilterAreaConfig::GetPreserveFiltersOnUnlink

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 20 · function

```
bool FSequencerFilterAreaConfig::GetPreserveFiltersOnUnlink() const
```

AST · строки 20–23

```
22 Возвращает bPreserveFiltersOnUnlink
```

<a id="sym-1088376"></a>

## FSequencerFilterAreaConfig::SetIsLinkedFiltering

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 25 · function

```
void FSequencerFilterAreaConfig::SetIsLinkedFiltering(bool bValue)
```

Выполняет присваивание bIsLinkedFiltering из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в bIsLinkedFiltering значение bValue
```

<a id="sym-1088377"></a>

## FSequencerFilterAreaConfig::IsLinkedFiltering

Source/Editor/Sequencer/Private/Filters/SequencerFilterAreaConfig.cpp, строка 30 · function

```
bool FSequencerFilterAreaConfig::IsLinkedFiltering() const
```

AST · строки 30–33

```
32 Возвращает bIsLinkedFiltering
```

<a id="sym-1088378"></a>

## FSequencerFilterBar::Make

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 46 · function

```
TSharedRef<FSequencerFilterBar> FSequencerFilterBar::Make(FFilterBarInitArgs InArgs)
```

AST · строки 46–54

```
48 Объявляет — TSharedRef<FSequencerFilterBar> FilterBar = MakeShared<FSequencerFilterBar>(MoveTemp(InArgs), FPrivateToken());
51 Вызывает FilterBar->BindCommands()
53 Возвращает FilterBar
```

<a id="sym-1088379"></a>

## FSequencerFilterBar::FSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 56 · function

```
FSequencerFilterBar::FSequencerFilterBar(FFilterBarInitArgs InArgs,FPrivateToken)
```

AST · строки 56–96

```
57 Инициализирует — : Sequencer(*InArgs.Sequencer) , FilterData(FString()) , CommandList(MakeShared<FUICommandList>()) , ClassTypeCategory(MakeShared<FFilterCategory>(LOCTEXT("ActorTypeFilterCategory", "Actor Type Filters"), FText())) , ComponentTypeCategory(MakeShared<FFilterCategory>(LOCTEXT("ObjectTypeFilterCategory", "Object Type Filters"), FText())) , MiscCategory(MakeShared<FFilterCategory>(LOCTEXT("MiscFilterCategory", "Misc Filters"), FText())) , TransientCategory(MakeShared<FFilterCategory>(LOCTEXT("TransientFilterCategory", "Transient Filters"), FText())) , CommonFilters(MakeShared<FSequencerTrackFilterCollection>(*this)) , InternalFilters(MakeShared<FSequencerTrackFilterCollection>(*this)) , TextFilter(MakeShared<FSequencerTrackFilter_CustomText>(*this)) , HideIsolateFilter(MakeShared<FSequencerTrackFilter_HideIsolate>(*this)) , LevelFilter(MakeShared<FSequencerTrackFilter_Level>(*this, TransientCategory)) , GroupFilter(MakeShared<FSequencerTrackFilter_Group>(*this, TransientCategory)) , SelectedFilter(MakeShared<FSequencerTrackFilter_Selected>(*this, MiscCategory)) , MultiSelectFilter(MakeShared<FSequencerTrackFilter_StickySelection>(*InArgs.Sequencer, *this, TransientCategory)) , ModifiedFilter(MakeShared<FSequencerTrackFilter_Modified>(*this, MiscCategory)) , SubIdentifier(MoveTemp(InArgs.SubIdentifier)) , Flags(InArgs.Flags) , FilterAreaConfigId(InArgs.FilterAreaConfigId)
77 Операция — InstanceCount++
79 Вызывает FSequencerTrackFilterCommands::Register()
81 Вызывает CommonFilters->OnChanged().AddRaw(this, &FSequencerFilterBar::RequestFilterUpdate)
82 Вызывает InternalFilters->OnChanged().AddRaw(this, &FSequencerFilterBar::RequestFilterUpdate)
83 Вызывает TextFilter->OnChanged().AddRaw(this, &FSequencerFilterBar::HandleTextFilterChanged)
84 Вызывает LevelFilter->OnChanged().AddRaw(this, &FSequencerFilterBar::RequestFilterUpdate)
85 Вызывает HideIsolateFilter->OnChanged().AddRaw(this, &FSequencerFilterBar::RequestFilterUpdate)
86 Вызывает SelectedFilter->OnChanged().AddRaw(this, &FSequencerFilterBar::RequestFilterUpdate)
88 Вызывает CreateDefaultFilters()
90 Вызывает CreateCustomTextFiltersFromConfig()
92 Вызывает FilterData.OnChangeFilterState().AddLambda([this](const TViewModelPtr<IOutlinerExtension>& InItem, bool bIsFilteredOut) { ChangeOutlinerExtensionFilterStateEvent.Broadcast(InItem, bIsFilteredOut); })
```

<a id="sym-1088380"></a>

## FSequencerFilterBar::FSequencerFilterBar::__anon8e9ca81e0102

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 93 · function

```
FSequencerFilterBar::FSequencerFilterBar::__anon8e9ca81e0102(const TViewModelPtr<IOutlinerExtension>& InItem, bool bIsFilteredOut)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Вызывает ChangeOutlinerExtensionFilterStateEvent.Broadcast(InItem, bIsFilteredOut)
```

<a id="sym-1088381"></a>

## FSequencerFilterBar::~FSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 98 · function

```
FSequencerFilterBar::~FSequencerFilterBar()
```

AST · строки 98–113

```
100 Операция — InstanceCount--
102 Если (InstanceCount == 0)
104   Вызывает FSequencerTrackFilterCommands::Unregister()
107 Вызывает CommonFilters->OnChanged().RemoveAll(this)
108 Вызывает InternalFilters->OnChanged().RemoveAll(this)
109 Вызывает TextFilter->OnChanged().RemoveAll(this)
110 Вызывает LevelFilter->OnChanged().RemoveAll(this)
111 Вызывает HideIsolateFilter->OnChanged().RemoveAll(this)
112 Вызывает SelectedFilter->OnChanged().RemoveAll(this)
```

<a id="sym-1088382"></a>

## FSequencerFilterBar::CreateTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 115 · function

```
TSharedPtr<ICustomTextFilter<FSequencerTrackFilterType>> FSequencerFilterBar::CreateTextFilter()
```

AST · строки 115–118

```
117 Возвращает MakeShared<FSequencerTrackFilter_CustomText>(*this)
```

<a id="sym-1088383"></a>

## FSequencerFilterBar::CopyFiltersFrom

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 120 · function

```
void FSequencerFilterBar::CopyFiltersFrom(const FSequencerFilterBar & InSource)
```

AST · строки 120–167

```
122 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
123 Если (!SequencerSettings)
125   Завершает вызов без значения
129 Объявляет — const auto BroadcastDeactivate = [this](const TSharedRef<FSequencerTrackFilter>& InFilter) { FiltersChangedEvent.Broadcast(ESequencerFilterChange::Disable, InFilter); return true; };
134 Вызывает CommonFilters->ForEachFilter(BroadcastDeactivate)
135 Вызывает InternalFilters->ForEachFilter(BroadcastDeactivate)
136 Вызывает Algo::ForEach(CustomTextFilters, BroadcastDeactivate)
139 Объявляет — FSequencerFilterBarConfig& SourceSettings = SequencerSettings->FindOrAddTrackFilterBar(InSource.GetIdentifier(), false);
140 Объявляет — FSequencerFilterBarConfig& TargetSettings = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
141 Записывает в TargetSettings значение SourceSettings
142 Вызывает SequencerSettings->SaveConfig()
145 Вызывает CreateDefaultFilters()
146 Вызывает CreateCustomTextFiltersFromConfig()
149 Объявляет — const auto BroadcastFilter = [this](const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { FiltersChangedEvent.Broadcast(ESequencerFilterChange::Activate, InFilter); } if (IsFilterEnabled(InFilter)) { FiltersChangedEvent.Broadcast(ESequencerFilterChange::Enable, InFilter); } return true; };
161 Вызывает CommonFilters->ForEachFilter(BroadcastFilter)
162 Вызывает InternalFilters->ForEachFilter(BroadcastFilter)
163 Вызывает Algo::ForEach(CustomTextFilters, BroadcastFilter)
166 Вызывает RequestFilterUpdate()
```

<a id="sym-1088384"></a>

## FSequencerFilterBar::CopyFiltersFrom::__anon8e9ca81e0202

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 130 · function

```
FSequencerFilterBar::CopyFiltersFrom::__anon8e9ca81e0202(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [this]
131 Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Disable, InFilter)
132 Возвращает true
```

<a id="sym-1088385"></a>

## FSequencerFilterBar::CopyFiltersFrom::__anon8e9ca81e0302

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 150 · function

```
FSequencerFilterBar::CopyFiltersFrom::__anon8e9ca81e0302(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 150–160

```
149 Захват лямбды — [this]
151 Если (IsFilterActive(InFilter))
153   Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Activate, InFilter)
155 Если (IsFilterEnabled(InFilter))
157   Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Enable, InFilter)
159 Возвращает true
```

<a id="sym-1088386"></a>

## FSequencerFilterBar::CreateDefaultFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 169 · function

```
void FSequencerFilterBar::CreateDefaultFilters()
```

AST · строки 169–270

```
171 Объявляет — auto AddFilterIfSupported = [this] (const TSharedPtr<FSequencerTrackFilterCollection>& InFilterCollection, const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterSupported(InFilter)) { InFilterCollection->Add(InFilter); } };
181 Вызывает InternalFilters->RemoveAll()
183 Вызывает AddFilterIfSupported(InternalFilters, LevelFilter)
184 Вызывает AddFilterIfSupported(InternalFilters, GroupFilter)
187 Вызывает CommonFilters->RemoveAll()
189 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Audio>(*this, ClassTypeCategory))
190 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_CameraCut>(*this, ClassTypeCategory))
191 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_DataLayer>(*this, ClassTypeCategory))
192 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Event>(*this, ClassTypeCategory))
193 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Fade>(*this, ClassTypeCategory))
194 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Folder>(*this, ClassTypeCategory))
195 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_LevelVisibility>(*this, ClassTypeCategory))
196 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Particle>(*this, ClassTypeCategory))
197 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_CinematicShot>(*this, ClassTypeCategory))
198 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Subsequence>(*this, ClassTypeCategory))
199 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_TimeDilation>(*this, ClassTypeCategory))
202 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Camera>(*this, ComponentTypeCategory))
203 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Light>(*this, ComponentTypeCategory))
204 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_SkeletalMesh>(*this, ComponentTypeCategory))
207 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Keyed>(*this, MiscCategory))
209 Вызывает AddFilterIfSupported(CommonFilters, SelectedFilter)
210 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Unbound>(*this, MiscCategory))
211 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_Condition>(*this, MiscCategory))
212 Вызывает AddFilterIfSupported(CommonFilters, MakeShared<FSequencerTrackFilter_TimeWarp>(*this, MiscCategory))
215 Цикл — for (TObjectIterator<USequencerTrackFilterExtension> ExtensionIt(RF_NoFlags); ExtensionIt; ++ExtensionIt)
217   Объявляет — const USequencerTrackFilterExtension* const PotentialExtension = *ExtensionIt;
218   Если (PotentialExtension && PotentialExtension->HasAnyFlags(RF_ClassDefaultObject) && !PotentialExtension->GetClass()->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract))
222     Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> ExtendedTrackFilters;
223     Вызывает PotentialExtension->AddTrackFilterExtensions(*this, ClassTypeCategory, ExtendedTrackFilters)
225     Перебор — for (const TSharedRef<FSequencerTrackFilter>& ExtendedTrackFilter : ExtendedTrackFilters)
227       Вызывает AddFilterIfSupported(CommonFilters, ExtendedTrackFilter)
232 Вызывает CommonFilters->Sort()
235 Если (USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings())
237   Объявляет — const FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
239   Объявляет — auto ActivateFilterIfConfigActive = [this, &Config](const TSharedRef<FSequencerTrackFilter>& InFilter) { const FString FilterName = InFilter->GetDisplayName().ToString(); if (Config.IsFilterActive(FilterName)) { InFilter->SetActive(true); } };
248   Вызывает CommonFilters->ForEachFilter([ActivateFilterIfConfigActive](const TSharedRef<FSequencerTrackFilter>& InFilter) { ActivateFilterIfConfigActive(InFilter); return true; })
253   Вызывает InternalFilters->ForEachFilter([ActivateFilterIfConfigActive](const TSharedRef<FSequencerTrackFilter>& InFilter) { ActivateFilterIfConfigActive(InFilter); return true; })
261 Вызывает SetFilterActive(MultiSelectFilter, true)
264 Вызывает CommonFilters->OnChanged().Broadcast()
265 Вызывает InternalFilters->OnChanged().Broadcast()
266 Вызывает TextFilter->OnChanged().Broadcast()
267 Вызывает LevelFilter->OnChanged().Broadcast()
268 Вызывает HideIsolateFilter->OnChanged().Broadcast()
269 Вызывает SelectedFilter->OnChanged().Broadcast()
```

<a id="sym-1088387"></a>

## FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0402

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 173 · function

```
FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0402(const TSharedPtr<FSequencerTrackFilterCollection>& InFilterCollection, const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 173–178

```
171 Захват лямбды — [this]
174 Если (IsFilterSupported(InFilter))
176   Вызывает InFilterCollection->Add(InFilter)
```

<a id="sym-1088388"></a>

## FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0502

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 240 · function

```
FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0502(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 240–246

```
239 Захват лямбды — [this, &Config]
241 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
242 Если (Config.IsFilterActive(FilterName))
244   Вызывает InFilter->SetActive(true)
```

<a id="sym-1088389"></a>

## FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0602

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 249 · function

```
FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0602(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 249–252

```
248 Захват лямбды — [ActivateFilterIfConfigActive]
250 Вызывает ActivateFilterIfConfigActive(InFilter)
251 Возвращает true
```

<a id="sym-1088390"></a>

## FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0702

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 254 · function

```
FSequencerFilterBar::CreateDefaultFilters::__anon8e9ca81e0702(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 254–257

```
253 Захват лямбды — [ActivateFilterIfConfigActive]
255 Вызывает ActivateFilterIfConfigActive(InFilter)
256 Возвращает true
```

<a id="sym-1088391"></a>

## FSequencerFilterBar::IsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 272 · function

```
bool FSequencerFilterBar::IsFilterBarVisible() const
```

AST · строки 272–281

```
274 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
275 Если (!SequencerSettings)
277   Возвращает true
279 Объявляет — const FSequencerFilterAreaConfig* const Config = SequencerSettings->FindTrackFilterArea(FilterAreaConfigId);
280 Возвращает !Config || Config->IsFilterBarVisible()
```

<a id="sym-1088392"></a>

## FSequencerFilterBar::ToggleFilterBarVisibilityCommand

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 283 · function

```
void FSequencerFilterBar::ToggleFilterBarVisibilityCommand()
```

AST · строки 283–294

```
285 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
286 Если (!SequencerSettings)
288   Завершает вызов без значения
290 Объявляет — constexpr bool bSaveConfig = false;
291 Объявляет — FSequencerFilterAreaConfig& Config = SequencerSettings->FindOrAddTrackFilterArea(FilterAreaConfigId, bSaveConfig);
292 Вызывает Config.SetIsFilterBarVisible(!Config.IsFilterBarVisible())
293 Вызывает SequencerSettings->SaveConfig()
```

<a id="sym-1088393"></a>

## FSequencerFilterBar::BindCommands

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 296 · function

```
void FSequencerFilterBar::BindCommands()
```

AST · строки 296–346

```
298 Объявляет — const FSequencerTrackFilterCommands& TrackFilterCommands = FSequencerTrackFilterCommands::Get();
300 Если (!FilterAreaConfigId.IsNone())
302   Вызывает CommandList->MapAction(TrackFilterCommands.ToggleFilterBarVisibility, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ToggleFilterBarVisibilityCommand), FCanExecuteAction::CreateLambda([]{ return true; }), FIsActionChecked::CreateSP(this, &FSequencerFilterBar::IsFilterBarVisible))
308 Вызывает CommandList->MapAction(TrackFilterCommands.ResetFilters, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ResetFilters), FCanExecuteAction::CreateSP(this, &FSequencerFilterBar::CanResetFilters))
312 Вызывает CommandList->MapAction(TrackFilterCommands.ToggleMuteFilters, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ToggleMuteFilters), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FSequencerFilterBar::AreFiltersMuted))
317 Вызывает CommandList->MapAction(TrackFilterCommands.DisableAllFilters, FExecuteAction::CreateLambda([this]() { EnableAllFilters(false, {}); }), FCanExecuteAction::CreateSP(this, &FSequencerFilterBar::HasAnyFilterEnabled))
324 Вызывает CommandList->MapAction(TrackFilterCommands.ToggleActivateEnabledFilters, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ToggleActivateAllEnabledFilters), FCanExecuteAction::CreateSP(this, &FSequencerFilterBar::HasAnyFilterEnabled))
328 Вызывает CommandList->MapAction(TrackFilterCommands.ActivateAllFilters, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ActivateAllEnabledFilters, true, TArray<FString>()))
331 Вызывает CommandList->MapAction(TrackFilterCommands.DeactivateAllFilters, FExecuteAction::CreateSP(this, &FSequencerFilterBar::ActivateAllEnabledFilters, false, TArray<FString>()))
335 Объявляет — UMovieSceneSequence* const FocusedSequence = Sequencer.GetFocusedMovieSceneSequence();
336 Если (!FocusedSequence)
338   Завершает вызов без значения
341 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>> AllFilters = GetFilterList(true);
342 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : AllFilters)
344   Вызывает Filter->BindCommands()
```

<a id="sym-1088394"></a>

## FSequencerFilterBar::BindCommands::__anon8e9ca81e0802

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 304 · function

```
FSequencerFilterBar::BindCommands::__anon8e9ca81e0802
```

Лямбда AST · строки 304–304

```
304 Захват лямбды — []
304 Возвращает true
```

<a id="sym-1088395"></a>

## FSequencerFilterBar::BindCommands::__anon8e9ca81e0902

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 319 · function

```
FSequencerFilterBar::BindCommands::__anon8e9ca81e0902()
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this]
320 Вызывает EnableAllFilters(false, {})
```

<a id="sym-1088396"></a>

## FSequencerFilterBar::CreateCustomTextFiltersFromConfig

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 348 · function

```
void FSequencerFilterBar::CreateCustomTextFiltersFromConfig()
```

AST · строки 348–366

```
350 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
351 Если (!SequencerSettings)
353   Завершает вызов без значения
356 Вызывает CustomTextFilters.Empty()
358 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
360 Перебор — for (const FCustomTextFilterData& CustomTextFilterData : Config.GetCustomTextFilters())
362   Объявляет — const TSharedRef<FSequencerTrackFilter_CustomText> NewCustomTextFilter = MakeShared<FSequencerTrackFilter_CustomText>(*this);
363   Вызывает NewCustomTextFilter->SetFromCustomTextFilterData(CustomTextFilterData)
364   Вызывает CustomTextFilters.Add(NewCustomTextFilter)
```

<a id="sym-1088397"></a>

## FSequencerFilterBar::GetSequencer

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 368 · function

```
ISequencer & FSequencerFilterBar::GetSequencer() const
```

Границы Ctags · строки 368–371

```
370 Возвращает Sequencer
```

<a id="sym-1088398"></a>

## FSequencerFilterBar::GetCommandList

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 373 · function

```
TSharedPtr<FUICommandList> FSequencerFilterBar::GetCommandList() const
```

AST · строки 373–376

```
375 Возвращает CommandList
```

<a id="sym-1088399"></a>

## FSequencerFilterBar::GetIdentifier

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 378 · function

```
FName FSequencerFilterBar::GetIdentifier() const
```

AST · строки 378–388

```
380 Если (const USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings())
382   Возвращает SubIdentifier.IsEmpty() ? *SequencerSettings->GetName() // E.g. "LevelSequencerEditor.Linked" : *FString::Printf(TEXT("%s.%s"), *SequencerSettings->GetName(), *SubIdentifier)
387 Возвращает TEXT("SequencerMain")
```

<a id="sym-1088400"></a>

## FSequencerFilterBar::AreFiltersMuted

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 390 · function

```
bool FSequencerFilterBar::AreFiltersMuted() const
```

AST · строки 390–393

```
392 Возвращает bFiltersMuted
```

<a id="sym-1088401"></a>

## FSequencerFilterBar::MuteFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 395 · function

```
void FSequencerFilterBar::MuteFilters(const bool bInMute)
```

AST · строки 395–406

```
397 Если (bFiltersMuted == bInMute)
399   Завершает вызов без значения
402 Записывает в bFiltersMuted значение bInMute
404 Вызывает OnMuteFiltersChangedEvent.Broadcast(bFiltersMuted)
405 Вызывает RequestFilterUpdate()
```

<a id="sym-1088402"></a>

## FSequencerFilterBar::ToggleMuteFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 408 · function

```
void FSequencerFilterBar::ToggleMuteFilters()
```

AST · строки 408–411

```
410 Вызывает MuteFilters(!AreFiltersMuted())
```

<a id="sym-1088403"></a>

## FSequencerFilterBar::CanResetFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 413 · function

```
bool FSequencerFilterBar::CanResetFilters() const
```

Возвращает результат HasAnyFiltersEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает HasAnyFiltersEnabled()
```

<a id="sym-1088404"></a>

## FSequencerFilterBar::ResetFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 418 · function

```
void FSequencerFilterBar::ResetFilters()
```

AST · строки 418–424

```
420 Вызывает EnableAllFilters(false, {})
421 Вызывает EnableCustomTextFilters(false)
422 Вызывает EnableAllGroupFilters(false)
423 Вызывает LevelFilter->ResetFilter()
```

<a id="sym-1088405"></a>

## FSequencerFilterBar::GetTextFilterString

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 426 · function

```
FString FSequencerFilterBar::GetTextFilterString() const
```

AST · строки 426–429

```
428 Возвращает TextFilter->GetRawFilterText().ToString()
```

<a id="sym-1088406"></a>

## FSequencerFilterBar::SetTextFilterString

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 431 · function

```
void FSequencerFilterBar::SetTextFilterString(const FString & InText)
```

AST · строки 431–435

```
433 Вызывает TextFilter->SetRawFilterText(FText::FromString(InText))
434 Вызывает RequestFilterUpdate()
```

<a id="sym-1088407"></a>

## FSequencerFilterBar::DoesTextFilterStringContainExpressionPair

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 437 · function

```
bool FSequencerFilterBar::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

Возвращает результат TextFilter->DoesTextFilterStringContainExpressionPair с аргументами InExpression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает TextFilter->DoesTextFilterStringContainExpressionPair(InExpression)
```

<a id="sym-1088408"></a>

## FSequencerFilterBar::GetTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 442 · function

```
TSharedRef<FSequencerTrackFilter_Text> FSequencerFilterBar::GetTextFilter() const
```

AST · строки 442–445

```
444 Возвращает TextFilter
```

<a id="sym-1088409"></a>

## FSequencerFilterBar::GetHideIsolateFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 447 · function

```
TSharedRef<FSequencerTrackFilter_HideIsolate> FSequencerFilterBar::GetHideIsolateFilter() const
```

AST · строки 447–450

```
449 Возвращает HideIsolateFilter
```

<a id="sym-1088410"></a>

## FSequencerFilterBar::GetFilterErrorText

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 452 · function

```
FText FSequencerFilterBar::GetFilterErrorText() const
```

Возвращает результат TextFilter->GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает TextFilter->GetFilterErrorText()
```

<a id="sym-1088411"></a>

## FSequencerFilterBar::HideTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 457 · function

```
void FSequencerFilterBar::HideTracks(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Передаёт управление HideIsolateFilter->HideTracks с аргументами InTracks, bInAddToExisting. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает HideIsolateFilter->HideTracks(InTracks, bInAddToExisting)
```

<a id="sym-1088412"></a>

## FSequencerFilterBar::UnhideTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 462 · function

```
void FSequencerFilterBar::UnhideTracks(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InTracks)
```

Передаёт управление HideIsolateFilter->UnhideTracks с аргументами InTracks. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает HideIsolateFilter->UnhideTracks(InTracks)
```

<a id="sym-1088413"></a>

## FSequencerFilterBar::IsolateTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 467 · function

```
void FSequencerFilterBar::IsolateTracks(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Передаёт управление HideIsolateFilter->IsolateTracks с аргументами InTracks, bInAddToExisting. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает HideIsolateFilter->IsolateTracks(InTracks, bInAddToExisting)
```

<a id="sym-1088414"></a>

## FSequencerFilterBar::UnisolateTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 472 · function

```
void FSequencerFilterBar::UnisolateTracks(const TSet<TWeakViewModelPtr<IOutlinerExtension>> & InTracks)
```

Передаёт управление HideIsolateFilter->UnisolateTracks с аргументами InTracks. Сам вызов записан как отдельная инструкция.

AST · строки 472–475

```
474 Вызывает HideIsolateFilter->UnisolateTracks(InTracks)
```

<a id="sym-1088415"></a>

## FSequencerFilterBar::HasHiddenTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 477 · function

```
bool FSequencerFilterBar::HasHiddenTracks() const
```

Возвращает результат HideIsolateFilter->HasHiddenTracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–480

```
479 Возвращает HideIsolateFilter->HasHiddenTracks()
```

<a id="sym-1088416"></a>

## FSequencerFilterBar::HasIsolatedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 482 · function

```
bool FSequencerFilterBar::HasIsolatedTracks() const
```

Возвращает результат HideIsolateFilter->HasIsolatedTracks без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает HideIsolateFilter->HasIsolatedTracks()
```

<a id="sym-1088417"></a>

## FSequencerFilterBar::RequestFilterUpdate

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 487 · function

```
void FSequencerFilterBar::RequestFilterUpdate()
```

Передаёт управление RequestUpdateEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает RequestUpdateEvent.Broadcast()
```

<a id="sym-1088418"></a>

## FSequencerFilterBar::FindFilterByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 492 · function

```
TSharedPtr<FSequencerTrackFilter> FSequencerFilterBar::FindFilterByDisplayName(const FString & InFilterName) const
```

AST · строки 492–509

```
494 Объявляет — TSharedPtr<FSequencerTrackFilter> OutFilter;
496 Вызывает CommonFilters->ForEachFilter([&InFilterName, &OutFilter] (const TSharedRef<FSequencerTrackFilter>& InFilter) { const FString FilterName = InFilter->GetDisplayName().ToString(); if (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase)) { OutFilter = InFilter; return false; } return true; })
508 Возвращает OutFilter
```

<a id="sym-1088419"></a>

## FSequencerFilterBar::FindFilterByDisplayName::__anon8e9ca81e0a02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 498 · function

```
FSequencerFilterBar::FindFilterByDisplayName::__anon8e9ca81e0a02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 498–506

```
496 Захват лямбды — [&InFilterName, &OutFilter]
499 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
500 Если (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase))
502   Записывает в OutFilter значение InFilter
503   Возвращает false
505 Возвращает true
```

<a id="sym-1088420"></a>

## FSequencerFilterBar::FindCustomTextFilterByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 511 · function

```
TSharedPtr<FSequencerTrackFilter_CustomText> FSequencerFilterBar::FindCustomTextFilterByDisplayName(const FString & InFilterName) const
```

AST · строки 511–526

```
513 Объявляет — TSharedPtr<FSequencerTrackFilter_CustomText> OutFilter;
515 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : CustomTextFilters)
517   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
518   Если (FilterName.Equals(InFilterName, ESearchCase::IgnoreCase))
520     Записывает в OutFilter значение CustomTextFilter
521     Выходит из ближайшего цикла или switch — break;
525 Возвращает OutFilter
```

<a id="sym-1088421"></a>

## FSequencerFilterBar::HasAnyFiltersEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 528 · function

```
bool FSequencerFilterBar::HasAnyFiltersEnabled() const
```

AST · строки 528–531

```
530 Возвращает HasEnabledCommonFilters() || HasEnabledCustomTextFilters() || AnyInternalFilterActive()
```

<a id="sym-1088422"></a>

## FSequencerFilterBar::IsFilterActiveByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 533 · function

```
bool FSequencerFilterBar::IsFilterActiveByDisplayName(const FString & InFilterName) const
```

AST · строки 533–540

```
535 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(InFilterName))
537   Возвращает IsFilterActive(Filter.ToSharedRef())
539 Возвращает false
```

<a id="sym-1088423"></a>

## FSequencerFilterBar::IsFilterEnabledByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 542 · function

```
bool FSequencerFilterBar::IsFilterEnabledByDisplayName(const FString & InFilterName) const
```

AST · строки 542–549

```
544 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(InFilterName))
546   Возвращает IsFilterEnabled(Filter.ToSharedRef())
548 Возвращает false
```

<a id="sym-1088424"></a>

## FSequencerFilterBar::SetFilterActiveByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 551 · function

```
bool FSequencerFilterBar::SetFilterActiveByDisplayName(const FString & InFilterName,const bool bInActive,const bool bInRequestFilterUpdate)
```

AST · строки 551–564

```
553 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(InFilterName))
555   Возвращает SetFilterActive(Filter.ToSharedRef(), bInActive, bInRequestFilterUpdate)
558 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindCustomTextFilterByDisplayName(InFilterName))
560   Возвращает SetFilterActive(Filter.ToSharedRef(), bInActive, bInRequestFilterUpdate)
563 Возвращает false
```

<a id="sym-1088425"></a>

## FSequencerFilterBar::SetFilterEnabledByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 566 · function

```
bool FSequencerFilterBar::SetFilterEnabledByDisplayName(const FString & InFilterName,const bool bInEnabled,const bool bInRequestFilterUpdate)
```

AST · строки 566–579

```
568 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(InFilterName))
570   Возвращает SetFilterEnabled(Filter.ToSharedRef(), bInEnabled, bInRequestFilterUpdate)
573 Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindCustomTextFilterByDisplayName(InFilterName))
575   Возвращает SetFilterEnabled(Filter.ToSharedRef(), bInEnabled, bInRequestFilterUpdate)
578 Возвращает false
```

<a id="sym-1088426"></a>

## FSequencerFilterBar::AnyCommonFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 581 · function

```
bool FSequencerFilterBar::AnyCommonFilterActive() const
```

AST · строки 581–597

```
583 Объявляет — bool bOutActiveFilter = false;
585 Вызывает CommonFilters->ForEachFilter([this, &bOutActiveFilter] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { bOutActiveFilter = true; return false; } return true; })
596 Возвращает bOutActiveFilter
```

<a id="sym-1088427"></a>

## FSequencerFilterBar::AnyCommonFilterActive::__anon8e9ca81e0b02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 587 · function

```
FSequencerFilterBar::AnyCommonFilterActive::__anon8e9ca81e0b02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 587–594

```
585 Захват лямбды — [this, &bOutActiveFilter]
588 Если (IsFilterActive(InFilter))
590   Записывает в bOutActiveFilter значение true
591   Возвращает false
593 Возвращает true
```

<a id="sym-1088428"></a>

## FSequencerFilterBar::AnyInternalFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 599 · function

```
bool FSequencerFilterBar::AnyInternalFilterActive() const
```

AST · строки 599–604

```
601 Объявляет — const bool bLevelFilterActive = LevelFilter->HasHiddenLevels();
602 Объявляет — const bool bGroupFilterActive = GroupFilter->HasActiveGroupFilter();
603 Возвращает bLevelFilterActive || bGroupFilterActive
```

<a id="sym-1088429"></a>

## FSequencerFilterBar::HasAnyFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 606 · function

```
bool FSequencerFilterBar::HasAnyFilterActive(const bool bCheckTextFilter,const bool bInCheckHideIsolateFilter,const bool bInCheckCommonFilters,const bool bInCheckInternalFilters,const bool bInCheckCustomTextFilters) const
```

AST · строки 606–628

```
612 Если (bFiltersMuted)
614   Возвращает false
617 Объявляет — const bool bTextFilterActive = bCheckTextFilter && TextFilter->IsActive();
618 Объявляет — const bool bHideIsolateFilterActive = bInCheckHideIsolateFilter && HideIsolateFilter->IsActive();
619 Объявляет — const bool bCommonFilterActive = bInCheckCommonFilters && AnyCommonFilterActive();
620 Объявляет — const bool bInternalFilterActive = bInCheckInternalFilters && AnyInternalFilterActive();
621 Объявляет — const bool bCustomTextFilterActive = bInCheckCustomTextFilters && AnyCustomTextFilterActive();
623 Возвращает bTextFilterActive || bHideIsolateFilterActive || bCommonFilterActive || bInternalFilterActive || bCustomTextFilterActive
```

<a id="sym-1088430"></a>

## FSequencerFilterBar::IsFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 630 · function

```
bool FSequencerFilterBar::IsFilterActive(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

AST · строки 630–642

```
632 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
633 Если (!SequencerSettings)
635   Возвращает false
638 Объявляет — const FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
640 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
641 Возвращает Config.IsFilterActive(FilterName)
```

<a id="sym-1088431"></a>

## FSequencerFilterBar::SetFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 644 · function

```
bool FSequencerFilterBar::SetFilterActive(const TSharedRef<FSequencerTrackFilter> & InFilter,const bool bInActive,const bool bInRequestFilterUpdate)
```

AST · строки 644–676

```
646 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
647 Если (!SequencerSettings)
649   Возвращает false
652 Объявляет — const bool bNewActive = InFilter->IsInverseFilter() ? !bInActive : bInActive;
654 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), true);
656 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
657 Объявляет — const bool bSuccess = Config.SetFilterActive(FilterName, bNewActive);
659 Если (bSuccess)
661   Вызывает SequencerSettings->SaveConfig()
663   Вызывает InFilter->SetActive(bNewActive)
665   Объявляет — const ESequencerFilterChange FilterChangeType = bNewActive ? ESequencerFilterChange::Activate : ESequencerFilterChange::Deactivate;
667   Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, InFilter)
669   Если (bInRequestFilterUpdate)
671     Вызывает RequestFilterUpdate()
675 Возвращает bSuccess
```

<a id="sym-1088432"></a>

## FSequencerFilterBar::EnableAllFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 678 · function

```
void FSequencerFilterBar::EnableAllFilters(const bool bInEnable,const TArray<FString> & InExceptionFilterNames)
```

AST · строки 678–697

```
680 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> ExceptionFilters;
681 Объявляет — TArray<TSharedRef<FSequencerTrackFilter_CustomText>> ExceptionCustomTextFilters;
683 Перебор — for (const FString& FilterName : InExceptionFilterNames)
685   Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(FilterName))
687     Вызывает ExceptionFilters.Add(Filter.ToSharedRef())
689   Иначе
689     Если (const TSharedPtr<FSequencerTrackFilter_CustomText> CustomTextFilter = FindCustomTextFilterByDisplayName(FilterName))
691       Вызывает ExceptionCustomTextFilters.Add(CustomTextFilter.ToSharedRef())
695 Вызывает EnableFilters(bInEnable, {}, ExceptionFilters)
696 Вызывает EnableCustomTextFilters(bInEnable, ExceptionCustomTextFilters)
```

<a id="sym-1088433"></a>

## FSequencerFilterBar::GetCommonFiltersImpl

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 699 · function

```
void FSequencerFilterBar::GetCommonFiltersImpl(TArray<TSharedPtr<void>> & OutTypeErasedFilters) const
```

AST · строки 699–705

```
701 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : CommonFilters->GetAllFilters())
703   Вызывает OutTypeErasedFilters.Add(Filter)
```

<a id="sym-1088434"></a>

## FSequencerFilterBar::ActivateCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 707 · function

```
void FSequencerFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<FString> & InExceptionFilterNames)
```

AST · строки 707–720

```
709 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> ExceptionFilters;
711 Перебор — for (const FString& FilterName : InExceptionFilterNames)
713   Если (const TSharedPtr<FSequencerTrackFilter> Filter = FindFilterByDisplayName(FilterName))
715     Вызывает ExceptionFilters.Add(Filter.ToSharedRef())
719 Возвращает ActivateCommonFilters(bInActivate, {}, ExceptionFilters)
```

<a id="sym-1088435"></a>

## FSequencerFilterBar::ActivateCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 722 · function

```
void FSequencerFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<TSharedRef<FFilterCategory>> InMatchCategories,const TArray<TSharedRef<FSequencerTrackFilter>> & InExceptions)
```

AST · строки 722–767

```
726 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
727 Если (!SequencerSettings)
729   Завершает вызов без значения
732 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
734 Объявляет — bool bNeedsSave = false;
736 Вызывает CommonFilters->ForEachFilter([this, bInActivate, &InExceptions, &Config, &bNeedsSave] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (InExceptions.Contains(InFilter)) { return true; } const FString FilterName = InFilter->GetDisplayName().ToString(); if (Config.SetFilterActive(FilterName, bInActivate)) { const ESequencerFilterChange FilterChangeType = bInActivate ? ESequencerFilterChange::Activate : ESequencerFilterChange::Deactivate; FiltersChangedEvent.Broadcast(FilterChangeType, InFilter); InFilter->SetActive(bInActivate); bNeedsSave = true; } return true; } , InMatchCategories)
761 Если (bNeedsSave)
763   Вызывает SequencerSettings->SaveConfig()
766 Вызывает RequestFilterUpdate()
```

<a id="sym-1088436"></a>

## FSequencerFilterBar::ActivateCommonFilters::__anon8e9ca81e0c02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 738 · function

```
FSequencerFilterBar::ActivateCommonFilters::__anon8e9ca81e0c02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 738–758

```
736 Захват лямбды — [this, bInActivate, &InExceptions, &Config, &bNeedsSave]
739 Если (InExceptions.Contains(InFilter))
741   Возвращает true
744 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
745 Если (Config.SetFilterActive(FilterName, bInActivate))
747   Объявляет — const ESequencerFilterChange FilterChangeType = bInActivate ? ESequencerFilterChange::Activate : ESequencerFilterChange::Deactivate;
750   Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, InFilter)
752   Вызывает InFilter->SetActive(bInActivate)
754   Записывает в bNeedsSave значение true
757 Возвращает true
```

<a id="sym-1088437"></a>

## FSequencerFilterBar::AreAllEnabledFiltersActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 769 · function

```
bool FSequencerFilterBar::AreAllEnabledFiltersActive(const bool bInActive,const TArray<FString> InExceptionFilterNames) const
```

AST · строки 769–802

```
771 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>> EnabledFilters = GetEnabledFilters();
772 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : EnabledFilters)
774   Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
775   Если (InExceptionFilterNames.Contains(FilterName))
777     Переходит к следующей итерации — continue;
780   Если (IsFilterActive(Filter) != bInActive)
782     Возвращает false
786 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> EnabledCustomTextFilters = GetEnabledCustomTextFilters();
787 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : EnabledCustomTextFilters)
789   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
790   Если (InExceptionFilterNames.Contains(FilterName))
792     Переходит к следующей итерации — continue;
795   Если (IsFilterActive(CustomTextFilter) != bInActive)
797     Возвращает false
801 Возвращает true
```

<a id="sym-1088438"></a>

## FSequencerFilterBar::ActivateAllEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 804 · function

```
void FSequencerFilterBar::ActivateAllEnabledFilters(const bool bInActivate,const TArray<FString> InExceptionFilterNames)
```

AST · строки 804–835

```
806 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>> EnabledFilters = GetEnabledFilters();
807 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : EnabledFilters)
809   Объявляет — const FString FilterName = Filter->GetDisplayName().ToString();
810   Если (InExceptionFilterNames.Contains(FilterName))
812     Переходит к следующей итерации — continue;
815   Если (IsFilterActive(Filter) != bInActivate)
817     Вызывает SetFilterActive(Filter, bInActivate)
821 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> EnabledCustomTextFilters = GetEnabledCustomTextFilters();
822 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : EnabledCustomTextFilters)
824   Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
825   Если (InExceptionFilterNames.Contains(FilterName))
827     Переходит к следующей итерации — continue;
830   Если (IsFilterActive(CustomTextFilter) != bInActivate)
832     Вызывает SetFilterActive(CustomTextFilter, bInActivate)
```

<a id="sym-1088439"></a>

## FSequencerFilterBar::ToggleActivateAllEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 837 · function

```
void FSequencerFilterBar::ToggleActivateAllEnabledFilters()
```

AST · строки 837–841

```
839 Объявляет — const bool bNewActive = !AreAllEnabledFiltersActive(true, {});
840 Вызывает ActivateAllEnabledFilters(bNewActive, {})
```

<a id="sym-1088440"></a>

## FSequencerFilterBar::GetActiveFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 843 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetActiveFilters() const
```

AST · строки 843–858

```
845 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> OutFilters;
847 Вызывает CommonFilters->ForEachFilter([this, &OutFilters] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { OutFilters.Add(InFilter); } return true; })
857 Возвращает OutFilters
```

<a id="sym-1088441"></a>

## FSequencerFilterBar::GetActiveFilters::__anon8e9ca81e0d02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 849 · function

```
FSequencerFilterBar::GetActiveFilters::__anon8e9ca81e0d02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 849–855

```
847 Захват лямбды — [this, &OutFilters]
850 Если (IsFilterActive(InFilter))
852   Вызывает OutFilters.Add(InFilter)
854 Возвращает true
```

<a id="sym-1088442"></a>

## FSequencerFilterBar::HasEnabledCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 860 · function

```
bool FSequencerFilterBar::HasEnabledCommonFilters() const
```

AST · строки 860–892

```
862 Объявляет — bool bOutReturn = false;
864 Вызывает CommonFilters->ForEachFilter([this, &bOutReturn] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterEnabled(InFilter)) { bOutReturn = true; return false; } return true; })
875 Если (bOutReturn)
877   Возвращает true
880 Вызывает InternalFilters->ForEachFilter([this, &bOutReturn] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterEnabled(InFilter)) { bOutReturn = true; return false; } return true; })
891 Возвращает bOutReturn
```

<a id="sym-1088443"></a>

## FSequencerFilterBar::HasEnabledCommonFilters::__anon8e9ca81e0e02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 866 · function

```
FSequencerFilterBar::HasEnabledCommonFilters::__anon8e9ca81e0e02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 866–873

```
864 Захват лямбды — [this, &bOutReturn]
867 Если (IsFilterEnabled(InFilter))
869   Записывает в bOutReturn значение true
870   Возвращает false
872 Возвращает true
```

<a id="sym-1088444"></a>

## FSequencerFilterBar::HasEnabledCommonFilters::__anon8e9ca81e0f02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 882 · function

```
FSequencerFilterBar::HasEnabledCommonFilters::__anon8e9ca81e0f02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 882–889

```
880 Захват лямбды — [this, &bOutReturn]
883 Если (IsFilterEnabled(InFilter))
885   Записывает в bOutReturn значение true
886   Возвращает false
888 Возвращает true
```

<a id="sym-1088445"></a>

## FSequencerFilterBar::HasEnabledFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 894 · function

```
bool FSequencerFilterBar::HasEnabledFilter(const TArray<TSharedRef<FSequencerTrackFilter>> & InFilters) const
```

AST · строки 894–907

```
896 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>>& Filters = InFilters.IsEmpty() ? GetCommonFilters() : InFilters;
898 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : Filters)
900   Если (IsFilterEnabled(Filter))
902     Возвращает true
906 Возвращает false
```

<a id="sym-1088446"></a>

## FSequencerFilterBar::HasAnyFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 909 · function

```
bool FSequencerFilterBar::HasAnyFilterEnabled() const
```

AST · строки 909–916

```
911 Объявляет — const bool bCommonFilterEnabled = HasEnabledCommonFilters();
912 Объявляет — const bool bCustomTextFilterEnabled = HasEnabledCustomTextFilters();
914 Возвращает bCommonFilterEnabled || bCustomTextFilterEnabled
```

<a id="sym-1088447"></a>

## FSequencerFilterBar::IsFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 918 · function

```
bool FSequencerFilterBar::IsFilterEnabled(TSharedRef<FSequencerTrackFilter> InFilter) const
```

AST · строки 918–930

```
920 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
921 Если (!SequencerSettings)
923   Возвращает false
926 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
928 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
929 Возвращает Config.IsFilterEnabled(FilterName)
```

<a id="sym-1088448"></a>

## FSequencerFilterBar::SetFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 932 · function

```
bool FSequencerFilterBar::SetFilterEnabled(const TSharedRef<FSequencerTrackFilter> InFilter,const bool bInEnabled,const bool bInRequestFilterUpdate)
```

AST · строки 932–965

```
934 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
935 Если (!SequencerSettings)
937   Возвращает false
940 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), true);
942 Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
943 Объявляет — const bool bSuccess = Config.SetFilterEnabled(FilterName, bInEnabled);
945 Если (bSuccess)
947   Вызывает SequencerSettings->SaveConfig()
949   Объявляет — const ESequencerFilterChange FilterChangeType = bInEnabled ? ESequencerFilterChange::Enable : ESequencerFilterChange::Disable;
951   Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, InFilter)
953   Если (!bInEnabled && IsFilterActive(InFilter))
955     Вызывает InFilter->SetActive(false)
958   Если (bInRequestFilterUpdate)
960     Вызывает RequestFilterUpdate()
964 Возвращает bSuccess
```

<a id="sym-1088449"></a>

## FSequencerFilterBar::EnableFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 967 · function

```
void FSequencerFilterBar::EnableFilters(const bool bInEnable,const TArray<TSharedRef<FFilterCategory>> InMatchCategories,const TArray<TSharedRef<FSequencerTrackFilter>> InExceptions)
```

AST · строки 967–1004

```
971 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
972 Если (!SequencerSettings)
974   Завершает вызов без значения
977 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), true);
979 Вызывает CommonFilters->ForEachFilter([this, bInEnable, &InExceptions, &Config] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (InExceptions.IsEmpty() || !InExceptions.Contains(InFilter)) { const FString FilterName = InFilter->GetDisplayName().ToString(); if (Config.SetFilterEnabled(FilterName, bInEnable)) { const ESequencerFilterChange FilterChangeType = bInEnable ? ESequencerFilterChange::Enable : ESequencerFilterChange::Disable; FiltersChangedEvent.Broadcast(FilterChangeType, InFilter); if (!bInEnable && IsFilterActive(InFilter)) { InFilter->SetActive(false); } } } return true; } , InMatchCategories)
1001 Вызывает SequencerSettings->SaveConfig()
1003 Вызывает RequestFilterUpdate()
```

<a id="sym-1088450"></a>

## FSequencerFilterBar::EnableFilters::__anon8e9ca81e1002

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 981 · function

```
FSequencerFilterBar::EnableFilters::__anon8e9ca81e1002(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 981–998

```
979 Захват лямбды — [this, bInEnable, &InExceptions, &Config]
982 Если (InExceptions.IsEmpty() || !InExceptions.Contains(InFilter))
984   Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
985   Если (Config.SetFilterEnabled(FilterName, bInEnable))
987     Объявляет — const ESequencerFilterChange FilterChangeType = bInEnable ? ESequencerFilterChange::Enable : ESequencerFilterChange::Disable;
989     Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, InFilter)
991     Если (!bInEnable && IsFilterActive(InFilter))
993       Вызывает InFilter->SetActive(false)
997 Возвращает true
```

<a id="sym-1088451"></a>

## FSequencerFilterBar::ToggleFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1006 · function

```
void FSequencerFilterBar::ToggleFilterEnabled(const TSharedRef<FSequencerTrackFilter> InFilter)
```

AST · строки 1006–1009

```
1008 Вызывает SetFilterEnabled(InFilter, !IsFilterEnabled(InFilter), true)
```

<a id="sym-1088452"></a>

## FSequencerFilterBar::GetEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1011 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetEnabledFilters() const
```

AST · строки 1011–1026

```
1013 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> OutFilters;
1015 Вызывает CommonFilters->ForEachFilter([this, &OutFilters] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterEnabled(InFilter)) { OutFilters.Add(InFilter); } return true; })
1025 Возвращает OutFilters
```

<a id="sym-1088453"></a>

## FSequencerFilterBar::GetEnabledFilters::__anon8e9ca81e1102

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1017 · function

```
FSequencerFilterBar::GetEnabledFilters::__anon8e9ca81e1102(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1017–1023

```
1015 Захват лямбды — [this, &OutFilters]
1018 Если (IsFilterEnabled(InFilter))
1020   Вызывает OutFilters.Add(InFilter)
1022 Возвращает true
```

<a id="sym-1088454"></a>

## FSequencerFilterBar::HasAnyCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1028 · function

```
bool FSequencerFilterBar::HasAnyCommonFilters() const
```

AST · строки 1028–1031

```
1030 Возвращает !CommonFilters->IsEmpty()
```

<a id="sym-1088455"></a>

## FSequencerFilterBar::AddFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1033 · function

```
bool FSequencerFilterBar::AddFilter(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 1033–1038

```
1035 Объявляет — const bool bSuccess = CommonFilters->Add(InFilter) == 1;
1037 Возвращает bSuccess
```

<a id="sym-1088456"></a>

## FSequencerFilterBar::RemoveFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1040 · function

```
bool FSequencerFilterBar::RemoveFilter(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 1040–1050

```
1042 Объявляет — const bool bSuccess = CommonFilters->Remove(InFilter) == 1;
1044 Если (bSuccess)
1046   Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Disable, InFilter)
1049 Возвращает bSuccess
```

<a id="sym-1088457"></a>

## FSequencerFilterBar::GetFilterDisplayNames

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1052 · function

```
TArray<FText> FSequencerFilterBar::GetFilterDisplayNames() const
```

Возвращает результат CommonFilters->GetFilterDisplayNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает CommonFilters->GetFilterDisplayNames()
```

<a id="sym-1088458"></a>

## FSequencerFilterBar::GetCustomTextFilterNames

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1057 · function

```
TArray<FText> FSequencerFilterBar::GetCustomTextFilterNames() const
```

AST · строки 1057–1068

```
1059 Объявляет — TArray<FText> OutLabels;
1061 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1063   Объявляет — const FCustomTextFilterData TextFilterData = CustomTextFilter->CreateCustomTextFilterData();
1064   Вызывает OutLabels.Add(TextFilterData.FilterLabel)
1067 Возвращает OutLabels
```

<a id="sym-1088459"></a>

## FSequencerFilterBar::GetTotalDisplayNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1070 · function

```
int32 FSequencerFilterBar::GetTotalDisplayNodeCount() const
```

Возвращает результат FilterData.GetTotalNodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает FilterData.GetTotalNodeCount()
```

<a id="sym-1088460"></a>

## FSequencerFilterBar::GetFilteredDisplayNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1075 · function

```
int32 FSequencerFilterBar::GetFilteredDisplayNodeCount() const
```

Возвращает результат FilterData.GetDisplayNodeCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1075–1078

```
1077 Возвращает FilterData.GetDisplayNodeCount()
```

<a id="sym-1088461"></a>

## FSequencerFilterBar::GetCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1080 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetCommonFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

Возвращает результат CommonFilters->GetAllFilters с аргументами InCategories. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1080–1083

```
1082 Возвращает CommonFilters->GetAllFilters(InCategories)
```

<a id="sym-1088462"></a>

## FSequencerFilterBar::AnyCustomTextFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1085 · function

```
bool FSequencerFilterBar::AnyCustomTextFilterActive() const
```

AST · строки 1085–1096

```
1087 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1089   Если (IsFilterActive(Filter))
1091     Возвращает true
1095 Возвращает false
```

<a id="sym-1088463"></a>

## FSequencerFilterBar::HasEnabledCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1098 · function

```
bool FSequencerFilterBar::HasEnabledCustomTextFilters() const
```

AST · строки 1098–1108

```
1100 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1102   Если (IsFilterEnabled(Filter))
1104     Возвращает true
1107 Возвращает false
```

<a id="sym-1088464"></a>

## FSequencerFilterBar::GetAllCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1110 · function

```
TArray<TSharedRef<FSequencerTrackFilter_CustomText>> FSequencerFilterBar::GetAllCustomTextFilters() const
```

AST · строки 1110–1113

```
1112 Возвращает CustomTextFilters
```

<a id="sym-1088465"></a>

## FSequencerFilterBar::AddCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1115 · function

```
bool FSequencerFilterBar::AddCustomTextFilter(const TSharedRef<FSequencerTrackFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

AST · строки 1115–1138

```
1117 Если (CustomTextFilters.Add(InFilter) != 1)
1119   Возвращает false
1122 Если (bInAddToConfig)
1124   Если (USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings())
1126     Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
1128     Если (Config.AddCustomTextFilter(InFilter->CreateCustomTextFilterData()))
1130       Вызывает SequencerSettings->SaveConfig()
1135 Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Activate, InFilter)
1137 Возвращает true
```

<a id="sym-1088466"></a>

## FSequencerFilterBar::RemoveCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1140 · function

```
bool FSequencerFilterBar::RemoveCustomTextFilter(const TSharedRef<FSequencerTrackFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

AST · строки 1140–1164

```
1142 Если (CustomTextFilters.Remove(InFilter) != 1)
1144   Возвращает false
1147 Если (bInAddToConfig)
1149   Если (USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings())
1151     Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
1153     Объявляет — const FString FilterName = InFilter->GetDisplayName().ToString();
1154     Если (Config.RemoveCustomTextFilter(FilterName))
1156       Вызывает SequencerSettings->SaveConfig()
1161 Вызывает FiltersChangedEvent.Broadcast(ESequencerFilterChange::Disable, InFilter)
1163 Возвращает true
```

<a id="sym-1088467"></a>

## FSequencerFilterBar::ActivateCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1166 · function

```
void FSequencerFilterBar::ActivateCustomTextFilters(const bool bInActivate,const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> InExceptions)
```

AST · строки 1166–1198

```
1168 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
1169 Если (!SequencerSettings)
1171   Завершает вызов без значения
1174 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
1176 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1178   Если (InExceptions.IsEmpty() || !InExceptions.Contains(CustomTextFilter))
1180     Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
1181     Если (Config.SetFilterActive(FilterName, bInActivate))
1183       Если (!bInActivate && IsFilterActive(CustomTextFilter))
1185         Вызывает CustomTextFilter->SetActive(false)
1188       Объявляет — const ESequencerFilterChange FilterChangeType = bInActivate ? ESequencerFilterChange::Activate : ESequencerFilterChange::Deactivate;
1190       Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, CustomTextFilter)
1195 Вызывает SequencerSettings->SaveConfig()
1197 Вызывает RequestFilterUpdate()
```

<a id="sym-1088468"></a>

## FSequencerFilterBar::EnableCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1200 · function

```
void FSequencerFilterBar::EnableCustomTextFilters(const bool bInEnable,const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> InExceptions)
```

AST · строки 1200–1232

```
1202 Объявляет — USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
1203 Если (!SequencerSettings)
1205   Завершает вызов без значения
1208 Объявляет — FSequencerFilterBarConfig& Config = SequencerSettings->FindOrAddTrackFilterBar(GetIdentifier(), false);
1210 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1212   Если (InExceptions.IsEmpty() || !InExceptions.Contains(CustomTextFilter))
1214     Объявляет — const FString FilterName = CustomTextFilter->GetDisplayName().ToString();
1215     Если (Config.SetFilterEnabled(FilterName, bInEnable))
1217       Если (!bInEnable && IsFilterActive(CustomTextFilter))
1219         Вызывает CustomTextFilter->SetActive(false)
1222       Объявляет — const ESequencerFilterChange FilterChangeType = bInEnable ? ESequencerFilterChange::Enable : ESequencerFilterChange::Disable;
1224       Вызывает FiltersChangedEvent.Broadcast(FilterChangeType, CustomTextFilter)
1229 Вызывает SequencerSettings->SaveConfig()
1231 Вызывает RequestFilterUpdate()
```

<a id="sym-1088469"></a>

## FSequencerFilterBar::GetEnabledCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1234 · function

```
TArray<TSharedRef<FSequencerTrackFilter_CustomText>> FSequencerFilterBar::GetEnabledCustomTextFilters() const
```

AST · строки 1234–1247

```
1236 Объявляет — TArray<TSharedRef<FSequencerTrackFilter_CustomText>> OutFilters;
1238 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& CustomTextFilter : CustomTextFilters)
1240   Если (IsFilterEnabled(CustomTextFilter))
1242     Вызывает OutFilters.Add(CustomTextFilter)
1246 Возвращает OutFilters
```

<a id="sym-1088470"></a>

## FSequencerFilterBar::GetFilterCategories

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1249 · function

```
TSet<TSharedRef<FFilterCategory>> FSequencerFilterBar::GetFilterCategories(const TSet<TSharedRef<FSequencerTrackFilter>> * InFilters) const
```

Возвращает результат CommonFilters->GetCategories с аргументами InFilters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1249–1252

```
1251 Возвращает CommonFilters->GetCategories(InFilters)
```

<a id="sym-1088471"></a>

## FSequencerFilterBar::GetConfigCategories

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1254 · function

```
TSet<TSharedRef<FFilterCategory>> FSequencerFilterBar::GetConfigCategories() const
```

AST · строки 1254–1257

```
1256 Возвращает { ClassTypeCategory, ComponentTypeCategory, MiscCategory }
```

<a id="sym-1088472"></a>

## FSequencerFilterBar::GetClassTypeCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1259 · function

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetClassTypeCategory() const
```

AST · строки 1259–1262

```
1261 Возвращает ClassTypeCategory
```

<a id="sym-1088473"></a>

## FSequencerFilterBar::GetComponentTypeCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1264 · function

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetComponentTypeCategory() const
```

AST · строки 1264–1267

```
1266 Возвращает ComponentTypeCategory
```

<a id="sym-1088474"></a>

## FSequencerFilterBar::GetMiscCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1269 · function

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetMiscCategory() const
```

AST · строки 1269–1272

```
1271 Возвращает MiscCategory
```

<a id="sym-1088475"></a>

## FSequencerFilterBar::HasActiveLevelFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1274 · function

```
bool FSequencerFilterBar::HasActiveLevelFilter() const
```

Возвращает результат LevelFilter->HasHiddenLevels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1274–1277

```
1276 Возвращает LevelFilter->HasHiddenLevels()
```

<a id="sym-1088476"></a>

## FSequencerFilterBar::HasAllLevelFiltersActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1279 · function

```
bool FSequencerFilterBar::HasAllLevelFiltersActive() const
```

Возвращает результат LevelFilter->HasAllLevelsHidden без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1282

```
1281 Возвращает LevelFilter->HasAllLevelsHidden()
```

<a id="sym-1088477"></a>

## FSequencerFilterBar::GetActiveLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1284 · function

```
const TSet<FString> & FSequencerFilterBar::GetActiveLevelFilters() const
```

Возвращает результат LevelFilter->GetHiddenLevels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1284–1287

```
1286 Возвращает LevelFilter->GetHiddenLevels()
```

<a id="sym-1088478"></a>

## FSequencerFilterBar::ActivateLevelFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1289 · function

```
void FSequencerFilterBar::ActivateLevelFilter(const FString & InLevelName,const bool bInActivate)
```

AST · строки 1289–1299

```
1291 Если (bInActivate)
1293   Вызывает LevelFilter->UnhideLevel(InLevelName)
1295 Иначе
1297   Вызывает LevelFilter->HideLevel(InLevelName)
```

<a id="sym-1088479"></a>

## FSequencerFilterBar::IsLevelFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1301 · function

```
bool FSequencerFilterBar::IsLevelFilterActive(const FString InLevelName) const
```

AST · строки 1301–1304

```
1303 Возвращает !LevelFilter->IsLevelHidden(InLevelName)
```

<a id="sym-1088480"></a>

## FSequencerFilterBar::EnableAllLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1306 · function

```
void FSequencerFilterBar::EnableAllLevelFilters(const bool bInEnable)
```

Передаёт управление LevelFilter->HideAllLevels с аргументами !bInEnable. Сам вызов записан как отдельная инструкция.

AST · строки 1306–1309

```
1308 Вызывает LevelFilter->HideAllLevels(!bInEnable)
```

<a id="sym-1088481"></a>

## FSequencerFilterBar::CanEnableAllLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1311 · function

```
bool FSequencerFilterBar::CanEnableAllLevelFilters(const bool bInEnable)
```

Возвращает результат LevelFilter->CanHideAllLevels с аргументами !bInEnable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1311–1314

```
1313 Возвращает LevelFilter->CanHideAllLevels(!bInEnable)
```

<a id="sym-1088482"></a>

## FSequencerFilterBar::EnableAllGroupFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1316 · function

```
void FSequencerFilterBar::EnableAllGroupFilters(const bool bInEnable)
```

AST · строки 1316–1334

```
1318 Объявляет — UMovieSceneSequence* const FocusedMovieSequence = Sequencer.GetFocusedMovieSceneSequence();
1319 Если (!FocusedMovieSequence)
1321   Завершает вызов без значения
1324 Объявляет — UMovieScene* const FocusedMovieScene = FocusedMovieSequence->GetMovieScene();
1325 Если (!FocusedMovieScene)
1327   Завершает вызов без значения
1330 Перебор — for (UMovieSceneNodeGroup* const NodeGroup : FocusedMovieScene->GetNodeGroups())
1332   Вызывает NodeGroup->SetEnableFilter(bInEnable)
```

<a id="sym-1088483"></a>

## FSequencerFilterBar::IsGroupFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1336 · function

```
bool FSequencerFilterBar::IsGroupFilterActive() const
```

Возвращает результат GroupFilter->HasActiveGroupFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1336–1339

```
1338 Возвращает GroupFilter->HasActiveGroupFilter()
```

<a id="sym-1088484"></a>

## FSequencerFilterBar::PassesAnyCommonFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1341 · function

```
bool FSequencerFilterBar::PassesAnyCommonFilter(const TViewModelPtr<IOutlinerExtension> & InNode)
```

AST · строки 1341–1376

```
1343 Объявляет — UMovieSceneSequence* const FocusedSequence = Sequencer.GetFocusedMovieSceneSequence();
1344 Если (!FocusedSequence)
1346   Возвращает true
1349 Объявляет — bool bPassedAnyFilters = false;
1350 Объявляет — bool bAnyFilterActive = false;
1353 Вызывает CommonFilters->ForEachFilter([this, &InNode, &bPassedAnyFilters, &bAnyFilterActive, FocusedSequence] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { bAnyFilterActive = true; if (InFilter->PassesFilter(InNode)) { bPassedAnyFilters = true; return false; // Stop processing filters } } return true; })
1370 Если (!bAnyFilterActive)
1372   Возвращает true
1375 Возвращает bPassedAnyFilters
```

<a id="sym-1088485"></a>

## FSequencerFilterBar::PassesAnyCommonFilter::__anon8e9ca81e1202

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1355 · function

```
FSequencerFilterBar::PassesAnyCommonFilter::__anon8e9ca81e1202(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1355–1368

```
1353 Захват лямбды — [this, &InNode, &bPassedAnyFilters, &bAnyFilterActive, FocusedSequence]
1356 Если (IsFilterActive(InFilter))
1358   Записывает в bAnyFilterActive значение true
1360   Если (InFilter->PassesFilter(InNode))
1362     Записывает в bPassedAnyFilters значение true
1363     Возвращает false
1367 Возвращает true
```

<a id="sym-1088486"></a>

## FSequencerFilterBar::PassesAllInternalFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1378 · function

```
bool FSequencerFilterBar::PassesAllInternalFilters(const TViewModelPtr<IOutlinerExtension> & InNode)
```

AST · строки 1378–1400

```
1380 Объявляет — UMovieSceneSequence* const FocusedSequence = Sequencer.GetFocusedMovieSceneSequence();
1381 Если (!FocusedSequence)
1383   Возвращает true
1386 Объявляет — bool bPassedAllFilters = true;
1388 Вызывает InternalFilters->ForEachFilter([this, &InNode, &bPassedAllFilters, FocusedSequence] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (!InFilter->PassesFilter(InNode)) { bPassedAllFilters = false; return false; // Stop processing filters } return true; })
1399 Возвращает bPassedAllFilters
```

<a id="sym-1088487"></a>

## FSequencerFilterBar::PassesAllInternalFilters::__anon8e9ca81e1302

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1390 · function

```
FSequencerFilterBar::PassesAllInternalFilters::__anon8e9ca81e1302(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1390–1397

```
1388 Захват лямбды — [this, &InNode, &bPassedAllFilters, FocusedSequence]
1391 Если (!InFilter->PassesFilter(InNode))
1393   Записывает в bPassedAllFilters значение false
1394   Возвращает false
1396 Возвращает true
```

<a id="sym-1088488"></a>

## FSequencerFilterBar::PassesAllCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1402 · function

```
bool FSequencerFilterBar::PassesAllCustomTextFilters(const TViewModelPtr<IOutlinerExtension> & InNode)
```

AST · строки 1402–1416

```
1404 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1406   Если (IsFilterActive(Filter))
1408     Если (!Filter->PassesFilter(InNode))
1410       Возвращает false
1415 Возвращает true
```

<a id="sym-1088489"></a>

## FSequencerFilterBar::GetWorld

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1418 · function

```
UWorld * FSequencerFilterBar::GetWorld() const
```

AST · строки 1418–1425

```
1420 Если (UObject* const PlaybackContext = Sequencer.GetPlaybackContext())
1422   Возвращает PlaybackContext->GetWorld()
1424 Возвращает nullptr
```

<a id="sym-1088490"></a>

## FSequencerFilterBar::PreFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1427 · function

```
void FSequencerFilterBar::PreFilter() const
```

AST · строки 1427–1458

```
1429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSequencerFilterBar::PreFilter)
1431 Объявляет — const auto PreFilter = [this](const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { InFilter->OnPreFilter(); } };
1439 Объявляет — const auto PreFilterCollection = [PreFilter](const TSharedRef<FSequencerTrackFilterCollection>& InCollection) { InCollection->ForEachFilter([PreFilter] (const TSharedRef<FSequencerTrackFilter>& InFilter) { PreFilter(InFilter); return true; }); };
1449 Вызывает PreFilterCollection(CommonFilters)
1450 Вызывает PreFilterCollection(InternalFilters)
1452 Вызывает PreFilter(TextFilter)
1453 Вызывает PreFilter(HideIsolateFilter)
1454 Вызывает PreFilter(LevelFilter)
1455 Вызывает PreFilter(GroupFilter)
1456 Вызывает PreFilter(SelectedFilter)
1457 Вызывает PreFilter(ModifiedFilter)
```

<a id="sym-1088491"></a>

## FSequencerFilterBar::PreFilter::__anon8e9ca81e1402

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1432 · function

```
FSequencerFilterBar::PreFilter::__anon8e9ca81e1402(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1432–1437

```
1431 Захват лямбды — [this]
1433 Если (IsFilterActive(InFilter))
1435   Вызывает InFilter->OnPreFilter()
```

<a id="sym-1088492"></a>

## FSequencerFilterBar::PreFilter::__anon8e9ca81e1502

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1440 · function

```
FSequencerFilterBar::PreFilter::__anon8e9ca81e1502(const TSharedRef<FSequencerTrackFilterCollection>& InCollection)
```

Лямбда AST · строки 1440–1447

```
1439 Захват лямбды — [PreFilter]
1441 Вызывает InCollection->ForEachFilter([PreFilter] (const TSharedRef<FSequencerTrackFilter>& InFilter) { PreFilter(InFilter); return true; })
```

<a id="sym-1088493"></a>

## FSequencerFilterBar::PreFilter::__anon8e9ca81e1502::__anon8e9ca81e1602

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1443 · function

```
FSequencerFilterBar::PreFilter::__anon8e9ca81e1502::__anon8e9ca81e1602(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1443–1446

```
1441 Захват лямбды — [PreFilter]
1444 Вызывает PreFilter(InFilter)
1445 Возвращает true
```

<a id="sym-1088494"></a>

## FSequencerFilterBar::FilterNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1460 · function

```
const FSequencerFilterData & FSequencerFilterBar::FilterNodes()
```

Границы Ctags · строки 1460–1476

```
1462 Операция — ++FilterSerial
1464 Вызывает EvaluateFilters()
1467 Если (const FSequenceModel* const SequenceModel = Sequencer.GetNodeTree()->GetRootNode()->CastThis<FSequenceModel>())
1469   Если (const TViewModelPtr<IOutlinerExtension> SpacerNode = CastViewModelChecked<IOutlinerExtension>(SequenceModel->GetBottomSpacer()))
1471     Вызывает ChangeOutlinerExtensionFilterStateEvent.Broadcast(SpacerNode, false)
1475 Возвращает FilterData
```

<a id="sym-1088495"></a>

## FSequencerFilterBar::GetFilterData

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1478 · function

```
FSequencerFilterData & FSequencerFilterBar::GetFilterData()
```

Границы Ctags · строки 1478–1481

```
1480 Возвращает FilterData
```

<a id="sym-1088496"></a>

## FSequencerFilterBar::GetTextFilterExpressionEvaluator

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1483 · function

```
const FTextFilterExpressionEvaluator & FSequencerFilterBar::GetTextFilterExpressionEvaluator() const
```

Границы Ctags · строки 1483–1486

```
1485 Возвращает GetTextFilter()->GetTextFilterExpressionEvaluator()
```

<a id="sym-1088497"></a>

## FSequencerFilterBar::GetTextFilterExpressionContexts

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1488 · function

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> FSequencerFilterBar::GetTextFilterExpressionContexts() const
```

AST · строки 1488–1506

```
1490 Объявляет — TArray<TSharedRef<ISequencerTextFilterExpressionContext>> TextExpressions;
1492 Вызывает Algo::Transform(TextFilter->GetTextFilterExpressionContexts(), TextExpressions , [](TSharedRef<FSequencerTextFilterExpressionContext> InExpressionContext) { return InExpressionContext; })
1498 Вызывает CommonFilters->ForEachFilter([] (const TSharedRef<FSequencerTrackFilter>& InFilter) { return true; })
1505 Возвращает TextExpressions
```

<a id="sym-1088498"></a>

## FSequencerFilterBar::GetTextFilterExpressionContexts::__anon8e9ca81e1702

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1494 · function

```
FSequencerFilterBar::GetTextFilterExpressionContexts::__anon8e9ca81e1702(TSharedRef<FSequencerTextFilterExpressionContext> InExpressionContext)
```

Лямбда AST · строки 1494–1496

```
1493 Захват лямбды — []
1495 Возвращает InExpressionContext
```

<a id="sym-1088499"></a>

## FSequencerFilterBar::GetTextFilterExpressionContexts::__anon8e9ca81e1802

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1500 · function

```
FSequencerFilterBar::GetTextFilterExpressionContexts::__anon8e9ca81e1802(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1500–1503

```
1498 Захват лямбды — []
1502 Возвращает true
```

<a id="sym-1088500"></a>

## FSequencerFilterBar::GenerateTextFilterStringFromEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1508 · function

```
FString FSequencerFilterBar::GenerateTextFilterStringFromEnabledFilters() const
```

AST · строки 1508–1532

```
1510 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> FiltersToSave;
1512 Вызывает FiltersToSave.Append(GetCommonFilters())
1514 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1516   Вызывает FiltersToSave.Add(Filter)
1519 Объявляет — FString GeneratedFilterString = TextFilter->GetRawFilterText().ToString();
1521 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : FiltersToSave)
1523   Если (IsFilterActive(Filter) && IsFilterEnabled(Filter))
1525     Объявляет — const FString AndAddString = GeneratedFilterString.IsEmpty() ? TEXT("") : TEXT(" AND ");
1526     Объявляет — const FString ThisFilterGeneratedString = FString::Format(TEXT("{0}{1}==TRUE"), { AndAddString, *Filter->GetName() });
1527     Вызывает GeneratedFilterString.Append(ThisFilterGeneratedString)
1531 Возвращает GeneratedFilterString
```

<a id="sym-1088501"></a>

## FSequencerFilterBar::EvaluateFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1534 · function

```
void FSequencerFilterBar::EvaluateFilters()
```

AST · строки 1534–1557

```
1537 Вызывает FilterData.Reset()
1539 Если (HasAnyFilterActive())
1541   Объявляет — const FSequencerFilterContext Filters = BuildActiveFilters();
1542   Вызывает InvokePreFilter(Filters)
1545   Перебор — for (const TViewModelPtr<IOutlinerExtension>& RootNode : Sequencer.GetNodeTree()->GetRootNodes())
1547     Вызывает FilterNodesRecursive(RootNode, Filters, {})
1550 Иначе
1552   Перебор — for (const TViewModelPtr<IOutlinerExtension>& RootNode : Sequencer.GetNodeTree()->GetRootNodes())
1554     Вызывает FilterData.FilterInParentChildNodes(RootNode, ENodeVisitFlags::IncludeSelf | ENodeVisitFlags::IncludeChildren)
```

<a id="sym-1088502"></a>

## FSequencerFilterBar::FilterNodesRecursive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1559 · function

```
bool FSequencerFilterBar::FilterNodesRecursive(const TViewModelPtr<IOutlinerExtension> & InStartNode,const FSequencerFilterContext & InFilters,const FRecursiveFilterOverrides & InOverrides)
```

AST · строки 1559–1635

```
1565 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSequencerFilterBar::FilterNodesRecursive)
1575 Объявляет — const USequencerSettings* const SequencerSettings = Sequencer.GetSequencerSettings();
1578 Если (EnumHasAnyFlags(Flags, EFilterFlags::PinnedItemsCanSkipFiltering) && SequencerSettings && !SequencerSettings->GetIncludePinnedInFilter())
1580   Объявляет — const TSharedPtr<IPinnableExtension> Pinnable = InStartNode.AsModel()->FindAncestorOfType<IPinnableExtension>(true);
1581   Если (Pinnable.IsValid() && Pinnable->IsPinned())
1583     Объявляет — const ENodeVisitFlags VisitFlags = ENodeVisitFlags::IncludeSelf | ENodeVisitFlags::IncludeChildren;
1584     Вызывает FilterData.FilterInParentChildNodes(InStartNode, VisitFlags)
1585     Возвращает true
1589 Объявляет — const FSequencerFilterEvaluation EvaluationResult = EvaluateSequencerFilterBar(InStartNode, InFilters, InOverrides);
1590 Объявляет — const bool bAllFiltersPassed = PassesFilterState(EvaluationResult.ItemResult);
1591 Объявляет — bool bAnyChildPassed = false;
1594 Объявляет — const bool bHasOverrideForAllFilters = InFilters.NumFilters() == EvaluationResult.NewOverrides.Overrides.Num();
1595 Если (bHasOverrideForAllFilters)
1597   Записывает в bAnyChildPassed значение bAllFiltersPassed
1598   Объявляет — const ENodeVisitFlags VisitFlags = ENodeVisitFlags::IncludeSelf | ENodeVisitFlags::IncludeChildren;
1599   Объявляет — const int32 Num = bAllFiltersPassed ? FilterData.FilterInParentChildNodes(InStartNode, VisitFlags) : FilterData.FilterOutParentChildNodes(InStartNode, VisitFlags);
1602   Вызывает FilterData.AddTotalNodeCount(Num)
1604 Иначе
1606   Вызывает FilterData.IncrementTotalNodeCount()
1609   Перебор — for (const TViewModelPtr<IOutlinerExtension>& Node : InStartNode.AsModel()->GetChildrenOfType<IOutlinerExtension>())
1611     Если (FilterNodesRecursive(Node, InFilters, EvaluationResult.NewOverrides))
1613       Записывает в bAnyChildPassed значение true
1618 Если (bAllFiltersPassed || bAnyChildPassed)
1622   Если (SequencerSettings && SequencerSettings->GetAutoExpandNodesOnFilterPass() && !FSlateApplication::Get().HasAnyMouseCaptor())
1625     Вызывает SetTrackParentsExpanded(InStartNode.ImplicitCast(), true)
1628   Вызывает FilterData.FilterInNodeWithAncestors(InStartNode)
1629   Возвращает true
1633 Вызывает FilterData.FilterOutNode(InStartNode)
1634 Возвращает false
```

<a id="sym-1088503"></a>

## FSequencerFilterBar::BuildActiveFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1637 · function

```
FSequencerFilterContext FSequencerFilterBar::BuildActiveFilters()
```

AST · строки 1637–1684

```
1639 Объявляет — FSequencerFilterContext Filters;
1641 Если (TextFilter->IsActive())
1643   Записывает в Filters.TextFilter значение &TextFilter.Get()
1646 Если (HideIsolateFilter->IsActive())
1648   Записывает в Filters.HideIsolate значение &HideIsolateFilter.Get()
1651 Вызывает CommonFilters->ForEachFilter([this, &Filters](const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { Filters.CommonFilters.Add(&InFilter.Get()); } return true; })
1661 Если (IsFilterActive(SelectedFilter) && IsFilterActive(MultiSelectFilter))
1663   Вызывает Filters.CommonFilters.Add(&MultiSelectFilter.Get())
1666 Вызывает InternalFilters->ForEachFilter([this, &Filters](const TSharedRef<FSequencerTrackFilter>& InFilter) { if (IsFilterActive(InFilter)) { Filters.InternalFilters.Add(&InFilter.Get()); } return true; })
1675 Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1677   Если (IsFilterActive(Filter))
1679     Вызывает Filters.CustomTextFilters.Add(&Filter.Get())
1683 Возвращает Filters
```

<a id="sym-1088504"></a>

## FSequencerFilterBar::BuildActiveFilters::__anon8e9ca81e1902

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1652 · function

```
FSequencerFilterBar::BuildActiveFilters::__anon8e9ca81e1902(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1652–1658

```
1651 Захват лямбды — [this, &Filters]
1653 Если (IsFilterActive(InFilter))
1655   Вызывает Filters.CommonFilters.Add(&InFilter.Get())
1657 Возвращает true
```

<a id="sym-1088505"></a>

## FSequencerFilterBar::BuildActiveFilters::__anon8e9ca81e1a02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1667 · function

```
FSequencerFilterBar::BuildActiveFilters::__anon8e9ca81e1a02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1667–1673

```
1666 Захват лямбды — [this, &Filters]
1668 Если (IsFilterActive(InFilter))
1670   Вызывает Filters.InternalFilters.Add(&InFilter.Get())
1672 Возвращает true
```

<a id="sym-1088506"></a>

## FSequencerFilterBar::HandleTextFilterChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1686 · function

```
void FSequencerFilterBar::HandleTextFilterChanged()
```

AST · строки 1686–1690

```
1688 Вызывает OnTextFilterTextChangedEvent.Broadcast()
1689 Вызывает RequestFilterUpdate()
```

<a id="sym-1088507"></a>

## FSequencerFilterBar::GetSelectedTracksOrAll

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1692 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> FSequencerFilterBar::GetSelectedTracksOrAll() const
```

AST · строки 1692–1696

```
1694 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = GetSequencer().GetViewModel();
1695 Возвращает SequencerViewModel ? ::GetSelectedTracksOrAll(*SequencerViewModel) : TSet<TWeakViewModelPtr<IOutlinerExtension>>()
```

<a id="sym-1088508"></a>

## FSequencerFilterBar::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1698 · function

```
TSet<TWeakViewModelPtr<IOutlinerExtension>> FSequencerFilterBar::GetSelectedTracks() const
```

AST · строки 1698–1702

```
1700 Объявляет — TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = GetSequencer().GetViewModel();
1701 Возвращает SequencerViewModel ? ::GetSelectedTracks(*SequencerViewModel) : TSet<TWeakViewModelPtr<IOutlinerExtension>>()
```

<a id="sym-1088509"></a>

## FSequencerFilterBar::HasSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1704 · function

```
bool FSequencerFilterBar::HasSelectedTracks() const
```

AST · строки 1704–1707

```
1706 Возвращает !GetSelectedTracks().IsEmpty()
```

<a id="sym-1088510"></a>

## FSequencerFilterBar::HideSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1709 · function

```
void FSequencerFilterBar::HideSelectedTracks()
```

AST · строки 1709–1714

```
1711 Объявляет — const bool bAddToExisting = !FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift);
1712 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> TracksToHide = GetSelectedTracks();
1713 Вызывает HideIsolateFilter->HideTracks(TracksToHide, bAddToExisting)
```

<a id="sym-1088511"></a>

## FSequencerFilterBar::IsolateSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1716 · function

```
void FSequencerFilterBar::IsolateSelectedTracks()
```

AST · строки 1716–1721

```
1718 Объявляет — const bool bAddToExisting = FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift);
1719 Объявляет — const TSet<TWeakViewModelPtr<IOutlinerExtension>> TracksToIsolate = GetSelectedTracks();
1720 Вызывает HideIsolateFilter->IsolateTracks(TracksToIsolate, bAddToExisting)
```

<a id="sym-1088512"></a>

## FSequencerFilterBar::ShowOnlyLocationCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1723 · function

```
void FSequencerFilterBar::ShowOnlyLocationCategoryGroups()
```

AST · строки 1723–1726

```
1725 Вызывает HideIsolateFilter->IsolateCategoryGroupTracks(GetSelectedTracksOrAll(), { TEXT("Location") }, false)
```

<a id="sym-1088513"></a>

## FSequencerFilterBar::ShowOnlyRotationCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1728 · function

```
void FSequencerFilterBar::ShowOnlyRotationCategoryGroups()
```

AST · строки 1728–1731

```
1730 Вызывает HideIsolateFilter->IsolateCategoryGroupTracks(GetSelectedTracksOrAll(), { TEXT("Rotation") }, false)
```

<a id="sym-1088514"></a>

## FSequencerFilterBar::ShowOnlyScaleCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1733 · function

```
void FSequencerFilterBar::ShowOnlyScaleCategoryGroups()
```

AST · строки 1733–1736

```
1735 Вызывает HideIsolateFilter->IsolateCategoryGroupTracks(GetSelectedTracksOrAll(), { TEXT("Scale") }, false)
```

<a id="sym-1088515"></a>

## FSequencerFilterBar::SetTrackParentsExpanded

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1738 · function

```
void FSequencerFilterBar::SetTrackParentsExpanded(const TViewModelPtr<IOutlinerExtension> & InNode,const bool bInExpanded)
```

AST · строки 1738–1747

```
1740 Перебор — for (const TViewModelPtr<IOutlinerExtension>& ParentNode : InNode.AsModel()->GetAncestorsOfType<IOutlinerExtension>())
1742   Если (ParentNode->IsExpanded() != bInExpanded)
1744     Вызывает ParentNode->SetExpansion(bInExpanded)
```

<a id="sym-1088516"></a>

## FSequencerFilterBar::GetFilterList

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1749 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetFilterList(const bool bInIncludeCustomTextFilters) const
```

AST · строки 1749–1768

```
1751 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> AllFilters;
1753 Вызывает AllFilters.Append(CommonFilters->GetAllFilters())
1754 Вызывает AllFilters.Append(InternalFilters->GetAllFilters())
1756 Вызывает AllFilters.Add(TextFilter)
1757 Вызывает AllFilters.Add(HideIsolateFilter)
1759 Если (bInIncludeCustomTextFilters)
1761   Перебор — for (const TSharedRef<FSequencerTrackFilter_CustomText>& Filter : CustomTextFilters)
1763     Вызывает AllFilters.Add(Filter)
1767 Возвращает AllFilters
```

<a id="sym-1088517"></a>

## FSequencerFilterBar::ShouldUpdateOnTrackValueChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1770 · function

```
bool FSequencerFilterBar::ShouldUpdateOnTrackValueChanged() const
```

AST · строки 1770–1788

```
1772 Если (bFiltersMuted)
1774   Возвращает false
1777 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>> AllFilters = GetFilterList();
1779 Перебор — for (const TSharedRef<FSequencerTrackFilter>& Filter : AllFilters)
1781   Если (Filter->ShouldUpdateOnTrackValueChanged() && IsFilterActive(Filter))
1783     Возвращает true
1787 Возвращает false
```

<a id="sym-1088518"></a>

## FSequencerFilterBar::IsFilterSupported

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1790 · function

```
bool FSequencerFilterBar::IsFilterSupported(const TSharedRef<FSequencerTrackFilter> & InFilter) const
```

AST · строки 1790–1802

```
1792 Объявляет — UMovieSceneSequence* const MovieSceneSequence = Sequencer.GetFocusedMovieSceneSequence();
1793 Если (!MovieSceneSequence)
1795   Возвращает false
1798 Объявляет — const FString FilterName = InFilter->GetName();
1799 Объявляет — const bool bFilterSupportsSequence = InFilter->SupportsSequence(MovieSceneSequence);
1800 Объявляет — const bool bSequenceSupportsFilter = MovieSceneSequence->IsFilterSupported(FilterName);
1801 Возвращает bFilterSupportsSequence || bSequenceSupportsFilter
```

<a id="sym-1088519"></a>

## FSequencerFilterBar::IsFilterSupported

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1804 · function

```
bool FSequencerFilterBar::IsFilterSupported(const FString & InFilterName) const
```

AST · строки 1804–1813

```
1806 Объявляет — const TArray<TSharedRef<FSequencerTrackFilter>> FilterList = GetFilterList();
1807 Объявляет — const TSharedRef<FSequencerTrackFilter>* const FoundFilter = FilterList.FindByPredicate( [InFilterName](const TSharedRef<FSequencerTrackFilter>& InFilter) { return InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase); });
1812 Возвращает FoundFilter ? IsFilterSupported(*FoundFilter) : false
```

<a id="sym-1088520"></a>

## FSequencerFilterBar::IsFilterSupported::__anon8e9ca81e1b02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1809 · function

```
FSequencerFilterBar::IsFilterSupported::__anon8e9ca81e1b02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1809–1811

```
1808 Захват лямбды — [InFilterName]
1810 Возвращает InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase)
```

<a id="sym-1088521"></a>

## FSequencerFilterBar::OpenTextExpressionHelp

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1815 · function

```
void FSequencerFilterBar::OpenTextExpressionHelp()
```

AST · строки 1815–1818

```
1817 Вызывает OpenDialog_TextExpressionHelp(SharedThis(this))
```

<a id="sym-1088522"></a>

## FSequencerFilterBar::SaveCurrentFilterSetAsCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1820 · function

```
void FSequencerFilterBar::SaveCurrentFilterSetAsCustomTextFilter()
```

AST · строки 1820–1825

```
1822 Объявляет — const FText NewFilterString = FText::FromString(GenerateTextFilterStringFromEnabledFilters());
```

<a id="sym-1088523"></a>

## FSequencerFilterBar::CreateNewTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1827 · function

```
void FSequencerFilterBar::CreateNewTextFilter()
```

AST · строки 1827–1832

```
1829 Объявляет — const FText NewFilterString = FText::FromString(GetTextFilterString());
```

<a id="sym-1088524"></a>

## FSequencerFilterBar::DoesCommonFilterPass

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1834 · function

```
bool FSequencerFilterBar::DoesCommonFilterPass(const TViewModelPtr<FViewModel> & InViewModel,const FString & InFilterName) const
```

AST · строки 1834–1851

```
1836 Объявляет — bool bAnyPassed = false;
1838 Вызывает CommonFilters->ForEachFilter([this, &bAnyPassed, &InViewModel, &InFilterName] (const TSharedRef<FSequencerTrackFilter>& InFilter) { if (InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase) && InFilter->PassesFilter(InViewModel.ImplicitCast())) { bAnyPassed = true; return false; // Stop looping } return true; })
1850 Возвращает bAnyPassed
```

<a id="sym-1088525"></a>

## FSequencerFilterBar::DoesCommonFilterPass::__anon8e9ca81e1c02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1840 · function

```
FSequencerFilterBar::DoesCommonFilterPass::__anon8e9ca81e1c02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1840–1848

```
1838 Захват лямбды — [this, &bAnyPassed, &InViewModel, &InFilterName]
1841 Если (InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase) && InFilter->PassesFilter(InViewModel.ImplicitCast()))
1844   Записывает в bAnyPassed значение true
1845   Возвращает false
1847 Возвращает true
```

<a id="sym-1088526"></a>

## FSequencerFilterBar::GetCommonFilterKeySuggestions

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1853 · function

```
void FSequencerFilterBar::GetCommonFilterKeySuggestions(TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

AST · строки 1853–1864

```
1855 Перебор — for (const TSharedRef<FSequencerTrackFilter>& CommonFilter : CommonFilters->GetAllFilters())
1857   Объявляет — FSequencerFilterSuggestion NewSuggestion;
1858   Записывает в NewSuggestion.Suggestion значение CommonFilter->GetName()
1859   Записывает в NewSuggestion.DisplayName значение CommonFilter->GetDisplayName()
1860   Записывает в NewSuggestion.Description значение CommonFilter->GetDefaultToolTipText()
1862   Вызывает OutSuggestions.AddUnique(NewSuggestion)
```

<a id="sym-1088527"></a>

## FSequencerFilterBar::GetCommonFilterValueSuggestions

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1866 · function

```
void FSequencerFilterBar::GetCommonFilterValueSuggestions(const FString & InKey,TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

AST · строки 1866–1876

```
1868 Перебор — for (const TSharedRef<FSequencerTrackFilter>& CommonFilter : CommonFilters->GetAllFilters())
1870   Если (InKey.Equals(CommonFilter->GetName(), ESearchCase::IgnoreCase))
1872     Вызывает FSequencerFilterSuggestion::MakeBooleanSuggestions(OutSuggestions)
1873     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1088528"></a>

## FSequencerFilterBar::IsCommonFilterName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1878 · function

```
bool FSequencerFilterBar::IsCommonFilterName(const FString & InFilterName) const
```

AST · строки 1878–1890

```
1880 Объявляет — bool bFoundFilter = false;
1882 Вызывает CommonFilters->ForEachFilter([&InFilterName, &bFoundFilter](const TSharedRef<FSequencerTrackFilter>& InFilter) { bFoundFilter = InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase); const bool bContinue = !bFoundFilter; return bContinue; })
1889 Возвращает bFoundFilter
```

<a id="sym-1088529"></a>

## FSequencerFilterBar::IsCommonFilterName::__anon8e9ca81e1d02

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.cpp, строка 1883 · function

```
FSequencerFilterBar::IsCommonFilterName::__anon8e9ca81e1d02(const TSharedRef<FSequencerTrackFilter>& InFilter)
```

Лямбда AST · строки 1883–1887

```
1882 Захват лямбды — [&InFilterName, &bFoundFilter]
1884 Записывает в bFoundFilter значение InFilter->GetName().Equals(InFilterName, ESearchCase::IgnoreCase)
1885 Объявляет — const bool bContinue = !bFoundFilter;
1886 Возвращает bContinue
```

<a id="sym-1088530"></a>

## FSequencerFilterBar::FPrivateToken::FPrivateToken

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 52 · prototype

```
FSequencerFilterBar::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1088531"></a>

## FSequencerFilterBar::DECLARE_EVENT_TwoParams

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 55 · prototype

```
FSequencerFilterBar::DECLARE_EVENT_TwoParams(FSequencerFilterBar,FSequencerFiltersChanged,const ESequencerFilterChange,const TSharedRef<FSequencerTrackFilter> &)
```

Явное объявление · строки 55–55

```
Объявляет событие. Аргументы объявления — (FSequencerFilterBar,FSequencerFiltersChanged,const ESequencerFilterChange,const TSharedRef<FSequencerTrackFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1088532"></a>

## FSequencerFilterBar::DECLARE_EVENT_TwoParams

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 56 · prototype

```
FSequencerFilterBar::DECLARE_EVENT_TwoParams(FSequencerFilterBar,FSequencerCustomTextFiltersChanged,const ESequencerFilterChange,const TSharedRef<FSequencerTrackFilter_CustomText> &)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (FSequencerFilterBar,FSequencerCustomTextFiltersChanged,const ESequencerFilterChange,const TSharedRef<FSequencerTrackFilter_CustomText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1088533"></a>

## FSequencerFilterBar::Make

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 59 · prototype

```
TSharedRef<FSequencerFilterBar> FSequencerFilterBar::Make(UE::Sequencer::FFilterBarInitArgs InArgs)
```

Комментарий исходника

```
Creates a filter bar instance.
```

<a id="sym-1088534"></a>

## FSequencerFilterBar::FSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 61 · prototype

```
FSequencerFilterBar::FSequencerFilterBar(UE::Sequencer::FFilterBarInitArgs InArgs,FPrivateToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088535"></a>

## FSequencerFilterBar::CreateTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 64 · prototype

```
TSharedPtr<ICustomTextFilter<FSequencerTrackFilterType>> FSequencerFilterBar::CreateTextFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088382)

<a id="sym-1088536"></a>

## FSequencerFilterBar::CopyFiltersFrom

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 71 · prototype

```
void FSequencerFilterBar::CopyFiltersFrom(const FSequencerFilterBar & InSource)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088383)

Комментарий исходника

```
Copies the activation and enabled state of all filters from InSource
to this filter bar. After the call, both instances contain identical
filter states.
```

<a id="sym-1088537"></a>

## FSequencerFilterBar::AreFiltersMuted

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 73 · prototype

```
bool FSequencerFilterBar::AreFiltersMuted() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088400)

<a id="sym-1088538"></a>

## FSequencerFilterBar::MuteFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 74 · prototype

```
void FSequencerFilterBar::MuteFilters(const bool bInMute)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088401)

<a id="sym-1088539"></a>

## FSequencerFilterBar::ToggleMuteFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 75 · prototype

```
void FSequencerFilterBar::ToggleMuteFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088402)

<a id="sym-1088540"></a>

## FSequencerFilterBar::CanResetFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 77 · prototype

```
bool FSequencerFilterBar::CanResetFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088403)

<a id="sym-1088541"></a>

## FSequencerFilterBar::ResetFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 78 · prototype

```
void FSequencerFilterBar::ResetFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088404)

<a id="sym-1088542"></a>

## FSequencerFilterBar::OnFiltersChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 80 · function

```
FSequencerFiltersChanged & FSequencerFilterBar::OnFiltersChanged()
```

Границы Ctags · строки 80–80

```
80 Возвращает FiltersChangedEvent
```

<a id="sym-1088543"></a>

## FSequencerFilterBar::GetTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 82 · prototype

```
TSharedRef<FSequencerTrackFilter_Text> FSequencerFilterBar::GetTextFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088408)

<a id="sym-1088544"></a>

## FSequencerFilterBar::GetHideIsolateFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 83 · prototype

```
TSharedRef<FSequencerTrackFilter_HideIsolate> FSequencerFilterBar::GetHideIsolateFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088409)

<a id="sym-1088545"></a>

## FSequencerFilterBar::GetFilterErrorText

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 84 · prototype

```
FText FSequencerFilterBar::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088410)

<a id="sym-1088546"></a>

## FSequencerFilterBar::HideTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 88 · prototype

```
void FSequencerFilterBar::HideTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088547"></a>

## FSequencerFilterBar::UnhideTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 89 · prototype

```
void FSequencerFilterBar::UnhideTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088548"></a>

## FSequencerFilterBar::IsolateTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 91 · prototype

```
void FSequencerFilterBar::IsolateTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks,const bool bInAddToExisting)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088549"></a>

## FSequencerFilterBar::UnisolateTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 92 · prototype

```
void FSequencerFilterBar::UnisolateTracks(const TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> & InTracks)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088550"></a>

## FSequencerFilterBar::HasHiddenTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 94 · prototype

```
bool FSequencerFilterBar::HasHiddenTracks() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088415)

<a id="sym-1088551"></a>

## FSequencerFilterBar::HasIsolatedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 95 · prototype

```
bool FSequencerFilterBar::HasIsolatedTracks() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088416)

<a id="sym-1088552"></a>

## FSequencerFilterBar::FindFilterByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 97 · prototype

```
TSharedPtr<FSequencerTrackFilter> FSequencerFilterBar::FindFilterByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088418)

<a id="sym-1088553"></a>

## FSequencerFilterBar::FindCustomTextFilterByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 98 · prototype

```
TSharedPtr<FSequencerTrackFilter_CustomText> FSequencerFilterBar::FindCustomTextFilterByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088420)

<a id="sym-1088554"></a>

## FSequencerFilterBar::HasAnyFiltersEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 100 · prototype

```
bool FSequencerFilterBar::HasAnyFiltersEnabled() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088421)

<a id="sym-1088555"></a>

## FSequencerFilterBar::GetIdentifier

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 104 · prototype

```
FName FSequencerFilterBar::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088399)

<a id="sym-1088556"></a>

## FSequencerFilterBar::GetSequencer

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 106 · prototype

```
ISequencer & FSequencerFilterBar::GetSequencer() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088397)

<a id="sym-1088557"></a>

## FSequencerFilterBar::GetCommandList

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 108 · prototype

```
TSharedPtr<FUICommandList> FSequencerFilterBar::GetCommandList() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088398)

<a id="sym-1088558"></a>

## FSequencerFilterBar::GetTextFilterString

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 110 · prototype

```
FString FSequencerFilterBar::GetTextFilterString() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088405)

<a id="sym-1088559"></a>

## FSequencerFilterBar::SetTextFilterString

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 111 · prototype

```
void FSequencerFilterBar::SetTextFilterString(const FString & InText)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088406)

<a id="sym-1088560"></a>

## FSequencerFilterBar::DoesTextFilterStringContainExpressionPair

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 113 · prototype

```
bool FSequencerFilterBar::DoesTextFilterStringContainExpressionPair(const ISequencerTextFilterExpressionContext & InExpression) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088407)

<a id="sym-1088561"></a>

## FSequencerFilterBar::RequestFilterUpdate

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 115 · prototype

```
void FSequencerFilterBar::RequestFilterUpdate()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088417)

<a id="sym-1088562"></a>

## FSequencerFilterBar::EnableAllFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 117 · prototype

```
void FSequencerFilterBar::EnableAllFilters(const bool bInEnable,const TArray<FString> & InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088432)

<a id="sym-1088563"></a>

## FSequencerFilterBar::ActivateCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 119 · prototype

```
void FSequencerFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<FString> & InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088434)

<a id="sym-1088564"></a>

## FSequencerFilterBar::AreAllEnabledFiltersActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 121 · prototype

```
bool FSequencerFilterBar::AreAllEnabledFiltersActive(const bool bInActive,const TArray<FString> InExceptionFilterNames) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088437)

<a id="sym-1088565"></a>

## FSequencerFilterBar::ActivateAllEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 122 · prototype

```
void FSequencerFilterBar::ActivateAllEnabledFilters(const bool bInActivate,const TArray<FString> InExceptionFilterNames)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088438)

<a id="sym-1088566"></a>

## FSequencerFilterBar::ToggleActivateAllEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 123 · prototype

```
void FSequencerFilterBar::ToggleActivateAllEnabledFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088439)

<a id="sym-1088567"></a>

## FSequencerFilterBar::IsFilterActiveByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 125 · prototype

```
bool FSequencerFilterBar::IsFilterActiveByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088422)

<a id="sym-1088568"></a>

## FSequencerFilterBar::IsFilterEnabledByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 126 · prototype

```
bool FSequencerFilterBar::IsFilterEnabledByDisplayName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088423)

<a id="sym-1088569"></a>

## FSequencerFilterBar::SetFilterActiveByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 127 · prototype

```
bool FSequencerFilterBar::SetFilterActiveByDisplayName(const FString & InFilterName,const bool bInActive,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088424)

<a id="sym-1088570"></a>

## FSequencerFilterBar::SetFilterEnabledByDisplayName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 128 · prototype

```
bool FSequencerFilterBar::SetFilterEnabledByDisplayName(const FString & InFilterName,const bool bInEnabled,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088425)

<a id="sym-1088571"></a>

## FSequencerFilterBar::GetFilterDisplayNames

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 130 · prototype

```
TArray<FText> FSequencerFilterBar::GetFilterDisplayNames() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088457)

<a id="sym-1088572"></a>

## FSequencerFilterBar::GetCustomTextFilterNames

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 131 · prototype

```
TArray<FText> FSequencerFilterBar::GetCustomTextFilterNames() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088458)

<a id="sym-1088573"></a>

## FSequencerFilterBar::GetTotalDisplayNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 133 · prototype

```
int32 FSequencerFilterBar::GetTotalDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088459)

<a id="sym-1088574"></a>

## FSequencerFilterBar::GetFilteredDisplayNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 134 · prototype

```
int32 FSequencerFilterBar::GetFilteredDisplayNodeCount() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088460)

<a id="sym-1088575"></a>

## FSequencerFilterBar::HideSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 140 · prototype

```
void FSequencerFilterBar::HideSelectedTracks()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088510)

<a id="sym-1088576"></a>

## FSequencerFilterBar::IsolateSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 141 · prototype

```
void FSequencerFilterBar::IsolateSelectedTracks()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088511)

<a id="sym-1088577"></a>

## FSequencerFilterBar::ShowOnlyLocationCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 143 · prototype

```
void FSequencerFilterBar::ShowOnlyLocationCategoryGroups()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088512)

<a id="sym-1088578"></a>

## FSequencerFilterBar::ShowOnlyRotationCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 144 · prototype

```
void FSequencerFilterBar::ShowOnlyRotationCategoryGroups()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088513)

<a id="sym-1088579"></a>

## FSequencerFilterBar::ShowOnlyScaleCategoryGroups

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 145 · prototype

```
void FSequencerFilterBar::ShowOnlyScaleCategoryGroups()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088514)

<a id="sym-1088580"></a>

## FSequencerFilterBar::HasSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 147 · prototype

```
bool FSequencerFilterBar::HasSelectedTracks() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088509)

<a id="sym-1088581"></a>

## FSequencerFilterBar::GetFilterData

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 149 · prototype

```
FSequencerFilterData & FSequencerFilterBar::GetFilterData()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088495)

<a id="sym-1088582"></a>

## FSequencerFilterBar::GetTextFilterExpressionEvaluator

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 151 · prototype

```
const FTextFilterExpressionEvaluator & FSequencerFilterBar::GetTextFilterExpressionEvaluator() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088496)

<a id="sym-1088583"></a>

## FSequencerFilterBar::GetTextFilterExpressionContexts

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 152 · prototype

```
TArray<TSharedRef<ISequencerTextFilterExpressionContext>> FSequencerFilterBar::GetTextFilterExpressionContexts() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088497)

<a id="sym-1088584"></a>

## FSequencerFilterBar::GenerateTextFilterStringFromEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 153 · prototype

```
FString FSequencerFilterBar::GenerateTextFilterStringFromEnabledFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088500)

<a id="sym-1088585"></a>

## FSequencerFilterBar::AnyCommonFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 159 · prototype

```
bool FSequencerFilterBar::AnyCommonFilterActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088426)

<a id="sym-1088586"></a>

## FSequencerFilterBar::AnyInternalFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 160 · prototype

```
bool FSequencerFilterBar::AnyInternalFilterActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088428)

<a id="sym-1088587"></a>

## FSequencerFilterBar::HasAnyFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 161 · prototype

```
bool FSequencerFilterBar::HasAnyFilterActive(const bool bCheckTextFilter=true,const bool bInCheckHideIsolateFilter=true,const bool bInCheckCommonFilters=true,const bool bInCheckInternalFilters=true,const bool bInCheckCustomTextFilters=true) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088429)

<a id="sym-1088588"></a>

## FSequencerFilterBar::IsFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 166 · prototype

```
bool FSequencerFilterBar::IsFilterActive(const TSharedRef<FSequencerTrackFilter> InFilter) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088430)

<a id="sym-1088589"></a>

## FSequencerFilterBar::SetFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 167 · prototype

```
bool FSequencerFilterBar::SetFilterActive(const TSharedRef<FSequencerTrackFilter> & InFilter,const bool bInActive,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088431)

<a id="sym-1088590"></a>

## FSequencerFilterBar::ActivateCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 168 · prototype

```
void FSequencerFilterBar::ActivateCommonFilters(const bool bInActivate,const TArray<TSharedRef<FFilterCategory>> InMatchCategories,const TArray<TSharedRef<FSequencerTrackFilter>> & InExceptions)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088435)

<a id="sym-1088591"></a>

## FSequencerFilterBar::GetActiveFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 171 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetActiveFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088440)

<a id="sym-1088592"></a>

## FSequencerFilterBar::HasEnabledCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 175 · prototype

```
bool FSequencerFilterBar::HasEnabledCommonFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088442)

<a id="sym-1088593"></a>

## FSequencerFilterBar::HasEnabledFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 176 · prototype

```
bool FSequencerFilterBar::HasEnabledFilter(const TArray<TSharedRef<FSequencerTrackFilter>> & InFilters={}) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088445)

<a id="sym-1088594"></a>

## FSequencerFilterBar::HasAnyFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 177 · prototype

```
bool FSequencerFilterBar::HasAnyFilterEnabled() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088446)

<a id="sym-1088595"></a>

## FSequencerFilterBar::IsFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 178 · prototype

```
bool FSequencerFilterBar::IsFilterEnabled(TSharedRef<FSequencerTrackFilter> InFilter) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088447)

<a id="sym-1088596"></a>

## FSequencerFilterBar::SetFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 179 · prototype

```
bool FSequencerFilterBar::SetFilterEnabled(const TSharedRef<FSequencerTrackFilter> InFilter,const bool bInEnabled,const bool bInRequestFilterUpdate=true)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088448)

<a id="sym-1088597"></a>

## FSequencerFilterBar::EnableFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 180 · prototype

```
void FSequencerFilterBar::EnableFilters(const bool bInEnable,const TArray<TSharedRef<FFilterCategory>> InMatchCategories={} ,const TArray<TSharedRef<FSequencerTrackFilter>> InExceptions={})
```

[Разбор связанной реализации](symbols-1089.md#sym-1088449)

<a id="sym-1088598"></a>

## FSequencerFilterBar::ToggleFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 183 · prototype

```
void FSequencerFilterBar::ToggleFilterEnabled(const TSharedRef<FSequencerTrackFilter> InFilter)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088451)

<a id="sym-1088599"></a>

## FSequencerFilterBar::GetEnabledFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 184 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetEnabledFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088452)

<a id="sym-1088600"></a>

## FSequencerFilterBar::HasAnyCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 188 · prototype

```
bool FSequencerFilterBar::HasAnyCommonFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088454)

<a id="sym-1088601"></a>

## FSequencerFilterBar::AddFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 189 · prototype

```
bool FSequencerFilterBar::AddFilter(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088455)

<a id="sym-1088602"></a>

## FSequencerFilterBar::RemoveFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 190 · prototype

```
bool FSequencerFilterBar::RemoveFilter(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088456)

<a id="sym-1088603"></a>

## FSequencerFilterBar::GetCommonFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 192 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetCommonFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories={}) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088461)

<a id="sym-1088604"></a>

## FSequencerFilterBar::AnyCustomTextFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 196 · prototype

```
bool FSequencerFilterBar::AnyCustomTextFilterActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088462)

<a id="sym-1088605"></a>

## FSequencerFilterBar::HasEnabledCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 197 · prototype

```
bool FSequencerFilterBar::HasEnabledCustomTextFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088463)

<a id="sym-1088606"></a>

## FSequencerFilterBar::GetAllCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 198 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter_CustomText>> FSequencerFilterBar::GetAllCustomTextFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088464)

<a id="sym-1088607"></a>

## FSequencerFilterBar::AddCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 199 · prototype

```
bool FSequencerFilterBar::AddCustomTextFilter(const TSharedRef<FSequencerTrackFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088465)

<a id="sym-1088608"></a>

## FSequencerFilterBar::RemoveCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 200 · prototype

```
bool FSequencerFilterBar::RemoveCustomTextFilter(const TSharedRef<FSequencerTrackFilter_CustomText> & InFilter,const bool bInAddToConfig)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088466)

<a id="sym-1088609"></a>

## FSequencerFilterBar::ActivateCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 201 · prototype

```
void FSequencerFilterBar::ActivateCustomTextFilters(const bool bInActivate,const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> InExceptions={})
```

[Разбор связанной реализации](symbols-1089.md#sym-1088467)

<a id="sym-1088610"></a>

## FSequencerFilterBar::EnableCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 202 · prototype

```
void FSequencerFilterBar::EnableCustomTextFilters(const bool bInEnable,const TArray<TSharedRef<FSequencerTrackFilter_CustomText>> InExceptions={})
```

[Разбор связанной реализации](symbols-1089.md#sym-1088468)

<a id="sym-1088611"></a>

## FSequencerFilterBar::GetEnabledCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 203 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter_CustomText>> FSequencerFilterBar::GetEnabledCustomTextFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088469)

<a id="sym-1088612"></a>

## FSequencerFilterBar::GetFilterCategories

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 207 · prototype

```
TSet<TSharedRef<FFilterCategory>> FSequencerFilterBar::GetFilterCategories(const TSet<TSharedRef<FSequencerTrackFilter>> * InFilters=nullptr) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088470)

<a id="sym-1088613"></a>

## FSequencerFilterBar::GetConfigCategories

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 208 · prototype

```
TSet<TSharedRef<FFilterCategory>> FSequencerFilterBar::GetConfigCategories() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088471)

<a id="sym-1088614"></a>

## FSequencerFilterBar::GetClassTypeCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 209 · prototype

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetClassTypeCategory() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088472)

<a id="sym-1088615"></a>

## FSequencerFilterBar::GetComponentTypeCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 210 · prototype

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetComponentTypeCategory() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088473)

<a id="sym-1088616"></a>

## FSequencerFilterBar::GetMiscCategory

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 211 · prototype

```
TSharedRef<FFilterCategory> FSequencerFilterBar::GetMiscCategory() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088474)

<a id="sym-1088617"></a>

## FSequencerFilterBar::HasActiveLevelFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 215 · prototype

```
bool FSequencerFilterBar::HasActiveLevelFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088475)

<a id="sym-1088618"></a>

## FSequencerFilterBar::HasAllLevelFiltersActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 216 · prototype

```
bool FSequencerFilterBar::HasAllLevelFiltersActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088476)

<a id="sym-1088619"></a>

## FSequencerFilterBar::GetActiveLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 217 · prototype

```
const TSet<FString> & FSequencerFilterBar::GetActiveLevelFilters() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088477)

<a id="sym-1088620"></a>

## FSequencerFilterBar::ActivateLevelFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 218 · prototype

```
void FSequencerFilterBar::ActivateLevelFilter(const FString & InLevelName,const bool bInActivate)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088478)

<a id="sym-1088621"></a>

## FSequencerFilterBar::IsLevelFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 219 · prototype

```
bool FSequencerFilterBar::IsLevelFilterActive(const FString InLevelName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088479)

<a id="sym-1088622"></a>

## FSequencerFilterBar::EnableAllLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 220 · prototype

```
void FSequencerFilterBar::EnableAllLevelFilters(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088480)

<a id="sym-1088623"></a>

## FSequencerFilterBar::CanEnableAllLevelFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 221 · prototype

```
bool FSequencerFilterBar::CanEnableAllLevelFilters(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088481)

<a id="sym-1088624"></a>

## FSequencerFilterBar::EnableAllGroupFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 225 · prototype

```
void FSequencerFilterBar::EnableAllGroupFilters(const bool bInEnable)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088482)

<a id="sym-1088625"></a>

## FSequencerFilterBar::IsGroupFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 226 · prototype

```
bool FSequencerFilterBar::IsGroupFilterActive() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088483)

<a id="sym-1088626"></a>

## FSequencerFilterBar::SetTrackParentsExpanded

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 230 · prototype

```
void FSequencerFilterBar::SetTrackParentsExpanded(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InNode,const bool bInExpanded)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1625](symbols-1089.md#sym-1088502)

<a id="sym-1088627"></a>

## FSequencerFilterBar::GetWorld

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 232 · prototype

```
UWorld * FSequencerFilterBar::GetWorld() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088489)

<a id="sym-1088628"></a>

## FSequencerFilterBar::FilterNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 234 · prototype

```
const FSequencerFilterData & FSequencerFilterBar::FilterNodes()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088494)

<a id="sym-1088629"></a>

## FSequencerFilterBar::GetFilterSerial

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 241 · function

```
uint32 FSequencerFilterBar::GetFilterSerial() const
```

AST · строки 241–241

```
241 Возвращает FilterSerial
```

<a id="sym-1088630"></a>

## FSequencerFilterBar::ShouldUpdateOnTrackValueChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 243 · prototype

```
bool FSequencerFilterBar::ShouldUpdateOnTrackValueChanged() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088517)

<a id="sym-1088631"></a>

## FSequencerFilterBar::IsFilterSupported

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 245 · prototype

```
bool FSequencerFilterBar::IsFilterSupported(const TSharedRef<FSequencerTrackFilter> & InFilter) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088518)

<a id="sym-1088632"></a>

## FSequencerFilterBar::IsFilterSupported

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 246 · prototype

```
bool FSequencerFilterBar::IsFilterSupported(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088519)

<a id="sym-1088633"></a>

## FSequencerFilterBar::OnRequestUpdate

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 248 · function

```
FSimpleMulticastDelegate & FSequencerFilterBar::OnRequestUpdate()
```

Границы Ctags · строки 248–248

```
248 Возвращает RequestUpdateEvent
```

<a id="sym-1088634"></a>

## FSequencerFilterBar::OnTextFilterTextChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 249 · function

```
FSimpleMulticastDelegate & FSequencerFilterBar::OnTextFilterTextChanged()
```

Границы Ctags · строки 249–249

```
249 Возвращает OnTextFilterTextChangedEvent
```

<a id="sym-1088635"></a>

## FSequencerFilterBar::OnMuteFiltersChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 250 · function

```
FMuteStateChangedDelegate & FSequencerFilterBar::OnMuteFiltersChanged()
```

Границы Ctags · строки 250–250

```
250 Возвращает OnMuteFiltersChangedEvent
```

<a id="sym-1088636"></a>

## FSequencerFilterBar::OnChangeOutlinerExtensionFilterState

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 251 · function

```
UE::Sequencer::FChangeOutlinerExtensionFilterState & FSequencerFilterBar::OnChangeOutlinerExtensionFilterState()
```

Границы Ctags · строки 251–251

```
251 Возвращает ChangeOutlinerExtensionFilterStateEvent
```

<a id="sym-1088637"></a>

## FSequencerFilterBar::OpenTextExpressionHelp

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 253 · prototype

```
void FSequencerFilterBar::OpenTextExpressionHelp()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088521)

<a id="sym-1088638"></a>

## FSequencerFilterBar::SaveCurrentFilterSetAsCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 254 · prototype

```
void FSequencerFilterBar::SaveCurrentFilterSetAsCustomTextFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088522)

<a id="sym-1088639"></a>

## FSequencerFilterBar::CreateNewTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 255 · prototype

```
void FSequencerFilterBar::CreateNewTextFilter()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088523)

<a id="sym-1088640"></a>

## FSequencerFilterBar::DoesCommonFilterPass

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 257 · prototype

```
bool FSequencerFilterBar::DoesCommonFilterPass(const UE::Sequencer::TViewModelPtr<UE::Sequencer::FViewModel> & InViewModel,const FString & InFilterName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1088641"></a>

## FSequencerFilterBar::GetCommonFilterKeySuggestions

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 259 · prototype

```
void FSequencerFilterBar::GetCommonFilterKeySuggestions(TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088526)

<a id="sym-1088642"></a>

## FSequencerFilterBar::GetCommonFilterValueSuggestions

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 260 · prototype

```
void FSequencerFilterBar::GetCommonFilterValueSuggestions(const FString & InKey,TArray<FSequencerFilterSuggestion> & OutSuggestions) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088527)

<a id="sym-1088643"></a>

## FSequencerFilterBar::IsCommonFilterName

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 262 · prototype

```
bool FSequencerFilterBar::IsCommonFilterName(const FString & InFilterName) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088528)

<a id="sym-1088644"></a>

## FSequencerFilterBar::GetFilterList

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 264 · prototype

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerFilterBar::GetFilterList(const bool bInIncludeCustomTextFilters=false) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088516)

<a id="sym-1088645"></a>

## FSequencerFilterBar::GetCommonFiltersImpl

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 267 · prototype

```
void FSequencerFilterBar::GetCommonFiltersImpl(TArray<TSharedPtr<void>> & OutTypeErasedFilters) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088433)

<a id="sym-1088646"></a>

## FSequencerFilterBar::CreateDefaultFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 269 · prototype

```
void FSequencerFilterBar::CreateDefaultFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088386)

<a id="sym-1088647"></a>

## FSequencerFilterBar::CreateCustomTextFiltersFromConfig

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 270 · prototype

```
void FSequencerFilterBar::CreateCustomTextFiltersFromConfig()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088396)

<a id="sym-1088648"></a>

## FSequencerFilterBar::PassesAnyCommonFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 272 · prototype

```
bool FSequencerFilterBar::PassesAnyCommonFilter(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088649"></a>

## FSequencerFilterBar::PassesAllInternalFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 273 · prototype

```
bool FSequencerFilterBar::PassesAllInternalFilters(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088650"></a>

## FSequencerFilterBar::PassesAllCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 274 · prototype

```
bool FSequencerFilterBar::PassesAllCustomTextFilters(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1088651"></a>

## FSequencerFilterBar::PreFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 277 · prototype

```
void FSequencerFilterBar::PreFilter() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088490)

Комментарий исходника

```
Calls the event before nodes are filtered to give filters a chance to pre-process
```

<a id="sym-1088652"></a>

## FSequencerFilterBar::IsFilterBarVisible

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 342 · prototype

```
bool FSequencerFilterBar::IsFilterBarVisible() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088391)

<a id="sym-1088653"></a>

## FSequencerFilterBar::ToggleFilterBarVisibilityCommand

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 343 · prototype

```
void FSequencerFilterBar::ToggleFilterBarVisibilityCommand()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088392)

<a id="sym-1088654"></a>

## FSequencerFilterBar::GetSelectedTracksOrAll

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 346 · prototype

```
TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> FSequencerFilterBar::GetSelectedTracksOrAll() const
```

Комментарий исходника

```
@return Gets the selected IOutlinerExtensions, or all of them if nothing is selected.
```

<a id="sym-1088655"></a>

## FSequencerFilterBar::GetSelectedTracks

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 349 · prototype

```
TSet<UE::Sequencer::TWeakViewModelPtr<UE::Sequencer::IOutlinerExtension>> FSequencerFilterBar::GetSelectedTracks() const
```

Комментарий исходника

```
@return Gets the selected IOutlinerExtensions.
```

<a id="sym-1088656"></a>

## FSequencerFilterBar::BindCommands

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 352 · prototype

```
void FSequencerFilterBar::BindCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088393)

Комментарий исходника

```
Binds all commands that the filter bar or its filters handle.
```

<a id="sym-1088657"></a>

## FSequencerFilterBar::EvaluateFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 355 · prototype

```
void FSequencerFilterBar::EvaluateFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088501)

Комментарий исходника

```
New algorithm for filtering nodes.
```

<a id="sym-1088658"></a>

## FSequencerFilterBar::BuildActiveFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 357 · prototype

```
UE::Sequencer::FSequencerFilterContext FSequencerFilterBar::BuildActiveFilters()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088503)

Комментарий исходника

```
@return Filter that are active and should be evaluated.
```

<a id="sym-1088659"></a>

## FSequencerFilterBar::FilterNodesRecursive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 359 · prototype

```
bool FSequencerFilterBar::FilterNodesRecursive(const UE::Sequencer::TViewModelPtr<UE::Sequencer::IOutlinerExtension> & InStartNode,const UE::Sequencer::FSequencerFilterContext & InFilters,const UE::Sequencer::FRecursiveFilterOverrides & InOverrides)
```

Комментарий исходника

```
Do not call directly! Should only be called by FilterNodes().
```

<a id="sym-1088660"></a>

## FSequencerFilterBar::HandleTextFilterChanged

Source/Editor/Sequencer/Private/Filters/SequencerFilterBar.h, строка 366 · prototype

```
void FSequencerFilterBar::HandleTextFilterChanged()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088506)

Комментарий исходника

```
Invoked when the text filter changes.
```

<a id="sym-1088661"></a>

## FSequencerFilterBarConfig::IsFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 7 · function

```
bool FSequencerFilterBarConfig::IsFilterEnabled(const FString & InFilterName) const
```

Возвращает результат ActiveFilters.EnabledStates.Contains с аргументами InFilterName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает ActiveFilters.EnabledStates.Contains(InFilterName)
```

<a id="sym-1088662"></a>

## FSequencerFilterBarConfig::SetFilterEnabled

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 12 · function

```
bool FSequencerFilterBarConfig::SetFilterEnabled(const FString & InFilterName,const bool bInActive)
```

AST · строки 12–23

```
14 Если (bInActive)
16   Вызывает ActiveFilters.EnabledStates.FindOrAdd(InFilterName)
17   Возвращает true
19 Иначе
21   Возвращает ActiveFilters.EnabledStates.Remove(InFilterName) == 1
```

<a id="sym-1088663"></a>

## FSequencerFilterBarConfig::IsFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 25 · function

```
bool FSequencerFilterBarConfig::IsFilterActive(const FString & InFilterName) const
```

AST · строки 25–32

```
27 Если (ActiveFilters.EnabledStates.Contains(InFilterName))
29   Возвращает ActiveFilters.EnabledStates[InFilterName]
31 Возвращает false
```

<a id="sym-1088664"></a>

## FSequencerFilterBarConfig::SetFilterActive

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 34 · function

```
bool FSequencerFilterBarConfig::SetFilterActive(const FString & InFilterName,const bool bInActive)
```

AST · строки 34–51

```
36 Если (bool* EnabledStatePtr = ActiveFilters.EnabledStates.Find(InFilterName))
38   Если (*EnabledStatePtr == bInActive)
40     Возвращает false
43   Записывает в *EnabledStatePtr значение bInActive
45   Возвращает true
48 Записывает в ActiveFilters.EnabledStates.Add(InFilterName) значение bInActive
50 Возвращает true
```

<a id="sym-1088665"></a>

## FSequencerFilterBarConfig::GetCommonActiveSet

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 53 · function

```
const FSequencerFilterSet & FSequencerFilterBarConfig::GetCommonActiveSet() const
```

Границы Ctags · строки 53–56

```
55 Возвращает ActiveFilters
```

<a id="sym-1088666"></a>

## FSequencerFilterBarConfig::GetCustomTextFilters

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 58 · function

```
TArray<FCustomTextFilterData> & FSequencerFilterBarConfig::GetCustomTextFilters()
```

Границы Ctags · строки 58–61

```
60 Возвращает CustomTextFilters
```

<a id="sym-1088667"></a>

## FSequencerFilterBarConfig::HasCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 63 · function

```
bool FSequencerFilterBarConfig::HasCustomTextFilter(const FString & InFilterName) const
```

AST · строки 63–70

```
65 Объявляет — const FCustomTextFilterData* const FoundFilterData = CustomTextFilters.FindByPredicate([&InFilterName](const FCustomTextFilterData& InFilterData) { return InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase); });
69 Возвращает FoundFilterData != nullptr
```

<a id="sym-1088668"></a>

## FSequencerFilterBarConfig::HasCustomTextFilter::__anon3d8764740102

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 66 · function

```
FSequencerFilterBarConfig::HasCustomTextFilter::__anon3d8764740102(const FCustomTextFilterData& InFilterData)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&InFilterName]
67 Возвращает InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase)
```

<a id="sym-1088669"></a>

## FSequencerFilterBarConfig::FindCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 72 · function

```
FCustomTextFilterData * FSequencerFilterBarConfig::FindCustomTextFilter(const FString & InFilterName)
```

AST · строки 72–78

```
74 Возвращает CustomTextFilters.FindByPredicate([&InFilterName](const FCustomTextFilterData& InFilterData) { return InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase); })
```

<a id="sym-1088670"></a>

## FSequencerFilterBarConfig::FindCustomTextFilter::__anon3d8764740202

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 75 · function

```
FSequencerFilterBarConfig::FindCustomTextFilter::__anon3d8764740202(const FCustomTextFilterData& InFilterData)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [&InFilterName]
76 Возвращает InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase)
```

<a id="sym-1088671"></a>

## FSequencerFilterBarConfig::AddCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 80 · function

```
bool FSequencerFilterBarConfig::AddCustomTextFilter(FCustomTextFilterData InFilterData)
```

AST · строки 80–88

```
82 Если (!HasCustomTextFilter(InFilterData.FilterLabel.ToString()))
84   Вызывает CustomTextFilters.Add(MoveTemp(InFilterData))
85   Возвращает true
87 Возвращает false
```

<a id="sym-1088672"></a>

## FSequencerFilterBarConfig::RemoveCustomTextFilter

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 90 · function

```
bool FSequencerFilterBarConfig::RemoveCustomTextFilter(const FString & InFilterName)
```

AST · строки 90–105

```
92 Если (HasCustomTextFilter(InFilterName))
94   Объявляет — const int32 IndexToRemove = CustomTextFilters.IndexOfByPredicate([&InFilterName](const FCustomTextFilterData& InFilterData) { return InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase); });
98   Если (IndexToRemove != INDEX_NONE)
100     Вызывает CustomTextFilters.RemoveAt(IndexToRemove)
101     Возвращает true
104 Возвращает false
```

<a id="sym-1088673"></a>

## FSequencerFilterBarConfig::RemoveCustomTextFilter::__anon3d8764740302

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 95 · function

```
FSequencerFilterBarConfig::RemoveCustomTextFilter::__anon3d8764740302(const FCustomTextFilterData& InFilterData)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [&InFilterName]
96 Возвращает InFilterData.FilterLabel.ToString().Equals(InFilterName, ESearchCase::IgnoreCase)
```

<a id="sym-1088674"></a>

## FSequencerFilterBarConfig::GetFilterBarLayout

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 108 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EFilterBarLayout FSequencerFilterBarConfig::GetFilterBarLayout() const
```

AST · строки 108–111

```
110 Возвращает FilterBarLayout_DEPRECATED
```

<a id="sym-1088675"></a>

## FSequencerFilterBarConfig::SetFilterBarLayout

Source/Editor/Sequencer/Private/Filters/SequencerFilterBarConfig.cpp, строка 115 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void FSequencerFilterBarConfig::SetFilterBarLayout(const EFilterBarLayout InLayout)
```

Выполняет присваивание FilterBarLayout_DEPRECATED из InLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в FilterBarLayout_DEPRECATED значение InLayout
```

<a id="sym-1088676"></a>

## FSequencerFilterData::FSequencerFilterData

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 12 · function

```
FSequencerFilterData::FSequencerFilterData(const FString & InRawFilterText)
```

AST · строки 12–15

```
13 Инициализирует — : RawFilterText(InRawFilterText)
14 Пустое тело функции.
```

<a id="sym-1088677"></a>

## FSequencerFilterData::operator ==

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 17 · function

```
bool FSequencerFilterData::operator ==(const FSequencerFilterData & InRhs) const
```

AST · строки 17–22

```
19 Возвращает GetTotalNodeCount() == InRhs.GetTotalNodeCount() && GetDisplayNodeCount() == InRhs.GetDisplayNodeCount() && ContainsFilterInNodes(InRhs)
```

<a id="sym-1088678"></a>

## FSequencerFilterData::operator !=

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 24 · function

```
bool FSequencerFilterData::operator !=(const FSequencerFilterData & InRhs) const
```

AST · строки 24–27

```
26 Возвращает !(*this == InRhs)
```

<a id="sym-1088679"></a>

## FSequencerFilterData::Reset

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 29 · function

```
void FSequencerFilterData::Reset()
```

AST · строки 29–35

```
31 Вызывает ProcessedNodes.Reset()
32 Вызывает FilterInNodes.Reset()
34 Записывает в TotalNodeCount значение 0
```

<a id="sym-1088680"></a>

## FSequencerFilterData::GetRawFilterText

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 37 · function

```
FString FSequencerFilterData::GetRawFilterText() const
```

AST · строки 37–40

```
39 Возвращает RawFilterText
```

<a id="sym-1088681"></a>

## FSequencerFilterData::GetDisplayNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 42 · function

```
uint32 FSequencerFilterData::GetDisplayNodeCount() const
```

Возвращает результат FilterInNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает FilterInNodes.Num()
```

<a id="sym-1088682"></a>

## FSequencerFilterData::GetTotalNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 47 · function

```
uint32 FSequencerFilterData::GetTotalNodeCount() const
```

AST · строки 47–50

```
49 Возвращает TotalNodeCount
```

<a id="sym-1088683"></a>

## FSequencerFilterData::GetFilterInCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 52 · function

```
uint32 FSequencerFilterData::GetFilterInCount() const
```

Возвращает результат FilterInNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FilterInNodes.Num()
```

<a id="sym-1088684"></a>

## FSequencerFilterData::GetFilterOutCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 57 · function

```
uint32 FSequencerFilterData::GetFilterOutCount() const
```

AST · строки 57–60

```
59 Возвращает GetTotalNodeCount() - GetFilterInCount()
```

<a id="sym-1088685"></a>

## FSequencerFilterData::IncrementTotalNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 62 · function

```
void FSequencerFilterData::IncrementTotalNodeCount()
```

AST · строки 62–65

```
64 Операция — ++TotalNodeCount
```

<a id="sym-1088686"></a>

## FSequencerFilterData::AddTotalNodeCount

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 67 · function

```
void FSequencerFilterData::AddTotalNodeCount(int32 InNodeCount)
```

AST · строки 67–70

```
69 Обновляет TotalNodeCount операцией += с FMath::Max(0, InNodeCount)
```

<a id="sym-1088687"></a>

## FSequencerFilterData::FilterInNode

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 72 · function

```
void FSequencerFilterData::FilterInNode(TWeakViewModelPtr<IOutlinerExtension> InNodeWeak)
```

AST · строки 72–82

```
74 Вызывает ProcessedNodes.Add(InNodeWeak)
76 Вызывает FilterInNodes.Add(InNodeWeak)
78 Если (const TViewModelPtr<IOutlinerExtension> Node = InNodeWeak.Pin())
80   Вызывает ChangeFilterStateEvent.Broadcast(Node, false)
```

<a id="sym-1088688"></a>

## FSequencerFilterData::FilterOutNode

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 84 · function

```
void FSequencerFilterData::FilterOutNode(TWeakViewModelPtr<IOutlinerExtension> InNodeWeak)
```

AST · строки 84–98

```
86 Вызывает ProcessedNodes.Add(InNodeWeak)
88 Объявляет — const FSetElementId ElementId = FilterInNodes.FindId(InNodeWeak);
89 Если (ElementId.IsValidId())
91   Вызывает FilterInNodes.Remove(ElementId)
94 Если (const TViewModelPtr<IOutlinerExtension> Node = InNodeWeak.Pin())
96   Вызывает ChangeFilterStateEvent.Broadcast(Node, true)
```

<a id="sym-1088689"></a>

## FSequencerFilterData::FilterInParentChildNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 100 · function

```
void FSequencerFilterData::FilterInParentChildNodes(const TViewModelPtr<IOutlinerExtension> & InNode,const bool bInIncludeSelf,const bool bInIncludeParents,const bool bInIncludeChildren)
```

AST · строки 100–109

```
104 Объявляет — const ENodeVisitFlags Flags = (bInIncludeSelf ? ENodeVisitFlags::IncludeSelf : ENodeVisitFlags::None) | (bInIncludeParents ? ENodeVisitFlags::IncludeParents : ENodeVisitFlags::None) | (bInIncludeChildren ? ENodeVisitFlags::IncludeChildren : ENodeVisitFlags::None);
108 Вызывает FilterInParentChildNodes(InNode, Flags)
```

<a id="sym-1088690"></a>

## FSequencerFilterData::FilterInParentChildNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 111 · function

```
int32 FSequencerFilterData::FilterInParentChildNodes(const TViewModelPtr<IOutlinerExtension> & InNode,ENodeVisitFlags InFlags)
```

AST · строки 111–115

```
113 Объявляет — const auto FilterInLambda = [this](const TViewModelPtr<IOutlinerExtension>& Node){ FilterInNode(Node); };
114 Возвращает ApplyToNodes(InNode, FilterInLambda, InFlags)
```

<a id="sym-1088691"></a>

## FSequencerFilterData::FilterInParentChildNodes::__anon42dd41a30102

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 113 · function

```
FSequencerFilterData::FilterInParentChildNodes::__anon42dd41a30102(const TViewModelPtr<IOutlinerExtension>& Node)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [this]
113 Вызывает FilterInNode(Node)
```

<a id="sym-1088692"></a>

## FSequencerFilterData::FilterOutParentChildNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 117 · function

```
int32 FSequencerFilterData::FilterOutParentChildNodes(const TViewModelPtr<IOutlinerExtension> & InNode,ENodeVisitFlags InFlags)
```

AST · строки 117–121

```
119 Объявляет — const auto FilterOutLambda = [this](const TViewModelPtr<IOutlinerExtension>& Node){ FilterOutNode(Node); };
120 Возвращает ApplyToNodes(InNode, FilterOutLambda, InFlags)
```

<a id="sym-1088693"></a>

## FSequencerFilterData::FilterOutParentChildNodes::__anon42dd41a30202

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 119 · function

```
FSequencerFilterData::FilterOutParentChildNodes::__anon42dd41a30202(const TViewModelPtr<IOutlinerExtension>& Node)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [this]
119 Вызывает FilterOutNode(Node)
```

<a id="sym-1088694"></a>

## FSequencerFilterData::FilterInNodeWithAncestors

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 123 · function

```
void FSequencerFilterData::FilterInNodeWithAncestors(const TViewModelPtr<IOutlinerExtension> & InNode)
```

Передаёт управление FilterInParentChildNodes с аргументами InNode, ENodeVisitFlags::IncludeSelf | ENodeVisitFlags::IncludeParents. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает FilterInParentChildNodes(InNode, ENodeVisitFlags::IncludeSelf | ENodeVisitFlags::IncludeParents)
```

<a id="sym-1088695"></a>

## FSequencerFilterData::ContainsFilterInNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 128 · function

```
bool FSequencerFilterData::ContainsFilterInNodes(const FSequencerFilterData & InOtherData) const
```

Возвращает результат FilterInNodes.Includes с аргументами InOtherData.FilterInNodes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FilterInNodes.Includes(InOtherData.FilterInNodes)
```

<a id="sym-1088696"></a>

## FSequencerFilterData::IsFilteredOut

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 133 · function

```
bool FSequencerFilterData::IsFilteredOut(const TViewModelPtr<IOutlinerExtension> & InNode) const
```

AST · строки 133–137

```
136 Возвращает ProcessedNodes.Contains(InNode) && !FilterInNodes.Contains(InNode)
```

<a id="sym-1088697"></a>

## FSequencerFilterData::ResolveTrack

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 139 · function

```
TWeakViewModelPtr<ITrackExtension> FSequencerFilterData::ResolveTrack(FSequencerTrackFilterType InNode)
```

AST · строки 139–167

```
141 Если (!InNode.IsValid())
143   Возвращает nullptr
146 Объявляет — const TWeakViewModelPtr<IOutlinerExtension> WeakOutlinerNode = InNode.ImplicitCast();
149 Если (ResolvedTracks.Contains(WeakOutlinerNode))
151   Если (const TViewModelPtr<ITrackExtension> ResolvedTrack = ResolvedTracks[WeakOutlinerNode].Pin())
153     Возвращает ResolvedTrack
156   Вызывает ResolvedTracks.Remove(WeakOutlinerNode)
160 Если (const TViewModelPtr<ITrackExtension> AncestorTrack = InNode->FindAncestorOfType<ITrackExtension>(true))
162   Вызывает ResolvedTracks.Add(WeakOutlinerNode, AncestorTrack)
163   Возвращает AncestorTrack
166 Возвращает nullptr
```

<a id="sym-1088698"></a>

## FSequencerFilterData::ResolveMovieSceneTrackObject

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 169 · function

```
UMovieSceneTrack * FSequencerFilterData::ResolveMovieSceneTrackObject(FSequencerTrackFilterType InNode)
```

AST · строки 169–199

```
171 Если (!InNode.IsValid())
173   Возвращает nullptr
176 Объявляет — const TWeakViewModelPtr<IOutlinerExtension> WeakOutlinerNode = InNode.ImplicitCast();
179 Если (ResolvedTrackObjects.Contains(WeakOutlinerNode))
181   Если (ResolvedTrackObjects[WeakOutlinerNode].IsValid())
183     Возвращает ResolvedTrackObjects[WeakOutlinerNode].Get()
186   Вызывает ResolvedTrackObjects.Remove(WeakOutlinerNode)
189 Если (const TViewModelPtr<ITrackExtension> AncestorTrackModel = InNode->FindAncestorOfType<ITrackExtension>(true))
191   Если (UMovieSceneTrack* const TrackObject = AncestorTrackModel->GetTrack())
193     Вызывает ResolvedTrackObjects.Add(WeakOutlinerNode, TrackObject)
194     Возвращает TrackObject
198 Возвращает nullptr
```

<a id="sym-1088699"></a>

## FSequencerFilterData::ResolveTrackBoundObject

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 201 · function

```
UObject * FSequencerFilterData::ResolveTrackBoundObject(ISequencer & InSequencer,FSequencerTrackFilterType InNode)
```

AST · строки 201–231

```
203 Если (!InNode.IsValid())
205   Возвращает nullptr
208 Объявляет — const TWeakViewModelPtr<IOutlinerExtension> WeakOutlinerNode = InNode.ImplicitCast();
211 Если (ResolvedObjects.Contains(WeakOutlinerNode))
213   Если (ResolvedObjects[WeakOutlinerNode].IsValid())
215     Возвращает ResolvedObjects[WeakOutlinerNode].Get()
218   Вызывает ResolvedObjects.Remove(WeakOutlinerNode)
221 Если (const TViewModelPtr<IObjectBindingExtension> ObjectBindingModel = InNode->FindAncestorOfType<IObjectBindingExtension>(true))
223   Если (UObject* const BoundObject = InSequencer.FindSpawnedObjectOrTemplate(ObjectBindingModel->GetObjectGuid()))
225     Вызывает ResolvedObjects.Add(WeakOutlinerNode, BoundObject)
226     Возвращает BoundObject
230 Возвращает nullptr
```

<a id="sym-1088700"></a>

## FSequencerFilterData::ApplyToNodes

Source/Editor/Sequencer/Private/Filters/SequencerFilterData.cpp, строка 233 · function

```
int32 FSequencerFilterData::ApplyToNodes(const TViewModelPtr<IOutlinerExtension> & InNode,TFunctionRef<void (const TViewModelPtr<IOutlinerExtension> &)> && InCallback,ENodeVisitFlags InFlags)
```

AST · строки 233–270

```
239 Объявляет — int32 NodeCount = 0;
240 Если (!InNode.IsValid())
242   Возвращает NodeCount
245 Если (EnumHasAnyFlags(InFlags, ENodeVisitFlags::IncludeParents))
247   Перебор — for (TViewModelPtr<IOutlinerExtension> ParentNode : InNode.AsModel()->GetAncestorsOfType<IOutlinerExtension>())
249     Операция — ++NodeCount
250     Вызывает InCallback(ParentNode)
254 Если (EnumHasAnyFlags(InFlags, ENodeVisitFlags::IncludeSelf))
256   Операция — ++NodeCount
257   Вызывает InCallback(InNode)
260 Если (EnumHasAnyFlags(InFlags, ENodeVisitFlags::IncludeChildren))
262   Перебор — for (TViewModelPtr<IOutlinerExtension> ChildNode : InNode.AsModel()->GetDescendantsOfType<IOutlinerExtension>())
264     Операция — ++NodeCount
265     Вызывает InCallback(ChildNode)
269 Возвращает NodeCount
```

<a id="sym-1088701"></a>

## FSequencerTrackFilterCollection::FSequencerTrackFilterCollection

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 8 · function

```
FSequencerTrackFilterCollection::FSequencerTrackFilterCollection(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 8–11

```
9 Инициализирует — : FilterInterface(InFilterInterface)
10 Пустое тело функции.
```

<a id="sym-1088702"></a>

## FSequencerTrackFilterCollection::ContainsFilter

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 13 · function

```
bool FSequencerTrackFilterCollection::ContainsFilter(const TSharedRef<FSequencerTrackFilter> & InItem) const
```

AST · строки 13–29

```
15 Объявляет — bool bOutContains = false;
17 Вызывает ForEachFilter([&InItem, &bOutContains] (const TSharedRef<FSequencerTrackFilter>& InTrackFilter) -> bool { if (InItem == InTrackFilter) { bOutContains = true; return false; } return true; })
28 Возвращает bOutContains
```

<a id="sym-1088703"></a>

## FSequencerTrackFilterCollection::ContainsFilter::__anon4d8f182a0102

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 19 · function

```
bool FSequencerTrackFilterCollection::ContainsFilter::__anon4d8f182a0102(const TSharedRef<FSequencerTrackFilter>& InTrackFilter)
```

Лямбда AST · строки 19–26

```
17 Захват лямбды — [&InItem, &bOutContains]
20 Если (InItem == InTrackFilter)
22   Записывает в bOutContains значение true
23   Возвращает false
25 Возвращает true
```

<a id="sym-1088704"></a>

## FSequencerTrackFilterCollection::RemoveAll

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 31 · function

```
void FSequencerTrackFilterCollection::RemoveAll()
```

AST · строки 31–43

```
33 Объявляет — using namespace UE::Sequencer;
35 Перебор — for (const TSharedPtr<IFilter<TViewModelPtr<FViewModel>>>& Filter : ChildFilters)
37   Вызывает Filter->OnChanged().RemoveAll(this)
40 Вызывает ChildFilters.Empty()
42 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1088705"></a>

## FSequencerTrackFilterCollection::Add

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 45 · function

```
int32 FSequencerTrackFilterCollection::Add(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 45–61

```
47 Объявляет — int32 ExistingIdx = INDEX_NONE;
48 Если (ChildFilters.Find(InFilter, ExistingIdx))
51   Возвращает ExistingIdx
54 Вызывает InFilter->OnChanged().AddSP(this, &FSequencerTrackFilterCollection::OnChildFilterChanged)
56 Объявляет — int32 Result = ChildFilters.Add(InFilter);
58 Вызывает ChangedEvent.Broadcast()
60 Возвращает Result
```

<a id="sym-1088706"></a>

## FSequencerTrackFilterCollection::Remove

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 63 · function

```
int32 FSequencerTrackFilterCollection::Remove(const TSharedRef<FSequencerTrackFilter> & InFilter)
```

AST · строки 63–76

```
65 Вызывает InFilter->OnChanged().RemoveAll(this)
67 Объявляет — int32 Result = ChildFilters.Remove(InFilter);
70 Если (Result > 0)
72   Вызывает ChangedEvent.Broadcast()
75 Возвращает Result
```

<a id="sym-1088707"></a>

## FSequencerTrackFilterCollection::GetFilterAtIndex

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 78 · function

```
TSharedRef<FSequencerTrackFilter> FSequencerTrackFilterCollection::GetFilterAtIndex(const int32 InIndex)
```

AST · строки 78–82

```
80 Вызывает check(ChildFilters.IsValidIndex(InIndex))
81 Возвращает StaticCastSharedPtr<FSequencerTrackFilter>(ChildFilters[InIndex]).ToSharedRef()
```

<a id="sym-1088708"></a>

## FSequencerTrackFilterCollection::Num

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 84 · function

```
int32 FSequencerTrackFilterCollection::Num() const
```

Возвращает результат ChildFilters.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ChildFilters.Num()
```

<a id="sym-1088709"></a>

## FSequencerTrackFilterCollection::IsEmpty

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 89 · function

```
bool FSequencerTrackFilterCollection::IsEmpty() const
```

Возвращает результат ChildFilters.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает ChildFilters.IsEmpty()
```

<a id="sym-1088710"></a>

## FSequencerTrackFilterCollection::Sort

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 94 · function

```
void FSequencerTrackFilterCollection::Sort()
```

AST · строки 94–106

```
96 Вызывает ChildFilters.Sort([](const TSharedPtr<IFilter<FSequencerTrackFilterType>>& LHS, const TSharedPtr<IFilter<FSequencerTrackFilterType>>& RHS) { const TSharedPtr<FSequencerTrackFilter> CastedLHS = StaticCastSharedPtr<FSequencerTrackFilter>(LHS); const TSharedPtr<FSequencerTrackFilter> CastedRHS = StaticCastSharedPtr<FSequencerTrackFilter>(RHS); if (CastedLHS.IsValid() && CastedRHS.IsValid()) { return CastedLHS->GetDisplayName().ToString() < CastedRHS->GetDisplayName().ToString(); } return true; })
```

<a id="sym-1088711"></a>

## FSequencerTrackFilterCollection::Sort::__anon4d8f182a0202

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 97 · function

```
FSequencerTrackFilterCollection::Sort::__anon4d8f182a0202(const TSharedPtr<IFilter<FSequencerTrackFilterType>>& LHS, const TSharedPtr<IFilter<FSequencerTrackFilterType>>& RHS)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — []
98 Объявляет — const TSharedPtr<FSequencerTrackFilter> CastedLHS = StaticCastSharedPtr<FSequencerTrackFilter>(LHS);
99 Объявляет — const TSharedPtr<FSequencerTrackFilter> CastedRHS = StaticCastSharedPtr<FSequencerTrackFilter>(RHS);
100 Если (CastedLHS.IsValid() && CastedRHS.IsValid())
102   Возвращает CastedLHS->GetDisplayName().ToString() < CastedRHS->GetDisplayName().ToString()
104 Возвращает true
```

<a id="sym-1088712"></a>

## FSequencerTrackFilterCollection::OnChildFilterChanged

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 108 · function

```
void FSequencerTrackFilterCollection::OnChildFilterChanged()
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1088713"></a>

## FSequencerTrackFilterCollection::GetFilterDisplayNames

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 113 · function

```
TArray<FText> FSequencerTrackFilterCollection::GetFilterDisplayNames() const
```

AST · строки 113–125

```
115 Объявляет — TArray<FText> OutDisplayNames;
117 Вызывает ForEachFilter([&OutDisplayNames] (const TSharedRef<FSequencerTrackFilter>& InTrackFilter) -> bool { OutDisplayNames.Add(InTrackFilter->GetDisplayName()); return true; })
124 Возвращает OutDisplayNames
```

<a id="sym-1088714"></a>

## FSequencerTrackFilterCollection::GetFilterDisplayNames::__anon4d8f182a0302

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 119 · function

```
bool FSequencerTrackFilterCollection::GetFilterDisplayNames::__anon4d8f182a0302(const TSharedRef<FSequencerTrackFilter>& InTrackFilter)
```

Лямбда AST · строки 119–122

```
117 Захват лямбды — [&OutDisplayNames]
120 Вызывает OutDisplayNames.Add(InTrackFilter->GetDisplayName())
121 Возвращает true
```

<a id="sym-1088715"></a>

## FSequencerTrackFilterCollection::GetAllFilters

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 127 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerTrackFilterCollection::GetAllFilters(const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

AST · строки 127–140

```
129 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> OutFilters;
131 Вызывает ForEachFilter([&OutFilters] (const TSharedRef<FSequencerTrackFilter>& InTrackFilter) -> bool { OutFilters.Add(InTrackFilter); return true; } , InCategories)
139 Возвращает OutFilters
```

<a id="sym-1088716"></a>

## FSequencerTrackFilterCollection::GetAllFilters::__anon4d8f182a0402

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 133 · function

```
bool FSequencerTrackFilterCollection::GetAllFilters::__anon4d8f182a0402(const TSharedRef<FSequencerTrackFilter>& InTrackFilter)
```

Лямбда AST · строки 133–136

```
131 Захват лямбды — [&OutFilters]
134 Вызывает OutFilters.Add(InTrackFilter)
135 Возвращает true
```

<a id="sym-1088717"></a>

## FSequencerTrackFilterCollection::GetCategories

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 142 · function

```
TSet<TSharedRef<FFilterCategory>> FSequencerTrackFilterCollection::GetCategories(const TSet<TSharedRef<FSequencerTrackFilter>> * InFilters) const
```

AST · строки 142–163

```
144 Объявляет — TSet<TSharedRef<FFilterCategory>> OutCategories;
146 Вызывает ForEachFilter([InFilters, &OutCategories] (const TSharedRef<FSequencerTrackFilter>& InTrackFilter) -> bool { if (!InFilters || InFilters->Contains(InTrackFilter)) { if (const TSharedPtr<FFilterCategory> Category = InTrackFilter->GetCategory()) { if (const TSharedPtr<FFilterCategory> CategoryCasted = StaticCastSharedPtr<FFilterCategory>(Category)) { OutCategories.Add(CategoryCasted.ToSharedRef()); } } } return true; })
162 Возвращает OutCategories
```

<a id="sym-1088718"></a>

## FSequencerTrackFilterCollection::GetCategories::__anon4d8f182a0502

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 148 · function

```
bool FSequencerTrackFilterCollection::GetCategories::__anon4d8f182a0502(const TSharedRef<FSequencerTrackFilter>& InTrackFilter)
```

Лямбда AST · строки 148–160

```
146 Захват лямбды — [InFilters, &OutCategories]
149 Если (!InFilters || InFilters->Contains(InTrackFilter))
151   Если (const TSharedPtr<FFilterCategory> Category = InTrackFilter->GetCategory())
153     Если (const TSharedPtr<FFilterCategory> CategoryCasted = StaticCastSharedPtr<FFilterCategory>(Category))
155       Вызывает OutCategories.Add(CategoryCasted.ToSharedRef())
159 Возвращает true
```

<a id="sym-1088719"></a>

## FSequencerTrackFilterCollection::GetCategoryFilters

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 165 · function

```
TArray<TSharedRef<FSequencerTrackFilter>> FSequencerTrackFilterCollection::GetCategoryFilters(const TSharedRef<FFilterCategory> & InCategory) const
```

AST · строки 165–180

```
167 Объявляет — TArray<TSharedRef<FSequencerTrackFilter>> OutFilters;
169 Вызывает ForEachFilter([&InCategory, &OutFilters] (const TSharedRef<FSequencerTrackFilter>& InTrackFilter) -> bool { if (InTrackFilter->GetCategory() == InCategory) { OutFilters.Add(InTrackFilter); } return true; })
179 Возвращает OutFilters
```

<a id="sym-1088720"></a>

## FSequencerTrackFilterCollection::GetCategoryFilters::__anon4d8f182a0602

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 171 · function

```
bool FSequencerTrackFilterCollection::GetCategoryFilters::__anon4d8f182a0602(const TSharedRef<FSequencerTrackFilter>& InTrackFilter)
```

Лямбда AST · строки 171–177

```
169 Захват лямбды — [&InCategory, &OutFilters]
172 Если (InTrackFilter->GetCategory() == InCategory)
174   Вызывает OutFilters.Add(InTrackFilter)
176 Возвращает true
```

<a id="sym-1088721"></a>

## FSequencerTrackFilterCollection::ForEachFilter

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCollection.cpp, строка 182 · function

```
void FSequencerTrackFilterCollection::ForEachFilter(const TFunctionRef<bool (const TSharedRef<FSequencerTrackFilter> &)> & InFunction,const TArray<TSharedRef<FFilterCategory>> & InCategories) const
```

AST · строки 182–211

```
185 Объявляет — using namespace UE::Sequencer;
187 Объявляет — UMovieSceneSequence* const RootSequence = FilterInterface.GetSequencer().GetRootMovieSceneSequence();
188 Если (!RootSequence)
190   Завершает вызов без значения
193 Перебор — for (const TSharedPtr<IFilter<TViewModelPtr<FViewModel>>>& Filter : ChildFilters)
195   Объявляет — const TSharedPtr<FSequencerTrackFilter> FilterCasted = StaticCastSharedPtr<FSequencerTrackFilter>(Filter);
196   Если (!FilterCasted.IsValid())
198     Переходит к следующей итерации — continue;
201   Если (!InCategories.IsEmpty() && InCategories.Contains(FilterCasted->GetCategory()))
203     Переходит к следующей итерации — continue;
206   Если (!InFunction(FilterCasted.ToSharedRef()))
208     Завершает вызов без значения
```

<a id="sym-1088722"></a>

## FSequencerTrackFilterCommands::FSequencerTrackFilterCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.cpp, строка 8 · function

```
FSequencerTrackFilterCommands::FSequencerTrackFilterCommands()
```

AST · строки 8–14

```
9 Инициализирует — : TCommands<FSequencerTrackFilterCommands>("SequencerTrackFilters" , LOCTEXT("SequencerTrackFilters", "Sequencer Track Filters") , TEXT("Sequencer") , FAppStyle::GetAppStyleSetName())
13 Пустое тело функции.
```

<a id="sym-1088723"></a>

## FSequencerTrackFilterCommands::RegisterCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.cpp, строка 16 · function

```
void FSequencerTrackFilterCommands::RegisterCommands()
```

AST с фрагментами · строки 16–71

```
18 Вызывает UI_COMMAND(ToggleFilterBarVisibility, "Filter Bar Visibility", "Toggle the visibility of the filter bar. The filter bar will only be displayed when there are enabled filters", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::F))
20 Вызывает UI_COMMAND(ResetFilters, "Reset Filters", "Reset all enabled filters", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ToggleMuteFilters, "Mute Filters", "Mute or Unmute all active filters", EUserInterfaceActionType::ToggleButton, FInputChord())
24 Вызывает UI_COMMAND(DisableAllFilters, "Remove All Filters", "Disables all filters and removes them from the filter bar", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(ToggleActivateEnabledFilters, "Toggle Active State", "Activates or deactivates all enabled filters", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ActivateAllFilters, "Activate All Filters", "Activates all enabled filters", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(DeactivateAllFilters, "Deactivate All Filters", "Deactivates all enabled filters", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(ToggleLinkedFiltering, "Toggle Linked Filtering", "Toggles whether filtering should use the filter state shared with other UI or its own instance.", EUserInterfaceActionType::ToggleButton, FInputChord())
32 Вызывает UI_COMMAND(TogglePreserveFiltersOnUnlink, "Preserve Filters on Unlink", "Toggles whether when you unlink your filters, you want the filters in your linked filter bar to be copied into the unlinked filter bar.", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(HideSelectedTracks, "Hide Selected Tracks", "Hide all selected tracks", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::W))
35 Вызывает UI_COMMAND(IsolateSelectedTracks, "Isolate Selected Tracks", "Isolate all selected tracks", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::Q))
37 Вызывает UI_COMMAND(ClearHiddenTracks, "Show Hidden Tracks", "Show all hidden tracks", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::W))
38 Вызывает UI_COMMAND(ClearIsolatedTracks, "Unisolate Isolated Tracks", "Unisolate all isolated tracks", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::Q))
40 Вызывает UI_COMMAND(ShowAllTracks, "Show All Tracks", "Show all tracks", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::E))
42 Вызывает UI_COMMAND(ShowLocationCategoryGroups, "Show Location Groups", "Show all location category groups and hide everything else", EUserInterfaceActionType::Button, FInputChord(EKeys::P))
43 Вызывает UI_COMMAND(ShowRotationCategoryGroups, "Show Rotation Groups", "Show all rotation category groups and hide everything else", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
44 Вызывает UI_COMMAND(ShowScaleCategoryGroups, "Show Scale Groups", "Show all scale category groups and hide everything else", EUserInterfaceActionType::Button, FInputChord(EKeys::C))
46 Вызывает UI_COMMAND(ToggleFilter_Audio, "Toggle Audio Filter", "Toggle the filter for Audio tracks", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(ToggleFilter_DataLayer, "Toggle Data Layer Filter", "Toggle the filter for Data Layer tracks", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND(ToggleFilter_Event, "Toggle Event Filter", "Toggle the filter for Event tracks", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(ToggleFilter_Fade, "Toggle Fade Filter", "Toggle the filter for Fade tracks", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(ToggleFilter_Folder, "Toggle Folder Filter", "Toggle the filter for Folder tracks", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(ToggleFilter_LevelVisibility, "Toggle Level Visibility Filter", "Toggle the filter for Level Visibility tracks", EUserInterfaceActionType::Button, FInputChord())
52 Вызывает UI_COMMAND(ToggleFilter_Particle, "Toggle Particle Filter", "Toggle the filter for Particle tracks", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(ToggleFilter_CinematicShot, "Toggle Cinematic Shot Filter", "Toggle the filter for Cinematic Shot tracks", EUserInterfaceActionType::Button, FInputChord())
54 Вызывает UI_COMMAND(ToggleFilter_Subsequence, "Toggle Sub Tracks Filter", "Toggle the filter for Sub tracks", EUserInterfaceActionType::Button, FInputChord())
55 Вызывает UI_COMMAND(ToggleFilter_TimeDilation, "Toggle Time Dilation Filter", "Toggle the filter for Time Dilation tracks", EUserInterfaceActionType::Button, FInputChord())
56 Вызывает UI_COMMAND(ToggleFilter_TimeWarp, "Toggle Time Warp Filter", "Toggle the filter for Time Warp tracks", EUserInterfaceActionType::Button, FInputChord())
58 Вызывает UI_COMMAND(ToggleFilter_Camera, "Toggle Camera Filter", "Toggle the filter for Camera tracks", EUserInterfaceActionType::Button, FInputChord())
59 Вызывает UI_COMMAND(ToggleFilter_CameraCut, "Toggle Camera Cut Filter", "Toggle the filter for Camera Cut tracks", EUserInterfaceActionType::Button, FInputChord())
60 Вызывает UI_COMMAND(ToggleFilter_Light, "Toggle Light Filter", "Toggle the filter for Light tracks", EUserInterfaceActionType::Button, FInputChord())
61 Вызывает UI_COMMAND(ToggleFilter_SkeletalMesh, "Toggle Skeletal Mesh Filter", "Toggle the filter for Skeletal Mesh tracks", EUserInterfaceActionType::Button, FInputChord())
63 Вызывает UI_COMMAND(ToggleFilter_Condition, "Toggle Condition Filter", "Toggle the filter for tracks with conditions", EUserInterfaceActionType::Button, FInputChord())
64 Вызывает UI_COMMAND(ToggleFilter_Keyed, "Toggle Keyed Filter", "Toggle the filter for Keyed tracks", EUserInterfaceActionType::Button, FInputChord(EKeys::U))
65 Вызывает UI_COMMAND(ToggleFilter_Modified, "Toggle Modified Filter", "Toggle the filter for Modified tracks", EUserInterfaceActionType::Button, FInputChord())
66 Вызывает UI_COMMAND(ToggleFilter_Selected, "Toggle Selected In Viewport Filter", "Toggle the filter for Selected In Viewport tracks", EUserInterfaceActionType::Button, FInputChord(EKeys::F10))
67 Вызывает UI_COMMAND(ToggleFilter_Unbound, "Toggle Unbound Filter", "Toggle the filter for Unbound tracks", EUserInterfaceActionType::Button, FInputChord())
69 Вызывает UI_COMMAND(ToggleFilter_Groups, "Toggle Groups Filter", "Toggle the filter for Group tracks", EUserInterfaceActionType::Button, FInputChord())
70 Вызывает UI_COMMAND(ToggleFilter_Levels, "Toggle Levels Filter", "Toggle the filter for Level tracks", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1088724"></a>

## FSequencerTrackFilterCommands::GetAllCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.cpp, строка 73 · function

```
TArray<TSharedPtr<FUICommandInfo>> FSequencerTrackFilterCommands::GetAllCommands() const
```

AST · строки 73–126

```
75 Объявляет — TArray<TSharedPtr<FUICommandInfo>> OutCommands;
77 Вызывает OutCommands.Add(ToggleFilterBarVisibility)
79 Вызывает OutCommands.Add(ResetFilters)
81 Вызывает OutCommands.Add(ToggleMuteFilters)
83 Вызывает OutCommands.Add(DisableAllFilters)
85 Вызывает OutCommands.Add(ToggleActivateEnabledFilters)
87 Вызывает OutCommands.Add(HideSelectedTracks)
88 Вызывает OutCommands.Add(IsolateSelectedTracks)
90 Вызывает OutCommands.Add(ClearHiddenTracks)
91 Вызывает OutCommands.Add(ClearIsolatedTracks)
93 Вызывает OutCommands.Add(ShowAllTracks)
95 Вызывает OutCommands.Add(ShowLocationCategoryGroups)
96 Вызывает OutCommands.Add(ShowRotationCategoryGroups)
97 Вызывает OutCommands.Add(ShowScaleCategoryGroups)
99 Вызывает OutCommands.Add(ToggleFilter_Audio)
100 Вызывает OutCommands.Add(ToggleFilter_DataLayer)
101 Вызывает OutCommands.Add(ToggleFilter_Event)
102 Вызывает OutCommands.Add(ToggleFilter_Fade)
103 Вызывает OutCommands.Add(ToggleFilter_Folder)
104 Вызывает OutCommands.Add(ToggleFilter_LevelVisibility)
105 Вызывает OutCommands.Add(ToggleFilter_Particle)
106 Вызывает OutCommands.Add(ToggleFilter_CinematicShot)
107 Вызывает OutCommands.Add(ToggleFilter_Subsequence)
108 Вызывает OutCommands.Add(ToggleFilter_TimeDilation)
109 Вызывает OutCommands.Add(ToggleFilter_TimeWarp)
111 Вызывает OutCommands.Add(ToggleFilter_Camera)
112 Вызывает OutCommands.Add(ToggleFilter_CameraCut)
113 Вызывает OutCommands.Add(ToggleFilter_Light)
114 Вызывает OutCommands.Add(ToggleFilter_SkeletalMesh)
116 Вызывает OutCommands.Add(ToggleFilter_Condition)
117 Вызывает OutCommands.Add(ToggleFilter_Keyed)
118 Вызывает OutCommands.Add(ToggleFilter_Modified)
119 Вызывает OutCommands.Add(ToggleFilter_Selected)
120 Вызывает OutCommands.Add(ToggleFilter_Unbound)
122 Вызывает OutCommands.Add(ToggleFilter_Groups)
123 Вызывает OutCommands.Add(ToggleFilter_Levels)
125 Возвращает OutCommands
```

<a id="sym-1088725"></a>

## FSequencerTrackFilterCommands::FSequencerTrackFilterCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.h, строка 12 · prototype

```
FSequencerTrackFilterCommands::FSequencerTrackFilterCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088722)

<a id="sym-1088726"></a>

## FSequencerTrackFilterCommands::RegisterCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.h, строка 15 · prototype

```
void FSequencerTrackFilterCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088723)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-1088727"></a>

## FSequencerTrackFilterCommands::GetAllCommands

Source/Editor/Sequencer/Private/Filters/SequencerTrackFilterCommands.h, строка 18 · prototype

```
TArray<TSharedPtr<FUICommandInfo>> FSequencerTrackFilterCommands::GetAllCommands() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088724)

<a id="sym-1088728"></a>

## FSequencerTextFilterExpressionContext::FSequencerTextFilterExpressionContext

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 12 · function

```
FSequencerTextFilterExpressionContext::FSequencerTextFilterExpressionContext(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FilterInterface(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-1088729"></a>

## FSequencerTextFilterExpressionContext::SetFilterItem

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 17 · function

```
void FSequencerTextFilterExpressionContext::SetFilterItem(FSequencerTrackFilterType InFilterItem)
```

Выполняет присваивание FilterItem из InFilterItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в FilterItem значение InFilterItem
```

<a id="sym-1088730"></a>

## FSequencerTextFilterExpressionContext::TestBasicStringExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 22 · function

```
bool FSequencerTextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 22–70

```
25 Объявляет — constexpr ETextFilterTextComparisonMode TextComparisonMode = ETextFilterTextComparisonMode::Partial;
27 Перебор — for (const FViewModelPtr& OutlinerItem : FilterItem->GetAncestors(/*bIncludeThis=*/true))
29   Если (const TViewModelPtr<FChannelGroupOutlinerModel> ChannelGroupOutlinerModel = OutlinerItem.ImplicitCast())
31     Объявляет — const FTextFilterString TrackLabel = ChannelGroupOutlinerModel->GetLabel().ToString();
32     Если (TextFilterUtils::TestBasicStringExpression(TrackLabel, InValue, TextComparisonMode))
34       Возвращает true
37     Объявляет — const FTextFilterString ChannelName = ChannelGroupOutlinerModel->GetChannelName();
38     Если (TextFilterUtils::TestBasicStringExpression(ChannelName, InValue, TextComparisonMode))
40       Возвращает true
43   Иначе
43     Если (const TViewModelPtr<FCategoryGroupModel> CategoryGroupModel = OutlinerItem.ImplicitCast())
45       Объявляет — const FTextFilterString CategoryName = CategoryGroupModel->GetCategoryName();
46       Если (TextFilterUtils::TestBasicStringExpression(CategoryName, InValue, TextComparisonMode))
48         Возвращает true
51     Иначе
51       Если (const TViewModelPtr<FChannelGroupModel> ChannelGroupModel = OutlinerItem.ImplicitCast())
53         Объявляет — const FTextFilterString CategoryName = ChannelGroupModel->GetChannelName();
54         Если (TextFilterUtils::TestBasicStringExpression(CategoryName, InValue, TextComparisonMode))
56           Возвращает true
59       Иначе
59         Если (const TViewModelPtr<IOutlinerExtension> OutlinerExtension = OutlinerItem.ImplicitCast())
61           Объявляет — const FTextFilterString TrackLabel = OutlinerExtension->GetLabel().ToString();
62           Если (TextFilterUtils::TestBasicStringExpression(TrackLabel, InValue, TextComparisonMode))
64             Возвращает true
69 Возвращает false
```

<a id="sym-1088731"></a>

## FSequencerTextFilterExpressionContext::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 72 · function

```
bool FSequencerTextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 72–89

```
77 Если (!FilterItem.IsValid())
79   Возвращает false
82 Объявляет — const TSet<FName> Keys = GetKeys();
83 Если (!Keys.IsEmpty() && !Keys.Contains(InKey))
85   Возвращает false
88 Возвращает !InValue.IsEmpty()
```

<a id="sym-1088732"></a>

## FSequencerTextFilterExpressionContext::GetFocusedMovieSceneSequence

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 91 · function

```
UMovieSceneSequence * FSequencerTextFilterExpressionContext::GetFocusedMovieSceneSequence() const
```

AST · строки 91–94

```
93 Возвращает FilterInterface.GetSequencer().GetFocusedMovieSceneSequence()
```

<a id="sym-1088733"></a>

## FSequencerTextFilterExpressionContext::GetFocusedGetMovieScene

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 96 · function

```
UMovieScene * FSequencerTextFilterExpressionContext::GetFocusedGetMovieScene() const
```

AST · строки 96–100

```
98 Объявляет — const UMovieSceneSequence* const FocusedMovieSceneSequence = GetFocusedMovieSceneSequence();
99 Возвращает FocusedMovieSceneSequence ? FocusedMovieSceneSequence->GetMovieScene() : nullptr
```

<a id="sym-1088734"></a>

## FSequencerTextFilterExpressionContext::GetMovieSceneTrack

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 102 · function

```
UMovieSceneTrack * FSequencerTextFilterExpressionContext::GetMovieSceneTrack() const
```

AST · строки 102–105

```
104 Возвращает FilterInterface.GetFilterData().ResolveMovieSceneTrackObject(FilterItem)
```

<a id="sym-1088735"></a>

## FSequencerTextFilterExpressionContext::GetBoundObject

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpressionContext.cpp, строка 107 · function

```
UObject * FSequencerTextFilterExpressionContext::GetBoundObject() const
```

AST · строки 107–110

```
109 Возвращает FilterInterface.GetFilterData().ResolveTrackBoundObject(FilterInterface.GetSequencer(), FilterItem)
```

<a id="sym-1088736"></a>

## FSequencerTextFilterExpression_BindingName::FSequencerTextFilterExpression_BindingName

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.cpp, строка 11 · function

```
FSequencerTextFilterExpression_BindingName::FSequencerTextFilterExpression_BindingName(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-1088737"></a>

## FSequencerTextFilterExpression_BindingName::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.cpp, строка 16 · function

```
TSet<FName> FSequencerTextFilterExpression_BindingName::GetKeys() const
```

AST · строки 16–19

```
18 Возвращает { TEXT("BindingName") }
```

<a id="sym-1088738"></a>

## FSequencerTextFilterExpression_BindingName::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.cpp, строка 21 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_BindingName::GetValueType() const
```

AST · строки 21–24

```
23 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088739"></a>

## FSequencerTextFilterExpression_BindingName::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.cpp, строка 26 · function

```
FText FSequencerTextFilterExpression_BindingName::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_BindingName", "Filter by track object binding name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ExpressionDescription_BindingName", "Filter by track object binding name")
```

<a id="sym-1088740"></a>

## FSequencerTextFilterExpression_BindingName::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.cpp, строка 31 · function

```
bool FSequencerTextFilterExpression_BindingName::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 31–51

```
36 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
38   Возвращает true
41 Перебор — for (const TViewModelPtr<FObjectBindingModel>& ObjectBindingModel : FilterItem->GetAncestorsOfType<FObjectBindingModel>())
43   Объявляет — const FString Label = ObjectBindingModel->GetLabel().ToString();
44   Если (TextFilterUtils::TestComplexExpression(Label, InValue, InComparisonOperation, InTextComparisonMode))
46     Возвращает true
50 Возвращает false
```

<a id="sym-1088741"></a>

## FSequencerTextFilterExpression_BindingName::FSequencerTextFilterExpression_BindingName

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.h, строка 10 · prototype

```
FSequencerTextFilterExpression_BindingName::FSequencerTextFilterExpression_BindingName(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088736)

<a id="sym-1088742"></a>

## FSequencerTextFilterExpression_BindingName::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_BindingName::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088737)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088743"></a>

## FSequencerTextFilterExpression_BindingName::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_BindingName::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088738)

<a id="sym-1088744"></a>

## FSequencerTextFilterExpression_BindingName::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_BindingName::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088739)

<a id="sym-1088745"></a>

## FSequencerTextFilterExpression_BindingName::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingName.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_BindingName::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088740)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088746"></a>

## FSequencerTextFilterExpression_BindingType::FSequencerTextFilterExpression_BindingType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.cpp, строка 16 · function

```
FSequencerTextFilterExpression_BindingType::FSequencerTextFilterExpression_BindingType(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 16–19

```
17 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
18 Пустое тело функции.
```

<a id="sym-1088747"></a>

## FSequencerTextFilterExpression_BindingType::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.cpp, строка 21 · function

```
TSet<FName> FSequencerTextFilterExpression_BindingType::GetKeys() const
```

AST · строки 21–24

```
23 Возвращает { TEXT("BindingClass"), TEXT("BindingType") }
```

<a id="sym-1088748"></a>

## FSequencerTextFilterExpression_BindingType::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.cpp, строка 26 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_BindingType::GetValueType() const
```

AST · строки 26–29

```
28 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088749"></a>

## FSequencerTextFilterExpression_BindingType::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.cpp, строка 31 · function

```
FText FSequencerTextFilterExpression_BindingType::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_BindingType", "Filter by presence of a binding with the given type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("ExpressionDescription_BindingType", "Filter by presence of a binding with the given type")
```

<a id="sym-1088750"></a>

## FSequencerTextFilterExpression_BindingType::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.cpp, строка 36 · function

```
bool FSequencerTextFilterExpression_BindingType::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 36–117

```
41 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
43   Возвращает true
46 Объявляет — const TViewModelPtr<IObjectBindingExtension> ObjectBindingExtension = FilterItem->FindAncestorOfType<IObjectBindingExtension>(true);
47 Если (!ObjectBindingExtension.IsValid())
49   Возвращает false
52 Объявляет — FGuid ObjectBindingID = ObjectBindingExtension->GetObjectGuid();
54 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
55 Если (!FocusedSequence)
57   Возвращает true
60 Объявляет — const FMovieSceneBindingReferences* BindingReferences = FocusedSequence->GetBindingReferences();
61 Объявляет — const FMovieSceneBindingReference* BindingReference = BindingReferences ? BindingReferences->GetReference(ObjectBindingID, 0) : nullptr;
64 Если (TextFilterUtils::TestComplexExpression(TEXT("Possessable"), InValue, InComparisonOperation, InTextComparisonMode))
66   Если (!BindingReferences)
68     Возвращает FocusedSequence->GetMovieScene()->FindPossessable(ObjectBindingID) != nullptr
70   Иначе
70     Если (!BindingReference)
72       Возвращает false
74     Иначе
76       Возвращает !BindingReference->Locator.IsEmpty() && BindingReference->CustomBinding == nullptr
79 Иначе
79   Если (TextFilterUtils::TestComplexExpression(TEXT("Spawnable"), InValue, InComparisonOperation, InTextComparisonMode))
81     Если (!BindingReferences)
83       Возвращает FocusedSequence->GetMovieScene()->FindSpawnable(ObjectBindingID) != nullptr
85     Иначе
85       Если (!BindingReference)
87         Возвращает false
89       Иначе
91         Возвращает Cast<UMovieSceneSpawnableBindingBase>(BindingReference->CustomBinding) != nullptr
94   Иначе
94     Если (TextFilterUtils::TestComplexExpression(TEXT("Replaceable"), InValue, InComparisonOperation, InTextComparisonMode))
96       Если (!BindingReferences)
98         Возвращает FocusedSequence->GetMovieScene()->FindSpawnable(ObjectBindingID) != nullptr
100       Иначе
100         Если (!BindingReference)
102           Возвращает false
104         Иначе
106           Возвращает Cast<UMovieSceneReplaceableBindingBase>(BindingReference->CustomBinding) != nullptr
109     Иначе
109       Если (!BindingReference || !BindingReference->CustomBinding)
111         Возвращает false
113       Иначе
115         Возвращает TextFilterUtils::TestComplexExpression(BindingReference->CustomBinding->GetClass()->GetName(), InValue, InComparisonOperation, InTextComparisonMode)
```

<a id="sym-1088751"></a>

## FSequencerTextFilterExpression_BindingType::FSequencerTextFilterExpression_BindingType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.h, строка 10 · prototype

```
FSequencerTextFilterExpression_BindingType::FSequencerTextFilterExpression_BindingType(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088746)

<a id="sym-1088752"></a>

## FSequencerTextFilterExpression_BindingType::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_BindingType::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088747)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088753"></a>

## FSequencerTextFilterExpression_BindingType::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_BindingType::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088748)

<a id="sym-1088754"></a>

## FSequencerTextFilterExpression_BindingType::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_BindingType::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088749)

<a id="sym-1088755"></a>

## FSequencerTextFilterExpression_BindingType::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_BindingType.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_BindingType::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088750)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088756"></a>

## FSequencerTextFilterExpression_Condition::FSequencerTextFilterExpression_Condition

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.cpp, строка 13 · function

```
FSequencerTextFilterExpression_Condition::FSequencerTextFilterExpression_Condition(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Пустое тело функции.
```

<a id="sym-1088757"></a>

## FSequencerTextFilterExpression_Condition::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.cpp, строка 18 · function

```
TSet<FName> FSequencerTextFilterExpression_Condition::GetKeys() const
```

AST · строки 18–21

```
20 Возвращает { TEXT("Condition"), TEXT("HasCondition") }
```

<a id="sym-1088758"></a>

## FSequencerTextFilterExpression_Condition::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.cpp, строка 23 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Condition::GetValueType() const
```

AST · строки 23–26

```
25 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088759"></a>

## FSequencerTextFilterExpression_Condition::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.cpp, строка 28 · function

```
FText FSequencerTextFilterExpression_Condition::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Condition", "Filter by presence of a condition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ExpressionDescription_Condition", "Filter by presence of a condition")
```

<a id="sym-1088760"></a>

## FSequencerTextFilterExpression_Condition::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.cpp, строка 33 · function

```
bool FSequencerTextFilterExpression_Condition::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 33–57

```
38 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
40   Возвращает true
43 Объявляет — const TViewModelPtr<IConditionableExtension> ConditionableExtension = FilterItem->FindAncestorOfType<IConditionableExtension>(true);
44 Если (!ConditionableExtension.IsValid())
46   Возвращает false
49 Объявляет — bool bPassed = ConditionableExtension->GetConditionState() != EConditionableConditionState::None;
51 Если (TViewModelPtr<FConditionStateCacheExtension> StateCache = CastViewModel<FConditionStateCacheExtension>(FilterItem.AsModel()->GetSharedData()))
53   Обновляет bPassed операцией |= с EnumHasAnyFlags(StateCache->GetCachedFlags(FilterItem->GetModelID()), ECachedConditionState::ParentHasCondition)
56 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
```

<a id="sym-1088761"></a>

## FSequencerTextFilterExpression_Condition::FSequencerTextFilterExpression_Condition

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Condition::FSequencerTextFilterExpression_Condition(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088756)

<a id="sym-1088762"></a>

## FSequencerTextFilterExpression_Condition::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Condition::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088757)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088763"></a>

## FSequencerTextFilterExpression_Condition::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Condition::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088758)

<a id="sym-1088764"></a>

## FSequencerTextFilterExpression_Condition::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Condition::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088759)

<a id="sym-1088765"></a>

## FSequencerTextFilterExpression_Condition::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Condition.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Condition::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088760)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088766"></a>

## FSequencerTextFilterExpression_ConditionClass::FSequencerTextFilterExpression_ConditionClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.cpp, строка 13 · function

```
FSequencerTextFilterExpression_ConditionClass::FSequencerTextFilterExpression_ConditionClass(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Пустое тело функции.
```

<a id="sym-1088767"></a>

## FSequencerTextFilterExpression_ConditionClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.cpp, строка 18 · function

```
TSet<FName> FSequencerTextFilterExpression_ConditionClass::GetKeys() const
```

AST · строки 18–21

```
20 Возвращает { TEXT("ConditionClass"), TEXT("ConditionType") }
```

<a id="sym-1088768"></a>

## FSequencerTextFilterExpression_ConditionClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.cpp, строка 23 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionClass::GetValueType() const
```

AST · строки 23–26

```
25 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088769"></a>

## FSequencerTextFilterExpression_ConditionClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.cpp, строка 28 · function

```
FText FSequencerTextFilterExpression_ConditionClass::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_ConditionClass", "Filter by presence of a condition with the given type". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ExpressionDescription_ConditionClass", "Filter by presence of a condition with the given type")
```

<a id="sym-1088770"></a>

## FSequencerTextFilterExpression_ConditionClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.cpp, строка 33 · function

```
bool FSequencerTextFilterExpression_ConditionClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 33–60

```
38 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
40   Возвращает true
43 Объявляет — const TViewModelPtr<IConditionableExtension> ConditionableExtension = FilterItem->FindAncestorOfType<IConditionableExtension>(true);
44 Если (!ConditionableExtension.IsValid())
46   Возвращает false
49 Если (ConditionableExtension->GetConditionState() == EConditionableConditionState::None)
51   Возвращает false
54 Если (const UMovieSceneCondition* Condition = ConditionableExtension->GetCondition())
56   Возвращает TextFilterUtils::TestComplexExpression(Condition->GetClass()->GetName(), InValue, InComparisonOperation, InTextComparisonMode)
59 Возвращает false
```

<a id="sym-1088771"></a>

## FSequencerTextFilterExpression_ConditionClass::FSequencerTextFilterExpression_ConditionClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.h, строка 10 · prototype

```
FSequencerTextFilterExpression_ConditionClass::FSequencerTextFilterExpression_ConditionClass(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088766)

<a id="sym-1088772"></a>

## FSequencerTextFilterExpression_ConditionClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_ConditionClass::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088767)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088773"></a>

## FSequencerTextFilterExpression_ConditionClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionClass::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088768)

<a id="sym-1088774"></a>

## FSequencerTextFilterExpression_ConditionClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_ConditionClass::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088769)

<a id="sym-1088775"></a>

## FSequencerTextFilterExpression_ConditionClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionClass.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_ConditionClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088770)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088776"></a>

## FSequencerTextFilterExpression_ConditionFunc::FSequencerTextFilterExpression_ConditionFunc

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.cpp, строка 14 · function

```
FSequencerTextFilterExpression_ConditionFunc::FSequencerTextFilterExpression_ConditionFunc(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 14–17

```
15 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
16 Пустое тело функции.
```

<a id="sym-1088777"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.cpp, строка 19 · function

```
TSet<FName> FSequencerTextFilterExpression_ConditionFunc::GetKeys() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("ConditionFunc"), TEXT("ConditionEndpoint") }
```

<a id="sym-1088778"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.cpp, строка 24 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionFunc::GetValueType() const
```

AST · строки 24–27

```
26 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088779"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.cpp, строка 29 · function

```
FText FSequencerTextFilterExpression_ConditionFunc::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_ConditionFunc", "Filter by presence of director blueprint condition with the given function/endpoint name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ExpressionDescription_ConditionFunc", "Filter by presence of director blueprint condition with the given function/endpoint name")
```

<a id="sym-1088780"></a>

## FSequencerTextFilterExpression_ConditionFunc::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.cpp, строка 34 · function

```
bool FSequencerTextFilterExpression_ConditionFunc::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 34–58

```
39 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
41   Возвращает true
44 Объявляет — const TViewModelPtr<IConditionableExtension> ConditionableExtension = FilterItem->FindAncestorOfType<IConditionableExtension>(true);
45 Если (!ConditionableExtension.IsValid())
47   Возвращает false
50 Если (const UMovieSceneDirectorBlueprintCondition* Condition = Cast<UMovieSceneDirectorBlueprintCondition>(ConditionableExtension->GetCondition()))
52   Если (Condition->DirectorBlueprintConditionData.Function && Condition->DirectorBlueprintConditionData.Function->Next)
54     Возвращает TextFilterUtils::TestComplexExpression(Condition->DirectorBlueprintConditionData.Function->Next->GetName(), InValue, InComparisonOperation, InTextComparisonMode)
57 Возвращает false
```

<a id="sym-1088781"></a>

## FSequencerTextFilterExpression_ConditionFunc::FSequencerTextFilterExpression_ConditionFunc

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.h, строка 10 · prototype

```
FSequencerTextFilterExpression_ConditionFunc::FSequencerTextFilterExpression_ConditionFunc(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088776)

<a id="sym-1088782"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_ConditionFunc::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088777)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088783"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionFunc::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088778)

<a id="sym-1088784"></a>

## FSequencerTextFilterExpression_ConditionFunc::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_ConditionFunc::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088779)

<a id="sym-1088785"></a>

## FSequencerTextFilterExpression_ConditionFunc::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionFunc.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_ConditionFunc::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088780)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088786"></a>

## FSequencerTextFilterExpression_ConditionPasses::FSequencerTextFilterExpression_ConditionPasses

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.cpp, строка 13 · function

```
FSequencerTextFilterExpression_ConditionPasses::FSequencerTextFilterExpression_ConditionPasses(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Пустое тело функции.
```

<a id="sym-1088787"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.cpp, строка 18 · function

```
TSet<FName> FSequencerTextFilterExpression_ConditionPasses::GetKeys() const
```

AST · строки 18–21

```
20 Возвращает { TEXT("ConditionPasses"), TEXT("ConditionEvaluates") }
```

<a id="sym-1088788"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.cpp, строка 23 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionPasses::GetValueType() const
```

AST · строки 23–26

```
25 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088789"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.cpp, строка 28 · function

```
FText FSequencerTextFilterExpression_ConditionPasses::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_ConditionPasses", "Filters based on the presence of a condition that is passing/failing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ExpressionDescription_ConditionPasses", "Filters based on the presence of a condition that is passing/failing")
```

<a id="sym-1088790"></a>

## FSequencerTextFilterExpression_ConditionPasses::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.cpp, строка 33 · function

```
bool FSequencerTextFilterExpression_ConditionPasses::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 33–63

```
38 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
40   Возвращает true
43 Объявляет — const TViewModelPtr<IConditionableExtension> ConditionableExtension = FilterItem->FindAncestorOfType<IConditionableExtension>(true);
44 Если (!ConditionableExtension.IsValid())
46   Возвращает false
49 Если (ConditionableExtension->GetConditionState() == EConditionableConditionState::None)
51   Возвращает false
54 Если (TViewModelPtr<FConditionStateCacheExtension> StateCache = CastViewModel<FConditionStateCacheExtension>(FilterItem.AsModel()->GetSharedData()))
56   Объявляет — bool bPassed = EnumHasAnyFlags(StateCache->GetCachedFlags(FilterItem->GetModelID()), ECachedConditionState::ConditionEvaluatingTrue) || EnumHasAnyFlags(StateCache->GetCachedFlags(FilterItem->GetModelID()), ECachedConditionState::ParentHasConditionEvaluatingTrue);
59   Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
62 Возвращает false
```

<a id="sym-1088791"></a>

## FSequencerTextFilterExpression_ConditionPasses::FSequencerTextFilterExpression_ConditionPasses

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.h, строка 10 · prototype

```
FSequencerTextFilterExpression_ConditionPasses::FSequencerTextFilterExpression_ConditionPasses(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088786)

<a id="sym-1088792"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_ConditionPasses::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088787)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088793"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ConditionPasses::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088788)

<a id="sym-1088794"></a>

## FSequencerTextFilterExpression_ConditionPasses::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_ConditionPasses::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088789)

<a id="sym-1088795"></a>

## FSequencerTextFilterExpression_ConditionPasses::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ConditionPasses.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_ConditionPasses::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088790)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088796"></a>

## FSequencerTextFilterExpression_CustomBinding::FSequencerTextFilterExpression_CustomBinding

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.cpp, строка 14 · function

```
FSequencerTextFilterExpression_CustomBinding::FSequencerTextFilterExpression_CustomBinding(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 14–17

```
15 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
16 Пустое тело функции.
```

<a id="sym-1088797"></a>

## FSequencerTextFilterExpression_CustomBinding::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.cpp, строка 19 · function

```
TSet<FName> FSequencerTextFilterExpression_CustomBinding::GetKeys() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("Custom"), TEXT("CustomBinding"), TEXT("IsCustom"), TEXT("IsCustomBinding") }
```

<a id="sym-1088798"></a>

## FSequencerTextFilterExpression_CustomBinding::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.cpp, строка 24 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_CustomBinding::GetValueType() const
```

AST · строки 24–27

```
26 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088799"></a>

## FSequencerTextFilterExpression_CustomBinding::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.cpp, строка 29 · function

```
FText FSequencerTextFilterExpression_CustomBinding::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_CustomBinding", "Filter by presence of a custom binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ExpressionDescription_CustomBinding", "Filter by presence of a custom binding")
```

<a id="sym-1088800"></a>

## FSequencerTextFilterExpression_CustomBinding::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.cpp, строка 34 · function

```
bool FSequencerTextFilterExpression_CustomBinding::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 34–67

```
39 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
41   Возвращает true
44 Объявляет — const TViewModelPtr<IObjectBindingExtension> ObjectBindingExtension = FilterItem->FindAncestorOfType<IObjectBindingExtension>(true);
45 Если (!ObjectBindingExtension.IsValid())
47   Возвращает false
50 Объявляет — FGuid ObjectBindingID = ObjectBindingExtension->GetObjectGuid();
52 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
53 Если (!FocusedSequence)
55   Возвращает true
58 Объявляет — const FMovieSceneBindingReferences* BindingReferences = FocusedSequence->GetBindingReferences();
59 Если (!BindingReferences)
61   Возвращает false
64 Объявляет — bool bHasCustomBinding = BindingReferences->GetCustomBinding(ObjectBindingID, 0) != nullptr;
66 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bHasCustomBinding)
```

<a id="sym-1088801"></a>

## FSequencerTextFilterExpression_CustomBinding::FSequencerTextFilterExpression_CustomBinding

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.h, строка 10 · prototype

```
FSequencerTextFilterExpression_CustomBinding::FSequencerTextFilterExpression_CustomBinding(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088796)

<a id="sym-1088802"></a>

## FSequencerTextFilterExpression_CustomBinding::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_CustomBinding::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088797)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088803"></a>

## FSequencerTextFilterExpression_CustomBinding::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_CustomBinding::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088798)

<a id="sym-1088804"></a>

## FSequencerTextFilterExpression_CustomBinding::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_CustomBinding::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088799)

<a id="sym-1088805"></a>

## FSequencerTextFilterExpression_CustomBinding::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_CustomBinding.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_CustomBinding::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088800)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088806"></a>

## FSequencerTextFilterExpression_Deactivated::FSequencerTextFilterExpression_Deactivated

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.cpp, строка 13 · function

```
FSequencerTextFilterExpression_Deactivated::FSequencerTextFilterExpression_Deactivated(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Пустое тело функции.
```

<a id="sym-1088807"></a>

## FSequencerTextFilterExpression_Deactivated::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.cpp, строка 18 · function

```
TSet<FName> FSequencerTextFilterExpression_Deactivated::GetKeys() const
```

AST · строки 18–21

```
20 Возвращает { TEXT("Deactive"), TEXT("Deactived"), TEXT("Deactivate"), TEXT("Deactivated") }
```

<a id="sym-1088808"></a>

## FSequencerTextFilterExpression_Deactivated::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.cpp, строка 23 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Deactivated::GetValueType() const
```

AST · строки 23–26

```
25 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088809"></a>

## FSequencerTextFilterExpression_Deactivated::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.cpp, строка 28 · function

```
FText FSequencerTextFilterExpression_Deactivated::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Deactivated", "Filter by track deactivated state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ExpressionDescription_Deactivated", "Filter by track deactivated state")
```

<a id="sym-1088810"></a>

## FSequencerTextFilterExpression_Deactivated::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.cpp, строка 33 · function

```
bool FSequencerTextFilterExpression_Deactivated::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 33–52

```
38 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
40   Возвращает true
43 Объявляет — const TViewModelPtr<IDeactivatableExtension> DeactivatableExtension = FilterItem->FindAncestorOfType<IDeactivatableExtension>(/*bIncludeThis=*/true);
45 Если (!DeactivatableExtension.IsValid())
47   Возвращает false
50 Объявляет — const bool bPassed = DeactivatableExtension->IsDeactivated();
51 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
```

<a id="sym-1088811"></a>

## FSequencerTextFilterExpression_Deactivated::FSequencerTextFilterExpression_Deactivated

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Deactivated::FSequencerTextFilterExpression_Deactivated(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088806)

<a id="sym-1088812"></a>

## FSequencerTextFilterExpression_Deactivated::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Deactivated::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088807)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088813"></a>

## FSequencerTextFilterExpression_Deactivated::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Deactivated::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088808)

<a id="sym-1088814"></a>

## FSequencerTextFilterExpression_Deactivated::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Deactivated::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088809)

<a id="sym-1088815"></a>

## FSequencerTextFilterExpression_Deactivated::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Deactivated.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Deactivated::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088810)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088816"></a>

## FSequencerTextFilterExpression_EmptyBinding::FSequencerTextFilterExpression_EmptyBinding

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.cpp, строка 14 · function

```
FSequencerTextFilterExpression_EmptyBinding::FSequencerTextFilterExpression_EmptyBinding(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 14–17

```
15 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
16 Пустое тело функции.
```

<a id="sym-1088817"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.cpp, строка 19 · function

```
TSet<FName> FSequencerTextFilterExpression_EmptyBinding::GetKeys() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("Empty"), TEXT("EmptyBinding"), TEXT("IsEmpty"), TEXT("IsEmptyBinding") }
```

<a id="sym-1088818"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.cpp, строка 24 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_EmptyBinding::GetValueType() const
```

AST · строки 24–27

```
26 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088819"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.cpp, строка 29 · function

```
FText FSequencerTextFilterExpression_EmptyBinding::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_EmptyBinding", "Filter by presence of an empty binding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ExpressionDescription_EmptyBinding", "Filter by presence of an empty binding")
```

<a id="sym-1088820"></a>

## FSequencerTextFilterExpression_EmptyBinding::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.cpp, строка 34 · function

```
bool FSequencerTextFilterExpression_EmptyBinding::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 34–74

```
39 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
41   Возвращает true
44 Объявляет — const TViewModelPtr<IObjectBindingExtension> ObjectBindingExtension = FilterItem->FindAncestorOfType<IObjectBindingExtension>(true);
45 Если (!ObjectBindingExtension.IsValid())
47   Возвращает false
50 Объявляет — FGuid ObjectBindingID = ObjectBindingExtension->GetObjectGuid();
52 Объявляет — const UMovieSceneSequence* FocusedSequence = GetFocusedMovieSceneSequence();
53 Если (!FocusedSequence)
55   Возвращает true
58 Объявляет — const FMovieSceneBindingReferences* BindingReferences = FocusedSequence->GetBindingReferences();
59 Если (!BindingReferences)
61   Возвращает false
64 Объявляет — const FMovieSceneBindingReference* Reference = BindingReferences->GetReference(ObjectBindingID, 0);
66 Если (!Reference)
68   Возвращает false
71 Объявляет — bool bIsEmptyBinding = Reference->Locator.IsEmpty() && Reference->CustomBinding == nullptr;
73 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bIsEmptyBinding)
```

<a id="sym-1088821"></a>

## FSequencerTextFilterExpression_EmptyBinding::FSequencerTextFilterExpression_EmptyBinding

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.h, строка 10 · prototype

```
FSequencerTextFilterExpression_EmptyBinding::FSequencerTextFilterExpression_EmptyBinding(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088816)

<a id="sym-1088822"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_EmptyBinding::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088817)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088823"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_EmptyBinding::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088818)

<a id="sym-1088824"></a>

## FSequencerTextFilterExpression_EmptyBinding::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_EmptyBinding::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088819)

<a id="sym-1088825"></a>

## FSequencerTextFilterExpression_EmptyBinding::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_EmptyBinding.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_EmptyBinding::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088820)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088826"></a>

## FSequencerTextFilterExpression_Filters::FSequencerTextFilterExpression_Filters

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.cpp, строка 13 · function

```
FSequencerTextFilterExpression_Filters::FSequencerTextFilterExpression_Filters(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 13–16

```
14 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Пустое тело функции.
```

<a id="sym-1088827"></a>

## FSequencerTextFilterExpression_Filters::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.cpp, строка 18 · function

```
TSet<FName> FSequencerTextFilterExpression_Filters::GetKeys() const
```

AST · строки 18–24

```
23 Возвращает {}
```

<a id="sym-1088828"></a>

## FSequencerTextFilterExpression_Filters::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.cpp, строка 26 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Filters::GetValueType() const
```

AST · строки 26–29

```
28 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088829"></a>

## FSequencerTextFilterExpression_Filters::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.cpp, строка 31 · function

```
FText FSequencerTextFilterExpression_Filters::GetDescription() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FText()
```

<a id="sym-1088830"></a>

## FSequencerTextFilterExpression_Filters::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.cpp, строка 36 · function

```
bool FSequencerTextFilterExpression_Filters::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 36–57

```
41 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
43   Возвращает true
48 Объявляет — const FString FilterName = InKey.ToString();
49 Объявляет — const bool bIsCommonFilter = FilterInterface.IsCommonFilterName(FilterName);
50 Если (!bIsCommonFilter)
52   Возвращает true
55 Объявляет — const bool bPassesFilter = FilterInterface.DoesCommonFilterPass(FilterItem.ImplicitCast(), InKey.ToString());
56 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassesFilter)
```

<a id="sym-1088831"></a>

## FSequencerTextFilterExpression_Filters::FSequencerTextFilterExpression_Filters

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Filters::FSequencerTextFilterExpression_Filters(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088826)

<a id="sym-1088832"></a>

## FSequencerTextFilterExpression_Filters::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Filters::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088827)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088833"></a>

## FSequencerTextFilterExpression_Filters::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Filters::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088828)

<a id="sym-1088834"></a>

## FSequencerTextFilterExpression_Filters::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Filters::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088829)

<a id="sym-1088835"></a>

## FSequencerTextFilterExpression_Filters::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Filters.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Filters::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088830)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088836"></a>

## FSequencerTextFilterExpression_Group::FSequencerTextFilterExpression_Group

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 12 · function

```
FSequencerTextFilterExpression_Group::FSequencerTextFilterExpression_Group(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-1088837"></a>

## FSequencerTextFilterExpression_Group::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 17 · function

```
TSet<FName> FSequencerTextFilterExpression_Group::GetKeys() const
```

AST · строки 17–20

```
19 Возвращает { TEXT("Group") }
```

<a id="sym-1088838"></a>

## FSequencerTextFilterExpression_Group::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 22 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Group::GetValueType() const
```

AST · строки 22–25

```
24 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088839"></a>

## FSequencerTextFilterExpression_Group::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 27 · function

```
FText FSequencerTextFilterExpression_Group::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Group", "Filter by group name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ExpressionDescription_Group", "Filter by group name")
```

<a id="sym-1088840"></a>

## FSequencerTextFilterExpression_Group::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 32 · function

```
bool FSequencerTextFilterExpression_Group::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 32–72

```
37 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
39   Возвращает true
42 Объявляет — const ISequencer& Sequencer = FilterInterface.GetSequencer();
44 Объявляет — const UMovieSceneSequence* const FocusedSequence = Sequencer.GetFocusedMovieSceneSequence();
45 Если (!FocusedSequence)
47   Возвращает true
50 Объявляет — UMovieScene* const FocusedMovieScene = FocusedSequence->GetMovieScene();
51 Если (!FocusedMovieScene)
53   Возвращает true
56 Объявляет — bool bPassed = false;
58 Вызывает FSequencerTrackFilter_Group::ForEachMovieSceneNodeGroup(FocusedMovieScene, FilterItem, [&InValue, InComparisonOperation, InTextComparisonMode, &bPassed](const TViewModelPtr<IOutlinerExtension>& InParent, UMovieSceneNodeGroup* const InNodeGroup) { const FString GroupPathName = IOutlinerExtension::GetPathName(InParent.AsModel()); if (InNodeGroup->ContainsNode(GroupPathName) && TextFilterUtils::TestComplexExpression(InNodeGroup->GetName(), InValue, InComparisonOperation, InTextComparisonMode)) { bPassed = true; return false; } return true; })
71 Возвращает bPassed
```

<a id="sym-1088841"></a>

## FSequencerTextFilterExpression_Group::TestComplexExpression::__anon11e29e610102

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.cpp, строка 60 · function

```
FSequencerTextFilterExpression_Group::TestComplexExpression::__anon11e29e610102(const TViewModelPtr<IOutlinerExtension>& InParent, UMovieSceneNodeGroup* const InNodeGroup)
```

Лямбда AST · строки 60–69

```
59 Захват лямбды — [&InValue, InComparisonOperation, InTextComparisonMode, &bPassed]
61 Объявляет — const FString GroupPathName = IOutlinerExtension::GetPathName(InParent.AsModel());
62 Если (InNodeGroup->ContainsNode(GroupPathName) && TextFilterUtils::TestComplexExpression(InNodeGroup->GetName(), InValue, InComparisonOperation, InTextComparisonMode))
65   Записывает в bPassed значение true
66   Возвращает false
68 Возвращает true
```

<a id="sym-1088842"></a>

## FSequencerTextFilterExpression_Group::FSequencerTextFilterExpression_Group

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Group::FSequencerTextFilterExpression_Group(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088836)

<a id="sym-1088843"></a>

## FSequencerTextFilterExpression_Group::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Group::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088837)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088844"></a>

## FSequencerTextFilterExpression_Group::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Group::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088838)

<a id="sym-1088845"></a>

## FSequencerTextFilterExpression_Group::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Group::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088839)

<a id="sym-1088846"></a>

## FSequencerTextFilterExpression_Group::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Group.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Group::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088840)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088847"></a>

## FSequencerTextFilterExpression_Keyed::FSequencerTextFilterExpression_Keyed

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.cpp, строка 10 · function

```
FSequencerTextFilterExpression_Keyed::FSequencerTextFilterExpression_Keyed(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 10–13

```
11 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
12 Пустое тело функции.
```

<a id="sym-1088848"></a>

## FSequencerTextFilterExpression_Keyed::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.cpp, строка 15 · function

```
TSet<FName> FSequencerTextFilterExpression_Keyed::GetKeys() const
```

AST · строки 15–18

```
17 Возвращает { TEXT("Keyed"), TEXT("Keys"), TEXT("Animated") }
```

<a id="sym-1088849"></a>

## FSequencerTextFilterExpression_Keyed::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.cpp, строка 20 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Keyed::GetValueType() const
```

AST · строки 20–23

```
22 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088850"></a>

## FSequencerTextFilterExpression_Keyed::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.cpp, строка 25 · function

```
FText FSequencerTextFilterExpression_Keyed::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Keys", "Filter by presence of keys". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ExpressionDescription_Keys", "Filter by presence of keys")
```

<a id="sym-1088851"></a>

## FSequencerTextFilterExpression_Keyed::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.cpp, строка 30 · function

```
bool FSequencerTextFilterExpression_Keyed::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 30–43

```
35 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
37   Возвращает true
40 Объявляет — const TSharedPtr<FSequencerTrackFilter_Keyed> Filter = MakeShared<FSequencerTrackFilter_Keyed>(FilterInterface);
41 Объявляет — const bool bPassesFilter = Filter->PassesFilter(FilterItem);
42 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassesFilter)
```

<a id="sym-1088852"></a>

## FSequencerTextFilterExpression_Keyed::FSequencerTextFilterExpression_Keyed

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Keyed::FSequencerTextFilterExpression_Keyed(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088847)

<a id="sym-1088853"></a>

## FSequencerTextFilterExpression_Keyed::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Keyed::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088848)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088854"></a>

## FSequencerTextFilterExpression_Keyed::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Keyed::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088849)

<a id="sym-1088855"></a>

## FSequencerTextFilterExpression_Keyed::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Keyed::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088850)

<a id="sym-1088856"></a>

## FSequencerTextFilterExpression_Keyed::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Keyed.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Keyed::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088851)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088857"></a>

## FSequencerTextFilterExpression_Level::FSequencerTextFilterExpression_Level

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.cpp, строка 12 · function

```
FSequencerTextFilterExpression_Level::FSequencerTextFilterExpression_Level(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-1088858"></a>

## FSequencerTextFilterExpression_Level::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.cpp, строка 17 · function

```
TSet<FName> FSequencerTextFilterExpression_Level::GetKeys() const
```

AST · строки 17–20

```
19 Возвращает { TEXT("Level"), TEXT("Map") }
```

<a id="sym-1088859"></a>

## FSequencerTextFilterExpression_Level::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.cpp, строка 22 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Level::GetValueType() const
```

AST · строки 22–25

```
24 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088860"></a>

## FSequencerTextFilterExpression_Level::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.cpp, строка 27 · function

```
FText FSequencerTextFilterExpression_Level::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Level", "Filter by level name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ExpressionDescription_Level", "Filter by level name")
```

<a id="sym-1088861"></a>

## FSequencerTextFilterExpression_Level::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.cpp, строка 32 · function

```
bool FSequencerTextFilterExpression_Level::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 32–75

```
37 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
39   Возвращает true
43 Объявляет — constexpr bool bIncludeThis = true;
44 Объявляет — const TViewModelPtr<IObjectBindingExtension> BindingExtension = FilterItem->FindAncestorOfType<IObjectBindingExtension>(bIncludeThis);
45 Если (!BindingExtension.IsValid())
47   Возвращает false
50 Объявляет — ISequencer& Sequencer = FilterInterface.GetSequencer();
52 Перебор — for (const TWeakObjectPtr<>& Object : Sequencer.FindObjectsInCurrentSequence(BindingExtension->GetObjectGuid()))
54   Если (!Object.IsValid())
56     Переходит к следующей итерации — continue;
59   Объявляет — const UPackage* const Package = Object->GetPackage();
60   Если (!Package)
62     Переходит к следующей итерации — continue;
66   Объявляет — const FString LevelName = FPackageName::GetShortName(Package->GetName());
68   Если (!TextFilterUtils::TestComplexExpression(LevelName, InValue, InComparisonOperation, InTextComparisonMode))
70     Возвращает false
74 Возвращает true
```

<a id="sym-1088862"></a>

## FSequencerTextFilterExpression_Level::FSequencerTextFilterExpression_Level

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Level::FSequencerTextFilterExpression_Level(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088857)

<a id="sym-1088863"></a>

## FSequencerTextFilterExpression_Level::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Level::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088858)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088864"></a>

## FSequencerTextFilterExpression_Level::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Level::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088859)

<a id="sym-1088865"></a>

## FSequencerTextFilterExpression_Level::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Level::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088860)

<a id="sym-1088866"></a>

## FSequencerTextFilterExpression_Level::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Level.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Level::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088861)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088867"></a>

## FSequencerTextFilterExpression_Locked::FSequencerTextFilterExpression_Locked

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.cpp, строка 11 · function

```
FSequencerTextFilterExpression_Locked::FSequencerTextFilterExpression_Locked(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-1088868"></a>

## FSequencerTextFilterExpression_Locked::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.cpp, строка 16 · function

```
TSet<FName> FSequencerTextFilterExpression_Locked::GetKeys() const
```

AST · строки 16–19

```
18 Возвращает { TEXT("Lock"), TEXT("Locked") }
```

<a id="sym-1088869"></a>

## FSequencerTextFilterExpression_Locked::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.cpp, строка 21 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Locked::GetValueType() const
```

AST · строки 21–24

```
23 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088870"></a>

## FSequencerTextFilterExpression_Locked::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.cpp, строка 26 · function

```
FText FSequencerTextFilterExpression_Locked::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Locked", "Filter by track locked state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ExpressionDescription_Locked", "Filter by track locked state")
```

<a id="sym-1088871"></a>

## FSequencerTextFilterExpression_Locked::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.cpp, строка 31 · function

```
bool FSequencerTextFilterExpression_Locked::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 31–49

```
36 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
38   Возвращает true
41 Объявляет — const TViewModelPtr<ILockableExtension> LockableExtension = FilterItem->FindAncestorOfType<ILockableExtension>(true);
42 Если (!LockableExtension.IsValid())
44   Возвращает false
47 Объявляет — const bool bPassed = LockableExtension->GetLockState() == ELockableLockState::Locked;
48 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
```

<a id="sym-1088872"></a>

## FSequencerTextFilterExpression_Locked::FSequencerTextFilterExpression_Locked

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Locked::FSequencerTextFilterExpression_Locked(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088867)

<a id="sym-1088873"></a>

## FSequencerTextFilterExpression_Locked::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Locked::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088868)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088874"></a>

## FSequencerTextFilterExpression_Locked::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Locked::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088869)

<a id="sym-1088875"></a>

## FSequencerTextFilterExpression_Locked::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Locked::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088870)

<a id="sym-1088876"></a>

## FSequencerTextFilterExpression_Locked::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Locked.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Locked::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088871)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088877"></a>

## FSequencerTextFilterExpression_Modified::FSequencerTextFilterExpression_Modified

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.cpp, строка 10 · function

```
FSequencerTextFilterExpression_Modified::FSequencerTextFilterExpression_Modified(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 10–13

```
11 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
12 Пустое тело функции.
```

<a id="sym-1088878"></a>

## FSequencerTextFilterExpression_Modified::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.cpp, строка 15 · function

```
TSet<FName> FSequencerTextFilterExpression_Modified::GetKeys() const
```

AST · строки 15–18

```
17 Возвращает { TEXT("Modified"), TEXT("Changed"), TEXT("Dirty") }
```

<a id="sym-1088879"></a>

## FSequencerTextFilterExpression_Modified::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.cpp, строка 20 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Modified::GetValueType() const
```

AST · строки 20–23

```
22 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088880"></a>

## FSequencerTextFilterExpression_Modified::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.cpp, строка 25 · function

```
FText FSequencerTextFilterExpression_Modified::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Modified", "Filter by modified state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ExpressionDescription_Modified", "Filter by modified state")
```

<a id="sym-1088881"></a>

## FSequencerTextFilterExpression_Modified::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.cpp, строка 30 · function

```
bool FSequencerTextFilterExpression_Modified::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 30–43

```
35 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
37   Возвращает true
40 Объявляет — const TSharedPtr<FSequencerTrackFilter_Modified> Filter = MakeShared<FSequencerTrackFilter_Modified>(FilterInterface);
41 Объявляет — const bool bFilterPassed = Filter->PassesFilter(FilterItem);
42 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bFilterPassed)
```

<a id="sym-1088882"></a>

## FSequencerTextFilterExpression_Modified::FSequencerTextFilterExpression_Modified

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Modified::FSequencerTextFilterExpression_Modified(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088877)

<a id="sym-1088883"></a>

## FSequencerTextFilterExpression_Modified::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Modified::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088878)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088884"></a>

## FSequencerTextFilterExpression_Modified::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Modified::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088879)

<a id="sym-1088885"></a>

## FSequencerTextFilterExpression_Modified::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Modified::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088880)

<a id="sym-1088886"></a>

## FSequencerTextFilterExpression_Modified::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Modified.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Modified::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088881)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088887"></a>

## FSequencerTextFilterExpression_Muted::FSequencerTextFilterExpression_Muted

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.cpp, строка 11 · function

```
FSequencerTextFilterExpression_Muted::FSequencerTextFilterExpression_Muted(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-1088888"></a>

## FSequencerTextFilterExpression_Muted::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.cpp, строка 16 · function

```
TSet<FName> FSequencerTextFilterExpression_Muted::GetKeys() const
```

AST · строки 16–19

```
18 Возвращает { TEXT("Mute"), TEXT("Muted") }
```

<a id="sym-1088889"></a>

## FSequencerTextFilterExpression_Muted::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.cpp, строка 21 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Muted::GetValueType() const
```

AST · строки 21–24

```
23 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088890"></a>

## FSequencerTextFilterExpression_Muted::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.cpp, строка 26 · function

```
FText FSequencerTextFilterExpression_Muted::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Muted", "Filter by track muted state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ExpressionDescription_Muted", "Filter by track muted state")
```

<a id="sym-1088891"></a>

## FSequencerTextFilterExpression_Muted::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.cpp, строка 31 · function

```
bool FSequencerTextFilterExpression_Muted::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 31–49

```
36 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
38   Возвращает true
41 Объявляет — const TViewModelPtr<IMutableExtension> MutableExtension = FilterItem->FindAncestorOfType<IMutableExtension>(true);
42 Если (!MutableExtension.IsValid())
44   Возвращает false
47 Объявляет — const bool bPassed = MutableExtension->IsMuted();
48 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
```

<a id="sym-1088892"></a>

## FSequencerTextFilterExpression_Muted::FSequencerTextFilterExpression_Muted

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Muted::FSequencerTextFilterExpression_Muted(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088887)

<a id="sym-1088893"></a>

## FSequencerTextFilterExpression_Muted::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Muted::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088888)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088894"></a>

## FSequencerTextFilterExpression_Muted::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Muted::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088889)

<a id="sym-1088895"></a>

## FSequencerTextFilterExpression_Muted::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Muted::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088890)

<a id="sym-1088896"></a>

## FSequencerTextFilterExpression_Muted::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Muted.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Muted::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088891)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088897"></a>

## FSequencerTextFilterExpression_Name::FSequencerTextFilterExpression_Name

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.cpp, строка 12 · function

```
FSequencerTextFilterExpression_Name::FSequencerTextFilterExpression_Name(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-1088898"></a>

## FSequencerTextFilterExpression_Name::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.cpp, строка 17 · function

```
TSet<FName> FSequencerTextFilterExpression_Name::GetKeys() const
```

AST · строки 17–20

```
19 Возвращает { TEXT("Name") }
```

<a id="sym-1088899"></a>

## FSequencerTextFilterExpression_Name::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.cpp, строка 22 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Name::GetValueType() const
```

AST · строки 22–25

```
24 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088900"></a>

## FSequencerTextFilterExpression_Name::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.cpp, строка 27 · function

```
FText FSequencerTextFilterExpression_Name::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Name", "Filter by track name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ExpressionDescription_Name", "Filter by track name")
```

<a id="sym-1088901"></a>

## FSequencerTextFilterExpression_Name::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.cpp, строка 32 · function

```
bool FSequencerTextFilterExpression_Name::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 32–86

```
60 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
62   Возвращает true
65 Объявляет — const bool bIsNotEqual = (InComparisonOperation == ETextFilterComparisonOperation::NotEqual);
69 Объявляет — const ETextFilterComparisonOperation ActualOperation = bIsNotEqual ? ETextFilterComparisonOperation::Equal : InComparisonOperation;
72 Объявляет — bool bAnyMatched = false;
74 Перебор — for (const TViewModelPtr<IOutlinerExtension>& OutlinerExtension : FilterItem->GetAncestorsOfType<IOutlinerExtension>(/*bIncludeThis=*/true))
77   Объявляет — const FString Label = OutlinerExtension->GetLabel().ToString();
78   Если (TextFilterUtils::TestComplexExpression(Label, InValue, ActualOperation, InTextComparisonMode))
80     Записывает в bAnyMatched значение true
81     Выходит из ближайшего цикла или switch — break;
85 Возвращает bIsNotEqual ? !bAnyMatched : bAnyMatched
```

<a id="sym-1088902"></a>

## FSequencerTextFilterExpression_Name::FSequencerTextFilterExpression_Name

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Name::FSequencerTextFilterExpression_Name(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088897)

<a id="sym-1088903"></a>

## FSequencerTextFilterExpression_Name::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Name::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088898)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088904"></a>

## FSequencerTextFilterExpression_Name::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Name::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088899)

<a id="sym-1088905"></a>

## FSequencerTextFilterExpression_Name::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Name::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088900)

<a id="sym-1088906"></a>

## FSequencerTextFilterExpression_Name::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Name.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Name::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088901)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088907"></a>

## FSequencerTextFilterExpression_ObjectClass::FSequencerTextFilterExpression_ObjectClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.cpp, строка 10 · function

```
FSequencerTextFilterExpression_ObjectClass::FSequencerTextFilterExpression_ObjectClass(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 10–13

```
11 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
12 Пустое тело функции.
```

<a id="sym-1088908"></a>

## FSequencerTextFilterExpression_ObjectClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.cpp, строка 15 · function

```
TSet<FName> FSequencerTextFilterExpression_ObjectClass::GetKeys() const
```

AST · строки 15–18

```
17 Возвращает { TEXT("ObjectClass"), TEXT("ObjectType") }
```

<a id="sym-1088909"></a>

## FSequencerTextFilterExpression_ObjectClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.cpp, строка 20 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ObjectClass::GetValueType() const
```

AST · строки 20–23

```
22 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088910"></a>

## FSequencerTextFilterExpression_ObjectClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.cpp, строка 25 · function

```
FText FSequencerTextFilterExpression_ObjectClass::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_ObjectClass", "Filter by bound object class name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("ExpressionDescription_ObjectClass", "Filter by bound object class name")
```

<a id="sym-1088911"></a>

## FSequencerTextFilterExpression_ObjectClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.cpp, строка 30 · function

```
bool FSequencerTextFilterExpression_ObjectClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 30–52

```
35 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
37   Возвращает true
40 Объявляет — ISequencer& Sequencer = FilterInterface.GetSequencer();
42 Если (UObject* const BoundObject = FilterInterface.GetFilterData().ResolveTrackBoundObject(Sequencer, FilterItem))
44   Объявляет — const FString BoundObjectClassName = BoundObject->GetClass()->GetName();
45   Если (TextFilterUtils::TestComplexExpression(BoundObjectClassName, InValue, InComparisonOperation, InTextComparisonMode))
47     Возвращает true
51 Возвращает false
```

<a id="sym-1088912"></a>

## FSequencerTextFilterExpression_ObjectClass::FSequencerTextFilterExpression_ObjectClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.h, строка 10 · prototype

```
FSequencerTextFilterExpression_ObjectClass::FSequencerTextFilterExpression_ObjectClass(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088907)

<a id="sym-1088913"></a>

## FSequencerTextFilterExpression_ObjectClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_ObjectClass::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088908)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088914"></a>

## FSequencerTextFilterExpression_ObjectClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_ObjectClass::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088909)

<a id="sym-1088915"></a>

## FSequencerTextFilterExpression_ObjectClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_ObjectClass::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088910)

<a id="sym-1088916"></a>

## FSequencerTextFilterExpression_ObjectClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_ObjectClass.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_ObjectClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088911)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088917"></a>

## FSequencerTextFilterExpression_Selected::FSequencerTextFilterExpression_Selected

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 12 · function

```
FSequencerTextFilterExpression_Selected::FSequencerTextFilterExpression_Selected(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–16

```
13 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
15 Вызывает BindSelectionChanged()
```

<a id="sym-1088918"></a>

## FSequencerTextFilterExpression_Selected::~FSequencerTextFilterExpression_Selected

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 18 · function

```
FSequencerTextFilterExpression_Selected::~FSequencerTextFilterExpression_Selected()
```

Передаёт управление UnbindSelectionChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UnbindSelectionChanged()
```

<a id="sym-1088919"></a>

## FSequencerTextFilterExpression_Selected::BindSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 23 · function

```
void FSequencerTextFilterExpression_Selected::BindSelectionChanged()
```

AST · строки 23–29

```
25 Если (!OnSelectionChangedHandle.IsValid())
27   Записывает в OnSelectionChangedHandle значение USelection::SelectionChangedEvent.AddRaw(this, &FSequencerTextFilterExpression_Selected::OnSelectionChanged)
```

<a id="sym-1088920"></a>

## FSequencerTextFilterExpression_Selected::UnbindSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 31 · function

```
void FSequencerTextFilterExpression_Selected::UnbindSelectionChanged()
```

AST · строки 31–38

```
33 Если (OnSelectionChangedHandle.IsValid())
35   Вызывает USelection::SelectionChangedEvent.Remove(OnSelectionChangedHandle)
36   Вызывает OnSelectionChangedHandle.Reset()
```

<a id="sym-1088921"></a>

## FSequencerTextFilterExpression_Selected::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 40 · function

```
TSet<FName> FSequencerTextFilterExpression_Selected::GetKeys() const
```

AST · строки 40–43

```
42 Возвращает { TEXT("Selected"), TEXT("Viewport") }
```

<a id="sym-1088922"></a>

## FSequencerTextFilterExpression_Selected::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 45 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Selected::GetValueType() const
```

AST · строки 45–48

```
47 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088923"></a>

## FSequencerTextFilterExpression_Selected::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 50 · function

```
FText FSequencerTextFilterExpression_Selected::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Selected", "Filter by viewport selection state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("ExpressionDescription_Selected", "Filter by viewport selection state")
```

<a id="sym-1088924"></a>

## FSequencerTextFilterExpression_Selected::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 55 · function

```
bool FSequencerTextFilterExpression_Selected::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 55–68

```
60 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
62   Возвращает true
65 Объявляет — const TSharedPtr<FSequencerTrackFilter_Selected> Filter = MakeShared<FSequencerTrackFilter_Selected>(FilterInterface);
66 Объявляет — const bool bFilterPassed = Filter->PassesFilter(FilterItem);
67 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bFilterPassed)
```

<a id="sym-1088925"></a>

## FSequencerTextFilterExpression_Selected::OnSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.cpp, строка 70 · function

```
void FSequencerTextFilterExpression_Selected::OnSelectionChanged(UObject * const InObject)
```

AST · строки 70–76

```
72 Если (FilterInterface.DoesTextFilterStringContainExpressionPair(*this))
74   Вызывает FilterInterface.RequestFilterUpdate()
```

<a id="sym-1088926"></a>

## FSequencerTextFilterExpression_Selected::FSequencerTextFilterExpression_Selected

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Selected::FSequencerTextFilterExpression_Selected(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088917)

<a id="sym-1088927"></a>

## FSequencerTextFilterExpression_Selected::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 14 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Selected::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088921)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088928"></a>

## FSequencerTextFilterExpression_Selected::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 15 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Selected::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088922)

<a id="sym-1088929"></a>

## FSequencerTextFilterExpression_Selected::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 16 · prototype

```
FText FSequencerTextFilterExpression_Selected::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088923)

<a id="sym-1088930"></a>

## FSequencerTextFilterExpression_Selected::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 20 · prototype

```
bool FSequencerTextFilterExpression_Selected::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088924)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088931"></a>

## FSequencerTextFilterExpression_Selected::BindSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 27 · prototype

```
void FSequencerTextFilterExpression_Selected::BindSelectionChanged()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088919)

<a id="sym-1088932"></a>

## FSequencerTextFilterExpression_Selected::UnbindSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 28 · prototype

```
void FSequencerTextFilterExpression_Selected::UnbindSelectionChanged()
```

[Разбор связанной реализации](symbols-1089.md#sym-1088920)

<a id="sym-1088933"></a>

## FSequencerTextFilterExpression_Selected::OnSelectionChanged

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Selected.h, строка 30 · prototype

```
void FSequencerTextFilterExpression_Selected::OnSelectionChanged(UObject * const InObject)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088925)

<a id="sym-1088934"></a>

## FSequencerTextFilterExpression_Soloed::FSequencerTextFilterExpression_Soloed

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.cpp, строка 11 · function

```
FSequencerTextFilterExpression_Soloed::FSequencerTextFilterExpression_Soloed(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-1088935"></a>

## FSequencerTextFilterExpression_Soloed::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.cpp, строка 16 · function

```
TSet<FName> FSequencerTextFilterExpression_Soloed::GetKeys() const
```

AST · строки 16–19

```
18 Возвращает { TEXT("Solo"), TEXT("Soloed") }
```

<a id="sym-1088936"></a>

## FSequencerTextFilterExpression_Soloed::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.cpp, строка 21 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Soloed::GetValueType() const
```

AST · строки 21–24

```
23 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088937"></a>

## FSequencerTextFilterExpression_Soloed::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.cpp, строка 26 · function

```
FText FSequencerTextFilterExpression_Soloed::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Soloed", "Filter by track soloed state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ExpressionDescription_Soloed", "Filter by track soloed state")
```

<a id="sym-1088938"></a>

## FSequencerTextFilterExpression_Soloed::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.cpp, строка 31 · function

```
bool FSequencerTextFilterExpression_Soloed::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 31–49

```
36 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
38   Возвращает true
41 Объявляет — const TViewModelPtr<ISoloableExtension> SoloableExtension = FilterItem->FindAncestorOfType<ISoloableExtension>(true);
42 Если (!SoloableExtension.IsValid())
44   Возвращает false
47 Объявляет — const bool bPassed = SoloableExtension->IsSolo();
48 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassed)
```

<a id="sym-1088939"></a>

## FSequencerTextFilterExpression_Soloed::FSequencerTextFilterExpression_Soloed

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Soloed::FSequencerTextFilterExpression_Soloed(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088934)

<a id="sym-1088940"></a>

## FSequencerTextFilterExpression_Soloed::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Soloed::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088935)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088941"></a>

## FSequencerTextFilterExpression_Soloed::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Soloed::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088936)

<a id="sym-1088942"></a>

## FSequencerTextFilterExpression_Soloed::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Soloed::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088937)

<a id="sym-1088943"></a>

## FSequencerTextFilterExpression_Soloed::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Soloed.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Soloed::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088938)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088944"></a>

## FSequencerTextFilterExpression_Tag::FSequencerTextFilterExpression_Tag

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.cpp, строка 12 · function

```
FSequencerTextFilterExpression_Tag::FSequencerTextFilterExpression_Tag(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 12–15

```
13 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
14 Пустое тело функции.
```

<a id="sym-1088945"></a>

## FSequencerTextFilterExpression_Tag::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.cpp, строка 17 · function

```
TSet<FName> FSequencerTextFilterExpression_Tag::GetKeys() const
```

AST · строки 17–20

```
19 Возвращает { TEXT("Tag") }
```

<a id="sym-1088946"></a>

## FSequencerTextFilterExpression_Tag::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.cpp, строка 22 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Tag::GetValueType() const
```

AST · строки 22–25

```
24 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088947"></a>

## FSequencerTextFilterExpression_Tag::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.cpp, строка 28 · function

```
FText FSequencerTextFilterExpression_Tag::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Tag", "Filter by track Sequencer tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("ExpressionDescription_Tag", "Filter by track Sequencer tag")
```

<a id="sym-1088948"></a>

## FSequencerTextFilterExpression_Tag::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.cpp, строка 33 · function

```
bool FSequencerTextFilterExpression_Tag::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 33–71

```
38 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
40   Возвращает true
43 Объявляет — const UMovieScene* const MovieScene = GetFocusedGetMovieScene();
44 Если (!MovieScene)
46   Возвращает true
49 Если (const TViewModelPtr<FObjectBindingModel> BindingModel = FilterItem->FindAncestorOfType<FObjectBindingModel>())
51   Объявляет — const ISequencer& Sequencer = FilterInterface.GetSequencer();
53   Объявляет — const FMovieSceneObjectBindingID ObjectBindingID(UE::MovieScene::FFixedObjectBindingID(BindingModel->GetObjectGuid(), Sequencer.GetFocusedTemplateID()));
54   Объявляет — const TMap<FName, FMovieSceneObjectBindingIDs>& AllTaggedBindings = MovieScene->AllTaggedBindings();
56   Перебор — for (const TTuple<FName, FMovieSceneObjectBindingIDs>& TagBindingPair : AllTaggedBindings)
58     Если (TagBindingPair.Value.IDs.Contains(ObjectBindingID))
60       Объявляет — const FString TagName = TagBindingPair.Key.ToString().ToUpper();
61       Объявляет — const FTextFilterString TagTextFilterString = TagName;
62       Если (TagTextFilterString.CompareText(InValue, ETextFilterTextComparisonMode::Partial))
64         Возвращает true
70 Возвращает false
```

<a id="sym-1088949"></a>

## FSequencerTextFilterExpression_Tag::FSequencerTextFilterExpression_Tag

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Tag::FSequencerTextFilterExpression_Tag(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088944)

<a id="sym-1088950"></a>

## FSequencerTextFilterExpression_Tag::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Tag::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088945)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088951"></a>

## FSequencerTextFilterExpression_Tag::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Tag::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088946)

<a id="sym-1088952"></a>

## FSequencerTextFilterExpression_Tag::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Tag::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088947)

<a id="sym-1088953"></a>

## FSequencerTextFilterExpression_Tag::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Tag.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Tag::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088948)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088954"></a>

## FSequencerTextFilterExpression_Time::FSequencerTextFilterExpression_Time

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 15 · function

```
FSequencerTextFilterExpression_Time::FSequencerTextFilterExpression_Time(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 15–18

```
16 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
17 Пустое тело функции.
```

<a id="sym-1088955"></a>

## FSequencerTextFilterExpression_Time::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 20 · function

```
TSet<FName> FSequencerTextFilterExpression_Time::GetKeys() const
```

AST · строки 20–23

```
22 Возвращает { TEXT("Time") }
```

<a id="sym-1088956"></a>

## FSequencerTextFilterExpression_Time::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 25 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Time::GetValueType() const
```

AST · строки 25–28

```
27 Возвращает ESequencerTextFilterValueType::Integer
```

<a id="sym-1088957"></a>

## FSequencerTextFilterExpression_Time::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 30 · function

```
FText FSequencerTextFilterExpression_Time::GetDescription() const
```

AST · строки 30–33

```
32 Возвращает LOCTEXT("ExpressionDescription_Time", "Filter by time range (frame number)")
```

<a id="sym-1088958"></a>

## FSequencerTextFilterExpression_Time::GetValueKeywords

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 35 · function

```
TArray<FSequencerTextFilterKeyword> FSequencerTextFilterExpression_Time::GetValueKeywords() const
```

AST · строки 35–42

```
37 Возвращает { { TEXT("Now"), LOCTEXT("NowKeywordDescription", "Use the current playhead time value") }, { TEXT("Start"), LOCTEXT("StartKeywordDescription", "Use the start time of the sequence") }, { TEXT("End"), LOCTEXT("EndKeywordDescription", "Use the end time of the sequence") } }
```

<a id="sym-1088959"></a>

## FSequencerTextFilterExpression_Time::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 44 · function

```
bool FSequencerTextFilterExpression_Time::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 44–103

```
49 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
51   Возвращает true
54 Объявляет — const UMovieScene* const FocusedMovieScene = GetFocusedGetMovieScene();
55 Если (!FocusedMovieScene)
57   Возвращает true
60 Объявляет — const TViewModelPtr<FChannelGroupOutlinerModel> ChannelGroupOutlinerModel = FilterItem.ImplicitCast();
61 Если (!ChannelGroupOutlinerModel.IsValid())
63   Возвращает false
66 Объявляет — ISequencer& Sequencer = FilterInterface.GetSequencer();
69 Объявляет — FTextFilterString ValueToCheck = InValue;
72 Если (ValueToCheck.AsString().Contains(":"))
74   Объявляет — FTimespan Timespan;
75   Вызывает FTimespan::Parse(InValue.AsString(), Timespan)
77   Объявляет — const double TotalSeconds = Timespan.GetTotalSeconds();
78   Объявляет — const FQualifiedFrameTime FrameTime(FFrameTime::FromDecimal(TotalSeconds), FocusedMovieScene->GetDisplayRate());
80   Записывает в ValueToCheck значение FString::FromInt(FrameTime.Time.FloorToFrame().Value)
83 Объявляет — const TArray<TSharedRef<IKeyArea>> CachedKeyAreas = ChannelGroupOutlinerModel->GetAllKeyAreas();
85 Если (ValueToCheck.CompareFString(TEXT("Now"), ETextFilterTextComparisonMode::Exact))
87   Объявляет — const FTextFilterString NowTimeValue = FString::FromInt(Sequencer.GetGlobalTime().Time.FrameNumber.Value);
88   Возвращает CompareTime(Sequencer, NowTimeValue, CachedKeyAreas, InComparisonOperation)
90 Если (ValueToCheck.CompareFString(TEXT("Start"), ETextFilterTextComparisonMode::Exact))
92   Объявляет — const FTextFilterString NowTimeValue = FString::FromInt(0);
93   Возвращает CompareTime(Sequencer, NowTimeValue, CachedKeyAreas, InComparisonOperation)
95 Если (ValueToCheck.CompareFString(TEXT("End"), ETextFilterTextComparisonMode::Exact))
97   Объявляет — const FFrameNumber PlaybackRange = FocusedMovieScene->GetPlaybackRange().Size<FFrameNumber>();
98   Объявляет — const FTextFilterString NowTimeValue = FString::FromInt(PlaybackRange.Value);
99   Возвращает CompareTime(Sequencer, NowTimeValue, CachedKeyAreas, InComparisonOperation)
102 Возвращает CompareTime(Sequencer, ValueToCheck, CachedKeyAreas, InComparisonOperation)
```

<a id="sym-1088960"></a>

## FSequencerTextFilterExpression_Time::CompareTime

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.cpp, строка 105 · function

```
bool FSequencerTextFilterExpression_Time::CompareTime(ISequencer & InSequencer,const FTextFilterString & InValue,const TArray<TSharedRef<IKeyArea>> & InKeyAreas,const ETextFilterComparisonOperation InComparisonOperation)
```

AST · строки 105–155

```
110 Если (!InValue.AsString().IsNumeric() || InKeyAreas.IsEmpty())
112   Возвращает false
115 Объявляет — const UMovieSceneSequence* const MovieSceneSequence = InSequencer.GetFocusedMovieSceneSequence();
116 Если (!MovieSceneSequence)
118   Возвращает false
121 Объявляет — const UMovieScene* const FocusedMovieScene = MovieSceneSequence->GetMovieScene();
122 Если (!FocusedMovieScene)
124   Возвращает false
127 Объявляет — const FFrameRate TickResolution = FocusedMovieScene->GetTickResolution();
128 Объявляет — const FFrameRate DisplayRate = FocusedMovieScene->GetDisplayRate();
130 Перебор — for (const TSharedRef<IKeyArea>& KeyArea : InKeyAreas)
132   Объявляет — TArray<FKeyHandle> OutKeyHandles;
133   Вызывает KeyArea->GetKeyHandles(OutKeyHandles)
134   Если (OutKeyHandles.IsEmpty())
136     Переходит к следующей итерации — continue;
139   Объявляет — TArray<FFrameNumber> OutKeyTimes;
140   Вызывает OutKeyTimes.AddUninitialized(OutKeyHandles.Num())
141   Вызывает KeyArea->GetKeyTimes(OutKeyHandles, OutKeyTimes)
143   Перебор — for (const FFrameNumber& FrameTime : OutKeyTimes)
145     Объявляет — const FFrameNumber ConvertedFrameNumber = ConvertFrameTime(FrameTime, TickResolution, DisplayRate).RoundToFrame();
146     Объявляет — const FTextFilterString KeyFrameString = FString::FromInt(ConvertedFrameNumber.Value);
147     Если (!InValue.CompareNumeric(KeyFrameString, InComparisonOperation))
149       Возвращает true
154 Возвращает false
```

<a id="sym-1088961"></a>

## FSequencerTextFilterExpression_Time::CompareTime

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 10 · prototype

```
bool FSequencerTextFilterExpression_Time::CompareTime(ISequencer & InSequencer,const FTextFilterString & InValue,const TArray<TSharedRef<IKeyArea>> & InKeyAreas,const ETextFilterComparisonOperation InComparisonOperation)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088960)

<a id="sym-1088962"></a>

## FSequencerTextFilterExpression_Time::FSequencerTextFilterExpression_Time

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 15 · prototype

```
FSequencerTextFilterExpression_Time::FSequencerTextFilterExpression_Time(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088954)

<a id="sym-1088963"></a>

## FSequencerTextFilterExpression_Time::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 18 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Time::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088955)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088964"></a>

## FSequencerTextFilterExpression_Time::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 19 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Time::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088956)

<a id="sym-1088965"></a>

## FSequencerTextFilterExpression_Time::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 20 · prototype

```
FText FSequencerTextFilterExpression_Time::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088957)

<a id="sym-1088966"></a>

## FSequencerTextFilterExpression_Time::GetValueKeywords

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 21 · prototype

```
TArray<FSequencerTextFilterKeyword> FSequencerTextFilterExpression_Time::GetValueKeywords() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088958)

<a id="sym-1088967"></a>

## FSequencerTextFilterExpression_Time::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Time.h, строка 25 · prototype

```
bool FSequencerTextFilterExpression_Time::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088959)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088968"></a>

## FSequencerTextFilterExpression_TrackClass::FSequencerTextFilterExpression_TrackClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.cpp, строка 11 · function

```
FSequencerTextFilterExpression_TrackClass::FSequencerTextFilterExpression_TrackClass(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 11–14

```
12 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
13 Пустое тело функции.
```

<a id="sym-1088969"></a>

## FSequencerTextFilterExpression_TrackClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.cpp, строка 16 · function

```
TSet<FName> FSequencerTextFilterExpression_TrackClass::GetKeys() const
```

AST · строки 16–19

```
18 Возвращает { TEXT("TrackClass"), TEXT("TrackType") }
```

<a id="sym-1088970"></a>

## FSequencerTextFilterExpression_TrackClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.cpp, строка 21 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_TrackClass::GetValueType() const
```

AST · строки 21–24

```
23 Возвращает ESequencerTextFilterValueType::String
```

<a id="sym-1088971"></a>

## FSequencerTextFilterExpression_TrackClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.cpp, строка 26 · function

```
FText FSequencerTextFilterExpression_TrackClass::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_TrackClass", "Filter by track class name". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("ExpressionDescription_TrackClass", "Filter by track class name")
```

<a id="sym-1088972"></a>

## FSequencerTextFilterExpression_TrackClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.cpp, строка 31 · function

```
bool FSequencerTextFilterExpression_TrackClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 31–51

```
36 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
38   Возвращает true
41 Если (UMovieSceneTrack* const TrackObject = GetMovieSceneTrack())
43   Объявляет — const FString TrackClassName = TrackObject->GetClass()->GetName();
44   Если (TextFilterUtils::TestComplexExpression(TrackClassName, InValue, InComparisonOperation, InTextComparisonMode))
46     Возвращает true
50 Возвращает false
```

<a id="sym-1088973"></a>

## FSequencerTextFilterExpression_TrackClass::FSequencerTextFilterExpression_TrackClass

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.h, строка 10 · prototype

```
FSequencerTextFilterExpression_TrackClass::FSequencerTextFilterExpression_TrackClass(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088968)

<a id="sym-1088974"></a>

## FSequencerTextFilterExpression_TrackClass::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_TrackClass::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088969)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088975"></a>

## FSequencerTextFilterExpression_TrackClass::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_TrackClass::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088970)

<a id="sym-1088976"></a>

## FSequencerTextFilterExpression_TrackClass::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_TrackClass::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088971)

<a id="sym-1088977"></a>

## FSequencerTextFilterExpression_TrackClass::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_TrackClass.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_TrackClass::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088972)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088978"></a>

## FSequencerTextFilterExpression_Unbound::FSequencerTextFilterExpression_Unbound

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.cpp, строка 14 · function

```
FSequencerTextFilterExpression_Unbound::FSequencerTextFilterExpression_Unbound(ISequencerTrackFilters & InFilterInterface)
```

AST · строки 14–17

```
15 Инициализирует — : FSequencerTextFilterExpressionContext(InFilterInterface)
16 Пустое тело функции.
```

<a id="sym-1088979"></a>

## FSequencerTextFilterExpression_Unbound::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.cpp, строка 19 · function

```
TSet<FName> FSequencerTextFilterExpression_Unbound::GetKeys() const
```

AST · строки 19–22

```
21 Возвращает { TEXT("Unbound"), TEXT("Missing") }
```

<a id="sym-1088980"></a>

## FSequencerTextFilterExpression_Unbound::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.cpp, строка 24 · function

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Unbound::GetValueType() const
```

AST · строки 24–27

```
26 Возвращает ESequencerTextFilterValueType::Boolean
```

<a id="sym-1088981"></a>

## FSequencerTextFilterExpression_Unbound::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.cpp, строка 29 · function

```
FText FSequencerTextFilterExpression_Unbound::GetDescription() const
```

Возвращает результат LOCTEXT с аргументами "ExpressionDescription_Unbound", "Filter by track unbound or missing objects". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("ExpressionDescription_Unbound", "Filter by track unbound or missing objects")
```

<a id="sym-1088982"></a>

## FSequencerTextFilterExpression_Unbound::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.cpp, строка 34 · function

```
bool FSequencerTextFilterExpression_Unbound::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 34–47

```
39 Если (!FSequencerTextFilterExpressionContext::TestComplexExpression(InKey, InValue, InComparisonOperation, InTextComparisonMode))
41   Возвращает true
44 Объявляет — const TSharedPtr<FSequencerTrackFilter_Unbound> Filter = MakeShared<FSequencerTrackFilter_Unbound>(FilterInterface);
45 Объявляет — const bool bPassesFilter = Filter->PassesFilter(FilterItem);
46 Возвращает CompareFStringForExactBool(InValue, InComparisonOperation, bPassesFilter)
```

<a id="sym-1088983"></a>

## FSequencerTextFilterExpression_Unbound::FSequencerTextFilterExpression_Unbound

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.h, строка 10 · prototype

```
FSequencerTextFilterExpression_Unbound::FSequencerTextFilterExpression_Unbound(ISequencerTrackFilters & InFilterInterface)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088978)

<a id="sym-1088984"></a>

## FSequencerTextFilterExpression_Unbound::GetKeys

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.h, строка 13 · prototype

```
TSet<FName> FSequencerTextFilterExpression_Unbound::GetKeys() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088979)

Комментарий исходника

```
~ Begin FSequencerTextFilterExpressionContext
```

<a id="sym-1088985"></a>

## FSequencerTextFilterExpression_Unbound::GetValueType

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.h, строка 14 · prototype

```
ESequencerTextFilterValueType FSequencerTextFilterExpression_Unbound::GetValueType() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088980)

<a id="sym-1088986"></a>

## FSequencerTextFilterExpression_Unbound::GetDescription

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.h, строка 15 · prototype

```
FText FSequencerTextFilterExpression_Unbound::GetDescription() const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088981)

<a id="sym-1088987"></a>

## FSequencerTextFilterExpression_Unbound::TestComplexExpression

Source/Editor/Sequencer/Private/Filters/TextExpressions/SequencerTextFilterExpression_Unbound.h, строка 19 · prototype

```
bool FSequencerTextFilterExpression_Unbound::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1089.md#sym-1088982)

Комментарий исходника

```
~ Begin ITextFilterExpressionContext
```

<a id="sym-1088988"></a>

## UE::Sequencer::InvokePreFilter

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.cpp, строка 11 · function

```
void UE::Sequencer::InvokePreFilter(const FSequencerFilterContext & InFilters)
```

AST · строки 11–37

```
13 Если (InFilters.TextFilter)
15   Вызывает InFilters.TextFilter.GetValue()->OnPreFilter()
18 Если (InFilters.HideIsolate)
20   Вызывает InFilters.HideIsolate.GetValue()->OnPreFilter()
23 Перебор — for (const TNotNull<FSequencerTrackFilter*> CustomTextFilter : InFilters.CustomTextFilters)
25   Вызывает CustomTextFilter->OnPreFilter()
28 Перебор — for (const TNotNull<FSequencerTrackFilter*> CommonFilter : InFilters.CommonFilters)
30   Вызывает CommonFilter->OnPreFilter()
33 Перебор — for (const TNotNull<FSequencerTrackFilter*> InternalFilter : InFilters.InternalFilters)
35   Вызывает InternalFilter->OnPreFilter()
```

<a id="sym-1088989"></a>

## UE::Sequencer::FilterEval::EvaluateFilter

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.cpp, строка 42 · function

```
requires std::is_base_of_v<FSequencerTrackFilter,TFilter> EItemFilterState UE::Sequencer::FilterEval::EvaluateFilter(const TViewModelPtr<IOutlinerExtension> & InItem,const TOptional<TNotNull<TFilter * >> InFilter,FRecursiveFilterOverrides & InOverrides)
```

AST · строки 42–49

```
48 Возвращает InFilter ? EvaluateSingle(InItem, *InFilter.GetValue(), InOverrides) : EItemFilterState::DoNotCare
```

<a id="sym-1088990"></a>

## UE::Sequencer::EvaluateSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.cpp, строка 52 · function

```
FSequencerFilterEvaluation UE::Sequencer::EvaluateSequencerFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,const FSequencerFilterContext & InFilters,const FRecursiveFilterOverrides & InOverrides)
```

AST · строки 52–99

```
58 Объявляет — FRecursiveFilterOverrides NewOverrides = InOverrides;
62 Объявляет — const EItemFilterState HideIsolateFilterResult = FilterEval::EvaluateFilter(InItem, InFilters.HideIsolate, NewOverrides);
63 Если (!PassesFilterState(HideIsolateFilterResult))
65   Возвращает FSequencerFilterEvaluation(HideIsolateFilterResult, NewOverrides)
68 Объявляет — const EItemFilterState TextFilterResult = FilterEval::EvaluateFilter(InItem, InFilters.TextFilter, NewOverrides);
69 Если (!PassesFilterState(TextFilterResult))
71   Возвращает FSequencerFilterEvaluation(TextFilterResult, NewOverrides)
74 Объявляет — const EItemFilterState CustomTextResult = EvaluateConjunctive(InItem, InFilters.CustomTextFilters, NewOverrides);
75 Если (!PassesFilterState(CustomTextResult))
77   Возвращает FSequencerFilterEvaluation(CustomTextResult, NewOverrides)
81 Объявляет — const EItemFilterState InternalEval = EvaluateConjunctive(InItem, InFilters.InternalFilters, NewOverrides);
82 Если (!PassesFilterState(InternalEval))
84   Возвращает FSequencerFilterEvaluation(InternalEval, NewOverrides)
88 Объявляет — const EItemFilterState CommonEval = EvaluateDisjunctive(InItem, InFilters.CommonFilters, NewOverrides);
89 Если (!PassesFilterState(CommonEval))
91   Возвращает FSequencerFilterEvaluation(CommonEval, NewOverrides)
95 Объявляет — const EItemFilterState CombinedResult = CombineConjunctive( TextFilterResult, HideIsolateFilterResult, CommonEval, InternalEval, CustomTextResult );
98 Возвращает FSequencerFilterEvaluation(CombinedResult, NewOverrides)
```

<a id="sym-1088991"></a>

## UE::Sequencer::FSequencerFilterContext::NumFilters

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.h, строка 39 · function

```
int32 UE::Sequencer::FSequencerFilterContext::NumFilters() const
```

AST · строки 39–46

```
41 Возвращает static_cast<int32>(TextFilter.IsSet()) + static_cast<int32>(HideIsolate.IsSet()) + CommonFilters.Num() + InternalFilters.Num() + CustomTextFilters.Num()
```

<a id="sym-1088992"></a>

## UE::Sequencer::InvokePreFilter

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.h, строка 60 · prototype

```
void UE::Sequencer::InvokePreFilter(const FSequencerFilterContext & InFilters)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088988)

Комментарий исходника

```
Calls FSequencerFilterBase::OnPreFilter on all filters that require it.
```

<a id="sym-1088993"></a>

## UE::Sequencer::EvaluateSequencerFilterBar

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterBarEvaluation.h, строка 63 · prototype

```
FSequencerFilterEvaluation UE::Sequencer::EvaluateSequencerFilterBar(const TViewModelPtr<IOutlinerExtension> & InItem,const FSequencerFilterContext & InFilters,const FRecursiveFilterOverrides & InOverrides)
```

[Разбор связанной реализации](symbols-1089.md#sym-1088990)

Комментарий исходника

```
Evaluates the filters if FSequencerFilterBar.
```

<a id="sym-1088994"></a>

## UE::Sequencer::FRecursiveFilterOverrides::FindOverride

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 13 · function

```
TOptional<EItemFilterState> UE::Sequencer::FRecursiveFilterOverrides::FindOverride(const FSequencerTrackFilter & InFilter) const
```

AST · строки 13–24

```
15 Перебор — for (const FFilterOverride& Override : Overrides)
17   Если (&Override.Filter == &InFilter)
19     Возвращает Override.ResultToApply
23 Возвращает {}
```

<a id="sym-1088995"></a>

## UE::Sequencer::FRecursiveFilterOverrides::AddOverride

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 26 · function

```
void UE::Sequencer::FRecursiveFilterOverrides::AddOverride(const FSequencerTrackFilter & InFilter,EItemFilterState InOverride)
```

AST · строки 26–38

```
28 Перебор — for (FFilterOverride& Override : Overrides)
30   Если (&Override.Filter == &InFilter)
32     Записывает в Override.ResultToApply значение InOverride
33     Завершает вызов без значения
37 Вызывает Overrides.Emplace(InFilter, InOverride)
```

<a id="sym-1088996"></a>

## UE::Sequencer::FilterGroup::Evaluate

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 43 · function

```
requires std::is_invocable_r_v<EItemFilterState,TCombineFunc,EItemFilterState,EItemFilterState> EItemFilterState UE::Sequencer::FilterGroup::Evaluate(const TViewModelPtr<IOutlinerExtension> & InItem,TConstArrayView<TNotNull<FSequencerTrackFilter * >> InFilters,FRecursiveFilterOverrides & InOutOverrides,TCombineFunc && InCombineFunc)
```

AST · строки 43–63

```
50 Объявляет — EItemFilterState CombinedResult = EItemFilterState::DoNotCare;
52 Перебор — for (const FSequencerTrackFilter* Filter : InFilters)
54   Объявляет — const EItemFilterState FilterResult = EvaluateSingle(InItem, *Filter, InOutOverrides);
55   Записывает в CombinedResult значение InCombineFunc(CombinedResult, FilterResult)
56   Если (CombinedResult == TStopCondition)
58     Возвращает CombinedResult
62 Возвращает CombinedResult
```

<a id="sym-1088997"></a>

## UE::Sequencer::EvaluateDisjunctive

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 66 · function

```
EItemFilterState UE::Sequencer::EvaluateDisjunctive(const TViewModelPtr<IOutlinerExtension> & InItem,TConstArrayView<TNotNull<FSequencerTrackFilter * >> InFilters,FRecursiveFilterOverrides & InOutOverrides)
```

AST · строки 66–76

```
72 Возвращает FilterGroup::Evaluate<EItemFilterState::Include>(InItem, InFilters, InOutOverrides, [](EItemFilterState Left, EItemFilterState Right) { return CombineDisjunctive(Left, Right); })
```

<a id="sym-1088998"></a>

## UE::Sequencer::EvaluateDisjunctive::__anon752240ca0102

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 73 · function

```
UE::Sequencer::EvaluateDisjunctive::__anon752240ca0102(EItemFilterState Left, EItemFilterState Right)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает CombineDisjunctive(Left, Right)
```

<a id="sym-1088999"></a>

## UE::Sequencer::EvaluateConjunctive

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 78 · function

```
EItemFilterState UE::Sequencer::EvaluateConjunctive(const TViewModelPtr<IOutlinerExtension> & InItem,TConstArrayView<TNotNull<FSequencerTrackFilter * >> InFilters,FRecursiveFilterOverrides & InOutOverrides)
```

AST · строки 78–88

```
84 Возвращает FilterGroup::Evaluate<EItemFilterState::Exclude>(InItem, InFilters, InOutOverrides, [](EItemFilterState Left, EItemFilterState Right) { return CombineConjunctive(Left, Right); })
```

<a id="sym-1089000"></a>

## UE::Sequencer::EvaluateConjunctive::__anon752240ca0202

Source/Editor/Sequencer/Private/Filters/Utils/Evaluation/FilterGroupEvaluation.cpp, строка 85 · function

```
UE::Sequencer::EvaluateConjunctive::__anon752240ca0202(EItemFilterState Left, EItemFilterState Right)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Возвращает CombineConjunctive(Left, Right)
```

