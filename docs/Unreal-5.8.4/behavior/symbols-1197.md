# Записи 1196001–1197000

[По модулям](README.md) · [Предыдущий том](symbols-1196.md) · [Следующий том](symbols-1198.md)

<a id="sym-1196001"></a>

## TextFormatTokens::ParseEscapedChar

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 267 · function

```
TOptional<FExpressionError> TextFormatTokens::ParseEscapedChar(const FTextFormatPatternDefinition & InPatternDef,FExpressionTokenConsumer & Consumer)
```

AST · строки 267–295

```
269 Объявляет — FTokenStream& Stream = Consumer.GetStream();
271 Объявляет — TOptional<FStringToken> Token = Stream.ParseSymbol(InPatternDef.EscapeChar);
272 Если (!Token.IsSet())
274   Возвращает TOptional<FExpressionError>()
277 Объявляет — FStringToken& TokenValue = Token.GetValue();
280 Объявляет — TOptional<FStringToken> EscapedChar = Consumer.GetStream().ParseSymbol(&TokenValue);
281 Если (!EscapedChar.IsSet())
283   Возвращает TOptional<FExpressionError>()
287 Объявляет — const TCHAR Character = *EscapedChar->GetTokenStartPos();
288 Если (InPatternDef.IsValidEscapeChar(Character))
291   Вызывает Consumer.Add(TokenValue, FEscapedCharacter(Character))
294 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1196002"></a>

## TextFormatTokens::ParseLiteral

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 297 · function

```
TOptional<FExpressionError> TextFormatTokens::ParseLiteral(const FTextFormatPatternDefinition & InPatternDef,FExpressionTokenConsumer & Consumer)
```

AST · строки 297–330

```
299 Объявляет — FTokenStream& Stream = Consumer.GetStream();
301 Объявляет — TOptional<FStringToken> Token;
303 Объявляет — bool bFirstChar = true;
304 Записывает в Token значение Stream.ParseToken([&](TCHAR C) { // Always include the first character, since if it was the start of a valid token then it would have been picked up by a higher priority token parser if (bFirstChar) { bFirstChar = false; return EParseState::Continue; } else if (!InPatternDef.IsLiteralBreakChar(C)) { return EParseState::Continue; } else { return EParseState::StopBefore; } })
323 Если (Token.IsSet())
326   Объявляет — FStringToken& TokenValue = Token.GetValue();
327   Вызывает Consumer.Add(TokenValue, FStringLiteral(TokenValue))
329 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1196003"></a>

## TextFormatTokens::ParseLiteral::__anon5245af290402

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 305 · function

```
TextFormatTokens::ParseLiteral::__anon5245af290402(TCHAR C)
```

Лямбда AST · строки 305–320

```
304 Захват лямбды — [&]
307 Если (bFirstChar)
309   Записывает в bFirstChar значение false
310   Возвращает EParseState::Continue
312 Иначе
312   Если (!InPatternDef.IsLiteralBreakChar(C))
314     Возвращает EParseState::Continue
316   Иначе
318     Возвращает EParseState::StopBefore
```

<a id="sym-1196004"></a>

## FPrivateTextFormatArguments::FPrivateTextFormatArguments

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 344 · function

```
FPrivateTextFormatArguments::FPrivateTextFormatArguments(FGetArgumentValue InGetArgumentValue,const int32 InEstimatedArgumentValuesLength,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 344–350

```
345 Инициализирует — : GetArgumentValue(InGetArgumentValue) , EstimatedArgumentValuesLength(InEstimatedArgumentValuesLength) , bRebuildText(bInRebuildText) , bRebuildAsSource(bInRebuildAsSource)
349 Пустое тело функции.
```

<a id="sym-1196005"></a>

## FTextFormatData::GetSharedEmptyInstance

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 364 · prototype

```
TSharedRef<FTextFormatData,ESPMode::ThreadSafe> FTextFormatData::GetSharedEmptyInstance()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196041)

Комментарий исходника

```
Get the common "empty" instance to use for a default constructed FTextFormat.
```

<a id="sym-1196006"></a>

## FTextFormatData::FTextFormatData

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 370 · prototype

```
FTextFormatData::FTextFormatData(FText && InText,ETextFormatFlags InFormatFlags,FTextFormatPatternDefinitionConstRef InPatternDef)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196042)

Комментарий исходника

```
Construct an instance from an FText.
The text will be immediately compiled.
```

<a id="sym-1196007"></a>

## FTextFormatData::FTextFormatData

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 376 · prototype

```
FTextFormatData::FTextFormatData(FString && InString,ETextFormatFlags InFormatFlags,FTextFormatPatternDefinitionConstRef InPatternDef)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196043)

Комментарий исходника

```
Construct an instance from an FString.
The string will be immediately compiled.
```

<a id="sym-1196008"></a>

## FTextFormatData::IsValid

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 381 · function

```
bool FTextFormatData::IsValid() const
```

AST · строки 381–385

```
383 Объявляет — UE::TScopeLock Lock(CompiledDataMutex);
384 Возвращает IsValid_NoLock()
```

<a id="sym-1196009"></a>

## FTextFormatData::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 390 · prototype

```
bool FTextFormatData::IdenticalTo(const FTextFormatData & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196044)

Комментарий исходника

```
Check whether this instance is considered identical to the other instance, based on the comparison flags provided.
```

<a id="sym-1196010"></a>

## FTextFormatData::ValidatePattern

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 396 · function

```
bool FTextFormatData::ValidatePattern(const FCulturePtr & InCulture,TArray<FString> & OutValidationErrors)
```

AST · строки 396–400

```
398 Объявляет — UE::TScopeLock Lock(CompiledDataMutex);
399 Возвращает ValidatePattern_NoLock(InCulture, OutValidationErrors)
```

<a id="sym-1196011"></a>

## FTextFormatData::Format

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 405 · function

```
FString FTextFormatData::Format(const FPrivateTextFormatArguments & InFormatArgs)
```

AST · строки 405–409

```
407 Объявляет — UE::TScopeLock Lock(CompiledDataMutex);
408 Возвращает Format_NoLock(InFormatArgs)
```

<a id="sym-1196012"></a>

## FTextFormatData::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 414 · function

```
void FTextFormatData::GetFormatArgumentNames(TArray<FString> & OutArgumentNames)
```

AST · строки 414–418

```
416 Объявляет — UE::TScopeLock Lock(CompiledDataMutex);
417 Вызывает GetFormatArgumentNames_NoLock(OutArgumentNames)
```

<a id="sym-1196013"></a>

## FTextFormatData::GetSourceText

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 424 · function

```
FText FTextFormatData::GetSourceText() const
```

AST · строки 424–427

```
426 Возвращает (SourceType == ESourceType::Text) ? SourceText : FText::FromString(SourceExpression)
```

<a id="sym-1196014"></a>

## FTextFormatData::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 433 · function

```
const FString & FTextFormatData::GetSourceString() const
```

Границы Ctags · строки 433–436

```
435 Возвращает (SourceType == ESourceType::Text) ? SourceText.ToString() : SourceExpression
```

<a id="sym-1196015"></a>

## FTextFormatData::GetExpressionType

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 441 · function

```
FTextFormat::EExpressionType FTextFormatData::GetExpressionType() const
```

Границы Ctags · строки 441–445

```
443 Объявляет — UE::TScopeLock Lock(CompiledDataMutex);
444 Возвращает CompiledExpressionType
```

<a id="sym-1196016"></a>

## FTextFormatData::GetFormatFlags

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 450 · function

```
ETextFormatFlags FTextFormatData::GetFormatFlags() const
```

AST · строки 450–453

```
452 Возвращает FormatFlags
```

<a id="sym-1196017"></a>

## FTextFormatData::GetPatternDefinition

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 458 · function

```
FTextFormatPatternDefinitionConstRef FTextFormatData::GetPatternDefinition() const
```

AST · строки 458–461

```
460 Возвращает PatternDef
```

<a id="sym-1196018"></a>

## FTextFormatData::IsValid_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 468 · prototype

```
bool FTextFormatData::IsValid_NoLock() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196045)

Комментарий исходника

```
Test to see whether this instance contains valid compiled data.
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196019"></a>

## FTextFormatData::Compile_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 474 · prototype

```
void FTextFormatData::Compile_NoLock()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196046)

Комментарий исходника

```
Compile the current state of the text into tokens that can be used for formatting.
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196020"></a>

## FTextFormatData::ConditionalCompile_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 480 · prototype

```
void FTextFormatData::ConditionalCompile_NoLock()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196047)

Комментарий исходника

```
Compile the current state of the text into tokens that can be used for formatting, but only if the text has changed since it was last compiled.
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196021"></a>

## FTextFormatData::ValidatePattern_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 486 · prototype

```
bool FTextFormatData::ValidatePattern_NoLock(const FCulturePtr & InCulture,TArray<FString> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196048)

Комментарий исходника

```
Validate the format pattern is valid based on the rules of the given culture (or null to use the current language).
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196022"></a>

## FTextFormatData::Format_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 492 · prototype

```
FString FTextFormatData::Format_NoLock(const FPrivateTextFormatArguments & InFormatArgs)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196049)

Комментарий исходника

```
Produce a formatted string using the given argument look-up.
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196023"></a>

## FTextFormatData::GetFormatArgumentNames_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 498 · prototype

```
void FTextFormatData::GetFormatArgumentNames_NoLock(TArray<FString> & OutArgumentNames)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196050)

Комментарий исходника

```
Append the names of any arguments to the given array.
Internal version that doesn't lock, so the calling code must handle that!
```

<a id="sym-1196024"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 578 · function

```
FTextFormat::FTextFormat()
```

AST · строки 578–581

```
579 Инициализирует — : TextFormatData(FTextFormatData::GetSharedEmptyInstance())
580 Пустое тело функции.
```

<a id="sym-1196025"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 583 · function

```
FTextFormat::FTextFormat(const FText & InText,ETextFormatFlags InFormatFlags)
```

AST · строки 583–586

```
584 Инициализирует — : TextFormatData(MakeShared<FTextFormatData, ESPMode::ThreadSafe>(CopyTemp(InText), InFormatFlags, FTextFormatPatternDefinition::GetDefault()))
585 Пустое тело функции.
```

<a id="sym-1196026"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 588 · function

```
FTextFormat::FTextFormat(const FText & InText,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags)
```

AST · строки 588–591

```
589 Инициализирует — : TextFormatData(MakeShared<FTextFormatData, ESPMode::ThreadSafe>(CopyTemp(InText), InFormatFlags, MoveTemp(InCustomPatternDef)))
590 Пустое тело функции.
```

<a id="sym-1196027"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 593 · function

```
FTextFormat::FTextFormat(FString && InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags)
```

AST · строки 593–596

```
594 Инициализирует — : TextFormatData(MakeShared<FTextFormatData, ESPMode::ThreadSafe>(MoveTemp(InString), InFormatFlags, MoveTemp(InCustomPatternDef)))
595 Пустое тело функции.
```

<a id="sym-1196028"></a>

## FTextFormat::FromString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 598 · function

```
FTextFormat FTextFormat::FromString(const FString & InString,ETextFormatFlags InFormatFlags)
```

AST · строки 598–601

```
600 Возвращает FTextFormat(CopyTemp(InString), FTextFormatPatternDefinition::GetDefault(), InFormatFlags)
```

<a id="sym-1196029"></a>

## FTextFormat::FromString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 603 · function

```
FTextFormat FTextFormat::FromString(FString && InString,ETextFormatFlags InFormatFlags)
```

AST · строки 603–606

```
605 Возвращает FTextFormat(MoveTemp(InString), FTextFormatPatternDefinition::GetDefault(), InFormatFlags)
```

<a id="sym-1196030"></a>

## FTextFormat::FromString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 608 · function

```
FTextFormat FTextFormat::FromString(const FString & InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags)
```

AST · строки 608–611

```
610 Возвращает FTextFormat(CopyTemp(InString), MoveTemp(InCustomPatternDef), InFormatFlags)
```

<a id="sym-1196031"></a>

## FTextFormat::FromString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 613 · function

```
FTextFormat FTextFormat::FromString(FString && InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags)
```

AST · строки 613–616

```
615 Возвращает FTextFormat(MoveTemp(InString), MoveTemp(InCustomPatternDef), InFormatFlags)
```

<a id="sym-1196032"></a>

## FTextFormat::IsValid

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 618 · function

```
bool FTextFormat::IsValid() const
```

Возвращает результат TextFormatData->IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает TextFormatData->IsValid()
```

<a id="sym-1196033"></a>

## FTextFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 623 · function

```
bool FTextFormat::IdenticalTo(const FTextFormat & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

Возвращает результат TextFormatData->IdenticalTo с аргументами *Other.TextFormatData, CompareModeFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает TextFormatData->IdenticalTo(*Other.TextFormatData, CompareModeFlags)
```

<a id="sym-1196034"></a>

## FTextFormat::GetSourceText

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 628 · function

```
FText FTextFormat::GetSourceText() const
```

Возвращает результат TextFormatData->GetSourceText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает TextFormatData->GetSourceText()
```

<a id="sym-1196035"></a>

## FTextFormat::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 633 · function

```
const FString & FTextFormat::GetSourceString() const
```

Возвращает результат TextFormatData->GetSourceString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 633–636

```
635 Возвращает TextFormatData->GetSourceString()
```

<a id="sym-1196036"></a>

## FTextFormat::GetExpressionType

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 638 · function

```
FTextFormat::EExpressionType FTextFormat::GetExpressionType() const
```

Возвращает результат TextFormatData->GetExpressionType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает TextFormatData->GetExpressionType()
```

<a id="sym-1196037"></a>

## FTextFormat::GetFormatFlags

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 643 · function

```
ETextFormatFlags FTextFormat::GetFormatFlags() const
```

Возвращает результат TextFormatData->GetFormatFlags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–646

```
645 Возвращает TextFormatData->GetFormatFlags()
```

<a id="sym-1196038"></a>

## FTextFormat::GetPatternDefinition

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 648 · function

```
FTextFormatPatternDefinitionConstRef FTextFormat::GetPatternDefinition() const
```

Возвращает результат TextFormatData->GetPatternDefinition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает TextFormatData->GetPatternDefinition()
```

<a id="sym-1196039"></a>

## FTextFormat::ValidatePattern

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 653 · function

```
bool FTextFormat::ValidatePattern(const FCulturePtr & InCulture,TArray<FString> & OutValidationErrors) const
```

Возвращает результат TextFormatData->ValidatePattern с аргументами InCulture, OutValidationErrors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает TextFormatData->ValidatePattern(InCulture, OutValidationErrors)
```

<a id="sym-1196040"></a>

## FTextFormat::GetFormatArgumentNames

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 658 · function

```
void FTextFormat::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

Передаёт управление TextFormatData->GetFormatArgumentNames с аргументами OutArgumentNames. Сам вызов записан как отдельная инструкция.

AST · строки 658–661

```
660 Вызывает TextFormatData->GetFormatArgumentNames(OutArgumentNames)
```

<a id="sym-1196041"></a>

## FTextFormatData::GetSharedEmptyInstance

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 664 · function

```
TSharedRef<FTextFormatData,ESPMode::ThreadSafe> FTextFormatData::GetSharedEmptyInstance()
```

AST · строки 664–668

```
666 Объявляет — static const TSharedRef<FTextFormatData> EmptyInstance = MakeShared<FTextFormatData, ESPMode::ThreadSafe>(FText(), ETextFormatFlags::Default, FTextFormatPatternDefinition::GetDefault());
667 Возвращает EmptyInstance
```

<a id="sym-1196042"></a>

## FTextFormatData::FTextFormatData

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 670 · function

```
FTextFormatData::FTextFormatData(FText && InText,ETextFormatFlags InFormatFlags,FTextFormatPatternDefinitionConstRef InPatternDef)
```

AST · строки 670–677

```
671 Инициализирует — : SourceType(ESourceType::Text) , FormatFlags(InFormatFlags) , PatternDef(MoveTemp(InPatternDef)) , SourceText(MoveTemp(InText))
676 Вызывает Compile_NoLock()
```

<a id="sym-1196043"></a>

## FTextFormatData::FTextFormatData

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 679 · function

```
FTextFormatData::FTextFormatData(FString && InString,ETextFormatFlags InFormatFlags,FTextFormatPatternDefinitionConstRef InPatternDef)
```

AST · строки 679–686

```
680 Инициализирует — : SourceType(ESourceType::String) , FormatFlags(InFormatFlags) , PatternDef(MoveTemp(InPatternDef)) , SourceExpression(MoveTemp(InString))
685 Вызывает Compile_NoLock()
```

<a id="sym-1196044"></a>

## FTextFormatData::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 688 · function

```
bool FTextFormatData::IdenticalTo(const FTextFormatData & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 688–710

```
690 Если (SourceType == Other.SourceType)
692   Выбор ветви — switch (SourceType)
694     Ветка ESourceType::Text
695       Возвращает SourceText.IdenticalTo(Other.SourceText, CompareModeFlags)
697     Ветка ESourceType::String
698       Если (EnumHasAnyFlags(CompareModeFlags, ETextIdenticalModeFlags::LexicalCompareInvariants))
700         Возвращает SourceExpression.Equals(Other.SourceExpression, ESearchCase::CaseSensitive)
702       Выходит из ближайшего цикла или switch — break;
704     Ветка default
705       Выходит из ближайшего цикла или switch — break;
709 Возвращает false
```

<a id="sym-1196045"></a>

## FTextFormatData::IsValid_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 712 · function

```
bool FTextFormatData::IsValid_NoLock() const
```

Результат определяет оператор != для левого операнда CompiledExpressionType и правого операнда FTextFormat::EExpressionType::Invalid.

AST · строки 712–715

```
714 Возвращает CompiledExpressionType != FTextFormat::EExpressionType::Invalid
```

<a id="sym-1196046"></a>

## FTextFormatData::Compile_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 717 · function

```
void FTextFormatData::Compile_NoLock()
```

AST · строки 717–798

```
719 Вызывает SCOPE_CYCLE_COUNTER(STAT_TextFormatData_Compile)
720 Вызывает LLM_SCOPE(ELLMTag::Localization)
722 Вызывает LexedExpression.Reset()
723 Если (SourceType == ESourceType::Text)
725   Записывает в SourceExpression значение SourceText.ToString()
726   Записывает в CompiledTextSnapshot значение FTextSnapshot(SourceText)
728 Записывает в CompiledExpressionType значение FTextFormat::EExpressionType::Simple
729 Записывает в BaseFormatStringLength значение 0
730 Записывает в FormatArgumentEstimateMultiplier значение 1
732 Объявляет — TValueOrError<TArray<FExpressionToken>, FExpressionError> Result = ExpressionParser::Lex(*SourceExpression, PatternDef->GetTextFormatDefinitions());
733 Объявляет — bool bValidExpression = Result.IsValid();
734 Если (bValidExpression)
736   Записывает в LexedExpression значение Result.StealValue()
739   Цикл — for (int32 TokenIndex = 0; TokenIndex < LexedExpression.Num(); ++TokenIndex)
741     Объявляет — const FExpressionToken& Token = LexedExpression[TokenIndex];
743     Если (const auto* Literal = Token.Node.Cast<TextFormatTokens::FStringLiteral>())
745       Обновляет BaseFormatStringLength операцией += с Literal->StringLen
747     Иначе
747       Если (auto* Escaped = Token.Node.Cast<TextFormatTokens::FEscapedCharacter>())
749         Обновляет BaseFormatStringLength операцией += с 1
751       Иначе
751         Если (const auto* ArgumentToken = Token.Node.Cast<TextFormatTokens::FArgumentTokenSpecifier>())
753           Записывает в CompiledExpressionType значение FTextFormat::EExpressionType::Complex
755           Если (LexedExpression.IsValidIndex(TokenIndex + 1))
757             Объявляет — const FExpressionToken& NextToken = LexedExpression[TokenIndex + 1];
760             Если (const auto* ArgumentModifierToken = NextToken.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
762               Если (EnumHasAnyFlags(FormatFlags, ETextFormatFlags::EvaluateArgumentModifiers))
764                 Объявляет — int32 ArgModLength = 0;
765                 Объявляет — bool ArgModUsesFormatArgs = false;
766                 Вызывает ArgumentModifierToken->TextFormatArgumentModifier->EstimateLength(ArgModLength, ArgModUsesFormatArgs)
768                 Обновляет BaseFormatStringLength операцией += с ArgModLength
769                 Обновляет FormatArgumentEstimateMultiplier операцией += с (ArgModUsesFormatArgs) ? 1 : 0
771               Иначе
773                 Обновляет BaseFormatStringLength операцией += с ArgumentModifierToken->ModifierPatternLen + 1
776               Операция — ++TokenIndex
777               Переходит к следующей итерации — continue;
781         Иначе
781           Если (Token.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
784             Объявляет — const FText ErrorSourceText = FText::FromString(Token.Context.GetString());
785             Записывает в Result значение MakeError(FExpressionError(FText::Format(LOCTEXT("UnexpectedArgumentModifierToken", "Unexpected 'argument modifier' token: {0} (token started at index {1})"), ErrorSourceText, Token.Context.GetCharacterIndex())))
786             Записывает в bValidExpression значение false
787             Выходит из ближайшего цикла или switch — break;
792 Если (!bValidExpression)
794   Вызывает LexedExpression.Reset()
795   Записывает в CompiledExpressionType значение FTextFormat::EExpressionType::Invalid
796   Записывает в LastCompileError значение Result.GetError().Text.ToString()
```

<a id="sym-1196047"></a>

## FTextFormatData::ConditionalCompile_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 800 · function

```
void FTextFormatData::ConditionalCompile_NoLock()
```

AST · строки 800–823

```
804 Объявляет — bool bRequiresCompile = SourceType == ESourceType::Text && !SourceText.IdenticalTo(FText::GetEmpty());
806 Если (bRequiresCompile)
808   Записывает в bRequiresCompile значение false
809   Если (!CompiledTextSnapshot.IdenticalTo(SourceText))
811     Если (!CompiledTextSnapshot.IsDisplayStringEqualTo(SourceText))
813       Записывает в bRequiresCompile значение true
815     Записывает в CompiledTextSnapshot значение FTextSnapshot(SourceText)
819 Если (bRequiresCompile)
821   Вызывает Compile_NoLock()
```

<a id="sym-1196048"></a>

## FTextFormatData::ValidatePattern_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 825 · function

```
bool FTextFormatData::ValidatePattern_NoLock(const FCulturePtr & InCulture,TArray<FString> & OutValidationErrors)
```

AST · строки 825–857

```
827 Вызывает ConditionalCompile_NoLock()
829 Если (CompiledExpressionType == FTextFormat::EExpressionType::Invalid)
831   Если (!LastCompileError.IsEmpty())
833     Вызывает OutValidationErrors.Add(LastCompileError)
835   Возвращает false
838 Если (CompiledExpressionType != FTextFormat::EExpressionType::Complex)
840   Возвращает true
843 Объявляет — const FCultureRef ResolvedCulture = InCulture ? InCulture.ToSharedRef() : FInternationalization::Get().GetCurrentLanguage();
845 Объявляет — bool bIsValidPattern = true;
846 Если (EnumHasAnyFlags(FormatFlags, ETextFormatFlags::EvaluateArgumentModifiers))
848   Перебор — for (const FExpressionToken& Token : LexedExpression)
850     Если (const auto* ArgumentModifierToken = Token.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
852       Обновляет bIsValidPattern операцией &= с ArgumentModifierToken->TextFormatArgumentModifier->Validate(ResolvedCulture, OutValidationErrors)
856 Возвращает bIsValidPattern
```

<a id="sym-1196049"></a>

## FTextFormatData::Format_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 859 · function

```
FString FTextFormatData::Format_NoLock(const FPrivateTextFormatArguments & InFormatArgs)
```

AST · строки 859–935

```
861 Если (SourceType == ESourceType::Text && InFormatArgs.bRebuildText)
863   Вызывает SourceText.Rebuild()
866 Вызывает ConditionalCompile_NoLock()
868 Если (LexedExpression.Num() == 0)
870   Возвращает SourceExpression
873 Объявляет — FString ResultString;
874 Вызывает ResultString.Reserve(BaseFormatStringLength + (InFormatArgs.EstimatedArgumentValuesLength * FormatArgumentEstimateMultiplier))
876 Объявляет — int32 ArgumentIndex = 0;
877 Цикл — for (int32 TokenIndex = 0; TokenIndex < LexedExpression.Num(); ++TokenIndex)
879   Объявляет — const FExpressionToken& Token = LexedExpression[TokenIndex];
881   Если (const auto* Literal = Token.Node.Cast<TextFormatTokens::FStringLiteral>())
883     Вызывает ResultString.AppendChars(Literal->StringStartPos, Literal->StringLen)
885   Иначе
885     Если (auto* Escaped = Token.Node.Cast<TextFormatTokens::FEscapedCharacter>())
887       Вызывает ResultString.AppendChar(Escaped->Character)
889     Иначе
889       Если (const auto* ArgumentToken = Token.Node.Cast<TextFormatTokens::FArgumentTokenSpecifier>())
891         Объявляет — const FFormatArgumentValue* const PossibleArgumentValue = InFormatArgs.GetArgumentValue(*ArgumentToken, ArgumentIndex++);
892         Если (PossibleArgumentValue)
894           Если (LexedExpression.IsValidIndex(TokenIndex + 1))
896             Объявляет — const FExpressionToken& NextToken = LexedExpression[TokenIndex + 1];
899             Если (const auto* ArgumentModifierToken = NextToken.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
901               Если (EnumHasAnyFlags(FormatFlags, ETextFormatFlags::EvaluateArgumentModifiers))
903                 Вызывает ArgumentModifierToken->TextFormatArgumentModifier->Evaluate(*PossibleArgumentValue, InFormatArgs, ResultString)
905               Иначе
908                 Вызывает ResultString.AppendChar(PatternDef->ArgModChar)
909                 Вызывает ResultString.AppendChars(ArgumentModifierToken->ModifierPatternStartPos, ArgumentModifierToken->ModifierPatternLen)
911               Операция — ++TokenIndex
912               Переходит к следующей итерации — continue;
916           Вызывает PossibleArgumentValue->ToFormattedString(InFormatArgs.bRebuildText, InFormatArgs.bRebuildAsSource, ResultString)
918         Иначе
920           Вызывает ResultString.AppendChar(PatternDef->ArgStartChar)
921           Вызывает ResultString.AppendChars(ArgumentToken->ArgumentNameStartPos, ArgumentToken->ArgumentNameLen)
922           Вызывает ResultString.AppendChar(PatternDef->ArgEndChar)
925       Иначе
925         Если (const auto* ArgumentModifierToken = Token.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
929           Вызывает ResultString.AppendChar(PatternDef->ArgModChar)
930           Вызывает ResultString.AppendChars(ArgumentModifierToken->ModifierPatternStartPos, ArgumentModifierToken->ModifierPatternLen)
934 Возвращает ResultString
```

<a id="sym-1196050"></a>

## FTextFormatData::GetFormatArgumentNames_NoLock

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 937 · function

```
void FTextFormatData::GetFormatArgumentNames_NoLock(TArray<FString> & OutArgumentNames)
```

AST · строки 937–970

```
939 Вызывает ConditionalCompile_NoLock()
941 Если (CompiledExpressionType != FTextFormat::EExpressionType::Complex)
943   Завершает вызов без значения
946 Перебор — for (const FExpressionToken& Token : LexedExpression)
948   Если (const auto* ArgumentToken = Token.Node.Cast<TextFormatTokens::FArgumentTokenSpecifier>())
952     Объявляет — const bool bIsInArray = OutArgumentNames.ContainsByPredicate([&](const FString& InEntry) -> bool { return ArgumentToken->ArgumentNameLen == InEntry.Len() && FCString::Strncmp(ArgumentToken->ArgumentNameStartPos, *InEntry, ArgumentToken->ArgumentNameLen) == 0; });
957     Если (!bIsInArray)
959       Вызывает OutArgumentNames.Add(FString::ConstructFromPtrSize(ArgumentToken->ArgumentNameStartPos, ArgumentToken->ArgumentNameLen))
962   Иначе
962     Если (const auto* ArgumentModifierToken = Token.Node.Cast<TextFormatTokens::FArgumentModifierTokenSpecifier>())
964       Если (EnumHasAnyFlags(FormatFlags, ETextFormatFlags::EvaluateArgumentModifiers))
966         Вызывает ArgumentModifierToken->TextFormatArgumentModifier->GetFormatArgumentNames(OutArgumentNames)
```

<a id="sym-1196051"></a>

## FTextFormatData::GetFormatArgumentNames_NoLock::__anon5245af290502

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 953 · function

```
bool FTextFormatData::GetFormatArgumentNames_NoLock::__anon5245af290502(const FString& InEntry)
```

Лямбда AST · строки 953–955

```
952 Захват лямбды — [&]
954 Возвращает ArgumentToken->ArgumentNameLen == InEntry.Len() && FCString::Strncmp(ArgumentToken->ArgumentNameStartPos, *InEntry, ArgumentToken->ArgumentNameLen) == 0
```

<a id="sym-1196052"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 973 · function

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition()
```

AST · строки 973–979

```
975 Вызывает TextFormatDefinitions.DefineToken([this](FExpressionTokenConsumer& Consumer) { return TextFormatTokens::ParseArgument(*this, Consumer); })
976 Вызывает TextFormatDefinitions.DefineToken([this](FExpressionTokenConsumer& Consumer) { return TextFormatTokens::ParseArgumentModifier(*this, Consumer); })
977 Вызывает TextFormatDefinitions.DefineToken([this](FExpressionTokenConsumer& Consumer) { return TextFormatTokens::ParseEscapedChar(*this, Consumer); })
978 Вызывает TextFormatDefinitions.DefineToken([this](FExpressionTokenConsumer& Consumer) { return TextFormatTokens::ParseLiteral(*this, Consumer); })
```

<a id="sym-1196053"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290602

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 975 · function

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290602(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 975–975

```
975 Захват лямбды — [this]
975 Возвращает TextFormatTokens::ParseArgument(*this, Consumer)
```

<a id="sym-1196054"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290702

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 976 · function

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290702(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 976–976

```
976 Захват лямбды — [this]
976 Возвращает TextFormatTokens::ParseArgumentModifier(*this, Consumer)
```

<a id="sym-1196055"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290802

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 977 · function

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290802(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — [this]
977 Возвращает TextFormatTokens::ParseEscapedChar(*this, Consumer)
```

<a id="sym-1196056"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290902

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 978 · function

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition::__anon5245af290902(FExpressionTokenConsumer& Consumer)
```

Лямбда AST · строки 978–978

```
978 Захват лямбды — [this]
978 Возвращает TextFormatTokens::ParseLiteral(*this, Consumer)
```

<a id="sym-1196057"></a>

## FTextFormatPatternDefinition::GetDefault

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 981 · function

```
FTextFormatPatternDefinitionConstRef FTextFormatPatternDefinition::GetDefault()
```

AST · строки 981–985

```
983 Объявляет — static FTextFormatPatternDefinitionConstRef DefaultFormatPatternDefinition = MakeShared<FTextFormatPatternDefinition, ESPMode::ThreadSafe>();
984 Возвращает DefaultFormatPatternDefinition
```

<a id="sym-1196058"></a>

## FTextFormatPatternDefinition::GetTextFormatDefinitions

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 987 · function

```
const FTokenDefinitions & FTextFormatPatternDefinition::GetTextFormatDefinitions() const
```

Границы Ctags · строки 987–990

```
989 Возвращает TextFormatDefinitions
```

<a id="sym-1196059"></a>

## FTextFormatter::FTextFormatter

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 993 · function

```
FTextFormatter::FTextFormatter()
```

AST · строки 993–999

```
995 Вызывает TextArgumentModifiers.Add(FTextFormatString::MakeReference(TEXT("plural")), [](const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef) { return FTextFormatArgumentModifier_PluralForm::Create(ETextPluralType::Cardinal, InArgsString, InPatternDef); })
996 Вызывает TextArgumentModifiers.Add(FTextFormatString::MakeReference(TEXT("ordinal")), [](const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef) { return FTextFormatArgumentModifier_PluralForm::Create(ETextPluralType::Ordinal, InArgsString, InPatternDef); })
997 Вызывает TextArgumentModifiers.Add(FTextFormatString::MakeReference(TEXT("gender")), [](const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef) { return FTextFormatArgumentModifier_GenderForm::Create(InArgsString, InPatternDef); })
998 Вызывает TextArgumentModifiers.Add(FTextFormatString::MakeReference(TEXT("hpp")), [](const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef) { return FTextFormatArgumentModifier_HangulPostPositions::Create(InArgsString); })
```

<a id="sym-1196060"></a>

## FTextFormatter::FTextFormatter::__anon5245af290a02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 995 · function

```
FTextFormatter::FTextFormatter::__anon5245af290a02(const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef)
```

Лямбда AST · строки 995–995

```
995 Захват лямбды — []
995 Возвращает FTextFormatArgumentModifier_PluralForm::Create(ETextPluralType::Cardinal, InArgsString, InPatternDef)
```

<a id="sym-1196061"></a>

## FTextFormatter::FTextFormatter::__anon5245af290b02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 996 · function

```
FTextFormatter::FTextFormatter::__anon5245af290b02(const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef)
```

Лямбда AST · строки 996–996

```
996 Захват лямбды — []
996 Возвращает FTextFormatArgumentModifier_PluralForm::Create(ETextPluralType::Ordinal, InArgsString, InPatternDef)
```

<a id="sym-1196062"></a>

## FTextFormatter::FTextFormatter::__anon5245af290c02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 997 · function

```
FTextFormatter::FTextFormatter::__anon5245af290c02(const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef)
```

Лямбда AST · строки 997–997

```
997 Захват лямбды — []
997 Возвращает FTextFormatArgumentModifier_GenderForm::Create(InArgsString, InPatternDef)
```

<a id="sym-1196063"></a>

## FTextFormatter::FTextFormatter::__anon5245af290d02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 998 · function

```
FTextFormatter::FTextFormatter::__anon5245af290d02(const FTextFormatString& InArgsString, const FTextFormatPatternDefinitionConstRef& InPatternDef)
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — []
998 Возвращает FTextFormatArgumentModifier_HangulPostPositions::Create(InArgsString)
```

<a id="sym-1196064"></a>

## FTextFormatter::Get

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1001 · function

```
FTextFormatter & FTextFormatter::Get()
```

Границы Ctags · строки 1001–1005

```
1003 Объявляет — static FTextFormatter TextFormatter;
1004 Возвращает TextFormatter
```

<a id="sym-1196065"></a>

## FTextFormatter::RegisterTextArgumentModifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1007 · function

```
void FTextFormatter::RegisterTextArgumentModifier(const FTextFormatString & InKeyword,FCompileTextArgumentModifierFuncPtr InCompileFunc)
```

AST · строки 1007–1011

```
1009 Объявляет — UE::TWriteScopeLock Lock(TextArgumentModifiersRW);
1010 Вызывает TextArgumentModifiers.Add(InKeyword, MoveTemp(InCompileFunc))
```

<a id="sym-1196066"></a>

## FTextFormatter::UnregisterTextArgumentModifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1013 · function

```
void FTextFormatter::UnregisterTextArgumentModifier(const FTextFormatString & InKeyword)
```

AST · строки 1013–1017

```
1015 Объявляет — UE::TWriteScopeLock Lock(TextArgumentModifiersRW);
1016 Вызывает TextArgumentModifiers.Remove(InKeyword)
```

<a id="sym-1196067"></a>

## FTextFormatter::FindTextArgumentModifier

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1019 · function

```
FTextFormatter::FCompileTextArgumentModifierFuncPtr FTextFormatter::FindTextArgumentModifier(const FTextFormatString & InKeyword) const
```

AST · строки 1019–1023

```
1021 Объявляет — UE::TReadScopeLock Lock(TextArgumentModifiersRW);
1022 Возвращает TextArgumentModifiers.FindRef(InKeyword)
```

<a id="sym-1196068"></a>

## FTextFormatter::Format

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1025 · function

```
FText FTextFormatter::Format(FTextFormat && InFmt,FFormatNamedArguments && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1025–1035

```
1027 Объявляет — FString ResultString = FormatStr(InFmt, InArguments, bInRebuildText, bInRebuildAsSource);
1029 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_NamedFormat>(MoveTemp(ResultString), MoveTemp(InFmt), MoveTemp(InArguments)));
1030 Если (!GIsEditor)
1032   Обновляет Result.Flags операцией |= с ETextFlag::Transient
1034 Возвращает Result
```

<a id="sym-1196069"></a>

## FTextFormatter::Format

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1037 · function

```
FText FTextFormatter::Format(FTextFormat && InFmt,FFormatOrderedArguments && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1037–1047

```
1039 Объявляет — FString ResultString = FormatStr(InFmt, InArguments, bInRebuildText, bInRebuildAsSource);
1041 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_OrderedFormat>(MoveTemp(ResultString), MoveTemp(InFmt), MoveTemp(InArguments)));
1042 Если (!GIsEditor)
1044   Обновляет Result.Flags операцией |= с ETextFlag::Transient
1046 Возвращает Result
```

<a id="sym-1196070"></a>

## FTextFormatter::Format

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1049 · function

```
FText FTextFormatter::Format(FTextFormat && InFmt,TArray<FFormatArgumentData> && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1049–1059

```
1051 Объявляет — FString ResultString = FormatStr(InFmt, InArguments, bInRebuildText, bInRebuildAsSource);
1053 Объявляет — FText Result = FText(MakeRefCount<FTextHistory_ArgumentDataFormat>(MoveTemp(ResultString), MoveTemp(InFmt), MoveTemp(InArguments)));
1054 Если (!GIsEditor)
1056   Обновляет Result.Flags операцией |= с ETextFlag::Transient
1058 Возвращает Result
```

<a id="sym-1196071"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1061 · function

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const FFormatNamedArguments & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1061–1087

```
1063 Если (FPlatformProcess::SupportsMultithreading())
1065   Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1068 Объявляет — int32 EstimatedArgumentValuesLength = 0;
1069 Перебор — for (const auto& Pair : InArguments)
1071   Обновляет EstimatedArgumentValuesLength операцией += с EstimateArgumentValueLength(Pair.Value)
1074 Объявляет — auto GetArgumentValue = [&InArguments](const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber) -> const FFormatArgumentValue* { for (const auto& Pair : InArguments) { if (ArgumentToken.ArgumentNameLen == Pair.Key.Len() && FCString::Strncmp(ArgumentToken.ArgumentNameStartPos, *Pair.Key, ArgumentToken.ArgumentNameLen) == 0) { return &Pair.Value; } } return nullptr; };
1086 Возвращает Format(InFmt, FPrivateTextFormatArguments(FPrivateTextFormatArguments::FGetArgumentValue(GetArgumentValue), EstimatedArgumentValuesLength, bInRebuildText, bInRebuildAsSource))
```

<a id="sym-1196072"></a>

## FTextFormatter::FormatStr::__anon5245af290e02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1075 · function

```
const FFormatArgumentValue * FTextFormatter::FormatStr::__anon5245af290e02(const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber)
```

Лямбда AST · строки 1075–1084

```
1074 Захват лямбды — [&InArguments]
1076 Перебор — for (const auto& Pair : InArguments)
1078   Если (ArgumentToken.ArgumentNameLen == Pair.Key.Len() && FCString::Strncmp(ArgumentToken.ArgumentNameStartPos, *Pair.Key, ArgumentToken.ArgumentNameLen) == 0)
1080     Возвращает &Pair.Value
1083 Возвращает nullptr
```

<a id="sym-1196073"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1089 · function

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const FFormatOrderedArguments & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1089–1119

```
1091 Если (FPlatformProcess::SupportsMultithreading())
1093   Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1096 Объявляет — int32 EstimatedArgumentValuesLength = 0;
1097 Перебор — for (const auto& Arg : InArguments)
1099   Обновляет EstimatedArgumentValuesLength операцией += с EstimateArgumentValueLength(Arg)
1102 Объявляет — const FString& FmtPattern = InFmt.GetSourceString();
1103 Объявляет — auto GetArgumentValue = [&InArguments, &FmtPattern](const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber) -> const FFormatArgumentValue* { int32 ArgumentIndex = ArgumentToken.ArgumentIndex; if (ArgumentIndex == INDEX_NONE) { // We failed to parse the argument name into a number... // We have existing code that is incorrectly using names in the format string when providing ordered arguments // ICU used to fallback to treating the index of the argument within the string as if it were the index specified // by the argument name, so we need to emulate that behavior to avoid breaking some format operations UE_LOGF(LogTextFormatter, Warning, "Failed to parse argument \"%ls\" as a number (using \"%d\" as a fallback). Please check your format string for errors: \"%ls\".", *FString::ConstructFromPtrSize(ArgumentToken.ArgumentNameStartPos, ArgumentToken.ArgumentNameLen), ArgumentNumber, *FmtPattern); ArgumentIndex = ArgumentNumber; } return InArguments.IsValidIndex(ArgumentIndex) ? &(InArguments[ArgumentIndex]) : nullptr; };
1118 Возвращает Format(InFmt, FPrivateTextFormatArguments(FPrivateTextFormatArguments::FGetArgumentValue(GetArgumentValue), EstimatedArgumentValuesLength, bInRebuildText, bInRebuildAsSource))
```

<a id="sym-1196074"></a>

## FTextFormatter::FormatStr::__anon5245af290f02

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1104 · function

```
const FFormatArgumentValue * FTextFormatter::FormatStr::__anon5245af290f02(const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber)
```

Лямбда AST · строки 1104–1116

```
1103 Захват лямбды — [&InArguments, &FmtPattern]
1105 Объявляет — int32 ArgumentIndex = ArgumentToken.ArgumentIndex;
1106 Если (ArgumentIndex == INDEX_NONE)
1112   Вызывает UE_LOGF(LogTextFormatter, Warning, "Failed to parse argument \"%ls\" as a number (using \"%d\" as a fallback). Please check your format string for errors: \"%ls\".", *FString::ConstructFromPtrSize(ArgumentToken.ArgumentNameStartPos, ArgumentToken.ArgumentNameLen), ArgumentNumber, *FmtPattern)
1113   Записывает в ArgumentIndex значение ArgumentNumber
1115 Возвращает InArguments.IsValidIndex(ArgumentIndex) ? &(InArguments[ArgumentIndex]) : nullptr
```

<a id="sym-1196075"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1121 · function

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const TArray<FFormatArgumentData> & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

AST · строки 1121–1150

```
1123 Если (FPlatformProcess::SupportsMultithreading())
1125   Вызывает checkf(FInternationalization::Get().IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1128 Объявляет — int32 EstimatedArgumentValuesLength = 0;
1129 Перебор — for (const auto& Arg : InArguments)
1131   Обновляет EstimatedArgumentValuesLength операцией += с EstimateArgumentValueLength(Arg.ArgumentValue)
1134 Объявляет — FFormatArgumentValue TmpArgumentValue;
1135 Объявляет — FFormatArgumentValue* TmpArgumentValuePtr = &TmpArgumentValue;
1136 Объявляет — auto GetArgumentValue = [&InArguments, &TmpArgumentValuePtr](const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber) -> const FFormatArgumentValue* { for (const auto& Arg : InArguments) { if (ArgumentToken.ArgumentNameLen == Arg.ArgumentName.Len() && FCString::Strncmp(ArgumentToken.ArgumentNameStartPos, *Arg.ArgumentName, ArgumentToken.ArgumentNameLen) == 0) { (*TmpArgumentValuePtr) = Arg.ToArgumentValue(); return TmpArgumentValuePtr; } } return nullptr; };
1149 Возвращает Format(InFmt, FPrivateTextFormatArguments(FPrivateTextFormatArguments::FGetArgumentValue(GetArgumentValue), EstimatedArgumentValuesLength, bInRebuildText, bInRebuildAsSource))
```

<a id="sym-1196076"></a>

## FTextFormatter::FormatStr::__anon5245af291002

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1137 · function

```
const FFormatArgumentValue * FTextFormatter::FormatStr::__anon5245af291002(const TextFormatTokens::FArgumentTokenSpecifier& ArgumentToken, int32 ArgumentNumber)
```

Лямбда AST · строки 1137–1147

```
1136 Захват лямбды — [&InArguments, &TmpArgumentValuePtr]
1138 Перебор — for (const auto& Arg : InArguments)
1140   Если (ArgumentToken.ArgumentNameLen == Arg.ArgumentName.Len() && FCString::Strncmp(ArgumentToken.ArgumentNameStartPos, *Arg.ArgumentName, ArgumentToken.ArgumentNameLen) == 0)
1142     Записывает в (*TmpArgumentValuePtr) значение Arg.ToArgumentValue()
1143     Возвращает TmpArgumentValuePtr
1146 Возвращает nullptr
```

<a id="sym-1196077"></a>

## FTextFormatter::Format

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1152 · function

```
FString FTextFormatter::Format(const FTextFormat & InFmt,const FPrivateTextFormatArguments & InFormatArgs)
```

AST · строки 1152–1171

```
1154 Объявляет — FTextFormat FmtPattern = InFmt;
1158 Если (InFormatArgs.bRebuildAsSource)
1160   Объявляет — FText FmtText = InFmt.GetSourceText();
1162   Если (InFormatArgs.bRebuildText)
1164     Вызывает FmtText.Rebuild()
1167   Записывает в FmtPattern значение FTextFormat(FmtText.BuildSourceString(), FmtPattern.GetPatternDefinition(), FmtPattern.GetFormatFlags())
1170 Возвращает FmtPattern.TextFormatData->Format(InFormatArgs)
```

<a id="sym-1196078"></a>

## FTextFormatter::ArgumentValueToFormattedString

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1173 · function

```
void FTextFormatter::ArgumentValueToFormattedString(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult)
```

Передаёт управление InValue.ToFormattedString с аргументами InFormatArgs.bRebuildText, InFormatArgs.bRebuildAsSource, OutResult. Сам вызов записан как отдельная инструкция.

AST · строки 1173–1176

```
1175 Вызывает InValue.ToFormattedString(InFormatArgs.bRebuildText, InFormatArgs.bRebuildAsSource, OutResult)
```

<a id="sym-1196079"></a>

## FTextFormatter::EstimateArgumentValueLength

Source/Runtime/Core/Private/Internationalization/TextFormatter.cpp, строка 1178 · function

```
int32 FTextFormatter::EstimateArgumentValueLength(const FFormatArgumentValue & ArgumentValue)
```

AST · строки 1178–1194

```
1180 Выбор ветви — switch (ArgumentValue.GetType())
1182   Ветка EFormatArgumentType::Text
1183     Возвращает ArgumentValue.GetTextValue().ToString().Len()
1184   Ветка EFormatArgumentType::Int
1185   Ветка EFormatArgumentType::UInt
1186   Ветка EFormatArgumentType::Float
1187   Ветка EFormatArgumentType::Double
1188     Возвращает 20
1189   Ветка default
1190     Выходит из ближайшего цикла или switch — break;
1193 Возвращает 0
```

<a id="sym-1196080"></a>

## FTextGeneratorBase::GetTypeID

Source/Runtime/Core/Private/Internationalization/TextGeneratorBase.cpp, строка 10 · function

```
FName FTextGeneratorBase::GetTypeID() const
```

AST · строки 10–13

```
12 Возвращает NAME_None
```

<a id="sym-1196081"></a>

## FTextGeneratorBase::Serialize

Source/Runtime/Core/Private/Internationalization/TextGeneratorBase.cpp, строка 15 · function

```
void FTextGeneratorBase::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 15–18

```
17 Вызывает checkf(false, TEXT("Serialization is not supported for this text generator type"))
```

<a id="sym-1196082"></a>

## FTextGeneratorRegistry::Get

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.cpp, строка 9 · function

```
FTextGeneratorRegistry & FTextGeneratorRegistry::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FTextGeneratorRegistry Instance;
12 Возвращает Instance
```

<a id="sym-1196083"></a>

## FTextGeneratorRegistry::FindRegisteredTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.cpp, строка 15 · function

```
FText::FCreateTextGeneratorDelegate FTextGeneratorRegistry::FindRegisteredTextGenerator(FName TypeID) const
```

AST · строки 15–20

```
17 Объявляет — FScopeLock ScopeLock(&TextGeneratorFactoryMapLock);
18 Объявляет — const FText::FCreateTextGeneratorDelegate* Result = TextGeneratorFactoryMap.Find(TypeID);
19 Возвращает Result ? *Result : FText::FCreateTextGeneratorDelegate()
```

<a id="sym-1196084"></a>

## FTextGeneratorRegistry::RegisterTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.cpp, строка 22 · function

```
void FTextGeneratorRegistry::RegisterTextGenerator(FName TypeID,FText::FCreateTextGeneratorDelegate FactoryFunction)
```

AST · строки 22–28

```
24 Объявляет — FScopeLock ScopeLock(&TextGeneratorFactoryMapLock);
25 Вызывает check(FactoryFunction.IsBound())
26 Вызывает ensureAlways(!TextGeneratorFactoryMap.Contains(TypeID))
27 Вызывает TextGeneratorFactoryMap.Add(TypeID, MoveTemp(FactoryFunction))
```

<a id="sym-1196085"></a>

## FTextGeneratorRegistry::UnregisterTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.cpp, строка 30 · function

```
void FTextGeneratorRegistry::UnregisterTextGenerator(FName TypeID)
```

AST · строки 30–34

```
32 Объявляет — FScopeLock ScopeLock(&TextGeneratorFactoryMapLock);
33 Вызывает TextGeneratorFactoryMap.Remove(TypeID)
```

<a id="sym-1196086"></a>

## FTextGeneratorRegistry::Get

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.h, строка 14 · prototype

```
FTextGeneratorRegistry & FTextGeneratorRegistry::Get()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196082)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1196087"></a>

## FTextGeneratorRegistry::FindRegisteredTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.h, строка 21 · prototype

```
FText::FCreateTextGeneratorDelegate FTextGeneratorRegistry::FindRegisteredTextGenerator(FName TypeID) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196083)

Комментарий исходника

```
Returns the text generator factory function registered under the specified name, if any.

@param TypeID the name under which to look up the factory function
```

<a id="sym-1196088"></a>

## FTextGeneratorRegistry::RegisterTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.h, строка 29 · prototype

```
void FTextGeneratorRegistry::RegisterTextGenerator(FName TypeID,FText::FCreateTextGeneratorDelegate FactoryFunction)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196084)

Комментарий исходника

```
Registers a factory function to be used with serialization of text generators within FText.

@param TypeID the name under which to register the factory function. Must match ITextGenerator::GetTypeID().
@param FactoryFunction the factory function to create the generator instance
```

<a id="sym-1196089"></a>

## FTextGeneratorRegistry::UnregisterTextGenerator

Source/Runtime/Core/Private/Internationalization/TextGeneratorRegistry.h, строка 38 · prototype

```
void FTextGeneratorRegistry::UnregisterTextGenerator(FName TypeID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196085)

Комментарий исходника

```
Unregisters a factory function to be used with serialization of text generators within FText.

@param TypeID the name to remove from registration

@see RegisterTextGenerator
```

<a id="sym-1196090"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextHistory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1196091"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogTextHistory)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1196092"></a>

## TextStringificationUtil::PeekMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 31 · function

```
bool TextStringificationUtil::PeekMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

AST · строки 31–34

```
33 Возвращает FCString::Strncmp(Buffer, InMarker, InMarkerLen) == 0
```

<a id="sym-1196093"></a>

## TextStringificationUtil::PeekInsensitiveMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 36 · function

```
bool TextStringificationUtil::PeekInsensitiveMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

AST · строки 36–39

```
38 Возвращает FCString::Strnicmp(Buffer, InMarker, InMarkerLen) == 0
```

<a id="sym-1196094"></a>

## TextStringificationUtil::SkipMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 41 · function

```
const TCHAR * TextStringificationUtil::SkipMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

AST · строки 41–50

```
43 Если (!PeekMarker(Buffer, InMarker, InMarkerLen))
45   Возвращает nullptr
48 Обновляет Buffer операцией += с InMarkerLen
49 Возвращает Buffer
```

<a id="sym-1196095"></a>

## TextStringificationUtil::SkipInsensitiveMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 52 · function

```
const TCHAR * TextStringificationUtil::SkipInsensitiveMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

AST · строки 52–61

```
54 Если (!PeekInsensitiveMarker(Buffer, InMarker, InMarkerLen))
56   Возвращает nullptr
59 Обновляет Buffer операцией += с InMarkerLen
60 Возвращает Buffer
```

<a id="sym-1196096"></a>

## TextStringificationUtil::SkipWhitespace

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 63 · function

```
const TCHAR * TextStringificationUtil::SkipWhitespace(const TCHAR * Buffer)
```

AST · строки 63–71

```
65 Цикл с условием — while (*Buffer && (*Buffer == TCHAR(' ') || *Buffer == TCHAR('\t')) && *Buffer != TCHAR('\n') && *Buffer != TCHAR('\r'))
67   Операция — ++Buffer
70 Возвращает Buffer
```

<a id="sym-1196097"></a>

## TextStringificationUtil::SkipWhitespaceToCharacter

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 73 · function

```
const TCHAR * TextStringificationUtil::SkipWhitespaceToCharacter(const TCHAR * Buffer,const TCHAR InChar)
```

AST · строки 73–83

```
75 Записывает в Buffer значение SkipWhitespace(Buffer)
77 Если (Buffer && *Buffer != InChar)
79   Возвращает nullptr
82 Возвращает Buffer
```

<a id="sym-1196098"></a>

## TextStringificationUtil::SkipWhitespaceAndCharacter

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 85 · function

```
const TCHAR * TextStringificationUtil::SkipWhitespaceAndCharacter(const TCHAR * Buffer,const TCHAR InChar)
```

AST · строки 85–95

```
87 Записывает в Buffer значение SkipWhitespaceToCharacter(Buffer, InChar)
89 Если (Buffer)
91   Операция — ++Buffer
94 Возвращает Buffer
```

<a id="sym-1196099"></a>

## TextStringificationUtil::ReadNumberFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 97 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFromBuffer(const TCHAR * Buffer,FFormatArgumentValue & OutValue)
```

AST · строки 97–150

```
99 Объявляет — static const TCHAR* ValidNumericChars = TEXT("+-0123456789.ful");
100 Объявляет — static const TCHAR* SuffixNumericChars = TEXT("ful");
102 Объявляет — FString NumericString;
103 Цикл с условием — while (*Buffer && FCString::Strchr(ValidNumericChars, *Buffer))
105   Обновляет NumericString операцией += с *Buffer++
108 Объявляет — FString SuffixString;
109 Цикл с условием — while (NumericString.Len() > 0 && FCString::Strchr(SuffixNumericChars, NumericString[NumericString.Len() - 1]))
111   Обновляет SuffixString операцией += с NumericString[NumericString.Len() - 1]
112   Вызывает NumericString.RemoveAt(NumericString.Len() - 1, EAllowShrinking::No)
115 Если (!NumericString.IsNumeric())
117   Возвращает nullptr
120 Если (FCString::Strchr(*SuffixString, TEXT('f')))
123   Объявляет — float LocalFloat = 0.0f;
124   Вызывает LexFromString(LocalFloat, *NumericString)
125   Записывает в OutValue значение FFormatArgumentValue(LocalFloat)
127 Иначе
127   Если (FCString::Strchr(*SuffixString, TEXT('u')))
130     Объявляет — uint64 LocalUInt = 0;
131     Вызывает LexFromString(LocalUInt, *NumericString)
132     Записывает в OutValue значение FFormatArgumentValue(LocalUInt)
134   Иначе
134     Если (FCString::Strchr(*NumericString, TEXT('.')))
137       Объявляет — double LocalDouble = 0.0;
138       Вызывает LexFromString(LocalDouble, *NumericString)
139       Записывает в OutValue значение FFormatArgumentValue(LocalDouble)
141     Иначе
144       Объявляет — int64 LocalInt = 0;
145       Вызывает LexFromString(LocalInt, *NumericString)
146       Записывает в OutValue значение FFormatArgumentValue(LocalInt)
149 Возвращает Buffer
```

<a id="sym-1196100"></a>

## TextStringificationUtil::ReadAlnumFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 152 · function

```
const TCHAR * TextStringificationUtil::ReadAlnumFromBuffer(const TCHAR * Buffer,FString & OutValue)
```

AST · строки 152–166

```
154 Вызывает OutValue.Reset()
155 Цикл с условием — while (*Buffer && (FChar::IsAlnum(*Buffer) || *Buffer == TEXT('_')))
157   Обновляет OutValue операцией += с *Buffer++
160 Если (OutValue.IsEmpty())
162   Возвращает nullptr
165 Возвращает Buffer
```

<a id="sym-1196101"></a>

## TextStringificationUtil::ReadQuotedStringFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 168 · function

```
const TCHAR * TextStringificationUtil::ReadQuotedStringFromBuffer(const TCHAR * Buffer,FString & OutStr)
```

AST · строки 168–199

```
171 Объявляет — const bool bIsMacroWrapped = TEXT_STRINGIFICATION_PEEK_MARKER(TextMarker);
172 Если (bIsMacroWrapped)
175   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextMarker)
178   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
183 Объявляет — int32 CharsRead = 0;
184 Если (!FParse::QuotedString(Buffer, OutStr, &CharsRead))
186   Возвращает nullptr
188 Обновляет Buffer операцией += с CharsRead
192 Если (bIsMacroWrapped)
195   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
198 Возвращает Buffer
```

<a id="sym-1196102"></a>

## TextStringificationUtil::WriteNumberFormattingOptionToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 202 · function

```
void TextStringificationUtil::WriteNumberFormattingOptionToBuffer(FString & Buffer,const TCHAR * OptionFunctionName,const T & OptionValue,const T & DefaultOptionValue,TFunctionRef<void (FString &,const T &)> WriteOptionValue)
```

AST · строки 202–215

```
204 Если (OptionValue != DefaultOptionValue)
206   Если (!Buffer.IsEmpty())
208     Обновляет Buffer операцией += с TEXT('.')
210   Обновляет Buffer операцией += с OptionFunctionName
211   Обновляет Buffer операцией += с TEXT('(')
212   Вызывает WriteOptionValue(Buffer, OptionValue)
213   Обновляет Buffer операцией += с TEXT(')')
```

<a id="sym-1196103"></a>

## TextStringificationUtil::WriteNumberFormattingOptionsToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 217 · function

```
void TextStringificationUtil::WriteNumberFormattingOptionsToBuffer(FString & Buffer,const FNumberFormattingOptions & Options)
```

AST · строки 217–245

```
219 Объявляет — auto WriteBoolOption = [](FString& OutValueBuffer, const bool& InValue) { OutValueBuffer += LexToString(InValue); };
224 Объявляет — auto WriteIntOption = [](FString& OutValueBuffer, const int32& InValue) { OutValueBuffer += LexToString(InValue); };
229 Объявляет — auto WriteRoundingModeOption = [](FString& OutValueBuffer, const ERoundingMode& InValue) { WriteScopedEnumToBuffer(OutValueBuffer, TEXT("ERoundingMode::"), InValue); };
234 Объявляет — static const FNumberFormattingOptions DefaultOptions;
236 Операция — #define WRITE_CUSTOM_OPTION(Option, WriteOptionValue) WriteNumberFormattingOptionToBuffer<decltype(Options.Option)>(Buffer, TEXT("Set"#Option), Options.Option, DefaultOptions.Option, WriteOptionValue)
237 Вызывает WRITE_CUSTOM_OPTION(AlwaysSign, WriteBoolOption)
238 Вызывает WRITE_CUSTOM_OPTION(UseGrouping, WriteBoolOption)
239 Вызывает WRITE_CUSTOM_OPTION(RoundingMode, WriteRoundingModeOption)
240 Вызывает WRITE_CUSTOM_OPTION(MinimumIntegralDigits, WriteIntOption)
241 Вызывает WRITE_CUSTOM_OPTION(MaximumIntegralDigits, WriteIntOption)
242 Вызывает WRITE_CUSTOM_OPTION(MinimumFractionalDigits, WriteIntOption)
243 Вызывает WRITE_CUSTOM_OPTION(MaximumFractionalDigits, WriteIntOption)
244 Операция — #undef WRITE_CUSTOM_OPTION
```

<a id="sym-1196104"></a>

## TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70102

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 220 · function

```
TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70102(FString& OutValueBuffer, const bool& InValue)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — []
221 Обновляет OutValueBuffer операцией += с LexToString(InValue)
```

<a id="sym-1196105"></a>

## TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70202

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 225 · function

```
TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70202(FString& OutValueBuffer, const int32& InValue)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — []
226 Обновляет OutValueBuffer операцией += с LexToString(InValue)
```

<a id="sym-1196106"></a>

## TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70302

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 230 · function

```
TextStringificationUtil::WriteNumberFormattingOptionsToBuffer::__anon3ca35ca70302(FString& OutValueBuffer, const ERoundingMode& InValue)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Вызывает WriteScopedEnumToBuffer(OutValueBuffer, TEXT("ERoundingMode::"), InValue)
```

<a id="sym-1196107"></a>

## TextStringificationUtil::ReadNumberFormattingOptionFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 248 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFormattingOptionFromBuffer(const TCHAR * Buffer,const FString & OptionFunctionName,T & OutOptionValue,TFunctionRef<const TCHAR * (const TCHAR *,T &)> ReadOptionValue)
```

AST · строки 248–267

```
250 Если (PeekMarker(Buffer, *OptionFunctionName, OptionFunctionName.Len()))
253   Обновляет Buffer операцией += с OptionFunctionName.Len()
256   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
259   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
260   Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ReadOptionValue, OutOptionValue)
263   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
266 Возвращает Buffer
```

<a id="sym-1196108"></a>

## TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 269 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer(const TCHAR * Buffer,FNumberFormattingOptions & OutOptions)
```

AST · строки 269–349

```
271 Объявляет — auto ReadBoolOption = [](const TCHAR* InValueBuffer, bool& OutValue) -> const TCHAR* { #define READ_BOOL_OPTION(Value) \ { \ static const FString ValueString = TEXT(#Value); \ if (FCString::Strnicmp(InValueBuffer, *ValueString, ValueString.Len()) == 0) \ { \ OutValue = Value; \ InValueBuffer += ValueString.Len(); \ return InValueBuffer; \ } \ } READ_BOOL_OPTION(true); READ_BOOL_OPTION(false); #undef READ_BOOL_OPTION return nullptr; };
290 Объявляет — auto ReadNumericOption = [](const TCHAR* InValueBuffer, int32& OutValue) -> const TCHAR* { FFormatArgumentValue ReadValue; InValueBuffer = ReadNumberFromBuffer(InValueBuffer, ReadValue); if (!InValueBuffer) { return nullptr; } switch (ReadValue.GetType()) { case EFormatArgumentType::Int: OutValue = (int32)ReadValue.GetIntValue(); break; case EFormatArgumentType::UInt: OutValue = (int32)ReadValue.GetUIntValue(); break; case EFormatArgumentType::Float: OutValue = (int32)ReadValue.GetFloatValue(); break; case EFormatArgumentType::Double: OutValue = (int32)ReadValue.GetDoubleValue(); break; default: return nullptr; } return InValueBuffer; };
320 Объявляет — auto ReadRoundingModeOption = [](const TCHAR* InValueBuffer, ERoundingMode& OutValue) -> const TCHAR* { static const FString RoundingModeMarker = "ERoundingMode::"; return ReadScopedEnumFromBuffer(InValueBuffer, RoundingModeMarker, OutValue); };
326 Объявляет — bool bDidReadOption = true;
327 Цикл с условием — while (bDidReadOption)
329   Записывает в bDidReadOption значение false
330   Операция — #define READ_CUSTOM_OPTION(Option, ReadOptionValue) \ { \ static const FString OptionMarker = TEXT("Set"#Option); \ if (*Buffer == TEXT('.')) { ++Buffer; } \ const TCHAR* const ValueStart = Buffer; \ TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ReadNumberFormattingOptionFromBuffer<decltype(OutOptions.Option)>, OptionMarker, OutOptions.Option, ReadOptionValue); \ if (Buffer != ValueStart) { bDidReadOption = true; } \ }
338   Вызывает READ_CUSTOM_OPTION(AlwaysSign, ReadBoolOption)
339   Вызывает READ_CUSTOM_OPTION(UseGrouping, ReadBoolOption)
340   Вызывает READ_CUSTOM_OPTION(RoundingMode, ReadRoundingModeOption)
341   Вызывает READ_CUSTOM_OPTION(MinimumIntegralDigits, ReadNumericOption)
342   Вызывает READ_CUSTOM_OPTION(MaximumIntegralDigits, ReadNumericOption)
343   Вызывает READ_CUSTOM_OPTION(MinimumFractionalDigits, ReadNumericOption)
344   Вызывает READ_CUSTOM_OPTION(MaximumFractionalDigits, ReadNumericOption)
345   Операция — #undef READ_CUSTOM_OPTION
348 Возвращает Buffer
```

<a id="sym-1196109"></a>

## TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70402

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 272 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70402(const TCHAR* InValueBuffer, bool& OutValue)
```

Лямбда AST · строки 272–288

```
271 Захват лямбды — []
273 Операция — #define READ_BOOL_OPTION(Value) \ { \ static const FString ValueString = TEXT(#Value); \ if (FCString::Strnicmp(InValueBuffer, *ValueString, ValueString.Len()) == 0) \ { \ OutValue = Value; \ InValueBuffer += ValueString.Len(); \ return InValueBuffer; \ } \ }
283 Вызывает READ_BOOL_OPTION(true)
284 Вызывает READ_BOOL_OPTION(false)
285 Операция — #undef READ_BOOL_OPTION
287 Возвращает nullptr
```

<a id="sym-1196110"></a>

## TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70502

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 291 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70502(const TCHAR* InValueBuffer, int32& OutValue)
```

Лямбда AST · строки 291–318

```
290 Захват лямбды — []
292 Объявляет — FFormatArgumentValue ReadValue;
293 Записывает в InValueBuffer значение ReadNumberFromBuffer(InValueBuffer, ReadValue)
294 Если (!InValueBuffer)
296   Возвращает nullptr
299 Выбор ветви — switch (ReadValue.GetType())
301   Ветка EFormatArgumentType::Int
302     Записывает в OutValue значение (int32)ReadValue.GetIntValue()
303     Выходит из ближайшего цикла или switch — break;
304   Ветка EFormatArgumentType::UInt
305     Записывает в OutValue значение (int32)ReadValue.GetUIntValue()
306     Выходит из ближайшего цикла или switch — break;
307   Ветка EFormatArgumentType::Float
308     Записывает в OutValue значение (int32)ReadValue.GetFloatValue()
309     Выходит из ближайшего цикла или switch — break;
310   Ветка EFormatArgumentType::Double
311     Записывает в OutValue значение (int32)ReadValue.GetDoubleValue()
312     Выходит из ближайшего цикла или switch — break;
313   Ветка default
314     Возвращает nullptr
317 Возвращает InValueBuffer
```

<a id="sym-1196111"></a>

## TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70602

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 321 · function

```
const TCHAR * TextStringificationUtil::ReadNumberFormattingOptionsFromBuffer::__anon3ca35ca70602(const TCHAR* InValueBuffer, ERoundingMode& OutValue)
```

Лямбда AST · строки 321–324

```
320 Захват лямбды — []
322 Объявляет — static const FString RoundingModeMarker = "ERoundingMode::";
323 Возвращает ReadScopedEnumFromBuffer(InValueBuffer, RoundingModeMarker, OutValue)
```

<a id="sym-1196112"></a>

## TextStringificationUtil::WriteNumberOrPercentToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 351 · function

```
void TextStringificationUtil::WriteNumberOrPercentToBuffer(FString & Buffer,const TCHAR * TokenMarker,const FFormatArgumentValue & SourceValue,const TOptional<FNumberFormattingOptions> & FormatOptions,FCulturePtr TargetCulture,const bool bStripPackageNamespace)
```

AST · строки 351–392

```
353 Объявляет — FString Suffix;
354 Объявляет — FString CustomOptions;
355 Если (FormatOptions.IsSet())
357   Если (FormatOptions->IsIdentical(FNumberFormattingOptions::DefaultWithGrouping()))
359     Записывает в Suffix значение GroupedSuffix
361   Иначе
361     Если (FormatOptions->IsIdentical(FNumberFormattingOptions::DefaultNoGrouping()))
363       Записывает в Suffix значение UngroupedSuffix
365     Иначе
367       Вызывает WriteNumberFormattingOptionsToBuffer(CustomOptions, FormatOptions.GetValue())
368       Если (!CustomOptions.IsEmpty())
370         Записывает в Suffix значение CustomSuffix
377 Обновляет Buffer операцией += с TokenMarker
378 Обновляет Buffer операцией += с Suffix
379 Обновляет Buffer операцией += с TEXT("(")
380 Вызывает SourceValue.ToExportedString(Buffer, bStripPackageNamespace)
381 Если (Suffix == CustomSuffix)
383   Обновляет Buffer операцией += с TEXT(", ")
384   Обновляет Buffer операцией += с CustomOptions
386 Обновляет Buffer операцией += с TEXT(", \"")
387 Если (TargetCulture)
389   Обновляет Buffer операцией += с TargetCulture->GetName().ReplaceCharWithEscapedChar()
391 Обновляет Buffer операцией += с TEXT("\")")
```

<a id="sym-1196113"></a>

## TextStringificationUtil::ReadNumberOrPercentFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 394 · function

```
const TCHAR * TextStringificationUtil::ReadNumberOrPercentFromBuffer(const TCHAR * Buffer,const FString & TokenMarker,FFormatArgumentValue & OutSourceValue,TOptional<FNumberFormattingOptions> & OutFormatOptions,FCulturePtr & OutTargetCulture)
```

AST · строки 394–457

```
396 Если (PeekMarker(Buffer, *TokenMarker, TokenMarker.Len()))
400   Обновляет Buffer операцией += с TokenMarker.Len()
402   Объявляет — const bool bIsCustom = TEXT_STRINGIFICATION_PEEK_MARKER(CustomSuffix);
403   Если (bIsCustom)
405     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(CustomSuffix)
407   Иначе
407     Если (TEXT_STRINGIFICATION_PEEK_MARKER(GroupedSuffix))
409       Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(GroupedSuffix)
410       Записывает в OutFormatOptions значение FNumberFormattingOptions::DefaultWithGrouping()
412     Иначе
412       Если (TEXT_STRINGIFICATION_PEEK_MARKER(UngroupedSuffix))
414         Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(UngroupedSuffix)
415         Записывает в OutFormatOptions значение FNumberFormattingOptions::DefaultNoGrouping()
417       Иначе
419         Вызывает OutFormatOptions.Reset()
423   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
426   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
427   Вызывает TEXT_STRINGIFICATION_READ_NUMBER(OutSourceValue)
429   Если (bIsCustom)
432     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
435     Объявляет — FNumberFormattingOptions LocalFormatOptions;
436     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
437     Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ReadNumberFormattingOptionsFromBuffer, LocalFormatOptions)
438     Записывает в OutFormatOptions значение MoveTemp(LocalFormatOptions)
442   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
445   Объявляет — FString CultureNameString;
446   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
447   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(CultureNameString)
448   Записывает в OutTargetCulture значение (CultureNameString.IsEmpty()) ? nullptr : FInternationalization::Get().GetCulture(CultureNameString)
451   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
453   Возвращает Buffer
456 Возвращает nullptr
```

<a id="sym-1196114"></a>

## TextStringificationUtil::WriteDateTimeToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 459 · function

```
void TextStringificationUtil::WriteDateTimeToBuffer(FString & Buffer,const TCHAR * TokenMarker,const FDateTime & DateTime,const EDateTimeStyle::Type * DateStylePtr,const EDateTimeStyle::Type * TimeStylePtr,const FString * CustomPattern,const FString & TimeZone,FCulturePtr TargetCulture,const bool bStripPackageNamespace)
```

AST · строки 459–522

```
461 Объявляет — auto WriteDateTimeStyle = [](FString& OutValueBuffer, const EDateTimeStyle::Type& InValue) { WriteScopedEnumToBuffer(OutValueBuffer, TEXT("EDateTimeStyle::"), InValue); };
466 Объявляет — const bool bIsCustom = DateStylePtr && *DateStylePtr == EDateTimeStyle::Custom;
467 Объявляет — const bool bIsInvariantTz = TimeZone == FText::GetInvariantTimeZone();
469 Объявляет — FString Suffix;
470 Если (bIsCustom)
472   Обновляет Suffix операцией += с CustomSuffix
474 Если (bIsInvariantTz)
476   Обновляет Suffix операцией += с LocalSuffix
478 Иначе
480   Обновляет Suffix операцией += с UtcSuffix
487 Обновляет Buffer операцией += с TokenMarker
488 Обновляет Buffer операцией += с Suffix
489 Обновляет Buffer операцией += с TEXT("(")
490 Вызывает FFormatArgumentValue(DateTime.ToUnixTimestamp()).ToExportedString(Buffer, bStripPackageNamespace)
491 Если (bIsCustom)
493   Обновляет Buffer операцией += с TEXT(", \"")
494   Обновляет Buffer операцией += с CustomPattern ? CustomPattern->ReplaceCharWithEscapedChar() : FString()
495   Обновляет Buffer операцией += с TEXT("\"")
497 Иначе
499   Если (DateStylePtr)
501     Обновляет Buffer операцией += с TEXT(", ")
502     Вызывает WriteDateTimeStyle(Buffer, *DateStylePtr)
504   Если (TimeStylePtr)
506     Обновляет Buffer операцией += с TEXT(", ")
507     Вызывает WriteDateTimeStyle(Buffer, *TimeStylePtr)
510 Если (!bIsInvariantTz)
512   Обновляет Buffer операцией += с TEXT(", \"")
513   Обновляет Buffer операцией += с TimeZone.ReplaceCharWithEscapedChar()
514   Обновляет Buffer операцией += с TEXT("\"")
516 Обновляет Buffer операцией += с TEXT(", \"")
517 Если (TargetCulture)
519   Обновляет Buffer операцией += с TargetCulture->GetName().ReplaceCharWithEscapedChar()
521 Обновляет Buffer операцией += с TEXT("\")")
```

<a id="sym-1196115"></a>

## TextStringificationUtil::WriteDateTimeToBuffer::__anon3ca35ca70702

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 462 · function

```
TextStringificationUtil::WriteDateTimeToBuffer::__anon3ca35ca70702(FString& OutValueBuffer, const EDateTimeStyle::Type& InValue)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — []
463 Вызывает WriteScopedEnumToBuffer(OutValueBuffer, TEXT("EDateTimeStyle::"), InValue)
```

<a id="sym-1196116"></a>

## TextStringificationUtil::ReadDateTimeFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 524 · function

```
const TCHAR * TextStringificationUtil::ReadDateTimeFromBuffer(const TCHAR * Buffer,const FString & TokenMarker,FDateTime & OutDateTime,EDateTimeStyle::Type * OutDateStylePtr,EDateTimeStyle::Type * OutTimeStylePtr,FString * OutCustomPattern,FString & OutTimeZone,FCulturePtr & OutTargetCulture)
```

AST · строки 524–656

```
526 Объявляет — auto ReadDateTimeStyle = [](const TCHAR* InValueBuffer, EDateTimeStyle::Type& OutValue) -> const TCHAR* { static const FString DateTimeStyleMarker = "EDateTimeStyle::"; return ReadScopedEnumFromBuffer(InValueBuffer, DateTimeStyleMarker, OutValue); };
532 Если (PeekMarker(Buffer, *TokenMarker, TokenMarker.Len()))
538   Обновляет Buffer операцией += с TokenMarker.Len()
540   Объявляет — const bool bIsCustom = TEXT_STRINGIFICATION_PEEK_MARKER(CustomSuffix);
541   Если (bIsCustom)
543     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(CustomSuffix)
546   Если (TEXT_STRINGIFICATION_PEEK_MARKER(LocalSuffix))
548     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(LocalSuffix)
549     Записывает в OutTimeZone значение FText::GetInvariantTimeZone()
551   Иначе
551     Если (TEXT_STRINGIFICATION_PEEK_MARKER(UtcSuffix))
553       Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(UtcSuffix)
554       Вызывает OutTimeZone.Reset()
556     Иначе
558       Возвращает nullptr
562   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
565   Объявляет — FFormatArgumentValue UnixTimestampValue;
566   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
567   Вызывает TEXT_STRINGIFICATION_READ_NUMBER(UnixTimestampValue)
569   Выбор ветви — switch (UnixTimestampValue.GetType())
571     Ветка EFormatArgumentType::Int
572       Записывает в OutDateTime значение FDateTime::FromUnixTimestamp(UnixTimestampValue.GetIntValue())
573       Выходит из ближайшего цикла или switch — break;
574     Ветка EFormatArgumentType::UInt
575       Записывает в OutDateTime значение FDateTime::FromUnixTimestamp(UnixTimestampValue.GetUIntValue())
576       Выходит из ближайшего цикла или switch — break;
577     Ветка EFormatArgumentType::Float
578       Записывает в OutDateTime значение FDateTime::FromUnixTimestamp((int64)UnixTimestampValue.GetFloatValue())
579       Выходит из ближайшего цикла или switch — break;
580     Ветка EFormatArgumentType::Double
581       Записывает в OutDateTime значение FDateTime::FromUnixTimestamp((int64)UnixTimestampValue.GetDoubleValue())
582       Выходит из ближайшего цикла или switch — break;
583     Ветка default
584       Возвращает nullptr
587   Если (bIsCustom)
589     Если (OutDateStylePtr)
591       Записывает в *OutDateStylePtr значение EDateTimeStyle::Custom
593     Если (OutTimeStylePtr)
595       Записывает в *OutTimeStylePtr значение EDateTimeStyle::Custom
599     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
602     Объявляет — FString CustomPatternTempString;
603     Объявляет — FString& CustomPatternStringRef = OutCustomPattern ? *OutCustomPattern : CustomPatternTempString;
604     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
605     Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(CustomPatternStringRef)
607   Иначе
609     Если (OutDateStylePtr)
612       Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
615       Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
616       Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ReadDateTimeStyle, *OutDateStylePtr)
619     Если (OutTimeStylePtr)
622       Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
625       Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
626       Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ReadDateTimeStyle, *OutTimeStylePtr)
630   Если (OutTimeZone.IsEmpty())
633     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
636     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
637     Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(OutTimeZone)
641   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
644   Объявляет — FString CultureNameString;
645   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
646   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(CultureNameString)
647   Записывает в OutTargetCulture значение (CultureNameString.IsEmpty()) ? nullptr : FInternationalization::Get().GetCulture(CultureNameString)
650   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
652   Возвращает Buffer
655 Возвращает nullptr
```

<a id="sym-1196117"></a>

## TextStringificationUtil::ReadDateTimeFromBuffer::__anon3ca35ca70802

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 527 · function

```
const TCHAR * TextStringificationUtil::ReadDateTimeFromBuffer::__anon3ca35ca70802(const TCHAR* InValueBuffer, EDateTimeStyle::Type& OutValue)
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — []
528 Объявляет — static const FString DateTimeStyleMarker = "EDateTimeStyle::";
529 Возвращает ReadScopedEnumFromBuffer(InValueBuffer, DateTimeStyleMarker, OutValue)
```

<a id="sym-1196118"></a>

## TextStringificationUtil::WriteTextFormatToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 659 · function

```
void TextStringificationUtil::WriteTextFormatToBuffer(FString & Buffer,const FString & TokenMarker,const FTextFormat & SourceFmt,const bool bStripPackageNamespace,TFunctionRef<void (FTextFormatArgumentEnumeratorCallback)> ArgumentEnumerator)
```

AST · строки 659–678

```
662 Обновляет Buffer операцией += с TokenMarker
663 Обновляет Buffer операцией += с TEXT("(")
664 Вызывает FTextStringHelper::WriteToBuffer(Buffer, SourceFmt.GetSourceText(), /*bRequireQuotes*/true, bStripPackageNamespace)
665 Вызывает ArgumentEnumerator([&Buffer, bStripPackageNamespace](const FString* InKey, const FFormatArgumentValue& InValue) { if (InKey) { Buffer += TEXT(", \""); Buffer += *InKey; Buffer += TEXT("\""); } Buffer += TEXT(", "); InValue.ToExportedString(Buffer, bStripPackageNamespace); })
677 Обновляет Buffer операцией += с TEXT(")")
```

<a id="sym-1196119"></a>

## TextStringificationUtil::WriteTextFormatToBuffer::__anon3ca35ca70902

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 666 · function

```
TextStringificationUtil::WriteTextFormatToBuffer::__anon3ca35ca70902(const FString* InKey, const FFormatArgumentValue& InValue)
```

Лямбда AST · строки 666–676

```
665 Захват лямбды — [&Buffer, bStripPackageNamespace]
667 Если (InKey)
669   Обновляет Buffer операцией += с TEXT(", \"")
670   Обновляет Buffer операцией += с *InKey
671   Обновляет Buffer операцией += с TEXT("\"")
674 Обновляет Buffer операцией += с TEXT(", ")
675 Вызывает InValue.ToExportedString(Buffer, bStripPackageNamespace)
```

<a id="sym-1196120"></a>

## FTextHistory::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 686 · function

```
const FString & FTextHistory::GetDevNotes() const
```

Границы Ctags · строки 686–690

```
688 Объявляет — static const FString EmptyNotes = TEXT("");
689 Возвращает EmptyNotes
```

<a id="sym-1196121"></a>

## FTextHistory::GetGlobalHistoryRevision

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 693 · function

```
uint16 FTextHistory::GetGlobalHistoryRevision() const
```

AST · строки 693–697

```
695 Объявляет — UE::TScopeLock _(Mutex);
696 Возвращает GlobalRevision
```

<a id="sym-1196122"></a>

## FTextHistory::GetLocalHistoryRevision

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 699 · function

```
uint16 FTextHistory::GetLocalHistoryRevision() const
```

AST · строки 699–703

```
701 Объявляет — UE::TScopeLock _(Mutex);
702 Возвращает LocalRevision
```

<a id="sym-1196123"></a>

## FTextHistory::UpdateDisplayStringIfOutOfDate

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 705 · function

```
void FTextHistory::UpdateDisplayStringIfOutOfDate()
```

AST · строки 705–724

```
707 Если (CanUpdateDisplayString())
709   Объявляет — uint16 CurrentGlobalRevision = 0;
710   Объявляет — uint16 CurrentLocalRevision = 0;
711   Вызывает FTextLocalizationManager::Get().GetTextRevisions(GetTextId(), CurrentGlobalRevision, CurrentLocalRevision)
714   Объявляет — UE::TScopeLock _(Mutex);
716   Если (GlobalRevision != CurrentGlobalRevision || LocalRevision != CurrentLocalRevision)
718     Записывает в GlobalRevision значение CurrentGlobalRevision
719     Записывает в LocalRevision значение CurrentLocalRevision
721     Вызывает UpdateDisplayString()
```

<a id="sym-1196124"></a>

## FTextHistory::MarkDisplayStringOutOfDate

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 726 · function

```
void FTextHistory::MarkDisplayStringOutOfDate()
```

AST · строки 726–733

```
729 Объявляет — UE::TScopeLock _(Mutex);
731 Записывает в GlobalRevision значение 0
732 Записывает в LocalRevision значение 0
```

<a id="sym-1196125"></a>

## FTextHistory::MarkDisplayStringUpToDate

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 735 · function

```
void FTextHistory::MarkDisplayStringUpToDate()
```

AST · строки 735–751

```
737 Объявляет — const bool bCanUpdate = CanUpdateDisplayString();
740 Объявляет — UE::TScopeLock _(Mutex);
742 Если (bCanUpdate)
744   Вызывает FTextLocalizationManager::Get().GetTextRevisions(GetTextId(), GlobalRevision, LocalRevision)
746 Иначе
748   Записывает в GlobalRevision значение 0
749   Записывает в LocalRevision значение 0
```

<a id="sym-1196126"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 756 · function

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString)
```

AST · строки 756–760

```
757 Инициализирует — : TextId(InTextId) , SourceString(MoveTemp(InSourceString))
759 Пустое тело функции.
```

<a id="sym-1196127"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 762 · function

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString,FTextConstDisplayStringPtr && InLocalizedString)
```

AST · строки 762–768

```
763 Инициализирует — : TextId(InTextId) , SourceString(MoveTemp(InSourceString)) , LocalizedString(MoveTemp(InLocalizedString))
767 Вызывает MarkDisplayStringUpToDate()
```

<a id="sym-1196128"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 771 · function

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString,FString && InDevNotes)
```

AST · строки 771–776

```
772 Инициализирует — : TextId(InTextId) , SourceString(MoveTemp(InSourceString)) , DevNotes(MoveTemp(InDevNotes))
775 Пустое тело функции.
```

<a id="sym-1196129"></a>

## FTextHistory_Base::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 779 · function

```
FTextId FTextHistory_Base::GetTextId() const
```

AST · строки 779–782

```
781 Возвращает TextId
```

<a id="sym-1196130"></a>

## FTextHistory_Base::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 784 · function

```
FTextConstDisplayStringPtr FTextHistory_Base::GetLocalizedString() const
```

AST · строки 784–787

```
786 Возвращает LocalizedString
```

<a id="sym-1196131"></a>

## FTextHistory_Base::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 789 · function

```
const FString & FTextHistory_Base::GetSourceString() const
```

Границы Ctags · строки 789–792

```
791 Возвращает SourceString
```

<a id="sym-1196132"></a>

## FTextHistory_Base::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 794 · function

```
const FString & FTextHistory_Base::GetDisplayString() const
```

Границы Ctags · строки 794–797

```
796 Возвращает LocalizedString ? *LocalizedString : SourceString
```

<a id="sym-1196133"></a>

## FTextHistory_Base::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 799 · function

```
FString FTextHistory_Base::BuildInvariantDisplayString() const
```

AST · строки 799–802

```
801 Возвращает SourceString
```

<a id="sym-1196134"></a>

## FTextHistory_Base::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 804 · function

```
bool FTextHistory_Base::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 804–808

```
806 Объявляет — const FTextHistory_Base& CastOther = static_cast<const FTextHistory_Base&>(Other);
807 Возвращает false
```

<a id="sym-1196135"></a>

## FTextHistory_Base::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 810 · function

```
void FTextHistory_Base::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 810–938

```
812 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
814 Если (BaseArchive.IsLoading())
816   Объявляет — FTextKey Namespace;
817   Вызывает Namespace.SerializeAsString(Record.EnterField(TEXT("Namespace")))
819   Объявляет — FTextKey Key;
820   Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
822   Операция — Record << SA_VALUE(TEXT("SourceString"), SourceString)
824   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
827     Если (GIsEditor && !Record.GetUnderlyingArchive().HasAnyPortFlags(PPF_DuplicateVerbatim | PPF_DuplicateForPIE))
829       Объявляет — const FString PackageNamespace = TextNamespaceUtil::GetPackageNamespace(BaseArchive);
830       Если (!PackageNamespace.IsEmpty())
832         Объявляет — const FString NamespaceStr = Namespace.ToString();
833         Объявляет — const FString FullNamespace = TextNamespaceUtil::BuildFullNamespace(NamespaceStr, PackageNamespace);
834         Если (!NamespaceStr.Equals(FullNamespace, ESearchCase::CaseSensitive))
838           Записывает в Namespace значение FullNamespace
839           Записывает в Key значение FGuid::NewGuid().ToString()
844   Ветка препроцессора — #if WITH_EDITOR
845     Если (!GIsEditor)
848       Записывает в Namespace значение TextNamespaceUtil::StripPackageNamespace(Namespace.ToString())
852   Записывает в TextId значение FTextId(Namespace, Key)
853   Вызывает LocalizedString.Reset()
854   Вызывает MarkDisplayStringOutOfDate()
856 Иначе
856   Если (BaseArchive.IsSaving())
858     Объявляет — FTextKey Namespace = TextId.GetNamespace();
859     Объявляет — FTextKey Key = TextId.GetKey();
861     Если (BaseArchive.IsCooking())
864       Записывает в Namespace значение TextNamespaceUtil::StripPackageNamespace(Namespace.ToString())
866     Иначе
868       Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
870         Если (GIsEditor && !BaseArchive.HasAnyPortFlags(PPF_DuplicateVerbatim | PPF_DuplicateForPIE))
872           Объявляет — const FString PackageNamespace = TextNamespaceUtil::GetPackageNamespace(BaseArchive);
873           Если (!PackageNamespace.IsEmpty())
875             Объявляет — const FString NamespaceStr = Namespace.ToString();
876             Объявляет — const FString FullNamespace = TextNamespaceUtil::BuildFullNamespace(NamespaceStr, PackageNamespace);
877             Если (!NamespaceStr.Equals(FullNamespace, ESearchCase::CaseSensitive))
881               Записывает в Namespace значение FullNamespace
882               Записывает в Key значение FGuid::NewGuid().ToString()
888       Ветка препроцессора — #if WITH_EDITOR
890         Если (GIsEditor && Key.IsEmpty() && (BaseArchive.IsPersistent() && !BaseArchive.HasAnyPortFlags(PPF_Duplicate)))
892           Записывает в Key значение FGuid::NewGuid().ToString()
896         Если (GIsEditor && BaseArchive.IsPersistent() && BaseArchive.GetLinker() && (TextId.GetNamespace() != Namespace || TextId.GetKey() != Key))
898           Записывает в TextId значение FTextId(Namespace, Key)
899           Вызывает LocalizedString.Reset()
900           Вызывает MarkDisplayStringOutOfDate()
906     Вызывает Namespace.SerializeAsString(Record.EnterField(TEXT("Namespace")))
909     Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
912     Операция — Record << SA_VALUE(TEXT("SourceString"), SourceString)
915 Ветка препроцессора — #if WITH_EDITORONLY_DATA || IS_PROGRAM
916   Вызывает BaseArchive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
917   Если (BaseArchive.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::AddDevNotesToFText && !BaseArchive.IsFilterEditorOnly() && !BaseArchive.IsNetArchive())
919     Если (BaseArchive.IsLoading())
921       Объявляет — FString LoadedDevNotes;
922       Операция — Record << SA_VALUE(TEXT("DevNotes"), LoadedDevNotes)
923       Ветка препроцессора — #if WITH_EDITORONLY_DATA
924         Записывает в DevNotes значение MoveTemp(LoadedDevNotes)
927     Иначе
927       Если (BaseArchive.IsSaving())
929         Ветка препроцессора — #if WITH_EDITORONLY_DATA
930           Операция — Record << SA_VALUE(TEXT("DevNotes"), DevNotes)
931           Ветка препроцессора — #else
932             Объявляет — FString EmptyDevNotes;
933             Операция — Record << SA_VALUE(TEXT("DevNotes"), EmptyDevNotes)
```

<a id="sym-1196136"></a>

## FTextHistory_Base::CanUpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 940 · function

```
bool FTextHistory_Base::CanUpdateDisplayString()
```

AST · строки 940–943

```
942 Возвращает FTextLocalizationManager::IsDisplayStringSupportEnabled() && !TextId.IsEmpty()
```

<a id="sym-1196137"></a>

## FTextHistory_Base::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 945 · function

```
void FTextHistory_Base::UpdateDisplayString()
```

AST с фрагментами · строки 945–957

```
947 Вызывает check(!TextId.IsEmpty())
950 Объявляет — FTextConstDisplayStringPtr NewLocalizedString;
951 Операция — UE_AUTORTFM_OPEN { NewLocalizedString = FTextLocalizationManager::Get().GetDisplayString(TextId.GetNamespace(), TextId.GetKey(), SourceString.IsEmpty() ? nullptr : &SourceString); }
956 Записывает в LocalizedString значение NewLocalizedString
```

<a id="sym-1196138"></a>

## FTextHistory_Base::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 960 · function

```
const FString & FTextHistory_Base::GetDevNotes() const
```

Границы Ctags · строки 960–963

```
962 Возвращает DevNotes
```

<a id="sym-1196139"></a>

## FTextHistory_Base::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 966 · function

```
bool FTextHistory_Base::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

AST · строки 966–972

```
968 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NsLocTextMarker) || TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocTextMarker) || TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NsNoteLocTextMarker) || TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NoteLocTextMarker)
```

<a id="sym-1196140"></a>

## FTextHistory_Base::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 974 · function

```
const TCHAR * FTextHistory_Base::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 974–1137

```
976 Операция — #define LOC_DEFINE_REGION
977 Объявляет — const bool bIsNsNoteLocTextMarker = TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NsNoteLocTextMarker);
978 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NsLocTextMarker) || bIsNsNoteLocTextMarker)
981   Если (bIsNsNoteLocTextMarker)
983     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::NsNoteLocTextMarker)
985   Иначе
987     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::NsLocTextMarker)
991   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
994   Объявляет — FString NamespaceString;
995   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
996   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(NamespaceString)
999   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1002   Объявляет — FString KeyString;
1003   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1004   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(KeyString)
1007   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1010   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1011   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(SourceString)
1014   Если (bIsNsNoteLocTextMarker)
1016     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1018     Объявляет — FString ReadDevNotes;
1019     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1020     Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(ReadDevNotes)
1021     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1022       Записывает в DevNotes значение MoveTemp(ReadDevNotes)
1027   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1029   Если (KeyString.IsEmpty())
1031     Записывает в KeyString значение FGuid::NewGuid().ToString()
1034   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
1035     Если (GIsEditor && PackageNamespace && *PackageNamespace)
1037       Объявляет — const FString FullNamespace = TextNamespaceUtil::BuildFullNamespace(NamespaceString, PackageNamespace);
1038       Если (!NamespaceString.Equals(FullNamespace, ESearchCase::CaseSensitive))
1042         Записывает в NamespaceString значение FullNamespace
1043         Записывает в KeyString значение FGuid::NewGuid().ToString()
1047   Если (!GIsEditor)
1050     Вызывает TextNamespaceUtil::StripPackageNamespaceInline(NamespaceString)
1052   Записывает в TextId значение FTextId(NamespaceString, KeyString)
1053   Вызывает LocalizedString.Reset()
1054   Вызывает MarkDisplayStringOutOfDate()
1056   Возвращает Buffer
1059 Объявляет — const bool bIsNoteLocTextMarker = TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::NoteLocTextMarker);
1060 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocTextMarker) || bIsNoteLocTextMarker)
1064   Если (bIsNoteLocTextMarker)
1066     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::NoteLocTextMarker)
1068   Иначе
1070     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocTextMarker)
1074   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
1077   Объявляет — FString KeyString;
1078   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1079   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(KeyString)
1082   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1085   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1086   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(SourceString)
1089   Если (bIsNoteLocTextMarker)
1091     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1093     Объявляет — FString ReadDevNotes;
1094     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1095     Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(ReadDevNotes)
1096     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1097       Записывает в DevNotes значение MoveTemp(ReadDevNotes)
1102   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1104   Если (KeyString.IsEmpty())
1106     Записывает в KeyString значение FGuid::NewGuid().ToString()
1109   Объявляет — FString NamespaceString = (TextNamespace) ? TextNamespace : FString();
1110   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
1111     Если (GIsEditor && PackageNamespace && *PackageNamespace)
1113       Объявляет — const FString FullNamespace = TextNamespaceUtil::BuildFullNamespace(NamespaceString, PackageNamespace);
1114       Если (!NamespaceString.Equals(FullNamespace, ESearchCase::CaseSensitive))
1118         Записывает в NamespaceString значение FullNamespace
1119         Записывает в KeyString значение FGuid::NewGuid().ToString()
1123   Если (!GIsEditor)
1126     Вызывает TextNamespaceUtil::StripPackageNamespaceInline(NamespaceString)
1128   Записывает в TextId значение FTextId(NamespaceString, KeyString)
1129   Вызывает LocalizedString.Reset()
1130   Вызывает MarkDisplayStringOutOfDate()
1132   Возвращает Buffer
1134 Операция — #undef LOC_DEFINE_REGION
1136 Возвращает nullptr
```

<a id="sym-1196141"></a>

## FTextHistory_Base::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1139 · function

```
bool FTextHistory_Base::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1139–1183

```
1141 Если (!TextId.IsEmpty())
1143   Объявляет — FString Namespace = TextId.GetNamespace().ToString();
1144   Объявляет — FString Key = TextId.GetKey().ToString();
1145   Если (bStripPackageNamespace)
1147     Вызывает TextNamespaceUtil::StripPackageNamespaceInline(Namespace)
1150   Операция — #define LOC_DEFINE_REGION
1151   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1152     Объявляет — const FString DevNotesToWrite = GetDevNotes().TrimStartAndEnd();
1153     Если (!DevNotesToWrite.IsEmpty())
1156       Обновляет Buffer операцией += с TEXT("NSNOTELOCTEXT(\"")
1157       Обновляет Buffer операцией += с Namespace.ReplaceCharWithEscapedChar()
1158       Обновляет Buffer операцией += с TEXT("\", \"")
1159       Обновляет Buffer операцией += с Key.ReplaceCharWithEscapedChar()
1160       Обновляет Buffer операцией += с TEXT("\", \"")
1161       Обновляет Buffer операцией += с SourceString.ReplaceCharWithEscapedChar()
1162       Обновляет Buffer операцией += с TEXT("\", \"")
1163       Обновляет Buffer операцией += с DevNotesToWrite.ReplaceCharWithEscapedChar()
1164       Обновляет Buffer операцией += с TEXT("\")")
1166       Возвращает true
1170   Обновляет Buffer операцией += с TEXT("NSLOCTEXT(\"")
1171   Обновляет Buffer операцией += с Namespace.ReplaceCharWithEscapedChar()
1172   Обновляет Buffer операцией += с TEXT("\", \"")
1173   Обновляет Buffer операцией += с Key.ReplaceCharWithEscapedChar()
1174   Обновляет Buffer операцией += с TEXT("\", \"")
1175   Обновляет Buffer операцией += с SourceString.ReplaceCharWithEscapedChar()
1176   Обновляет Buffer операцией += с TEXT("\")")
1177   Операция — #undef LOC_DEFINE_REGION
1179   Возвращает true
1182 Возвращает false
```

<a id="sym-1196142"></a>

## FTextHistory_Generated::FTextHistory_Generated

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1188 · function

```
FTextHistory_Generated::FTextHistory_Generated(FString && InDisplayString)
```

AST · строки 1188–1192

```
1189 Инициализирует — : DisplayString(MoveTemp(InDisplayString))
1191 Вызывает MarkDisplayStringUpToDate()
```

<a id="sym-1196143"></a>

## FTextHistory_Generated::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1194 · function

```
const FString & FTextHistory_Generated::GetDisplayString() const
```

Границы Ctags · строки 1194–1197

```
1196 Возвращает DisplayString
```

<a id="sym-1196144"></a>

## FTextHistory_Generated::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1199 · function

```
void FTextHistory_Generated::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1199–1207

```
1201 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1203 Если (BaseArchive.IsLoading())
1205   Вызывает MarkDisplayStringOutOfDate()
```

<a id="sym-1196145"></a>

## FTextHistory_Generated::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1209 · function

```
void FTextHistory_Generated::UpdateDisplayString()
```

AST · строки 1209–1212

```
1211 Записывает в DisplayString значение BuildLocalizedDisplayString()
```

<a id="sym-1196146"></a>

## FTextHistory_NamedFormat::FTextHistory_NamedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1217 · function

```
FTextHistory_NamedFormat::FTextHistory_NamedFormat(FString && InDisplayString,FTextFormat && InSourceFmt,FFormatNamedArguments && InArguments)
```

AST · строки 1217–1222

```
1218 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceFmt(MoveTemp(InSourceFmt)) , Arguments(MoveTemp(InArguments))
1221 Пустое тело функции.
```

<a id="sym-1196147"></a>

## FTextHistory_NamedFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1224 · function

```
bool FTextHistory_NamedFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1224–1249

```
1226 Объявляет — const FTextHistory_NamedFormat& CastOther = static_cast<const FTextHistory_NamedFormat&>(Other);
1228 Если (!SourceFmt.IdenticalTo(CastOther.SourceFmt, CompareModeFlags))
1230   Возвращает false
1233 Если (Arguments.Num() == CastOther.Arguments.Num())
1235   Объявляет — bool bMatchesAllArgs = true;
1236   Перебор — for (const auto& ArgNameDataPair : Arguments)
1238     Объявляет — const FFormatArgumentValue* OtherArgData = CastOther.Arguments.Find(ArgNameDataPair.Key);
1239     Обновляет bMatchesAllArgs операцией &= с (OtherArgData && ArgNameDataPair.Value.IdenticalTo(*OtherArgData, CompareModeFlags))
1240     Если (!bMatchesAllArgs)
1242       Выходит из ближайшего цикла или switch — break;
1245   Возвращает bMatchesAllArgs
1248 Возвращает false
```

<a id="sym-1196148"></a>

## FTextHistory_NamedFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1251 · function

```
FString FTextHistory_NamedFormat::BuildLocalizedDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1251–1254

```
1253 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, false)
```

<a id="sym-1196149"></a>

## FTextHistory_NamedFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1256 · function

```
FString FTextHistory_NamedFormat::BuildInvariantDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1256–1259

```
1258 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, true)
```

<a id="sym-1196150"></a>

## FTextHistory_NamedFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1261 · function

```
void FTextHistory_NamedFormat::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1261–1280

```
1263 Вызывает FTextHistory_Generated::Serialize(Record)
1265 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1267 Если (BaseArchive.IsSaving())
1269   Объявляет — FText FormatText = SourceFmt.GetSourceText();
1270   Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1272 Иначе
1272   Если (BaseArchive.IsLoading())
1274     Объявляет — FText FormatText;
1275     Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1276     Записывает в SourceFmt значение FTextFormat(FormatText)
1279 Операция — Record << SA_VALUE(TEXT("Arguments"), Arguments)
```

<a id="sym-1196151"></a>

## FTextHistory_NamedFormat::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1282 · function

```
bool FTextHistory_NamedFormat::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenFormatNamedMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1282–1285

```
1284 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenFormatNamedMarker)
```

<a id="sym-1196152"></a>

## FTextHistory_NamedFormat::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1287 · function

```
const TCHAR * FTextHistory_NamedFormat::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1287–1340

```
1289 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenFormatNamedMarker))
1292   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocGenFormatNamedMarker)
1295   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
1298   Объявляет — FText FormatText;
1299   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1300   Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(FTextStringHelper::ReadFromBuffer, FormatText, nullptr, nullptr, true)
1301   Записывает в SourceFmt значение FTextFormat(FormatText)
1304   Вызывает Arguments.Reset()
1305   Цикл — for (;;)
1308     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1309     Если (*Buffer != TEXT(','))
1312       Выходит из ближайшего цикла или switch — break;
1316     Операция — ++Buffer
1319     Объявляет — FString ArgumentName;
1320     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1321     Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(ArgumentName)
1324     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1327     Объявляет — FFormatArgumentValue& ArgumentValue = Arguments.Add(MoveTemp(ArgumentName));
1328     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1329     Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ArgumentValue.FromExportedString)
1333   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1335   Вызывает MarkDisplayStringOutOfDate()
1336   Возвращает Buffer
1339 Возвращает nullptr
```

<a id="sym-1196153"></a>

## FTextHistory_NamedFormat::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1342 · function

```
bool FTextHistory_NamedFormat::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1342–1352

```
1344 Вызывает TextStringificationUtil::WriteTextFormatToBuffer(Buffer, TextStringificationUtil::LocGenFormatNamedMarker, SourceFmt, bStripPackageNamespace, [this](TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback) { for (const auto& ArgumentPair : Arguments) { Callback(&ArgumentPair.Key, ArgumentPair.Value); } })
1351 Возвращает true
```

<a id="sym-1196154"></a>

## FTextHistory_NamedFormat::WriteToBuffer::__anon3ca35ca70a02

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1345 · function

```
FTextHistory_NamedFormat::WriteToBuffer::__anon3ca35ca70a02(TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback)
```

Лямбда AST · строки 1345–1350

```
1344 Захват лямбды — [this]
1346 Перебор — for (const auto& ArgumentPair : Arguments)
1348   Вызывает Callback(&ArgumentPair.Key, ArgumentPair.Value)
```

<a id="sym-1196155"></a>

## FTextHistory_NamedFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1354 · function

```
void FTextHistory_NamedFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

AST · строки 1354–1371

```
1357 Вызывает FTextInspector::GetHistoricFormatData(SourceFmt.GetSourceText(), OutHistoricFormatData)
1359 Цикл — for (auto It = Arguments.CreateConstIterator(); It; ++It)
1361   Объявляет — const FFormatArgumentValue& ArgumentValue = It.Value();
1362   Если (ArgumentValue.GetType() == EFormatArgumentType::Text)
1365     Вызывает FTextInspector::GetHistoricFormatData(ArgumentValue.GetTextValue(), OutHistoricFormatData)
1370 Вызывает OutHistoricFormatData.Emplace(InText, FTextFormat(SourceFmt), FFormatNamedArguments(Arguments))
```

<a id="sym-1196156"></a>

## FTextHistory_OrderedFormat::FTextHistory_OrderedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1376 · function

```
FTextHistory_OrderedFormat::FTextHistory_OrderedFormat(FString && InDisplayString,FTextFormat && InSourceFmt,FFormatOrderedArguments && InArguments)
```

AST · строки 1376–1381

```
1377 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceFmt(MoveTemp(InSourceFmt)) , Arguments(MoveTemp(InArguments))
1380 Пустое тело функции.
```

<a id="sym-1196157"></a>

## FTextHistory_OrderedFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1383 · function

```
bool FTextHistory_OrderedFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1383–1403

```
1385 Объявляет — const FTextHistory_OrderedFormat& CastOther = static_cast<const FTextHistory_OrderedFormat&>(Other);
1387 Если (!SourceFmt.IdenticalTo(CastOther.SourceFmt, CompareModeFlags))
1389   Возвращает false
1392 Если (Arguments.Num() == CastOther.Arguments.Num())
1394   Объявляет — bool bMatchesAllArgs = true;
1395   Цикл — for (int32 ArgIndex = 0; ArgIndex < Arguments.Num() && bMatchesAllArgs; ++ArgIndex)
1397     Обновляет bMatchesAllArgs операцией &= с Arguments[ArgIndex].IdenticalTo(CastOther.Arguments[ArgIndex], CompareModeFlags)
1399   Возвращает bMatchesAllArgs
1402 Возвращает false
```

<a id="sym-1196158"></a>

## FTextHistory_OrderedFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1405 · function

```
FString FTextHistory_OrderedFormat::BuildLocalizedDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1405–1408

```
1407 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, false)
```

<a id="sym-1196159"></a>

## FTextHistory_OrderedFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1410 · function

```
FString FTextHistory_OrderedFormat::BuildInvariantDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1410–1413

```
1412 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, true)
```

<a id="sym-1196160"></a>

## FTextHistory_OrderedFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1415 · function

```
void FTextHistory_OrderedFormat::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1415–1434

```
1417 Вызывает FTextHistory_Generated::Serialize(Record)
1419 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1421 Если (BaseArchive.IsSaving())
1423   Объявляет — FText FormatText = SourceFmt.GetSourceText();
1424   Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1426 Иначе
1426   Если (BaseArchive.IsLoading())
1428     Объявляет — FText FormatText;
1429     Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1430     Записывает в SourceFmt значение FTextFormat(FormatText)
1433 Операция — Record << SA_VALUE(TEXT("Arguments"), Arguments)
```

<a id="sym-1196161"></a>

## FTextHistory_OrderedFormat::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1436 · function

```
bool FTextHistory_OrderedFormat::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenFormatOrderedMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1436–1439

```
1438 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenFormatOrderedMarker)
```

<a id="sym-1196162"></a>

## FTextHistory_OrderedFormat::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1441 · function

```
const TCHAR * FTextHistory_OrderedFormat::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1441–1486

```
1443 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenFormatOrderedMarker))
1446   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocGenFormatOrderedMarker)
1449   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
1452   Объявляет — FText FormatText;
1453   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1454   Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(FTextStringHelper::ReadFromBuffer, FormatText, nullptr, nullptr, true)
1455   Записывает в SourceFmt значение FTextFormat(FormatText)
1458   Вызывает Arguments.Reset()
1459   Цикл — for (;;)
1462     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1463     Если (*Buffer != TEXT(','))
1466       Выходит из ближайшего цикла или switch — break;
1470     Операция — ++Buffer
1473     Объявляет — FFormatArgumentValue& ArgumentValue = Arguments.AddDefaulted_GetRef();
1474     Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1475     Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(ArgumentValue.FromExportedString)
1479   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1481   Вызывает MarkDisplayStringOutOfDate()
1482   Возвращает Buffer
1485 Возвращает nullptr
```

<a id="sym-1196163"></a>

## FTextHistory_OrderedFormat::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1488 · function

```
bool FTextHistory_OrderedFormat::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1488–1498

```
1490 Вызывает TextStringificationUtil::WriteTextFormatToBuffer(Buffer, TextStringificationUtil::LocGenFormatOrderedMarker, SourceFmt, bStripPackageNamespace, [this](TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback) { for (const FFormatArgumentValue& ArgumentValue : Arguments) { Callback(nullptr, ArgumentValue); } })
1497 Возвращает true
```

<a id="sym-1196164"></a>

## FTextHistory_OrderedFormat::WriteToBuffer::__anon3ca35ca70b02

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1491 · function

```
FTextHistory_OrderedFormat::WriteToBuffer::__anon3ca35ca70b02(TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback)
```

Лямбда AST · строки 1491–1496

```
1490 Захват лямбды — [this]
1492 Перебор — for (const FFormatArgumentValue& ArgumentValue : Arguments)
1494   Вызывает Callback(nullptr, ArgumentValue)
```

<a id="sym-1196165"></a>

## FTextHistory_OrderedFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1500 · function

```
void FTextHistory_OrderedFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

AST · строки 1500–1524

```
1503 Вызывает FTextInspector::GetHistoricFormatData(SourceFmt.GetSourceText(), OutHistoricFormatData)
1505 Цикл — for (auto It = Arguments.CreateConstIterator(); It; ++It)
1507   Объявляет — const FFormatArgumentValue& ArgumentValue = *It;
1508   Если (ArgumentValue.GetType() == EFormatArgumentType::Text)
1511     Вызывает FTextInspector::GetHistoricFormatData(ArgumentValue.GetTextValue(), OutHistoricFormatData)
1516 Объявляет — FFormatNamedArguments NamedArgs;
1517 Вызывает NamedArgs.Reserve(Arguments.Num())
1518 Цикл — for (int32 ArgIndex = 0; ArgIndex < Arguments.Num(); ++ArgIndex)
1520   Объявляет — const FFormatArgumentValue& ArgumentValue = Arguments[ArgIndex];
1521   Вызывает NamedArgs.Emplace(FString::FromInt(ArgIndex), ArgumentValue)
1523 Вызывает OutHistoricFormatData.Emplace(InText, FTextFormat(SourceFmt), MoveTemp(NamedArgs))
```

<a id="sym-1196166"></a>

## FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1529 · function

```
FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat(FString && InDisplayString,FTextFormat && InSourceFmt,TArray<FFormatArgumentData> && InArguments)
```

AST · строки 1529–1534

```
1530 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceFmt(MoveTemp(InSourceFmt)) , Arguments(MoveTemp(InArguments))
1533 Пустое тело функции.
```

<a id="sym-1196167"></a>

## FTextHistory_ArgumentDataFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1536 · function

```
bool FTextHistory_ArgumentDataFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1536–1556

```
1538 Объявляет — const FTextHistory_ArgumentDataFormat& CastOther = static_cast<const FTextHistory_ArgumentDataFormat&>(Other);
1540 Если (!SourceFmt.IdenticalTo(CastOther.SourceFmt, CompareModeFlags))
1542   Возвращает false
1545 Если (Arguments.Num() == CastOther.Arguments.Num())
1547   Объявляет — bool bMatchesAllArgs = true;
1548   Цикл — for (int32 ArgIndex = 0; ArgIndex < Arguments.Num() && bMatchesAllArgs; ++ArgIndex)
1550     Обновляет bMatchesAllArgs операцией &= с Arguments[ArgIndex].ToArgumentValue().IdenticalTo(CastOther.Arguments[ArgIndex].ToArgumentValue(), CompareModeFlags)
1552   Возвращает bMatchesAllArgs
1555 Возвращает false
```

<a id="sym-1196168"></a>

## FTextHistory_ArgumentDataFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1558 · function

```
FString FTextHistory_ArgumentDataFormat::BuildLocalizedDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1558–1561

```
1560 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, false)
```

<a id="sym-1196169"></a>

## FTextHistory_ArgumentDataFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1563 · function

```
FString FTextHistory_ArgumentDataFormat::BuildInvariantDisplayString() const
```

Возвращает результат FTextFormatter::FormatStr с аргументами SourceFmt, Arguments, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1563–1566

```
1565 Возвращает FTextFormatter::FormatStr(SourceFmt, Arguments, true, true)
```

<a id="sym-1196170"></a>

## FTextHistory_ArgumentDataFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1568 · function

```
void FTextHistory_ArgumentDataFormat::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1568–1587

```
1570 Вызывает FTextHistory_Generated::Serialize(Record)
1572 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1574 Если (BaseArchive.IsSaving())
1576   Объявляет — FText FormatText = SourceFmt.GetSourceText();
1577   Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1579 Иначе
1579   Если (BaseArchive.IsLoading())
1581     Объявляет — FText FormatText;
1582     Операция — Record.EnterField(TEXT("FormatText")) << FormatText
1583     Записывает в SourceFmt значение FTextFormat(FormatText)
1586 Операция — Record << SA_VALUE(TEXT("Arguments"), Arguments)
```

<a id="sym-1196171"></a>

## FTextHistory_ArgumentDataFormat::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1589 · function

```
bool FTextHistory_ArgumentDataFormat::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1589–1592

```
1591 Возвращает false
```

<a id="sym-1196172"></a>

## FTextHistory_ArgumentDataFormat::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1594 · function

```
const TCHAR * FTextHistory_ArgumentDataFormat::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1594–1597

```
1596 Возвращает nullptr
```

<a id="sym-1196173"></a>

## FTextHistory_ArgumentDataFormat::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1599 · function

```
bool FTextHistory_ArgumentDataFormat::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1599–1609

```
1601 Вызывает TextStringificationUtil::WriteTextFormatToBuffer(Buffer, TextStringificationUtil::LocGenFormatNamedMarker, SourceFmt, bStripPackageNamespace, [this](TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback) { for (const FFormatArgumentData& Argument : Arguments) { Callback(&Argument.ArgumentName, Argument.ToArgumentValue()); } })
1608 Возвращает true
```

<a id="sym-1196174"></a>

## FTextHistory_ArgumentDataFormat::WriteToBuffer::__anon3ca35ca70c02

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1602 · function

```
FTextHistory_ArgumentDataFormat::WriteToBuffer::__anon3ca35ca70c02(TextStringificationUtil::FTextFormatArgumentEnumeratorCallback Callback)
```

Лямбда AST · строки 1602–1607

```
1601 Захват лямбды — [this]
1603 Перебор — for (const FFormatArgumentData& Argument : Arguments)
1605   Вызывает Callback(&Argument.ArgumentName, Argument.ToArgumentValue())
```

<a id="sym-1196175"></a>

## FTextHistory_ArgumentDataFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1611 · function

```
void FTextHistory_ArgumentDataFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

AST · строки 1611–1653

```
1614 Вызывает FTextInspector::GetHistoricFormatData(SourceFmt.GetSourceText(), OutHistoricFormatData)
1616 Перебор — for (const FFormatArgumentData& ArgumentData : Arguments)
1618   Если (ArgumentData.ArgumentValueType == EFormatArgumentType::Text)
1621     Вызывает FTextInspector::GetHistoricFormatData(ArgumentData.ArgumentValue, OutHistoricFormatData)
1626 Объявляет — FFormatNamedArguments NamedArgs;
1627 Вызывает NamedArgs.Reserve(Arguments.Num())
1628 Перебор — for (const FFormatArgumentData& ArgumentData : Arguments)
1630   Объявляет — FFormatArgumentValue ArgumentValue;
1631   Выбор ветви — switch (ArgumentData.ArgumentValueType)
1633     Ветка EFormatArgumentType::Int
1634       Записывает в ArgumentValue значение FFormatArgumentValue(ArgumentData.ArgumentValueInt)
1635       Выходит из ближайшего цикла или switch — break;
1636     Ветка EFormatArgumentType::Float
1637       Записывает в ArgumentValue значение FFormatArgumentValue(ArgumentData.ArgumentValueFloat)
1638       Выходит из ближайшего цикла или switch — break;
1639     Ветка EFormatArgumentType::Double
1640       Записывает в ArgumentValue значение FFormatArgumentValue(ArgumentData.ArgumentValueDouble)
1641       Выходит из ближайшего цикла или switch — break;
1642     Ветка EFormatArgumentType::Gender
1643       Записывает в ArgumentValue значение FFormatArgumentValue(ArgumentData.ArgumentValueGender)
1644       Выходит из ближайшего цикла или switch — break;
1645     Ветка default
1646       Записывает в ArgumentValue значение FFormatArgumentValue(ArgumentData.ArgumentValue)
1647       Выходит из ближайшего цикла или switch — break;
1650   Вызывает NamedArgs.Emplace(ArgumentData.ArgumentName, MoveTemp(ArgumentValue))
1652 Вызывает OutHistoricFormatData.Emplace(InText, FTextFormat(SourceFmt), MoveTemp(NamedArgs))
```

<a id="sym-1196176"></a>

## FTextHistory_FormatNumber::FTextHistory_FormatNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1658 · function

```
FTextHistory_FormatNumber::FTextHistory_FormatNumber(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

AST · строки 1658–1668

```
1659 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceValue(MoveTemp(InSourceValue)) , FormatOptions() , TargetCulture(MoveTemp(InTargetCulture))
1664 Если (InFormatOptions)
1666   Записывает в FormatOptions значение *InFormatOptions
```

<a id="sym-1196177"></a>

## FTextHistory_FormatNumber::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1670 · function

```
bool FTextHistory_FormatNumber::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 1670–1677

```
1672 Объявляет — const FTextHistory_FormatNumber& CastOther = static_cast<const FTextHistory_FormatNumber&>(Other);
1674 Возвращает SourceValue.IdenticalTo(CastOther.SourceValue, CompareModeFlags) && FormatOptions.Get(FNumberFormattingOptions::DefaultWithGrouping()).IsIdentical(CastOther.FormatOptions.Get(FNumberFormattingOptions::DefaultWithGrouping())) && TargetCulture == CastOther.TargetCulture
```

<a id="sym-1196178"></a>

## FTextHistory_FormatNumber::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1679 · function

```
void FTextHistory_FormatNumber::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1679–1723

```
1681 Вызывает FTextHistory_Generated::Serialize(Record)
1683 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1685 Операция — Record << SA_VALUE(TEXT("SourceValue"), SourceValue)
1687 Объявляет — bool bHasFormatOptions = FormatOptions.IsSet();
1688 Операция — Record << SA_VALUE(TEXT("bHasFormatOptions"), bHasFormatOptions)
1690 Если (BaseArchive.IsLoading())
1692   Если (bHasFormatOptions)
1694     Записывает в FormatOptions значение FNumberFormattingOptions()
1696   Иначе
1698     Вызывает FormatOptions.Reset()
1701 Если (bHasFormatOptions)
1703   Вызывает check(FormatOptions.IsSet())
1704   Объявляет — FNumberFormattingOptions& Options = FormatOptions.GetValue();
1705   Операция — Record << SA_VALUE(TEXT("Options"), Options)
1708 Если (BaseArchive.IsSaving())
1710   Объявляет — FString CultureName = TargetCulture.IsValid()? TargetCulture->GetName() : FString();
1711   Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
1713 Иначе
1713   Если (BaseArchive.IsLoading())
1715     Объявляет — FString CultureName;
1716     Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
1718     Если (!CultureName.IsEmpty())
1720       Записывает в TargetCulture значение FInternationalization::Get().GetCulture(CultureName)
```

<a id="sym-1196179"></a>

## FTextHistory_FormatNumber::BuildNumericDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1725 · function

```
FString FTextHistory_FormatNumber::BuildNumericDisplayString(const FDecimalNumberFormattingRules & InFormattingRules,const int32 InValueMultiplier) const
```

AST · строки 1725–1744

```
1727 Вызывает check(InValueMultiplier > 0)
1729 Объявляет — const FNumberFormattingOptions& FormattingOptions = (FormatOptions.IsSet()) ? FormatOptions.GetValue() : InFormattingRules.CultureDefaultFormattingOptions;
1730 Выбор ветви — switch (SourceValue.GetType())
1732   Ветка EFormatArgumentType::Int
1733     Возвращает FastDecimalFormat::NumberToString(SourceValue.GetIntValue() * static_cast<int64>(InValueMultiplier), InFormattingRules, FormattingOptions)
1734   Ветка EFormatArgumentType::UInt
1735     Возвращает FastDecimalFormat::NumberToString(SourceValue.GetUIntValue() * static_cast<uint64>(InValueMultiplier), InFormattingRules, FormattingOptions)
1736   Ветка EFormatArgumentType::Float
1737     Возвращает FastDecimalFormat::NumberToString(SourceValue.GetFloatValue() * static_cast<float>(InValueMultiplier), InFormattingRules, FormattingOptions)
1738   Ветка EFormatArgumentType::Double
1739     Возвращает FastDecimalFormat::NumberToString(SourceValue.GetDoubleValue() * static_cast<double>(InValueMultiplier), InFormattingRules, FormattingOptions)
1740   Ветка default
1741     Выходит из ближайшего цикла или switch — break;
1743 Возвращает FString()
```

<a id="sym-1196180"></a>

## FTextHistory_AsNumber::FTextHistory_AsNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1749 · function

```
FTextHistory_AsNumber::FTextHistory_AsNumber(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

AST · строки 1749–1752

```
1750 Инициализирует — : FTextHistory_FormatNumber(MoveTemp(InDisplayString), MoveTemp(InSourceValue), InFormatOptions, MoveTemp(InTargetCulture))
1751 Пустое тело функции.
```

<a id="sym-1196181"></a>

## FTextHistory_AsNumber::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1754 · function

```
FString FTextHistory_AsNumber::BuildLocalizedDisplayString() const
```

AST · строки 1754–1762

```
1756 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1757 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1758 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
1760 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetDecimalNumberFormattingRules();
1761 Возвращает BuildNumericDisplayString(FormattingRules)
```

<a id="sym-1196182"></a>

## FTextHistory_AsNumber::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1764 · function

```
FString FTextHistory_AsNumber::BuildInvariantDisplayString() const
```

AST · строки 1764–1772

```
1766 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1767 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1768 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
1770 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetDecimalNumberFormattingRules();
1771 Возвращает BuildNumericDisplayString(FormattingRules)
```

<a id="sym-1196183"></a>

## FTextHistory_AsNumber::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1774 · function

```
void FTextHistory_AsNumber::Serialize(FStructuredArchive::FRecord Record)
```

Передаёт управление FTextHistory_FormatNumber::Serialize с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 1774–1777

```
1776 Вызывает FTextHistory_FormatNumber::Serialize(Record)
```

<a id="sym-1196184"></a>

## FTextHistory_AsNumber::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1779 · function

```
bool FTextHistory_AsNumber::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenNumberMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1779–1782

```
1781 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenNumberMarker)
```

<a id="sym-1196185"></a>

## FTextHistory_AsNumber::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1784 · function

```
const TCHAR * FTextHistory_AsNumber::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1784–1790

```
1786 Объявляет — static const FString TokenMarker = TextStringificationUtil::LocGenNumberMarker;
1787 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TextStringificationUtil::ReadNumberOrPercentFromBuffer, TokenMarker, SourceValue, FormatOptions, TargetCulture)
1788 Вызывает MarkDisplayStringOutOfDate()
1789 Возвращает Buffer
```

<a id="sym-1196186"></a>

## FTextHistory_AsNumber::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1792 · function

```
bool FTextHistory_AsNumber::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1792–1796

```
1794 Вызывает TextStringificationUtil::WriteNumberOrPercentToBuffer(Buffer, TextStringificationUtil::LocGenNumberMarker, SourceValue, FormatOptions, TargetCulture, bStripPackageNamespace)
1795 Возвращает true
```

<a id="sym-1196187"></a>

## FTextHistory_AsNumber::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1798 · function

```
bool FTextHistory_AsNumber::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

AST · строки 1798–1802

```
1800 Записывает в OutHistoricNumericData значение FHistoricTextNumericData(FHistoricTextNumericData::EType::AsNumber, SourceValue, FormatOptions)
1801 Возвращает true
```

<a id="sym-1196188"></a>

## FTextHistory_AsPercent::FTextHistory_AsPercent

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1807 · function

```
FTextHistory_AsPercent::FTextHistory_AsPercent(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

AST · строки 1807–1810

```
1808 Инициализирует — : FTextHistory_FormatNumber(MoveTemp(InDisplayString), MoveTemp(InSourceValue), InFormatOptions, MoveTemp(InTargetCulture))
1809 Пустое тело функции.
```

<a id="sym-1196189"></a>

## FTextHistory_AsPercent::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1812 · function

```
FString FTextHistory_AsPercent::BuildLocalizedDisplayString() const
```

AST · строки 1812–1820

```
1814 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1815 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1816 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
1818 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetPercentFormattingRules();
1819 Возвращает BuildNumericDisplayString(FormattingRules, 100)
```

<a id="sym-1196190"></a>

## FTextHistory_AsPercent::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1822 · function

```
FString FTextHistory_AsPercent::BuildInvariantDisplayString() const
```

AST · строки 1822–1830

```
1824 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1825 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1826 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
1828 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetPercentFormattingRules();
1829 Возвращает BuildNumericDisplayString(FormattingRules, 100)
```

<a id="sym-1196191"></a>

## FTextHistory_AsPercent::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1832 · function

```
void FTextHistory_AsPercent::Serialize(FStructuredArchive::FRecord Record)
```

Передаёт управление FTextHistory_FormatNumber::Serialize с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 1832–1835

```
1834 Вызывает FTextHistory_FormatNumber::Serialize(Record)
```

<a id="sym-1196192"></a>

## FTextHistory_AsPercent::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1837 · function

```
bool FTextHistory_AsPercent::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenPercentMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1837–1840

```
1839 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenPercentMarker)
```

<a id="sym-1196193"></a>

## FTextHistory_AsPercent::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1842 · function

```
const TCHAR * FTextHistory_AsPercent::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1842–1848

```
1844 Объявляет — static const FString TokenMarker = TextStringificationUtil::LocGenPercentMarker;
1845 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TextStringificationUtil::ReadNumberOrPercentFromBuffer, TokenMarker, SourceValue, FormatOptions, TargetCulture)
1846 Вызывает MarkDisplayStringOutOfDate()
1847 Возвращает Buffer
```

<a id="sym-1196194"></a>

## FTextHistory_AsPercent::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1850 · function

```
bool FTextHistory_AsPercent::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1850–1854

```
1852 Вызывает TextStringificationUtil::WriteNumberOrPercentToBuffer(Buffer, TextStringificationUtil::LocGenPercentMarker, SourceValue, FormatOptions, TargetCulture, bStripPackageNamespace)
1853 Возвращает true
```

<a id="sym-1196195"></a>

## FTextHistory_AsPercent::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1856 · function

```
bool FTextHistory_AsPercent::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

AST · строки 1856–1860

```
1858 Записывает в OutHistoricNumericData значение FHistoricTextNumericData(FHistoricTextNumericData::EType::AsPercent, SourceValue, FormatOptions)
1859 Возвращает true
```

<a id="sym-1196196"></a>

## FTextHistory_AsCurrency::FTextHistory_AsCurrency

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1865 · function

```
FTextHistory_AsCurrency::FTextHistory_AsCurrency(FString && InDisplayString,FFormatArgumentValue InSourceValue,FString InCurrencyCode,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

AST · строки 1865–1869

```
1866 Инициализирует — : FTextHistory_FormatNumber(MoveTemp(InDisplayString), MoveTemp(InSourceValue), InFormatOptions, MoveTemp(InTargetCulture)) , CurrencyCode(MoveTemp(InCurrencyCode))
1868 Пустое тело функции.
```

<a id="sym-1196197"></a>

## FTextHistory_AsCurrency::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1871 · function

```
FString FTextHistory_AsCurrency::BuildLocalizedDisplayString() const
```

AST · строки 1871–1880

```
1873 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1874 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1875 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
1878 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
1879 Возвращает BuildNumericDisplayString(FormattingRules)
```

<a id="sym-1196198"></a>

## FTextHistory_AsCurrency::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1882 · function

```
FString FTextHistory_AsCurrency::BuildInvariantDisplayString() const
```

AST · строки 1882–1891

```
1884 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1885 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1886 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
1889 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
1890 Возвращает BuildNumericDisplayString(FormattingRules)
```

<a id="sym-1196199"></a>

## FTextHistory_AsCurrency::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1893 · function

```
void FTextHistory_AsCurrency::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 1893–1903

```
1895 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
1897 Если (BaseArchive.UEVer() >= VER_UE4_ADDED_CURRENCY_CODE_TO_FTEXT)
1899   Операция — Record << SA_VALUE(TEXT("CurrencyCode"), CurrencyCode)
1902 Вызывает FTextHistory_FormatNumber::Serialize(Record)
```

<a id="sym-1196200"></a>

## FTextHistory_AsCurrency::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1905 · function

```
bool FTextHistory_AsCurrency::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenCurrencyMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1905–1908

```
1907 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenCurrencyMarker)
```

<a id="sym-1196201"></a>

## FTextHistory_AsCurrency::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1910 · function

```
const TCHAR * FTextHistory_AsCurrency::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 1910–1977

```
1912 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1913 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1914 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
1916 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenCurrencyMarker))
1919   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocGenCurrencyMarker)
1922   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
1925   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1926   Вызывает TEXT_STRINGIFICATION_READ_NUMBER(SourceValue)
1929   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1932   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1933   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(CurrencyCode)
1936   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
1939   Объявляет — FString CultureNameString;
1940   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
1941   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(CultureNameString)
1942   Записывает в TargetCulture значение (CultureNameString.IsEmpty()) ? nullptr : FInternationalization::Get().GetCulture(CultureNameString)
1945   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
1948   Объявляет — double BaseValue = 0.0;
1949   Выбор ветви — switch (SourceValue.GetType())
1951     Ветка EFormatArgumentType::Int
1952       Записывает в BaseValue значение (double)SourceValue.GetIntValue()
1953       Выходит из ближайшего цикла или switch — break;
1954     Ветка EFormatArgumentType::UInt
1955       Записывает в BaseValue значение (double)SourceValue.GetUIntValue()
1956       Выходит из ближайшего цикла или switch — break;
1957     Ветка EFormatArgumentType::Float
1958       Записывает в BaseValue значение SourceValue.GetFloatValue()
1959       Выходит из ближайшего цикла или switch — break;
1960     Ветка EFormatArgumentType::Double
1961       Записывает в BaseValue значение SourceValue.GetDoubleValue()
1962       Выходит из ближайшего цикла или switch — break;
1963     Ветка default
1964       Возвращает nullptr
1968   Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
1969   Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
1970   Записывает в SourceValue значение BaseValue / static_cast<double>(FastDecimalFormat::Pow10(FormattingOptions.MaximumFractionalDigits))
1972   Вызывает MarkDisplayStringOutOfDate()
1973   Возвращает Buffer
1976 Возвращает nullptr
```

<a id="sym-1196202"></a>

## FTextHistory_AsCurrency::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 1979 · function

```
bool FTextHistory_AsCurrency::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 1979–2023

```
1981 Объявляет — FInternationalization& I18N = FInternationalization::Get();
1982 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
1983 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
1986 Объявляет — double DividedValue = 0.0;
1987 Выбор ветви — switch (SourceValue.GetType())
1989   Ветка EFormatArgumentType::Int
1990     Записывает в DividedValue значение (double)SourceValue.GetIntValue()
1991     Выходит из ближайшего цикла или switch — break;
1992   Ветка EFormatArgumentType::UInt
1993     Записывает в DividedValue значение (double)SourceValue.GetUIntValue()
1994     Выходит из ближайшего цикла или switch — break;
1995   Ветка EFormatArgumentType::Float
1996     Записывает в DividedValue значение SourceValue.GetFloatValue()
1997     Выходит из ближайшего цикла или switch — break;
1998   Ветка EFormatArgumentType::Double
1999     Записывает в DividedValue значение SourceValue.GetDoubleValue()
2000     Выходит из ближайшего цикла или switch — break;
2001   Ветка default
2002     Выходит из ближайшего цикла или switch — break;
2006 Объявляет — const FDecimalNumberFormattingRules& FormattingRules = Culture.GetCurrencyFormattingRules(CurrencyCode);
2007 Объявляет — const FNumberFormattingOptions& FormattingOptions = FormattingRules.CultureDefaultFormattingOptions;
2008 Объявляет — const int64 BaseVal = static_cast<int64>(DividedValue * static_cast<double>(FastDecimalFormat::Pow10(FormattingOptions.MaximumFractionalDigits)));
2011 Обновляет Buffer операцией += с TEXT("LOCGEN_CURRENCY(")
2012 Вызывает FFormatArgumentValue(BaseVal).ToExportedString(Buffer, bStripPackageNamespace)
2013 Обновляет Buffer операцией += с TEXT(", \"")
2014 Обновляет Buffer операцией += с CurrencyCode.ReplaceCharWithEscapedChar()
2015 Обновляет Buffer операцией += с TEXT("\", \"")
2016 Если (TargetCulture)
2018   Обновляет Buffer операцией += с TargetCulture->GetName().ReplaceCharWithEscapedChar()
2020 Обновляет Buffer операцией += с TEXT("\")")
2022 Возвращает true
```

<a id="sym-1196203"></a>

## FTextHistory_AsDate::FTextHistory_AsDate

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2028 · function

```
FTextHistory_AsDate::FTextHistory_AsDate(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InDateStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

AST · строки 2028–2039

```
2029 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceDateTime(MoveTemp(InSourceDateTime)) , DateStyle(InDateStyle) , TimeZone(MoveTemp(InTimeZone)) , TargetCulture(MoveTemp(InTargetCulture))
2035 Если (DateStyle == EDateTimeStyle::Custom)
2037   Записывает в DateStyle значение EDateTimeStyle::Default
```

<a id="sym-1196204"></a>

## FTextHistory_AsDate::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2041 · function

```
void FTextHistory_AsDate::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2041–2073

```
2043 Вызывает FTextHistory_Generated::Serialize(Record)
2045 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2047 Операция — Record << SA_VALUE(TEXT("SourceDateTime"), SourceDateTime)
2049 Объявляет — int8 DateStyleInt8 = (int8)DateStyle;
2050 Операция — Record << SA_VALUE(TEXT("DateStyleInt8"), DateStyleInt8)
2051 Записывает в DateStyle значение (EDateTimeStyle::Type)DateStyleInt8
2053 Если ( BaseArchive.UEVer() >= VER_UE4_FTEXT_HISTORY_DATE_TIMEZONE )
2055   Операция — Record << SA_VALUE(TEXT("TimeZone"), TimeZone)
2058 Если (BaseArchive.IsSaving())
2060   Объявляет — FString CultureName = TargetCulture.IsValid()? TargetCulture->GetName() : FString();
2061   Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2063 Иначе
2063   Если (BaseArchive.IsLoading())
2065     Объявляет — FString CultureName;
2066     Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2068     Если (!CultureName.IsEmpty())
2070       Записывает в TargetCulture значение FInternationalization::Get().GetCulture(CultureName)
```

<a id="sym-1196205"></a>

## FTextHistory_AsDate::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2075 · function

```
bool FTextHistory_AsDate::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenDateMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2075–2078

```
2077 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenDateMarker)
```

<a id="sym-1196206"></a>

## FTextHistory_AsDate::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2080 · function

```
const TCHAR * FTextHistory_AsDate::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 2080–2086

```
2082 Объявляет — static const FString TokenMarker = TextStringificationUtil::LocGenDateMarker;
2083 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TextStringificationUtil::ReadDateTimeFromBuffer, TokenMarker, SourceDateTime, &DateStyle, nullptr, nullptr, TimeZone, TargetCulture)
2084 Вызывает MarkDisplayStringOutOfDate()
2085 Возвращает Buffer
```

<a id="sym-1196207"></a>

## FTextHistory_AsDate::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2088 · function

```
bool FTextHistory_AsDate::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 2088–2092

```
2090 Вызывает TextStringificationUtil::WriteDateTimeToBuffer(Buffer, TextStringificationUtil::LocGenDateMarker, SourceDateTime, &DateStyle, nullptr, nullptr, TimeZone, TargetCulture, bStripPackageNamespace)
2091 Возвращает true
```

<a id="sym-1196208"></a>

## FTextHistory_AsDate::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2094 · function

```
bool FTextHistory_AsDate::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2094–2102

```
2096 Объявляет — const FTextHistory_AsDate& CastOther = static_cast<const FTextHistory_AsDate&>(Other);
2098 Возвращает SourceDateTime == CastOther.SourceDateTime && DateStyle == CastOther.DateStyle && TimeZone == CastOther.TimeZone && TargetCulture == CastOther.TargetCulture
```

<a id="sym-1196209"></a>

## FTextHistory_AsDate::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2104 · function

```
FString FTextHistory_AsDate::BuildLocalizedDisplayString() const
```

AST · строки 2104–2111

```
2106 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2107 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2108 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
2110 Возвращает FTextChronoFormatter::AsDate(SourceDateTime, DateStyle, TimeZone, Culture)
```

<a id="sym-1196210"></a>

## FTextHistory_AsDate::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2113 · function

```
FString FTextHistory_AsDate::BuildInvariantDisplayString() const
```

AST · строки 2113–2120

```
2115 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2116 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2117 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
2119 Возвращает FTextChronoFormatter::AsDate(SourceDateTime, DateStyle, TimeZone, Culture)
```

<a id="sym-1196211"></a>

## FTextHistory_AsTime::FTextHistory_AsTime

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2125 · function

```
FTextHistory_AsTime::FTextHistory_AsTime(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InTimeStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

AST · строки 2125–2136

```
2126 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceDateTime(MoveTemp(InSourceDateTime)) , TimeStyle(InTimeStyle) , TimeZone(MoveTemp(InTimeZone)) , TargetCulture(MoveTemp(InTargetCulture))
2132 Если (TimeStyle == EDateTimeStyle::Custom)
2134   Записывает в TimeStyle значение EDateTimeStyle::Default
```

<a id="sym-1196212"></a>

## FTextHistory_AsTime::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2138 · function

```
void FTextHistory_AsTime::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2138–2167

```
2140 Вызывает FTextHistory_Generated::Serialize(Record)
2142 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2144 Операция — Record << SA_VALUE(TEXT("SourceDateTime"), SourceDateTime)
2146 Объявляет — int8 TimeStyleInt8 = (int8)TimeStyle;
2147 Операция — Record << SA_VALUE(TEXT("TimeStyle"), TimeStyleInt8)
2148 Записывает в TimeStyle значение (EDateTimeStyle::Type)TimeStyleInt8
2150 Операция — Record << SA_VALUE(TEXT("TimeZone"), TimeZone)
2152 Если (BaseArchive.IsSaving())
2154   Объявляет — FString CultureName = TargetCulture.IsValid()? TargetCulture->GetName() : FString();
2155   Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2157 Иначе
2157   Если (BaseArchive.IsLoading())
2159     Объявляет — FString CultureName;
2160     Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2162     Если (!CultureName.IsEmpty())
2164       Записывает в TargetCulture значение FInternationalization::Get().GetCulture(CultureName)
```

<a id="sym-1196213"></a>

## FTextHistory_AsTime::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2169 · function

```
bool FTextHistory_AsTime::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenTimeMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2169–2172

```
2171 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenTimeMarker)
```

<a id="sym-1196214"></a>

## FTextHistory_AsTime::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2174 · function

```
const TCHAR * FTextHistory_AsTime::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 2174–2180

```
2176 Объявляет — static const FString TokenMarker = TextStringificationUtil::LocGenTimeMarker;
2177 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TextStringificationUtil::ReadDateTimeFromBuffer, TokenMarker, SourceDateTime, nullptr, &TimeStyle, nullptr, TimeZone, TargetCulture)
2178 Вызывает MarkDisplayStringOutOfDate()
2179 Возвращает Buffer
```

<a id="sym-1196215"></a>

## FTextHistory_AsTime::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2182 · function

```
bool FTextHistory_AsTime::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 2182–2186

```
2184 Вызывает TextStringificationUtil::WriteDateTimeToBuffer(Buffer, TextStringificationUtil::LocGenTimeMarker, SourceDateTime, nullptr, &TimeStyle, nullptr, TimeZone, TargetCulture, bStripPackageNamespace)
2185 Возвращает true
```

<a id="sym-1196216"></a>

## FTextHistory_AsTime::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2188 · function

```
bool FTextHistory_AsTime::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2188–2196

```
2190 Объявляет — const FTextHistory_AsTime& CastOther = static_cast<const FTextHistory_AsTime&>(Other);
2192 Возвращает SourceDateTime == CastOther.SourceDateTime && TimeStyle == CastOther.TimeStyle && TimeZone == CastOther.TimeZone && TargetCulture == CastOther.TargetCulture
```

<a id="sym-1196217"></a>

## FTextHistory_AsTime::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2198 · function

```
FString FTextHistory_AsTime::BuildLocalizedDisplayString() const
```

AST · строки 2198–2205

```
2200 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2201 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2202 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
2204 Возвращает FTextChronoFormatter::AsTime(SourceDateTime, TimeStyle, TimeZone, Culture)
```

<a id="sym-1196218"></a>

## FTextHistory_AsTime::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2207 · function

```
FString FTextHistory_AsTime::BuildInvariantDisplayString() const
```

AST · строки 2207–2214

```
2209 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2210 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2211 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
2213 Возвращает FTextChronoFormatter::AsTime(SourceDateTime, TimeStyle, TimeZone, Culture)
```

<a id="sym-1196219"></a>

## FTextHistory_AsDateTime::FTextHistory_AsDateTime

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2219 · function

```
FTextHistory_AsDateTime::FTextHistory_AsDateTime(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InDateStyle,const EDateTimeStyle::Type InTimeStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

AST · строки 2219–2236

```
2220 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceDateTime(MoveTemp(InSourceDateTime)) , DateStyle(InDateStyle) , TimeStyle(InTimeStyle) , CustomPattern() , TimeZone(MoveTemp(InTimeZone)) , TargetCulture(MoveTemp(InTargetCulture))
2228 Если (DateStyle == EDateTimeStyle::Custom)
2230   Записывает в DateStyle значение EDateTimeStyle::Default
2232 Если (TimeStyle == EDateTimeStyle::Custom)
2234   Записывает в TimeStyle значение EDateTimeStyle::Default
```

<a id="sym-1196220"></a>

## FTextHistory_AsDateTime::FTextHistory_AsDateTime

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2238 · function

```
FTextHistory_AsDateTime::FTextHistory_AsDateTime(FString && InDisplayString,FDateTime InSourceDateTime,FString InCustomPattern,FString InTimeZone,FCulturePtr InTargetCulture)
```

AST · строки 2238–2247

```
2239 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceDateTime(MoveTemp(InSourceDateTime)) , DateStyle(EDateTimeStyle::Custom) , TimeStyle(EDateTimeStyle::Custom) , CustomPattern(MoveTemp(InCustomPattern)) , TimeZone(MoveTemp(InTimeZone)) , TargetCulture(MoveTemp(InTargetCulture))
2246 Пустое тело функции.
```

<a id="sym-1196221"></a>

## FTextHistory_AsDateTime::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2249 · function

```
void FTextHistory_AsDateTime::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2249–2287

```
2251 Вызывает FTextHistory_Generated::Serialize(Record)
2253 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2255 Операция — Record << SA_VALUE(TEXT("SourceDateTime"), SourceDateTime)
2257 Объявляет — int8 DateStyleInt8 = (int8)DateStyle;
2258 Операция — Record << SA_VALUE(TEXT("DateStyle"), DateStyleInt8)
2259 Записывает в DateStyle значение (EDateTimeStyle::Type)DateStyleInt8
2261 Объявляет — int8 TimeStyleInt8 = (int8)TimeStyle;
2262 Операция — Record << SA_VALUE(TEXT("TimeStyle"), TimeStyleInt8)
2263 Записывает в TimeStyle значение (EDateTimeStyle::Type)TimeStyleInt8
2265 Если (DateStyle == EDateTimeStyle::Custom)
2267   Операция — Record << SA_VALUE(TEXT("CustomPattern"), CustomPattern)
2270 Операция — Record << SA_VALUE(TEXT("TimeZone"), TimeZone)
2272 Если (BaseArchive.IsSaving())
2274   Объявляет — FString CultureName = TargetCulture.IsValid()? TargetCulture->GetName() : FString();
2275   Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2277 Иначе
2277   Если (BaseArchive.IsLoading())
2279     Объявляет — FString CultureName;
2280     Операция — Record << SA_VALUE(TEXT("CultureName"), CultureName)
2282     Если (!CultureName.IsEmpty())
2284       Записывает в TargetCulture значение FInternationalization::Get().GetCulture(CultureName)
```

<a id="sym-1196222"></a>

## FTextHistory_AsDateTime::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2289 · function

```
bool FTextHistory_AsDateTime::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocGenDateTimeMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2289–2292

```
2291 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenDateTimeMarker)
```

<a id="sym-1196223"></a>

## FTextHistory_AsDateTime::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2294 · function

```
const TCHAR * FTextHistory_AsDateTime::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 2294–2300

```
2296 Объявляет — static const FString TokenMarker = TextStringificationUtil::LocGenDateTimeMarker;
2297 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(TextStringificationUtil::ReadDateTimeFromBuffer, TokenMarker, SourceDateTime, &DateStyle, &TimeStyle, &CustomPattern, TimeZone, TargetCulture)
2298 Вызывает MarkDisplayStringOutOfDate()
2299 Возвращает Buffer
```

<a id="sym-1196224"></a>

## FTextHistory_AsDateTime::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2302 · function

```
bool FTextHistory_AsDateTime::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 2302–2306

```
2304 Вызывает TextStringificationUtil::WriteDateTimeToBuffer(Buffer, TextStringificationUtil::LocGenDateTimeMarker, SourceDateTime, &DateStyle, &TimeStyle, &CustomPattern, TimeZone, TargetCulture, bStripPackageNamespace)
2305 Возвращает true
```

<a id="sym-1196225"></a>

## FTextHistory_AsDateTime::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2308 · function

```
bool FTextHistory_AsDateTime::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2308–2318

```
2310 Объявляет — const FTextHistory_AsDateTime& CastOther = static_cast<const FTextHistory_AsDateTime&>(Other);
2312 Возвращает SourceDateTime == CastOther.SourceDateTime && DateStyle == CastOther.DateStyle && TimeStyle == CastOther.TimeStyle && CustomPattern == CastOther.CustomPattern && TimeZone == CastOther.TimeZone && TargetCulture == CastOther.TargetCulture
```

<a id="sym-1196226"></a>

## FTextHistory_AsDateTime::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2320 · function

```
FString FTextHistory_AsDateTime::BuildLocalizedDisplayString() const
```

AST · строки 2320–2329

```
2322 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2323 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2324 Объявляет — const FCulture& Culture = TargetCulture.IsValid() ? *TargetCulture : *I18N.GetCurrentLocale();
2326 Возвращает DateStyle == EDateTimeStyle::Custom ? FTextChronoFormatter::AsDateTime(SourceDateTime, CustomPattern, TimeZone, Culture) : FTextChronoFormatter::AsDateTime(SourceDateTime, DateStyle, TimeStyle, TimeZone, Culture)
```

<a id="sym-1196227"></a>

## FTextHistory_AsDateTime::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2331 · function

```
FString FTextHistory_AsDateTime::BuildInvariantDisplayString() const
```

AST · строки 2331–2340

```
2333 Объявляет — FInternationalization& I18N = FInternationalization::Get();
2334 Вызывает checkf(I18N.IsInitialized() == true, TEXT("FInternationalization is not initialized. An FText formatting method was likely used in static object initialization - this is not supported."))
2335 Объявляет — const FCulture& Culture = *I18N.GetInvariantCulture();
2337 Возвращает DateStyle == EDateTimeStyle::Custom ? FTextChronoFormatter::AsDateTime(SourceDateTime, CustomPattern, TimeZone, Culture) : FTextChronoFormatter::AsDateTime(SourceDateTime, DateStyle, TimeStyle, TimeZone, Culture)
```

<a id="sym-1196228"></a>

## FTextHistory_Transform::FTextHistory_Transform

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2345 · function

```
FTextHistory_Transform::FTextHistory_Transform(FString && InDisplayString,FText InSourceText,const ETransformType InTransformType)
```

AST · строки 2345–2350

```
2346 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , SourceText(MoveTemp(InSourceText)) , TransformType(InTransformType)
2349 Пустое тело функции.
```

<a id="sym-1196229"></a>

## FTextHistory_Transform::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2352 · function

```
void FTextHistory_Transform::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2352–2362

```
2354 Вызывает FTextHistory_Generated::Serialize(Record)
2356 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2358 Операция — Record << SA_VALUE(TEXT("SourceText"), SourceText)
2360 Объявляет — uint8& TransformTypeRef = (uint8&)TransformType;
2361 Операция — Record << SA_VALUE(TEXT("TransformType"), TransformTypeRef)
```

<a id="sym-1196230"></a>

## FTextHistory_Transform::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2364 · function

```
bool FTextHistory_Transform::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

AST · строки 2364–2368

```
2366 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenToLowerMarker) || TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenToUpperMarker)
```

<a id="sym-1196231"></a>

## FTextHistory_Transform::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2370 · function

```
const TCHAR * FTextHistory_Transform::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 2370–2400

```
2373 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenToLowerMarker))
2375   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocGenToLowerMarker)
2376   Записывает в TransformType значение ETransformType::ToLower
2378 Иначе
2378   Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocGenToUpperMarker))
2380     Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocGenToUpperMarker)
2381     Записывает в TransformType значение ETransformType::ToUpper
2383   Иначе
2385     Возвращает nullptr
2389 Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
2392 Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
2393 Вызывает TEXT_STRINGIFICATION_FUNC_MODIFY_BUFFER_AND_VALIDATE(FTextStringHelper::ReadFromBuffer, SourceText, nullptr, nullptr, true)
2396 Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
2398 Вызывает MarkDisplayStringOutOfDate()
2399 Возвращает Buffer
```

<a id="sym-1196232"></a>

## FTextHistory_Transform::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2402 · function

```
bool FTextHistory_Transform::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 2402–2420

```
2405 Выбор ветви — switch (TransformType)
2407   Ветка ETransformType::ToLower
2408     Обновляет Buffer операцией += с TEXT("LOCGEN_TOLOWER(")
2409     Выходит из ближайшего цикла или switch — break;
2410   Ветка ETransformType::ToUpper
2411     Обновляет Buffer операцией += с TEXT("LOCGEN_TOUPPER(")
2412     Выходит из ближайшего цикла или switch — break;
2413   Ветка default
2414     Выходит из ближайшего цикла или switch — break;
2416 Вызывает FTextStringHelper::WriteToBuffer(Buffer, SourceText, /*bRequireQuotes*/true, bStripPackageNamespace)
2417 Обновляет Buffer операцией += с TEXT(")")
2419 Возвращает true
```

<a id="sym-1196233"></a>

## FTextHistory_Transform::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2422 · function

```
bool FTextHistory_Transform::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2422–2428

```
2424 Объявляет — const FTextHistory_Transform& CastOther = static_cast<const FTextHistory_Transform&>(Other);
2426 Возвращает SourceText.IdenticalTo(CastOther.SourceText, CompareModeFlags) && TransformType == CastOther.TransformType
```

<a id="sym-1196234"></a>

## FTextHistory_Transform::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2430 · function

```
FString FTextHistory_Transform::BuildLocalizedDisplayString() const
```

AST · строки 2430–2444

```
2432 Вызывает SourceText.Rebuild()
2434 Выбор ветви — switch (TransformType)
2436   Ветка ETransformType::ToLower
2437     Возвращает FTextTransformer::ToLower(SourceText.ToString())
2438   Ветка ETransformType::ToUpper
2439     Возвращает FTextTransformer::ToUpper(SourceText.ToString())
2440   Ветка default
2441     Выходит из ближайшего цикла или switch — break;
2443 Возвращает FString()
```

<a id="sym-1196235"></a>

## FTextHistory_Transform::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2446 · function

```
FString FTextHistory_Transform::BuildInvariantDisplayString() const
```

AST · строки 2446–2460

```
2448 Вызывает SourceText.Rebuild()
2450 Выбор ветви — switch (TransformType)
2452   Ветка ETransformType::ToLower
2453     Возвращает FTextTransformer::ToLower(SourceText.BuildSourceString())
2454   Ветка ETransformType::ToUpper
2455     Возвращает FTextTransformer::ToUpper(SourceText.BuildSourceString())
2456   Ветка default
2457     Выходит из ближайшего цикла или switch — break;
2459 Возвращает FString()
```

<a id="sym-1196236"></a>

## FTextHistory_Transform::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2462 · function

```
void FTextHistory_Transform::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

Передаёт управление FTextInspector::GetHistoricFormatData с аргументами SourceText, OutHistoricFormatData. Сам вызов записан как отдельная инструкция.

AST · строки 2462–2465

```
2464 Вызывает FTextInspector::GetHistoricFormatData(SourceText, OutHistoricFormatData)
```

<a id="sym-1196237"></a>

## FTextHistory_Transform::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2467 · function

```
bool FTextHistory_Transform::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

Возвращает результат FTextInspector::GetHistoricNumericData с аргументами SourceText, OutHistoricNumericData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2467–2470

```
2469 Возвращает FTextInspector::GetHistoricNumericData(SourceText, OutHistoricNumericData)
```

<a id="sym-1196238"></a>

## FTextHistory_Transform::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2473 · function

```
const FString & FTextHistory_Transform::GetDevNotes() const
```

Возвращает результат SourceText.GetDevNotes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2473–2476

```
2475 Возвращает SourceText.GetDevNotes()
```

<a id="sym-1196239"></a>

## FTextHistory_StringTableEntry::FTextHistory_StringTableEntry

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2482 · function

```
FTextHistory_StringTableEntry::FTextHistory_StringTableEntry(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

AST · строки 2482–2487

```
2483 Инициализирует — : StringTableReferenceData(MakeShared<FStringTableReferenceData, ESPMode::ThreadSafe>())
2485 Вызывает StringTableReferenceData->Initialize(InTableId, InKey, InLoadingPolicy)
2486 Вызывает MarkDisplayStringUpToDate()
```

<a id="sym-1196240"></a>

## FTextHistory_StringTableEntry::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2489 · function

```
FTextId FTextHistory_StringTableEntry::GetTextId() const
```

AST · строки 2489–2496

```
2491 Если (StringTableReferenceData)
2493   Возвращает StringTableReferenceData->GetTextId()
2495 Возвращает FTextId()
```

<a id="sym-1196241"></a>

## FTextHistory_StringTableEntry::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2498 · function

```
FTextConstDisplayStringPtr FTextHistory_StringTableEntry::GetLocalizedString() const
```

AST · строки 2498–2501

```
2500 Возвращает StringTableReferenceData ? StringTableReferenceData->ResolveDisplayString() : nullptr
```

<a id="sym-1196242"></a>

## FTextHistory_StringTableEntry::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2503 · function

```
const FString & FTextHistory_StringTableEntry::GetSourceString() const
```

Границы Ctags · строки 2503–2511

```
2505 Объявляет — FStringTableEntryConstPtr StringTableEntryPin = StringTableReferenceData ? StringTableReferenceData->ResolveStringTableEntry() : nullptr;
2506 Если (StringTableEntryPin.IsValid())
2508   Возвращает StringTableEntryPin->GetSourceString()
2510 Возвращает FStringTableEntry::GetPlaceholderSourceString()
```

<a id="sym-1196243"></a>

## FTextHistory_StringTableEntry::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2513 · function

```
const FString & FTextHistory_StringTableEntry::GetDisplayString() const
```

Границы Ctags · строки 2513–2523

```
2515 Если (FTextLocalizationManager::IsDisplayStringSupportEnabled())
2517   Если (FTextConstDisplayStringPtr DisplayString = GetLocalizedString())
2519     Возвращает *DisplayString
2522 Возвращает GetSourceString()
```

<a id="sym-1196244"></a>

## FTextHistory_StringTableEntry::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2525 · function

```
FString FTextHistory_StringTableEntry::BuildInvariantDisplayString() const
```

Возвращает результат GetSourceString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2525–2528

```
2527 Возвращает GetSourceString()
```

<a id="sym-1196245"></a>

## FTextHistory_StringTableEntry::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2530 · function

```
bool FTextHistory_StringTableEntry::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2530–2535

```
2532 Объявляет — const FTextHistory_StringTableEntry& CastOther = static_cast<const FTextHistory_StringTableEntry&>(Other);
2534 Возвращает StringTableReferenceData->IsIdentical(*CastOther.StringTableReferenceData)
```

<a id="sym-1196246"></a>

## FTextHistory_StringTableEntry::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2537 · function

```
void FTextHistory_StringTableEntry::GetTableIdAndKey(FName & OutTableId,FTextKey & OutKey) const
```

AST · строки 2537–2543

```
2539 Если (StringTableReferenceData)
2541   Вызывает StringTableReferenceData->GetTableIdAndKey(OutTableId, OutKey)
```

<a id="sym-1196247"></a>

## FTextHistory_StringTableEntry::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2545 · function

```
void FTextHistory_StringTableEntry::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2545–2578

```
2547 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2549 Если (BaseArchive.IsLoading())
2551   Объявляет — FName TableId;
2552   Объявляет — FTextKey Key;
2553   Операция — Record << SA_VALUE(TEXT("TableId"), TableId)
2554   Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
2556   Записывает в StringTableReferenceData значение MakeShared<FStringTableReferenceData, ESPMode::ThreadSafe>()
2557   Вызывает StringTableReferenceData->Initialize(TableId, Key, EStringTableLoadingPolicy::FindOrLoad)
2558   Вызывает MarkDisplayStringUpToDate()
2560 Иначе
2560   Если (BaseArchive.IsSaving())
2562     Объявляет — FName TableId;
2563     Объявляет — FTextKey Key;
2564     Если (StringTableReferenceData)
2566       Вызывает StringTableReferenceData->GetTableIdAndKey(TableId, Key)
2569     Операция — Record << SA_VALUE(TEXT("TableId"), TableId)
2570     Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
2574 Если (StringTableReferenceData)
2576   Вызывает StringTableReferenceData->CollectStringTableAssetReferences(Record)
```

<a id="sym-1196248"></a>

## FTextHistory_StringTableEntry::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2580 · function

```
void FTextHistory_StringTableEntry::UpdateDisplayString()
```

AST · строки 2580–2586

```
2582 Если (StringTableReferenceData)
2584   Вызывает StringTableReferenceData->ResolveDisplayString(/*bForceRefresh*/true)
```

<a id="sym-1196249"></a>

## FTextHistory_StringTableEntry::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2589 · function

```
const FString & FTextHistory_StringTableEntry::GetDevNotes() const
```

Границы Ctags · строки 2589–2600

```
2591 Если (StringTableReferenceData)
2593   Если (const FStringTableEntryConstPtr StringTableEntryPin = StringTableReferenceData->ResolveStringTableEntry())
2595     Возвращает StringTableEntryPin->GetDevNotes()
2599 Возвращает FTextHistory::GetDevNotes()
```

<a id="sym-1196250"></a>

## FTextHistory_StringTableEntry::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2603 · function

```
bool FTextHistory_StringTableEntry::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Возвращает результат TEXT_STRINGIFICATION_PEEK_MARKER с аргументами TextStringificationUtil::LocTableMarker. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2603–2606

```
2605 Возвращает TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocTableMarker)
```

<a id="sym-1196251"></a>

## FTextHistory_StringTableEntry::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2608 · function

```
const TCHAR * FTextHistory_StringTableEntry::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

AST · строки 2608–2646

```
2610 Операция — #define LOC_DEFINE_REGION
2611 Если (TEXT_STRINGIFICATION_PEEK_MARKER(TextStringificationUtil::LocTableMarker))
2614   Вызывает TEXT_STRINGIFICATION_SKIP_MARKER_LEN(TextStringificationUtil::LocTableMarker)
2617   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR('(')
2620   Объявляет — FString TableIdString;
2621   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
2622   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(TableIdString)
2623   Объявляет — FName TableId = *TableIdString;
2626   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(',')
2629   Объявляет — FString Key;
2630   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE()
2631   Вызывает TEXT_STRINGIFICATION_READ_QUOTED_STRING(Key)
2634   Вызывает TEXT_STRINGIFICATION_SKIP_WHITESPACE_AND_CHAR(')')
2637   Записывает в StringTableReferenceData значение MakeShared<FStringTableReferenceData, ESPMode::ThreadSafe>()
2638   Вызывает StringTableReferenceData->Initialize(TableId, MoveTemp(Key), EStringTableLoadingPolicy::FindOrLoad)
2639   Вызывает MarkDisplayStringUpToDate()
2641   Возвращает Buffer
2643 Операция — #undef LOC_DEFINE_REGION
2645 Возвращает nullptr
```

<a id="sym-1196252"></a>

## FTextHistory_StringTableEntry::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2648 · function

```
bool FTextHistory_StringTableEntry::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

AST · строки 2648–2671

```
2650 Если (StringTableReferenceData)
2652   Объявляет — FName TableId;
2653   Объявляет — FTextKey Key;
2654   Вызывает StringTableReferenceData->GetTableIdAndKey(TableId, Key)
2656   Объявляет — FString KeyStr = Key.ToString();
2658   Операция — #define LOC_DEFINE_REGION
2660   Обновляет Buffer операцией += с TEXT("LOCTABLE(\"")
2661   Обновляет Buffer операцией += с TableId.ToString().ReplaceCharWithEscapedChar()
2662   Обновляет Buffer операцией += с TEXT("\", \"")
2663   Обновляет Buffer операцией += с KeyStr.ReplaceCharWithEscapedChar()
2664   Обновляет Buffer операцией += с TEXT("\")")
2665   Операция — #undef LOC_DEFINE_REGION
2667   Возвращает true
2670 Возвращает false
```

<a id="sym-1196253"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::Initialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2673 · function

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::Initialize(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

Границы Ctags · строки 2673–2698

```
2675 Записывает в TableId значение InTableId
2676 Записывает в Key значение InKey
2677 Вызывает FStringTableRedirects::RedirectTableIdAndKey(TableId, Key)
2679 Если (InLoadingPolicy == EStringTableLoadingPolicy::Find)
2682   Записывает в LoadingPhase значение EStringTableLoadingPhase::Loaded
2683   Вызывает ResolveDisplayString()
2685 Иначе
2685   Если (InLoadingPolicy == EStringTableLoadingPolicy::FindOrFullyLoad && IStringTableEngineBridge::CanFindOrLoadStringTableAsset())
2688     Записывает в LoadingPhase значение EStringTableLoadingPhase::Loaded
2689     Вызывает IStringTableEngineBridge::FullyLoadStringTableAsset(TableId)
2690     Вызывает ResolveDisplayString()
2692   Иначе
2695     Записывает в LoadingPhase значение EStringTableLoadingPhase::PendingLoad
2696     Вызывает ConditionalBeginAssetLoad()
```

<a id="sym-1196254"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::IsIdentical

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2700 · function

```
bool FTextHistory_StringTableEntry::FStringTableReferenceData::IsIdentical(const FStringTableReferenceData & Other) const
```

Границы Ctags · строки 2700–2707

```
2702 Объявляет — UE::TScopeLock ScopeLock(DataCS);
2703 Объявляет — UE::TScopeLock OtherScopeLock(Other.DataCS);
2705 Возвращает TableId == Other.TableId && Key == Other.Key
```

<a id="sym-1196255"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableId

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2709 · function

```
FName FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableId() const
```

Границы Ctags · строки 2709–2713

```
2711 Объявляет — UE::TScopeLock ScopeLock(DataCS);
2712 Возвращает TableId
```

<a id="sym-1196256"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetKey

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2715 · function

```
FTextKey FTextHistory_StringTableEntry::FStringTableReferenceData::GetKey() const
```

Границы Ctags · строки 2715–2719

```
2717 Объявляет — UE::TScopeLock ScopeLock(DataCS);
2718 Возвращает Key
```

<a id="sym-1196257"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2721 · function

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableIdAndKey(FName & OutTableId,FTextKey & OutKey) const
```

Границы Ctags · строки 2721–2726

```
2723 Объявляет — UE::TScopeLock ScopeLock(DataCS);
2724 Записывает в OutTableId значение TableId
2725 Записывает в OutKey значение Key
```

<a id="sym-1196258"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2728 · function

```
FTextId FTextHistory_StringTableEntry::FStringTableReferenceData::GetTextId()
```

Границы Ctags · строки 2728–2735

```
2730 Если (FStringTableEntryConstPtr StringTableEntryPin = ResolveStringTableEntry())
2732   Возвращает StringTableEntryPin->GetDisplayStringId()
2734 Возвращает FTextId()
```

<a id="sym-1196259"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::CollectStringTableAssetReferences

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2737 · function

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::CollectStringTableAssetReferences(FStructuredArchive::FRecord Record)
```

Границы Ctags · строки 2737–2757

```
2739 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2741 Если (BaseArchive.IsObjectReferenceCollector())
2743   Объявляет — UE::TScopeLock ScopeLock(DataCS);
2745   Объявляет — const FName OldTableId = TableId;
2746   Вызывает IStringTableEngineBridge::CollectStringTableAssetReferences(TableId, Record.EnterField(TEXT("AssetReferences")))
2748   Если (TableId != OldTableId)
2751     Вызывает StringTableEntry.Reset()
2752     Вызывает DisplayString.Reset()
2756 Вызывает IStringTableEngineBridge::CollectStringTableAssetSearchableName(TableId, Key, BaseArchive)
```

<a id="sym-1196260"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveStringTableEntry

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2759 · function

```
FStringTableEntryConstPtr FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveStringTableEntry()
```

Границы Ctags · строки 2759–2803

```
2761 Объявляет — FStringTableEntryConstPtr StringTableEntryPin = StringTableEntry.Pin();
2763 Если (!StringTableEntryPin.IsValid())
2765   Вызывает ConditionalBeginAssetLoad()
2768 Если (!StringTableEntryPin.IsValid() || !StringTableEntryPin->IsOwned())
2770   Объявляет — UE::TScopeLock ScopeLock(DataCS);
2773   Вызывает StringTableEntry.Reset()
2774   Вызывает StringTableEntryPin.Reset()
2775   Вызывает DisplayString.Reset()
2777   Если (LoadingPhase != EStringTableLoadingPhase::Loaded)
2780     Возвращает nullptr
2783   Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
2784   Если (StringTable.IsValid())
2786     Если (!StringTable->IsLoaded())
2789       Возвращает nullptr
2791     Записывает в StringTableEntryPin значение StringTable->FindEntry(Key)
2794   Записывает в StringTableEntry значение StringTableEntryPin
2797 Если (!StringTableEntryPin.IsValid())
2799   Вызывает FStringTableRegistry::Get().LogMissingStringTableEntry(TableId, Key)
2802 Возвращает StringTableEntryPin
```

<a id="sym-1196261"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2805 · function

```
FTextConstDisplayStringPtr FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveDisplayString(const bool bForceRefresh)
```

Границы Ctags · строки 2805–2815

```
2807 Объявляет — FStringTableEntryConstPtr StringTableEntryPin = ResolveStringTableEntry();
2809 Если (StringTableEntryPin && (!DisplayString || bForceRefresh))
2811   Записывает в DisplayString значение StringTableEntryPin->GetDisplayString()
2814 Возвращает DisplayString
```

<a id="sym-1196262"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2817 · function

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad()
```

Границы Ctags · строки 2817–2858

```
2819 Если (!IStringTableEngineBridge::CanFindOrLoadStringTableAsset())
2821   Завершает вызов без значения
2824 Объявляет — FName TableIdToLoad;
2826 Объявляет — UE::TScopeLock ScopeLock(DataCS);
2828 Если (LoadingPhase != EStringTableLoadingPhase::PendingLoad)
2830   Завершает вызов без значения
2833 Записывает в TableIdToLoad значение TableId
2834 Записывает в LoadingPhase значение EStringTableLoadingPhase::Loading
2837 Вызывает IStringTableEngineBridge::LoadStringTableAsset(TableIdToLoad, [WeakThis = FStringTableReferenceDataWeakPtr(AsShared())](FName InRequestedTableId, FName InLoadedTableId) { // Was this request still valid? FStringTableReferenceDataPtr This = WeakThis.Pin(); if (!This) { return; } UE::TScopeLock ScopeLock(This->DataCS); check(This->TableId == InRequestedTableId); // If this string table loaded, then update the table ID using the potentially redirected value if (!InLoadedTableId.IsNone()) { This->TableId = InLoadedTableId; } This->LoadingPhase = EStringTableLoadingPhase::Loaded; This->ResolveDisplayString(); })
```

<a id="sym-1196263"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad::__anon3ca35ca70d02

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2838 · function

```
FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad::__anon3ca35ca70d02(FName InRequestedTableId, FName InLoadedTableId)
```

Лямбда AST · строки 2838–2857

```
2837 Захват лямбды — [WeakThis = FStringTableReferenceDataWeakPtr(AsShared())]
2840 Объявляет — FStringTableReferenceDataPtr This = WeakThis.Pin();
2841 Если (!This)
2843   Завершает вызов без значения
2846 Объявляет — UE::TScopeLock ScopeLock(This->DataCS);
2847 Вызывает check(This->TableId == InRequestedTableId)
2850 Если (!InLoadedTableId.IsNone())
2852   Записывает в This->TableId значение InLoadedTableId
2854 Записывает в This->LoadingPhase значение EStringTableLoadingPhase::Loaded
2856 Вызывает This->ResolveDisplayString()
```

<a id="sym-1196264"></a>

## FTextHistory_TextGenerator::FTextHistory_TextGenerator

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2864 · function

```
FTextHistory_TextGenerator::FTextHistory_TextGenerator(FString && InDisplayString,const TSharedRef<ITextGenerator> & InTextGenerator)
```

AST · строки 2864–2868

```
2865 Инициализирует — : FTextHistory_Generated(MoveTemp(InDisplayString)) , TextGenerator(InTextGenerator)
2867 Пустое тело функции.
```

<a id="sym-1196265"></a>

## FTextHistory_TextGenerator::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2870 · function

```
bool FTextHistory_TextGenerator::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

AST · строки 2870–2875

```
2872 Объявляет — const FTextHistory_TextGenerator& CastOther = static_cast<const FTextHistory_TextGenerator&>(Other);
2874 Возвращает false
```

<a id="sym-1196266"></a>

## FTextHistory_TextGenerator::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2877 · function

```
FString FTextHistory_TextGenerator::BuildLocalizedDisplayString() const
```

AST · строки 2877–2882

```
2879 Возвращает TextGenerator ? TextGenerator->BuildLocalizedDisplayString() : FString()
```

<a id="sym-1196267"></a>

## FTextHistory_TextGenerator::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2884 · function

```
FString FTextHistory_TextGenerator::BuildInvariantDisplayString() const
```

AST · строки 2884–2889

```
2886 Возвращает TextGenerator ? TextGenerator->BuildInvariantDisplayString() : FString()
```

<a id="sym-1196268"></a>

## FTextHistory_TextGenerator::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.cpp, строка 2891 · function

```
void FTextHistory_TextGenerator::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 2891–2957

```
2893 Вызывает FTextHistory_Generated::Serialize(Record)
2895 Объявляет — FArchive& BaseArchive = Record.GetUnderlyingArchive();
2897 Объявляет — FName GeneratorTypeID = (BaseArchive.IsSaving() && TextGenerator) ? TextGenerator->GetTypeID() : FName();
2900 Операция — Record << SA_VALUE(TEXT("GeneratorTypeID"), GeneratorTypeID)
2902 Объявляет — TArray<uint8> GeneratorContents;
2904 Если (BaseArchive.IsLoading())
2906   Вызывает TextGenerator.Reset()
2909   Если (GeneratorTypeID != NAME_None)
2911     Объявляет — FText::FCreateTextGeneratorDelegate FactoryFunction = FText::FindRegisteredTextGenerator(GeneratorTypeID);
2912     Операция — Record << SA_VALUE(TEXT("GeneratorContents"), GeneratorContents)
2914     Если (ensureMsgf(FactoryFunction.IsBound(), TEXT("FTextHistory_TextGenerator::Serialize(): Unable to find registered text generator for \"%s\". Use FText::RegisterTextGenerator() to register a handler."), *GeneratorTypeID.ToString()))
2917       Объявляет — FMemoryReader ArReader(GeneratorContents);
2918       Объявляет — FStructuredArchiveFromArchive ArStructuredReader(ArReader);
2921       Объявляет — FStructuredArchive::FRecord ContentRecord = ArStructuredReader.GetSlot().EnterRecord();
2922       Записывает в TextGenerator значение FactoryFunction.Execute(ContentRecord)
2923       Вызывает TextGenerator->Serialize(ContentRecord)
2926       Если (ArReader.IsError())
2928         Вызывает BaseArchive.SetError()
2933   Вызывает MarkDisplayStringOutOfDate()
2935 Иначе
2935   Если (BaseArchive.IsSaving())
2937     Если (ensureMsgf(GeneratorTypeID != NAME_None, TEXT("FTextHistory_TextGenerator::Serialize(): Attempting to serialize a generator type that is not serializable")))
2939       Вызывает ensureMsgf( FText::FindRegisteredTextGenerator(GeneratorTypeID).IsBound(), TEXT("FTextHistory_TextGenerator::Serialize(): No generator factory function is registered for type \"%s\". Deserialization will fail. Use FText::RegisterTextGenerator() to register a handler."), *GeneratorTypeID.ToString() )
2945       Объявляет — FMemoryWriter ArWriter(GeneratorContents);
2946       Объявляет — FStructuredArchiveFromArchive ArStructuredWriter(ArWriter);
2948       Вызывает TextGenerator->Serialize(ArStructuredWriter.GetSlot().EnterRecord())
2949       Операция — Record << SA_VALUE(TEXT("GeneratorContents"), GeneratorContents)
2951       Если (ArWriter.IsError())
2953         Вызывает BaseArchive.SetError()
```

<a id="sym-1196269"></a>

## TextStringificationUtil::PeekMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 85 · prototype

```
bool TextStringificationUtil::PeekMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196092)

<a id="sym-1196270"></a>

## TextStringificationUtil::PeekInsensitiveMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 86 · prototype

```
bool TextStringificationUtil::PeekInsensitiveMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196093)

<a id="sym-1196271"></a>

## TextStringificationUtil::SkipMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 91 · prototype

```
const TCHAR * TextStringificationUtil::SkipMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196094)

<a id="sym-1196272"></a>

## TextStringificationUtil::SkipInsensitiveMarker

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 92 · prototype

```
const TCHAR * TextStringificationUtil::SkipInsensitiveMarker(const TCHAR * Buffer,const TCHAR * InMarker,const int32 InMarkerLen)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196095)

<a id="sym-1196273"></a>

## TextStringificationUtil::SkipWhitespace

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 95 · prototype

```
const TCHAR * TextStringificationUtil::SkipWhitespace(const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196096)

<a id="sym-1196274"></a>

## TextStringificationUtil::SkipWhitespaceToCharacter

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 98 · prototype

```
const TCHAR * TextStringificationUtil::SkipWhitespaceToCharacter(const TCHAR * Buffer,const TCHAR InChar)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196097)

<a id="sym-1196275"></a>

## TextStringificationUtil::SkipWhitespaceAndCharacter

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 101 · prototype

```
const TCHAR * TextStringificationUtil::SkipWhitespaceAndCharacter(const TCHAR * Buffer,const TCHAR InChar)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196098)

<a id="sym-1196276"></a>

## TextStringificationUtil::ReadNumberFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 104 · prototype

```
const TCHAR * TextStringificationUtil::ReadNumberFromBuffer(const TCHAR * Buffer,FFormatArgumentValue & OutValue)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196099)

<a id="sym-1196277"></a>

## TextStringificationUtil::ReadAlnumFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 107 · prototype

```
const TCHAR * TextStringificationUtil::ReadAlnumFromBuffer(const TCHAR * Buffer,FString & OutValue)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196100)

<a id="sym-1196278"></a>

## TextStringificationUtil::ReadQuotedStringFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 110 · prototype

```
const TCHAR * TextStringificationUtil::ReadQuotedStringFromBuffer(const TCHAR * Buffer,FString & OutStr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196101)

<a id="sym-1196279"></a>

## TextStringificationUtil::ReadScopedEnumFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 114 · function

```
const TCHAR * TextStringificationUtil::ReadScopedEnumFromBuffer(const TCHAR * Buffer,const FString & Scope,T & OutValue)
```

AST · строки 114–131

```
116 Если (PeekInsensitiveMarker(Buffer, *Scope, Scope.Len()))
119   Обновляет Buffer операцией += с Scope.Len()
121   Объявляет — FString EnumValueString;
122   Записывает в Buffer значение ReadAlnumFromBuffer(Buffer, EnumValueString)
124   Если (Buffer && LexTryParseString(OutValue, *EnumValueString))
126     Возвращает Buffer
130 Возвращает nullptr
```

<a id="sym-1196280"></a>

## TextStringificationUtil::WriteScopedEnumToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 134 · function

```
void TextStringificationUtil::WriteScopedEnumToBuffer(FString & Buffer,const TCHAR * Scope,const T Value)
```

AST · строки 134–138

```
136 Обновляет Buffer операцией += с Scope
137 Обновляет Buffer операцией += с LexToString(Value)
```

<a id="sym-1196281"></a>

## FTextHistory::FTextHistory

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 146 · prototype

```
FTextHistory::FTextHistory()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196282"></a>

## FTextHistory::~FTextHistory

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 147 · prototype

```
FTextHistory::~FTextHistory()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196283"></a>

## FTextHistory::FTextHistory

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 150 · prototype

```
FTextHistory::FTextHistory(const FTextHistory &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1196284"></a>

## FTextHistory::operator =

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 151 · prototype

```
FTextHistory & FTextHistory::operator =(FTextHistory &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1196285"></a>

## FTextHistory::AddRef

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 154 · function

```
void FTextHistory::AddRef() const
```

AST · строки 154–154

```
154 Вызывает TRefCountingMixin<FTextHistory>::AddRef()
```

<a id="sym-1196286"></a>

## FTextHistory::Release

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 155 · function

```
FReturnedRefCountValue FTextHistory::Release() const
```

AST · строки 155–155

```
155 Возвращает TRefCountingMixin<FTextHistory>::Release()
```

<a id="sym-1196287"></a>

## FTextHistory::GetRefCount

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 156 · function

```
FReturnedRefCountValue FTextHistory::GetRefCount() const
```

AST · строки 156–156

```
156 Возвращает TRefCountingMixin<FTextHistory>::GetRefCount()
```

<a id="sym-1196288"></a>

## FTextHistory::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 159 · function

```
const FString & FTextHistory::GetSourceString() const
```

Возвращает результат GetDisplayString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–159

```
159 Возвращает GetDisplayString()
```

<a id="sym-1196289"></a>

## FTextHistory::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 160 · function

```
FTextConstDisplayStringPtr FTextHistory::GetLocalizedString() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 160–160

```
160 Возвращает nullptr
```

<a id="sym-1196290"></a>

## FTextHistory::GetGlobalHistoryRevision

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 161 · prototype

```
uint16 FTextHistory::GetGlobalHistoryRevision() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196121)

<a id="sym-1196291"></a>

## FTextHistory::GetLocalHistoryRevision

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 162 · prototype

```
uint16 FTextHistory::GetLocalHistoryRevision() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196122)

<a id="sym-1196292"></a>

## FTextHistory::GetTextHistory

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 163 · function

```
const FTextHistory & FTextHistory::GetTextHistory() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 163–163

```
163 Возвращает *this
```

<a id="sym-1196293"></a>

## FTextHistory::GetMutableTextHistory

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 164 · function

```
FTextHistory & FTextHistory::GetMutableTextHistory()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 164–164

```
164 Возвращает *this
```

<a id="sym-1196294"></a>

## FTextHistory::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 167 · prototype

```
ETextHistoryType FTextHistory::GetType() const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196295"></a>

## FTextHistory::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 172 · function

```
FTextId FTextHistory::GetTextId() const
```

Возвращает результат FTextId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает FTextId()
```

<a id="sym-1196296"></a>

## FTextHistory::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 177 · prototype

```
FString FTextHistory::BuildInvariantDisplayString() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196297"></a>

## FTextHistory::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 183 · prototype

```
bool FTextHistory::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196298"></a>

## FTextHistory::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 186 · prototype

```
void FTextHistory::Serialize(FStructuredArchive::FRecord Record)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196299"></a>

## FTextHistory::StaticShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 192 · function

```
bool FTextHistory::StaticShouldReadFromBuffer(const TCHAR * Buffer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–192

```
192 Возвращает false
```

<a id="sym-1196300"></a>

## FTextHistory::ShouldReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 193 · function

```
bool FTextHistory::ShouldReadFromBuffer(const TCHAR * Buffer) const
```

Возвращает результат StaticShouldReadFromBuffer с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает StaticShouldReadFromBuffer(Buffer)
```

<a id="sym-1196301"></a>

## FTextHistory::ReadFromBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 205 · function

```
const TCHAR * FTextHistory::ReadFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 205–205

```
205 Возвращает nullptr
```

<a id="sym-1196302"></a>

## FTextHistory::WriteToBuffer

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 216 · function

```
bool FTextHistory::WriteToBuffer(FString & Buffer,const bool bStripPackageNamespace) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 216–216

```
216 Возвращает false
```

<a id="sym-1196303"></a>

## FTextHistory::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 219 · function

```
void FTextHistory::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1196304"></a>

## FTextHistory::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 222 · function

```
bool FTextHistory::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 222–222

```
222 Возвращает false
```

<a id="sym-1196305"></a>

## FTextHistory::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 225 · prototype

```
const FString & FTextHistory::GetDevNotes() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196120)

<a id="sym-1196306"></a>

## FTextHistory::UpdateDisplayStringIfOutOfDate

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 229 · prototype

```
void FTextHistory::UpdateDisplayStringIfOutOfDate()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196123)

Комментарий исходника

```
Update the display string if the history is out-of-date
```

<a id="sym-1196307"></a>

## FTextHistory::CanUpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 233 · function

```
bool FTextHistory::CanUpdateDisplayString()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-1196308"></a>

## FTextHistory::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 236 · prototype

```
void FTextHistory::UpdateDisplayString()
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196309"></a>

## FTextHistory::MarkDisplayStringOutOfDate

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 239 · prototype

```
void FTextHistory::MarkDisplayStringOutOfDate()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196124)

Комментарий исходника

```
Mark the history revisions as out-of-date
```

<a id="sym-1196310"></a>

## FTextHistory::MarkDisplayStringUpToDate

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 242 · prototype

```
void FTextHistory::MarkDisplayStringUpToDate()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196125)

Комментарий исходника

```
Mark the history revisions as up-to-date
```

<a id="sym-1196311"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 257 · prototype

```
FTextHistory_Base::FTextHistory_Base()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196312"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 258 · prototype

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196126)

<a id="sym-1196313"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 259 · prototype

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString,FTextConstDisplayStringPtr && InLocalizedString)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196127)

<a id="sym-1196314"></a>

## FTextHistory_Base::FTextHistory_Base

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 261 · prototype

```
FTextHistory_Base::FTextHistory_Base(const FTextId & InTextId,FString && InSourceString,FString && InDevNotes)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196128)

<a id="sym-1196315"></a>

## FTextHistory_Base::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 266 · function

```
ETextHistoryType FTextHistory_Base::GetType() const
```

AST · строки 266–266

```
266 Возвращает ETextHistoryType::Base
```

<a id="sym-1196316"></a>

## FTextHistory_Base::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 267 · prototype

```
FTextId FTextHistory_Base::GetTextId() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196129)

<a id="sym-1196317"></a>

## FTextHistory_Base::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 268 · prototype

```
FTextConstDisplayStringPtr FTextHistory_Base::GetLocalizedString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196130)

<a id="sym-1196318"></a>

## FTextHistory_Base::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 269 · prototype

```
const FString & FTextHistory_Base::GetSourceString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196131)

<a id="sym-1196319"></a>

## FTextHistory_Base::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 270 · prototype

```
const FString & FTextHistory_Base::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196132)

<a id="sym-1196320"></a>

## FTextHistory_Base::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 271 · prototype

```
FString FTextHistory_Base::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196133)

<a id="sym-1196321"></a>

## FTextHistory_Base::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 272 · prototype

```
bool FTextHistory_Base::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196134)

<a id="sym-1196322"></a>

## FTextHistory_Base::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 273 · prototype

```
void FTextHistory_Base::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196135)

<a id="sym-1196323"></a>

## FTextHistory_Base::CanUpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 274 · prototype

```
bool FTextHistory_Base::CanUpdateDisplayString()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196136)

<a id="sym-1196324"></a>

## FTextHistory_Base::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 275 · prototype

```
void FTextHistory_Base::UpdateDisplayString()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196137)

<a id="sym-1196325"></a>

## FTextHistory_Base::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 277 · prototype

```
const FString & FTextHistory_Base::GetDevNotes() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196138)

<a id="sym-1196326"></a>

## FTextHistory_Generated::FTextHistory_Generated

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 299 · prototype

```
FTextHistory_Generated::FTextHistory_Generated()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196327"></a>

## FTextHistory_Generated::FTextHistory_Generated

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 300 · prototype

```
FTextHistory_Generated::FTextHistory_Generated(FString && InDisplayString)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196142)

<a id="sym-1196328"></a>

## FTextHistory_Generated::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 303 · function

```
FTextId FTextHistory_Generated::GetTextId() const
```

Возвращает результат FTextId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает FTextId()
```

<a id="sym-1196329"></a>

## FTextHistory_Generated::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 304 · prototype

```
const FString & FTextHistory_Generated::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196143)

<a id="sym-1196330"></a>

## FTextHistory_Generated::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 305 · prototype

```
void FTextHistory_Generated::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196144)

<a id="sym-1196331"></a>

## FTextHistory_Generated::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 306 · prototype

```
void FTextHistory_Generated::UpdateDisplayString()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196145)

<a id="sym-1196332"></a>

## FTextHistory_Generated::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 313 · prototype

```
FString FTextHistory_Generated::BuildLocalizedDisplayString() const
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1196333"></a>

## FTextHistory_NamedFormat::FTextHistory_NamedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 323 · prototype

```
FTextHistory_NamedFormat::FTextHistory_NamedFormat()
```

Явное объявление · строки 323–323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196334"></a>

## FTextHistory_NamedFormat::FTextHistory_NamedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 324 · prototype

```
FTextHistory_NamedFormat::FTextHistory_NamedFormat(FString && InDisplayString,FTextFormat && InSourceFmt,FFormatNamedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196146)

<a id="sym-1196335"></a>

## FTextHistory_NamedFormat::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 328 · function

```
ETextHistoryType FTextHistory_NamedFormat::GetType() const
```

AST · строки 328–328

```
328 Возвращает ETextHistoryType::NamedFormat
```

<a id="sym-1196336"></a>

## FTextHistory_NamedFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 329 · prototype

```
bool FTextHistory_NamedFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196147)

<a id="sym-1196337"></a>

## FTextHistory_NamedFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 330 · prototype

```
FString FTextHistory_NamedFormat::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196148)

<a id="sym-1196338"></a>

## FTextHistory_NamedFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 331 · prototype

```
FString FTextHistory_NamedFormat::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196149)

<a id="sym-1196339"></a>

## FTextHistory_NamedFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 332 · prototype

```
void FTextHistory_NamedFormat::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196150)

<a id="sym-1196340"></a>

## FTextHistory_NamedFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 333 · prototype

```
void FTextHistory_NamedFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196155)

<a id="sym-1196341"></a>

## FTextHistory_OrderedFormat::FTextHistory_OrderedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 347 · prototype

```
FTextHistory_OrderedFormat::FTextHistory_OrderedFormat()
```

Явное объявление · строки 347–347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196342"></a>

## FTextHistory_OrderedFormat::FTextHistory_OrderedFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 348 · prototype

```
FTextHistory_OrderedFormat::FTextHistory_OrderedFormat(FString && InDisplayString,FTextFormat && InSourceFmt,FFormatOrderedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196156)

<a id="sym-1196343"></a>

## FTextHistory_OrderedFormat::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 352 · function

```
ETextHistoryType FTextHistory_OrderedFormat::GetType() const
```

AST · строки 352–352

```
352 Возвращает ETextHistoryType::OrderedFormat
```

<a id="sym-1196344"></a>

## FTextHistory_OrderedFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 353 · prototype

```
bool FTextHistory_OrderedFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196157)

<a id="sym-1196345"></a>

## FTextHistory_OrderedFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 354 · prototype

```
FString FTextHistory_OrderedFormat::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196158)

<a id="sym-1196346"></a>

## FTextHistory_OrderedFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 355 · prototype

```
FString FTextHistory_OrderedFormat::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196159)

<a id="sym-1196347"></a>

## FTextHistory_OrderedFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 356 · prototype

```
void FTextHistory_OrderedFormat::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196160)

<a id="sym-1196348"></a>

## FTextHistory_OrderedFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 357 · prototype

```
void FTextHistory_OrderedFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196165)

<a id="sym-1196349"></a>

## FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 371 · prototype

```
FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat()
```

Явное объявление · строки 371–371

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196350"></a>

## FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 372 · prototype

```
FTextHistory_ArgumentDataFormat::FTextHistory_ArgumentDataFormat(FString && InDisplayString,FTextFormat && InSourceFmt,TArray<FFormatArgumentData> && InArguments)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196166)

<a id="sym-1196351"></a>

## FTextHistory_ArgumentDataFormat::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 376 · function

```
ETextHistoryType FTextHistory_ArgumentDataFormat::GetType() const
```

AST · строки 376–376

```
376 Возвращает ETextHistoryType::ArgumentFormat
```

<a id="sym-1196352"></a>

## FTextHistory_ArgumentDataFormat::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 377 · prototype

```
bool FTextHistory_ArgumentDataFormat::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196167)

<a id="sym-1196353"></a>

## FTextHistory_ArgumentDataFormat::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 378 · prototype

```
FString FTextHistory_ArgumentDataFormat::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196168)

<a id="sym-1196354"></a>

## FTextHistory_ArgumentDataFormat::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 379 · prototype

```
FString FTextHistory_ArgumentDataFormat::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196169)

<a id="sym-1196355"></a>

## FTextHistory_ArgumentDataFormat::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 380 · prototype

```
void FTextHistory_ArgumentDataFormat::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196170)

<a id="sym-1196356"></a>

## FTextHistory_ArgumentDataFormat::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 381 · prototype

```
void FTextHistory_ArgumentDataFormat::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196175)

<a id="sym-1196357"></a>

## FTextHistory_FormatNumber::FTextHistory_FormatNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 395 · prototype

```
FTextHistory_FormatNumber::FTextHistory_FormatNumber()
```

Явное объявление · строки 395–395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196358"></a>

## FTextHistory_FormatNumber::FTextHistory_FormatNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 396 · prototype

```
FTextHistory_FormatNumber::FTextHistory_FormatNumber(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196176)

<a id="sym-1196359"></a>

## FTextHistory_FormatNumber::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 399 · prototype

```
bool FTextHistory_FormatNumber::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196177)

Комментарий исходника

```
~ Begin FTextHistory Interface
```

<a id="sym-1196360"></a>

## FTextHistory_FormatNumber::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 400 · prototype

```
void FTextHistory_FormatNumber::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196178)

<a id="sym-1196361"></a>

## FTextHistory_FormatNumber::BuildNumericDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 405 · prototype

```
FString FTextHistory_FormatNumber::BuildNumericDisplayString(const FDecimalNumberFormattingRules & InFormattingRules,const int32 InValueMultiplier=1) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196179)

Комментарий исходника

```
Build the numeric display string using the given formatting rules
```

<a id="sym-1196362"></a>

## FTextHistory_AsNumber::FTextHistory_AsNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 419 · prototype

```
FTextHistory_AsNumber::FTextHistory_AsNumber()
```

Явное объявление · строки 419–419

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196363"></a>

## FTextHistory_AsNumber::FTextHistory_AsNumber

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 420 · prototype

```
FTextHistory_AsNumber::FTextHistory_AsNumber(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196180)

<a id="sym-1196364"></a>

## FTextHistory_AsNumber::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 424 · function

```
ETextHistoryType FTextHistory_AsNumber::GetType() const
```

AST · строки 424–424

```
424 Возвращает ETextHistoryType::AsNumber
```

<a id="sym-1196365"></a>

## FTextHistory_AsNumber::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 425 · prototype

```
FString FTextHistory_AsNumber::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196181)

<a id="sym-1196366"></a>

## FTextHistory_AsNumber::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 426 · prototype

```
FString FTextHistory_AsNumber::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196182)

<a id="sym-1196367"></a>

## FTextHistory_AsNumber::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 427 · prototype

```
void FTextHistory_AsNumber::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196183)

<a id="sym-1196368"></a>

## FTextHistory_AsNumber::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 428 · prototype

```
bool FTextHistory_AsNumber::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196187)

<a id="sym-1196369"></a>

## FTextHistory_AsPercent::FTextHistory_AsPercent

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 436 · prototype

```
FTextHistory_AsPercent::FTextHistory_AsPercent()
```

Явное объявление · строки 436–436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196370"></a>

## FTextHistory_AsPercent::FTextHistory_AsPercent

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 437 · prototype

```
FTextHistory_AsPercent::FTextHistory_AsPercent(FString && InDisplayString,FFormatArgumentValue InSourceValue,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196188)

<a id="sym-1196371"></a>

## FTextHistory_AsPercent::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 441 · function

```
ETextHistoryType FTextHistory_AsPercent::GetType() const
```

AST · строки 441–441

```
441 Возвращает ETextHistoryType::AsPercent
```

<a id="sym-1196372"></a>

## FTextHistory_AsPercent::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 442 · prototype

```
FString FTextHistory_AsPercent::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196189)

<a id="sym-1196373"></a>

## FTextHistory_AsPercent::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 443 · prototype

```
FString FTextHistory_AsPercent::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196190)

<a id="sym-1196374"></a>

## FTextHistory_AsPercent::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 444 · prototype

```
void FTextHistory_AsPercent::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196191)

<a id="sym-1196375"></a>

## FTextHistory_AsPercent::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 445 · prototype

```
bool FTextHistory_AsPercent::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196195)

<a id="sym-1196376"></a>

## FTextHistory_AsCurrency::FTextHistory_AsCurrency

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 453 · prototype

```
FTextHistory_AsCurrency::FTextHistory_AsCurrency()
```

Явное объявление · строки 453–453

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196377"></a>

## FTextHistory_AsCurrency::FTextHistory_AsCurrency

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 454 · prototype

```
FTextHistory_AsCurrency::FTextHistory_AsCurrency(FString && InDisplayString,FFormatArgumentValue InSourceValue,FString InCurrencyCode,const FNumberFormattingOptions * const InFormatOptions,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196196)

<a id="sym-1196378"></a>

## FTextHistory_AsCurrency::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 458 · function

```
ETextHistoryType FTextHistory_AsCurrency::GetType() const
```

AST · строки 458–458

```
458 Возвращает ETextHistoryType::AsCurrency
```

<a id="sym-1196379"></a>

## FTextHistory_AsCurrency::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 459 · prototype

```
FString FTextHistory_AsCurrency::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196197)

<a id="sym-1196380"></a>

## FTextHistory_AsCurrency::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 460 · prototype

```
FString FTextHistory_AsCurrency::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196198)

<a id="sym-1196381"></a>

## FTextHistory_AsCurrency::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 461 · prototype

```
void FTextHistory_AsCurrency::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196199)

<a id="sym-1196382"></a>

## FTextHistory_AsDate::FTextHistory_AsDate

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 473 · prototype

```
FTextHistory_AsDate::FTextHistory_AsDate()
```

Явное объявление · строки 473–473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196383"></a>

## FTextHistory_AsDate::FTextHistory_AsDate

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 474 · prototype

```
FTextHistory_AsDate::FTextHistory_AsDate(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InDateStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196203)

<a id="sym-1196384"></a>

## FTextHistory_AsDate::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 478 · function

```
ETextHistoryType FTextHistory_AsDate::GetType() const
```

AST · строки 478–478

```
478 Возвращает ETextHistoryType::AsDate
```

<a id="sym-1196385"></a>

## FTextHistory_AsDate::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 479 · prototype

```
bool FTextHistory_AsDate::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196208)

<a id="sym-1196386"></a>

## FTextHistory_AsDate::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 480 · prototype

```
FString FTextHistory_AsDate::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196209)

<a id="sym-1196387"></a>

## FTextHistory_AsDate::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 481 · prototype

```
FString FTextHistory_AsDate::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196210)

<a id="sym-1196388"></a>

## FTextHistory_AsDate::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 482 · prototype

```
void FTextHistory_AsDate::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196204)

<a id="sym-1196389"></a>

## FTextHistory_AsTime::FTextHistory_AsTime

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 500 · prototype

```
FTextHistory_AsTime::FTextHistory_AsTime()
```

Явное объявление · строки 500–500

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196390"></a>

## FTextHistory_AsTime::FTextHistory_AsTime

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 501 · prototype

```
FTextHistory_AsTime::FTextHistory_AsTime(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InTimeStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196211)

<a id="sym-1196391"></a>

## FTextHistory_AsTime::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 505 · function

```
ETextHistoryType FTextHistory_AsTime::GetType() const
```

AST · строки 505–505

```
505 Возвращает ETextHistoryType::AsTime
```

<a id="sym-1196392"></a>

## FTextHistory_AsTime::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 506 · prototype

```
bool FTextHistory_AsTime::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196216)

<a id="sym-1196393"></a>

## FTextHistory_AsTime::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 507 · prototype

```
FString FTextHistory_AsTime::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196217)

<a id="sym-1196394"></a>

## FTextHistory_AsTime::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 508 · prototype

```
FString FTextHistory_AsTime::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196218)

<a id="sym-1196395"></a>

## FTextHistory_AsTime::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 509 · prototype

```
void FTextHistory_AsTime::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196212)

<a id="sym-1196396"></a>

## FTextHistory_AsDateTime::FTextHistory_AsDateTime

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 527 · prototype

```
FTextHistory_AsDateTime::FTextHistory_AsDateTime()
```

Явное объявление · строки 527–527

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196397"></a>

## FTextHistory_AsDateTime::FTextHistory_AsDateTime

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 528 · prototype

```
FTextHistory_AsDateTime::FTextHistory_AsDateTime(FString && InDisplayString,FDateTime InSourceDateTime,const EDateTimeStyle::Type InDateStyle,const EDateTimeStyle::Type InTimeStyle,FString InTimeZone,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196219)

<a id="sym-1196398"></a>

## FTextHistory_AsDateTime::FTextHistory_AsDateTime

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 529 · prototype

```
FTextHistory_AsDateTime::FTextHistory_AsDateTime(FString && InDisplayString,FDateTime InSourceDateTime,FString InCustomPattern,FString InTimeZone,FCulturePtr InTargetCulture)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196220)

<a id="sym-1196399"></a>

## FTextHistory_AsDateTime::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 533 · function

```
ETextHistoryType FTextHistory_AsDateTime::GetType() const
```

AST · строки 533–533

```
533 Возвращает ETextHistoryType::AsDateTime
```

<a id="sym-1196400"></a>

## FTextHistory_AsDateTime::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 534 · prototype

```
bool FTextHistory_AsDateTime::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196225)

<a id="sym-1196401"></a>

## FTextHistory_AsDateTime::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 535 · prototype

```
FString FTextHistory_AsDateTime::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196226)

<a id="sym-1196402"></a>

## FTextHistory_AsDateTime::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 536 · prototype

```
FString FTextHistory_AsDateTime::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196227)

<a id="sym-1196403"></a>

## FTextHistory_AsDateTime::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 537 · prototype

```
void FTextHistory_AsDateTime::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196221)

<a id="sym-1196404"></a>

## FTextHistory_Transform::FTextHistory_Transform

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 567 · prototype

```
FTextHistory_Transform::FTextHistory_Transform()
```

Явное объявление · строки 567–567

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196405"></a>

## FTextHistory_Transform::FTextHistory_Transform

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 568 · prototype

```
FTextHistory_Transform::FTextHistory_Transform(FString && InDisplayString,FText InSourceText,const ETransformType InTransformType)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196228)

<a id="sym-1196406"></a>

## FTextHistory_Transform::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 572 · function

```
ETextHistoryType FTextHistory_Transform::GetType() const
```

AST · строки 572–572

```
572 Возвращает ETextHistoryType::Transform
```

<a id="sym-1196407"></a>

## FTextHistory_Transform::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 573 · prototype

```
bool FTextHistory_Transform::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196233)

<a id="sym-1196408"></a>

## FTextHistory_Transform::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 574 · prototype

```
FString FTextHistory_Transform::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196234)

<a id="sym-1196409"></a>

## FTextHistory_Transform::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 575 · prototype

```
FString FTextHistory_Transform::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196235)

<a id="sym-1196410"></a>

## FTextHistory_Transform::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 576 · prototype

```
void FTextHistory_Transform::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196229)

<a id="sym-1196411"></a>

## FTextHistory_Transform::GetHistoricFormatData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 577 · prototype

```
void FTextHistory_Transform::GetHistoricFormatData(const FText & InText,TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196236)

<a id="sym-1196412"></a>

## FTextHistory_Transform::GetHistoricNumericData

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 578 · prototype

```
bool FTextHistory_Transform::GetHistoricNumericData(const FText & InText,FHistoricTextNumericData & OutHistoricNumericData) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196237)

<a id="sym-1196413"></a>

## FTextHistory_Transform::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 580 · prototype

```
const FString & FTextHistory_Transform::GetDevNotes() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196238)

<a id="sym-1196414"></a>

## FTextHistory_StringTableEntry::FTextHistory_StringTableEntry

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 595 · prototype

```
FTextHistory_StringTableEntry::FTextHistory_StringTableEntry()
```

Явное объявление · строки 595–595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196415"></a>

## FTextHistory_StringTableEntry::FTextHistory_StringTableEntry

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 596 · prototype

```
FTextHistory_StringTableEntry::FTextHistory_StringTableEntry(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196239)

<a id="sym-1196416"></a>

## FTextHistory_StringTableEntry::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 600 · function

```
ETextHistoryType FTextHistory_StringTableEntry::GetType() const
```

AST · строки 600–600

```
600 Возвращает ETextHistoryType::StringTableEntry
```

<a id="sym-1196417"></a>

## FTextHistory_StringTableEntry::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 601 · prototype

```
FTextId FTextHistory_StringTableEntry::GetTextId() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196240)

<a id="sym-1196418"></a>

## FTextHistory_StringTableEntry::GetLocalizedString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 602 · prototype

```
FTextConstDisplayStringPtr FTextHistory_StringTableEntry::GetLocalizedString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196241)

<a id="sym-1196419"></a>

## FTextHistory_StringTableEntry::GetSourceString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 603 · prototype

```
const FString & FTextHistory_StringTableEntry::GetSourceString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196242)

<a id="sym-1196420"></a>

## FTextHistory_StringTableEntry::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 604 · prototype

```
const FString & FTextHistory_StringTableEntry::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196243)

<a id="sym-1196421"></a>

## FTextHistory_StringTableEntry::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 605 · prototype

```
FString FTextHistory_StringTableEntry::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196244)

<a id="sym-1196422"></a>

## FTextHistory_StringTableEntry::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 606 · prototype

```
bool FTextHistory_StringTableEntry::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196245)

<a id="sym-1196423"></a>

## FTextHistory_StringTableEntry::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 607 · prototype

```
void FTextHistory_StringTableEntry::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196247)

<a id="sym-1196424"></a>

## FTextHistory_StringTableEntry::UpdateDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 608 · prototype

```
void FTextHistory_StringTableEntry::UpdateDisplayString()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196248)

<a id="sym-1196425"></a>

## FTextHistory_StringTableEntry::GetDevNotes

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 610 · prototype

```
const FString & FTextHistory_StringTableEntry::GetDevNotes() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196249)

<a id="sym-1196426"></a>

## FTextHistory_StringTableEntry::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 614 · prototype

```
void FTextHistory_StringTableEntry::GetTableIdAndKey(FName & OutTableId,FTextKey & OutKey) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196246)

<a id="sym-1196427"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::Initialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 632 · prototype

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::Initialize(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196253)

Комментарий исходника

```
Initialize this data, immediately starting an asset load if required and possible
```

<a id="sym-1196428"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::IsIdentical

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 635 · prototype

```
bool FTextHistory_StringTableEntry::FStringTableReferenceData::IsIdentical(const FStringTableReferenceData & Other) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196254)

Комментарий исходника

```
Check whether this instance is considered identical to the other instance
```

<a id="sym-1196429"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 638 · prototype

```
FName FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableId() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196255)

Комментарий исходника

```
Get the string table ID being referenced
```

<a id="sym-1196430"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetKey

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 641 · prototype

```
FTextKey FTextHistory_StringTableEntry::FStringTableReferenceData::GetKey() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196256)

Комментарий исходника

```
Get the key within the string table being referenced
```

<a id="sym-1196431"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableIdAndKey

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 644 · prototype

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::GetTableIdAndKey(FName & OutTableId,FTextKey & OutKey) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196257)

Комментарий исходника

```
Get the table ID and key within it that are being referenced
```

<a id="sym-1196432"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::CollectStringTableAssetReferences

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 647 · prototype

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::CollectStringTableAssetReferences(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196259)

Комментарий исходника

```
Collect any string table asset references
```

<a id="sym-1196433"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::GetTextId

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 650 · prototype

```
FTextId FTextHistory_StringTableEntry::FStringTableReferenceData::GetTextId()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196258)

Комментарий исходника

```
Get the localized ID of this string table (if any).
```

<a id="sym-1196434"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveStringTableEntry

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 653 · prototype

```
FStringTableEntryConstPtr FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveStringTableEntry()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196260)

Комментарий исходника

```
Resolve the string table pointer, potentially re-caching it if it's missing or stale
```

<a id="sym-1196435"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 656 · prototype

```
FTextConstDisplayStringPtr FTextHistory_StringTableEntry::FStringTableReferenceData::ResolveDisplayString(const bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196261)

Комментарий исходника

```
Resolve the display string pointer, potentially re-caching it if the string table entry is missing or stale
```

<a id="sym-1196436"></a>

## FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 660 · prototype

```
void FTextHistory_StringTableEntry::FStringTableReferenceData::ConditionalBeginAssetLoad()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196262)

Комментарий исходника

```
Begin an asset load if required and possible
```

<a id="sym-1196437"></a>

## FTextHistory_TextGenerator::FTextHistory_TextGenerator

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 691 · prototype

```
FTextHistory_TextGenerator::FTextHistory_TextGenerator()
```

Явное объявление · строки 691–691

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196438"></a>

## FTextHistory_TextGenerator::FTextHistory_TextGenerator

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 692 · prototype

```
FTextHistory_TextGenerator::FTextHistory_TextGenerator(FString && InDisplayString,const TSharedRef<ITextGenerator> & InTextGenerator)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196264)

<a id="sym-1196439"></a>

## FTextHistory_TextGenerator::GetType

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 695 · function

```
ETextHistoryType FTextHistory_TextGenerator::GetType() const
```

AST · строки 695–695

```
695 Возвращает ETextHistoryType::TextGenerator
```

<a id="sym-1196440"></a>

## FTextHistory_TextGenerator::IdenticalTo

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 696 · prototype

```
bool FTextHistory_TextGenerator::IdenticalTo(const FTextHistory & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196265)

<a id="sym-1196441"></a>

## FTextHistory_TextGenerator::BuildLocalizedDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 697 · prototype

```
FString FTextHistory_TextGenerator::BuildLocalizedDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196266)

<a id="sym-1196442"></a>

## FTextHistory_TextGenerator::BuildInvariantDisplayString

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 698 · prototype

```
FString FTextHistory_TextGenerator::BuildInvariantDisplayString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196267)

<a id="sym-1196443"></a>

## FTextHistory_TextGenerator::Serialize

Source/Runtime/Core/Private/Internationalization/TextHistory.h, строка 699 · prototype

```
void FTextHistory_TextGenerator::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196268)

<a id="sym-1196444"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextKey,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1196445"></a>

## TChunkedPackedArray::Add

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 58 · function

```
int32 TChunkedPackedArray::Add(const uint32 ElementSize)
```

AST · строки 58–71

```
60 Если (Chunks.Num() == 0 || ChunkCursors[Chunks.Num() - 1] + ElementSize > BytesPerChunk)
62   Вызывает AllocateNewChunk()
65 Объявляет — const uint32 CurrentChunk = Chunks.Num() - 1;
66 Объявляет — int32 ResultIndex = (CurrentChunk << ChunkCursorBits) | ChunkCursors[CurrentChunk];
67 Обновляет ChunkCursors[CurrentChunk] операцией += с ElementSize
68 Операция — Count++
70 Возвращает ResultIndex
```

<a id="sym-1196446"></a>

## TChunkedPackedArray::GetFirstIndex

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 73 · function

```
int32 TChunkedPackedArray::GetFirstIndex() const
```

AST · строки 73–76

```
75 Возвращает Num() > 0 ? 0 : INDEX_NONE
```

<a id="sym-1196447"></a>

## TChunkedPackedArray::GetNextIndex

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 78 · function

```
int32 TChunkedPackedArray::GetNextIndex(const int32 ElementIndex,const uint32 ElementSize) const
```

AST · строки 78–91

```
80 Объявляет — uint32 ChunkIndex = ElementIndex >> ChunkCursorBits;
81 Объявляет — uint32 ChunkCursor = ElementIndex & ((1 << ChunkCursorBits) - 1);
83 Обновляет ChunkCursor операцией += с ElementSize
85 Если (ChunkCursor >= ChunkCursors[ChunkIndex])
87   Операция — ChunkIndex++
88   Записывает в ChunkCursor значение 0
90 Возвращает (ChunkIndex << ChunkCursorBits) | ChunkCursor
```

<a id="sym-1196448"></a>

## TChunkedPackedArray::Get

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 93 · function

```
InElementType & TChunkedPackedArray::Get(const int32 ElementIndex) const
```

Границы Ctags · строки 93–99

```
95 Объявляет — uint32 ChunkIndex = ElementIndex >> ChunkCursorBits;
96 Объявляет — uint32 ChunkCursor = ElementIndex & ((1 << ChunkCursorBits) - 1);
98 Возвращает *reinterpret_cast<InElementType*>(&Chunks[ChunkIndex][ChunkCursor])
```

<a id="sym-1196449"></a>

## TChunkedPackedArray::Num

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 101 · function

```
uint32 TChunkedPackedArray::Num() const
```

AST · строки 101–104

```
103 Возвращает Count
```

<a id="sym-1196450"></a>

## TChunkedPackedArray::~TChunkedPackedArray

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 106 · function

```
TChunkedPackedArray::~TChunkedPackedArray()
```

AST · строки 106–112

```
108 Перебор — for(uint8* Chunk : Chunks)
110   Вызывает FMemory::Free(Chunk)
```

<a id="sym-1196451"></a>

## TChunkedPackedArray::AllocateNewChunk

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 119 · function

```
void TChunkedPackedArray::AllocateNewChunk()
```

AST · строки 119–123

```
121 Вызывает Chunks.Add(static_cast<uint8*>(FMemory::Malloc(BytesPerChunk, 8)))
122 Вызывает ChunkCursors.Add(0)
```

<a id="sym-1196452"></a>

## FTextKeyState::FTextKeyState

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 129 · function

```
FTextKeyState::FTextKeyState()
```

AST · строки 129–133

```
132 Объявляет — UE::Core::EVisualizerDebuggingStateResult Result = UE::Core::FVisualizerDebuggingState::Assign(FGuid(0xd31281c0, 0x182b4419, 0x814e25be, 0x4b7e7b41), this);
```

<a id="sym-1196453"></a>

## FTextKeyState::FindOrAdd

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 135 · function

```
void FTextKeyState::FindOrAdd(FStringView InStr,FTextKey & OutTextKey)
```

AST с фрагментами · строки 135–148

```
137 Вызывает check(!InStr.IsEmpty())
140 Объявляет — const uint32 StrHash = TextKeyUtil::HashString(InStr);
144 Операция — UE_AUTORTFM_OPEN { FindOrAddImpl(InStr, StrHash, OutTextKey); }
```

<a id="sym-1196454"></a>

## FTextKeyState::FindOrAdd

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 150 · function

```
void FTextKeyState::FindOrAdd(FStringView InStr,const uint32 InStrHash,FTextKey & OutTextKey)
```

AST с фрагментами · строки 150–160

```
152 Вызывает check(!InStr.IsEmpty())
156 Операция — UE_AUTORTFM_OPEN { FindOrAddImpl(InStr, InStrHash, OutTextKey); }
```

<a id="sym-1196455"></a>

## FTextKeyState::AppendStringByIndex

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 162 · function

```
void FTextKeyState::AppendStringByIndex(const int32 InIndex,FString & Out) const
```

AST · строки 162–177

```
164 Вызывает check(InIndex != INDEX_NONE)
166 Объявляет — UE::TReadScopeLock ScopeLock(DataRW);
168 Объявляет — const FKeyData& KeyData = KeyDataAllocations.Get(InIndex);
169 Если (KeyData.IsStringView())
171   Обновляет Out операцией += с KeyData.AsStringView()
173 Иначе
175   Вызывает KeyData.AsGuid().AppendString(Out, EGuidFormats::Digits)
```

<a id="sym-1196456"></a>

## FTextKeyState::AppendStringByIndex

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 179 · function

```
void FTextKeyState::AppendStringByIndex(const int32 InIndex,FStringBuilderBase & Out) const
```

AST · строки 179–194

```
181 Вызывает check(InIndex != INDEX_NONE)
183 Объявляет — UE::TReadScopeLock ScopeLock(DataRW);
185 Объявляет — const FKeyData& KeyData = KeyDataAllocations.Get(InIndex);
186 Если (KeyData.IsStringView())
188   Обновляет Out операцией += с KeyData.AsStringView()
190 Иначе
192   Вызывает KeyData.AsGuid().AppendString(Out, EGuidFormats::Digits)
```

<a id="sym-1196457"></a>

## FTextKeyState::GetHashByIndex

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 196 · function

```
uint32 FTextKeyState::GetHashByIndex(const int32 InIndex) const
```

AST · строки 196–204

```
198 Вызывает check(InIndex != INDEX_NONE)
200 Объявляет — UE::TReadScopeLock ScopeLock(DataRW);
202 Объявляет — const FKeyData& KeyData = KeyDataAllocations.Get(InIndex);
203 Возвращает KeyData.StrHash
```

<a id="sym-1196458"></a>

## FTextKeyState::Shrink

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 206 · function

```
void FTextKeyState::Shrink()
```

AST · строки 206–209

```
207 Пустое тело функции.
```

<a id="sym-1196459"></a>

## FTextKeyState::GetState

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 211 · function

```
FTextKeyState & FTextKeyState::GetState()
```

Границы Ctags · строки 211–214

```
213 Возвращает TLazySingleton<FTextKeyState>::Get()
```

<a id="sym-1196460"></a>

## FTextKeyState::TearDown

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 216 · function

```
void FTextKeyState::TearDown()
```

AST · строки 216–219

```
218 Возвращает TLazySingleton<FTextKeyState>::TearDown()
```

<a id="sym-1196461"></a>

## FTextKeyState::FKeyDataView::FKeyDataView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 225 · function

```
FTextKeyState::FKeyDataView::FKeyDataView(FTextKeyStringView InStr,const uint32 InStrHash)
```

AST · строки 225–230

```
226 Инициализирует — : StrLen(InStr.Len()) , StrHash(InStrHash) , DataPtr(InStr.GetData())
229 Пустое тело функции.
```

<a id="sym-1196462"></a>

## FTextKeyState::FKeyDataView::FKeyDataView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 232 · function

```
FTextKeyState::FKeyDataView::FKeyDataView(const FGuid & InGuid,const uint32 InStrHash)
```

AST · строки 232–237

```
233 Инициализирует — : StrLen(INDEX_NONE) , StrHash(InStrHash) , DataPtr(&InGuid)
236 Пустое тело функции.
```

<a id="sym-1196463"></a>

## FTextKeyState::FKeyDataView::IsStringView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 239 · function

```
bool FTextKeyState::FKeyDataView::IsStringView() const
```

Результат определяет оператор >= для левого операнда StrLen и правого операнда 0.

AST · строки 239–242

```
241 Возвращает StrLen >= 0
```

<a id="sym-1196464"></a>

## FTextKeyState::FKeyDataView::IsGuid

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 244 · function

```
bool FTextKeyState::FKeyDataView::IsGuid() const
```

Результат определяет оператор == для левого операнда StrLen и правого операнда INDEX_NONE.

AST · строки 244–247

```
246 Возвращает StrLen == INDEX_NONE
```

<a id="sym-1196465"></a>

## FTextKeyState::FKeyDataView::AsStringView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 249 · function

```
FTextKeyStringView FTextKeyState::FKeyDataView::AsStringView() const
```

AST · строки 249–253

```
251 Вызывает checkf(IsStringView(), TEXT("AsStringView called on a FKeyDataView that doesn't reference a string!"))
252 Возвращает FTextKeyStringView(static_cast<const FTextKeyCharType*>(DataPtr), StrLen)
```

<a id="sym-1196466"></a>

## FTextKeyState::FKeyDataView::AsGuid

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 255 · function

```
const FGuid & FTextKeyState::FKeyDataView::AsGuid() const
```

Границы Ctags · строки 255–259

```
257 Вызывает checkf(IsGuid(), TEXT("AsGuid called on a FKeyDataView that doesn't reference a GUID!"))
258 Возвращает *static_cast<const FGuid*>(DataPtr)
```

<a id="sym-1196467"></a>

## FTextKeyState::FKeyData::IsStringView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 272 · function

```
bool FTextKeyState::FKeyData::IsStringView() const
```

Результат определяет оператор >= для левого операнда StrLen и правого операнда 0.

AST · строки 272–275

```
274 Возвращает StrLen >= 0
```

<a id="sym-1196468"></a>

## FTextKeyState::FKeyData::AsStringView

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 277 · function

```
FTextKeyStringView FTextKeyState::FKeyData::AsStringView() const
```

AST · строки 277–281

```
279 Вызывает checkf(IsStringView(), TEXT("AsStringView called on a FKeyData that doesn't reference a string!"))
280 Возвращает FTextKeyStringView(reinterpret_cast<const FTextKeyCharType*>(DataPtr), StrLen)
```

<a id="sym-1196469"></a>

## FTextKeyState::FKeyData::IsGuid

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 283 · function

```
bool FTextKeyState::FKeyData::IsGuid() const
```

Результат определяет оператор == для левого операнда StrLen и правого операнда INDEX_NONE.

AST · строки 283–286

```
285 Возвращает StrLen == INDEX_NONE
```

<a id="sym-1196470"></a>

## FTextKeyState::FKeyData::AsGuid

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 288 · function

```
const FGuid & FTextKeyState::FKeyData::AsGuid() const
```

Границы Ctags · строки 288–292

```
290 Вызывает checkf(IsGuid(), TEXT("AsGuid called on a FKeyData that doesn't reference a GUID!"))
291 Возвращает *reinterpret_cast<const FGuid*>(DataPtr)
```

<a id="sym-1196471"></a>

## operator ==

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 316 · function

```
bool operator ==(const TKeyDataA & A,const TKeyDataB & B)
```

AST · строки 316–329

```
318 Если (A.StrLen == B.StrLen)
320   Если (A.StrLen >= 0)
323     Возвращает FMemory::Memcmp(A.DataPtr, B.DataPtr, A.StrLen * sizeof(FTextKeyCharType)) == 0
326   Возвращает A.AsGuid() == B.AsGuid()
328 Возвращает false
```

<a id="sym-1196472"></a>

## FTextKeyState::FindOrAddImpl

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 331 · function

```
void FTextKeyState::FindOrAddImpl(FStringView InStr,const uint32 InStrHash,FTextKey & OutTextKey)
```

AST с фрагментами · строки 331–379

```
333 Объявляет — int32 Index = INDEX_NONE;
335 Ветка препроцессора — #if UE_TEXTKEY_SPLIT_GUID
336   Объявляет — auto IsCompatibleGuidString = [InStr](FGuid& OutGuid) { // Only checking for EGuidFormats::Digits as that's the default of FGuid::ToString() as used by FText keys
					if (FGuid::ParseExact(InStr, EGuidFormats::Digits, OutGuid))
					{
						// Secondary check that every digit character parsed was uppercase, as ParseExact doesn't separate // the parsing logic for Digits and DigitsLowercase, but we only optimize for uppercase as we need // the String -> TextKey -> String conversion to be lossless for case // We could support other GUID formats if needed, but it would mean tracking what kind of GUID // was parsed so that it could be reconstructed corectly when used with FGuid::ToString for (const TCHAR GuidChar : InStr) { if (!FChar::IsDigit(GuidChar) && !FChar::IsUpper(GuidChar)) { return false; } } return true; } return false; };
359   Объявляет — FGuid KeyGuid;
360   Если (IsCompatibleGuidString(KeyGuid))
362     Объявляет — const FKeyDataView KeyData = FKeyDataView(KeyGuid, InStrHash);
363     Записывает в Index значение FindOrAddData(KeyData)
365   Фрагмент с неоднозначным синтаксисом — else
368 Объявляет — auto ConvertedString = StrCast<FTextKeyCharType>(InStr.GetData(), InStr.Len());
369 Объявляет — const FKeyDataView KeyData = FKeyDataView(FTextKeyStringView(ConvertedString.Get(), ConvertedString.Length()), InStrHash);
370 Записывает в Index значение FindOrAddData(KeyData)
373 Вызывает check(Index != INDEX_NONE)
375 Записывает в OutTextKey.Index значение Index
376 Ветка препроцессора — #if UE_TEXTKEY_STORE_EMBEDDED_HASH
377   Записывает в OutTextKey.StrHash значение InStrHash
```

<a id="sym-1196473"></a>

## FTextKeyState::FindOrAddImpl::__anon7595551e0102

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 338 · function

```
FTextKeyState::FindOrAddImpl::__anon7595551e0102(FGuid& OutGuid)
```

Лямбда AST · строки 338–357

```
337 Захват лямбды — [InStr]
340 Если (FGuid::ParseExact(InStr, EGuidFormats::Digits, OutGuid))
347   Перебор — for (const TCHAR GuidChar : InStr)
349     Если (!FChar::IsDigit(GuidChar) && !FChar::IsUpper(GuidChar))
351       Возвращает false
354   Возвращает true
356 Возвращает false
```

<a id="sym-1196474"></a>

## FTextKeyState::FindOrAddData

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 381 · function

```
int32 FTextKeyState::FindOrAddData(const FKeyDataView & KeyData)
```

AST · строки 381–421

```
384 Объявляет — int32 NumElementsOnRead = 0;
386 Объявляет — UE::TReadScopeLock ScopeLock(DataRW);
388 Если (int32 FoundIndex = KeyDataAllocations.Find(KeyData); FoundIndex != INDEX_NONE)
391   Возвращает FoundIndex
394 Записывает в NumElementsOnRead значение KeyDataAllocations.Num()
399 Объявляет — UE::TWriteScopeLock ScopeLock(DataRW);
401 Если (KeyDataAllocations.Num() > NumElementsOnRead)
404   Если (int32 FoundIndex = KeyDataAllocations.Find(KeyData); FoundIndex != INDEX_NONE)
407     Возвращает FoundIndex
411 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/TextKeys"))
412 Если (KeyData.IsStringView())
414   Возвращает KeyDataAllocations.Add(KeyData.AsStringView(), KeyData.StrHash)
416 Иначе
418   Возвращает KeyDataAllocations.Add(KeyData.AsGuid(), KeyData.StrHash)
```

<a id="sym-1196475"></a>

## FTextKeyState::FKeyDataAllocator::FKeyDataAllocator

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 426 · prototype

```
FTextKeyState::FKeyDataAllocator::FKeyDataAllocator()
```

Явное объявление · строки 426–426

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1196476"></a>

## FTextKeyState::FKeyDataAllocator::~FKeyDataAllocator

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 428 · function

```
FTextKeyState::FKeyDataAllocator::~FKeyDataAllocator()
```

Передаёт управление FreeHash без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает FreeHash()
```

<a id="sym-1196477"></a>

## FTextKeyState::FKeyDataAllocator::Add

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 433 · function

```
int32 FTextKeyState::FKeyDataAllocator::Add(const FTextKeyStringView & InKeyStringView,uint32 StrHash)
```

AST · строки 433–455

```
435 Объявляет — const uint32 DataSizeBytes = InKeyStringView.Len() * sizeof(FTextKeyCharType);
436 Ветка препроцессора — #if UE_TEXTKEY_USE_INLINE_ALLOCATOR
437   Вызывает checkf(DataSizeBytes <= UE_TEXTKEY_MAX_SIZE_BYTES, TEXT("Key string size greater than UE_TEXTKEY_MAX_SIZE_BYTES"))
440 Объявляет — const int32 NewElementIndex = Add(DataSizeBytes, StrHash);
441 Объявляет — FKeyData& KeyData = Elements.Get(NewElementIndex);
443 Ветка препроцессора — #if UE_TEXTKEY_USE_INLINE_ALLOCATOR
444   Записывает в KeyData.StrLen значение static_cast<int16>(InKeyStringView.Len())
445   Вызывает FMemory::Memcpy(KeyData.DataPtr, InKeyStringView.GetData(), DataSizeBytes)
446   Ветка препроцессора — #else
447     Записывает в KeyData.StrLen значение InKeyStringView.Len()
449     Объявляет — void* DataBuffer = GetPersistentLinearAllocator().Allocate(DataSizeBytes, alignof(FTextKeyCharType));
450     Вызывает FMemory::Memcpy(DataBuffer, InKeyStringView.GetData(), DataSizeBytes)
451     Записывает в KeyData.DataPtr значение DataBuffer
454 Возвращает NewElementIndex
```

<a id="sym-1196478"></a>

## FTextKeyState::FKeyDataAllocator::Add

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 457 · function

```
int32 FTextKeyState::FKeyDataAllocator::Add(const FGuid & InKeyGuid,uint32 StrHash)
```

AST · строки 457–473

```
459 Объявляет — constexpr uint32 DataSizeBytes = sizeof(FGuid);
460 Объявляет — const int32 NewElementIndex = Add(DataSizeBytes, StrHash);
462 Объявляет — FKeyData& KeyData = Elements.Get(NewElementIndex);
463 Записывает в KeyData.StrLen значение INDEX_NONE
464 Ветка препроцессора — #if UE_TEXTKEY_USE_INLINE_ALLOCATOR
465   Объявляет — FGuid* GuidPtr = reinterpret_cast<FGuid*>(KeyData.DataPtr);
466   Ветка препроцессора — #else
467     Объявляет — FGuid* GuidPtr = static_cast<FGuid*>(GetPersistentLinearAllocator().Allocate(sizeof(FGuid), alignof(FGuid)));
468     Записывает в KeyData.DataPtr значение GuidPtr
470 Записывает в *GuidPtr значение InKeyGuid
472 Возвращает NewElementIndex
```

<a id="sym-1196479"></a>

## FTextKeyState::FKeyDataAllocator::Find

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 475 · function

```
int32 FTextKeyState::FKeyDataAllocator::Find(const FKeyDataView & InKeyData) const
```

AST · строки 475–494

```
477 Если (HashSize > 0)
479   Объявляет — const uint32 KeyDataHash = InKeyData.StrHash;
480   Объявляет — const uint32 HashIndex = KeyDataHash & (HashSize - 1);
482   Объявляет — int32 ElementIndex = Hash[HashIndex];
483   Цикл с условием — while (ElementIndex != INDEX_NONE)
485     Объявляет — const FKeyData& Element = Elements.Get(ElementIndex);
486     Если (Element == InKeyData)
488       Возвращает ElementIndex
490     Записывает в ElementIndex значение Element.NextElementIndex
493 Возвращает INDEX_NONE
```

<a id="sym-1196480"></a>

## FTextKeyState::FKeyDataAllocator::Get

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 496 · function

```
const FKeyData & FTextKeyState::FKeyDataAllocator::Get(int32 InIndex) const
```

Возвращает результат Elements.Get с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 496–499

```
498 Возвращает Elements.Get(InIndex)
```

<a id="sym-1196481"></a>

## FTextKeyState::FKeyDataAllocator::Num

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 501 · function

```
int32 FTextKeyState::FKeyDataAllocator::Num() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает Elements.Num()
```

<a id="sym-1196482"></a>

## FTextKeyState::FKeyDataAllocator::AllocateHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 507 · function

```
void FTextKeyState::FKeyDataAllocator::AllocateHash()
```

AST · строки 507–514

```
509 Записывает в Hash значение static_cast<int32*>(FMemory::Malloc(HashSize * sizeof(int32)))
510 Цикл — for (uint32 HashIndex = 0; HashIndex < HashSize; ++HashIndex)
512   Записывает в Hash[HashIndex] значение INDEX_NONE
```

<a id="sym-1196483"></a>

## FTextKeyState::FKeyDataAllocator::FreeHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 516 · function

```
void FTextKeyState::FKeyDataAllocator::FreeHash()
```

AST · строки 516–520

```
518 Вызывает FMemory::Free(Hash)
519 Записывает в Hash значение nullptr
```

<a id="sym-1196484"></a>

## FTextKeyState::FKeyDataAllocator::ConditionalRehash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 522 · function

```
void FTextKeyState::FKeyDataAllocator::ConditionalRehash(const int32 NumElements)
```

AST · строки 522–545

```
524 Объявляет — const uint32 NewHashSize = FMath::Max<uint32>(MinHashSize, FPlatformMath::RoundUpToPowerOfTwo(NumElements / DEFAULT_NUMBER_OF_ELEMENTS_PER_HASH_BUCKET));
525 Если (NewHashSize > HashSize)
527   Вызывает FreeHash()
528   Записывает в HashSize значение NewHashSize
529   Вызывает AllocateHash()
531   Объявляет — int32 ElementIndex = Elements.GetFirstIndex();
532   Цикл — for (uint32 ElementCount = 0; ElementCount < Elements.Num(); ++ElementCount)
534     Объявляет — FKeyData& Element = Elements.Get(ElementIndex);
536     Объявляет — const uint32 KeyDataHash = Element.StrHash;
537     Объявляет — const uint32 HashIndex = KeyDataHash & (HashSize - 1);
539     Записывает в Element.NextElementIndex значение Hash[HashIndex]
540     Записывает в Hash[HashIndex] значение ElementIndex
542     Записывает в ElementIndex значение Elements.GetNextIndex(ElementIndex, GetAllocationSize(Element))
```

<a id="sym-1196485"></a>

## FTextKeyState::FKeyDataAllocator::GetAllocationSize

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 547 · function

```
uint32 FTextKeyState::FKeyDataAllocator::GetAllocationSize(const FKeyData & KeyData)
```

AST · строки 547–559

```
549 Объявляет — uint32 DataSize;
550 Если (KeyData.IsStringView())
552   Записывает в DataSize значение KeyData.StrLen * sizeof(FTextKeyCharType)
554 Иначе
556   Записывает в DataSize значение sizeof(FGuid)
558 Возвращает GetAllocationSize(DataSize)
```

<a id="sym-1196486"></a>

## FTextKeyState::FKeyDataAllocator::GetAllocationSize

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 561 · function

```
uint32 FTextKeyState::FKeyDataAllocator::GetAllocationSize(const uint32 DataSize)
```

AST · строки 561–568

```
563 Ветка препроцессора — #if UE_TEXTKEY_USE_INLINE_ALLOCATOR
564   Возвращает Align(KeyDataHeaderSizeBytes + DataSize, alignof(FKeyData))
565   Ветка препроцессора — #else
566     Возвращает sizeof(FKeyData)
```

<a id="sym-1196487"></a>

## FTextKeyState::FKeyDataAllocator::Add

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 570 · function

```
int32 FTextKeyState::FKeyDataAllocator::Add(const uint32 DataSize,uint32 StrHash)
```

AST · строки 570–583

```
572 Вызывает ConditionalRehash(Elements.Num() + 1)
574 Объявляет — const uint32 HashIndex = StrHash & (HashSize - 1);
575 Объявляет — const int32 NewElementIndex = Elements.Add(GetAllocationSize(DataSize));
577 Объявляет — FKeyData& NewElement = Elements.Get(NewElementIndex);
578 Записывает в NewElement.StrHash значение StrHash
579 Записывает в NewElement.NextElementIndex значение Hash[HashIndex]
580 Записывает в Hash[HashIndex] значение NewElementIndex
582 Возвращает NewElementIndex
```

<a id="sym-1196488"></a>

## TextKeyUtil::SaveKeyString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 612 · function

```
bool TextKeyUtil::SaveKeyString(FArchive & Ar,const TCHAR * InStrPtr)
```

AST · строки 612–645

```
616 Вызывает check(!Ar.IsLoading())
618 Объявляет — const bool bSaveUnicodeChar = Ar.IsForcingUnicode() || !FCString::IsPureAnsi(InStrPtr);
619 Если (bSaveUnicodeChar)
622   Объявляет — FTCHARToUTF16 UTF16String(InStrPtr);
623   Объявляет — const int32 Num = UTF16String.Length() + 1;
625   Объявляет — int32 SaveNum = -Num;
626   Операция — Ar << SaveNum
628   Если (Num)
630     Вызывает Ar.Serialize((void*)UTF16String.Get(), sizeof(UTF16CHAR) * Num)
633 Иначе
635   Объявляет — int32 Num = FCString::Strlen(InStrPtr) + 1;
636   Операция — Ar << Num
638   Если (Num)
640     Вызывает Ar.Serialize((void*)StringCast<ANSICHAR>(InStrPtr, Num).Get(), sizeof(ANSICHAR) * Num)
644 Возвращает true
```

<a id="sym-1196489"></a>

## TextKeyUtil::LoadKeyString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 647 · function

```
bool TextKeyUtil::LoadKeyString(FArchive & Ar,FInlineStringBuffer & OutStrBuffer)
```

AST · строки 647–703

```
651 Вызывает check(Ar.IsLoading())
653 Объявляет — int32 SaveNum = 0;
654 Операция — Ar << SaveNum
656 Объявляет — const bool bLoadUnicodeChar = SaveNum < 0;
657 Если (bLoadUnicodeChar)
659   Записывает в SaveNum значение -SaveNum
663 Если (SaveNum < 0)
665   Вызывает Ar.SetCriticalError()
666   Возвращает false
670 Объявляет — const int64 MaxSerializeSize = Ar.GetMaxSerializeSize();
671 Если ((MaxSerializeSize > 0) && (SaveNum > MaxSerializeSize))
673   Вызывает Ar.SetCriticalError()
674   Возвращает false
678 Вызывает OutStrBuffer.AddUninitialized(SaveNum)
680 Если (SaveNum)
682   Если (bLoadUnicodeChar)
685     Объявляет — auto Passthru = StringMemoryPassthru<UCS2CHAR, TCHAR, InlineStringSize>(OutStrBuffer.GetData(), SaveNum, SaveNum);
686     Вызывает Ar.Serialize(Passthru.Get(), SaveNum * sizeof(UCS2CHAR))
687     Записывает в Passthru.Get()[SaveNum - 1] значение 0
688     Вызывает Passthru.Apply()
690   Иначе
693     Объявляет — auto Passthru = StringMemoryPassthru<ANSICHAR, TCHAR, InlineStringSize>(OutStrBuffer.GetData(), SaveNum, SaveNum);
694     Вызывает Ar.Serialize(Passthru.Get(), SaveNum * sizeof(ANSICHAR))
695     Записывает в Passthru.Get()[SaveNum - 1] значение 0
696     Вызывает Passthru.Apply()
699   Вызывает UE_CLOGF(SaveNum > InlineStringSize, LogTextKey, VeryVerbose, "Key string '%ls' was larger (%d) than the inline size (%d) and caused an allocation!", OutStrBuffer.GetData(), SaveNum, InlineStringSize)
702 Возвращает true
```

<a id="sym-1196490"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 705 · function

```
uint32 TextKeyUtil::HashString(const FTCHARToUTF16 & InStr)
```

AST · строки 705–709

```
707 Объявляет — const uint64 StrHash = CityHash64((const char*)InStr.Get(), InStr.Length() * sizeof(UTF16CHAR));
708 Возвращает GetTypeHash(StrHash)
```

<a id="sym-1196491"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 713 · function

```
FTextKey::FTextKey(FStringView InStr)
```

AST · строки 713–723

```
715 Если (InStr.IsEmpty())
717   Вызывает Reset()
719 Иначе
721   Вызывает FTextKeyState::GetState().FindOrAdd(InStr, *this)
```

<a id="sym-1196492"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 725 · function

```
FTextKey::FTextKey(const TCHAR * InStr)
```

AST · строки 725–728

```
726 Инициализирует — : FTextKey(FStringView(InStr))
727 Пустое тело функции.
```

<a id="sym-1196493"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 730 · function

```
FTextKey::FTextKey(const FString & InStr)
```

AST · строки 730–733

```
731 Инициализирует — : FTextKey(FStringView(InStr))
732 Пустое тело функции.
```

<a id="sym-1196494"></a>

## FTextKey::ToString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 735 · function

```
FString FTextKey::ToString() const
```

AST · строки 735–740

```
737 Объявляет — FString Out;
738 Вызывает AppendString(Out)
739 Возвращает Out
```

<a id="sym-1196495"></a>

## FTextKey::ToString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 742 · function

```
void FTextKey::ToString(FString & Out) const
```

AST · строки 742–746

```
744 Вызывает Out.Reset()
745 Вызывает AppendString(Out)
```

<a id="sym-1196496"></a>

## FTextKey::ToString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 748 · function

```
void FTextKey::ToString(FStringBuilderBase & Out) const
```

AST · строки 748–752

```
750 Вызывает Out.Reset()
751 Вызывает AppendString(Out)
```

<a id="sym-1196497"></a>

## FTextKey::AppendString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 754 · function

```
void FTextKey::AppendString(FString & Out) const
```

AST · строки 754–760

```
756 Если (Index != INDEX_NONE)
758   Вызывает FTextKeyState::GetState().AppendStringByIndex(Index, Out)
```

<a id="sym-1196498"></a>

## FTextKey::AppendString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 762 · function

```
void FTextKey::AppendString(FStringBuilderBase & Out) const
```

AST · строки 762–768

```
764 Если (Index != INDEX_NONE)
766   Вызывает FTextKeyState::GetState().AppendStringByIndex(Index, Out)
```

<a id="sym-1196499"></a>

## GetTypeHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 770 · function

```
uint32 GetTypeHash(const FTextKey & A)
```

AST · строки 770–779

```
772 Ветка препроцессора — #if UE_TEXTKEY_STORE_EMBEDDED_HASH
773   Возвращает A.StrHash
774   Ветка препроцессора — #else
775     Возвращает A.Index != INDEX_NONE ? FTextKeyState::GetState().GetHashByIndex(A.Index) : 0
```

<a id="sym-1196500"></a>

## FTextKey::SerializeAsString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 781 · function

```
void FTextKey::SerializeAsString(FArchive & Ar)
```

AST · строки 781–803

```
783 Если (Ar.IsLoading())
785   Объявляет — TextKeyUtil::FInlineStringBuffer StrBuffer;
786   Вызывает TextKeyUtil::LoadKeyString(Ar, StrBuffer)
788   Если (StrBuffer.Num() <= 1)
790     Вызывает Reset()
792   Иначе
794     Вызывает FTextKeyState::GetState().FindOrAdd(FStringView(StrBuffer.GetData(), StrBuffer.Num() - 1), *this)
797 Иначе
799   Объявляет — TextKeyUtil::FInlineStringBuilder StrBuilder;
800   Вызывает AppendString(StrBuilder)
801   Вызывает TextKeyUtil::SaveKeyString(Ar, *StrBuilder)
```

<a id="sym-1196501"></a>

## FTextKey::SerializeWithHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 805 · function

```
void FTextKey::SerializeWithHash(FArchive & Ar)
```

AST · строки 805–833

```
807 Если (Ar.IsLoading())
809   Объявляет — uint32 TmpStrHash = 0;
810   Операция — Ar << TmpStrHash
812   Объявляет — TextKeyUtil::FInlineStringBuffer StrBuffer;
813   Вызывает TextKeyUtil::LoadKeyString(Ar, StrBuffer)
815   Если (StrBuffer.Num() <= 1)
817     Вызывает Reset()
819   Иначе
821     Вызывает FTextKeyState::GetState().FindOrAdd(FStringView(StrBuffer.GetData(), StrBuffer.Num() - 1), TmpStrHash, *this)
824 Иначе
826   Объявляет — uint32 TmpStrHash = GetTypeHash(*this);
827   Операция — Ar << TmpStrHash
829   Объявляет — TextKeyUtil::FInlineStringBuilder StrBuilder;
830   Вызывает AppendString(StrBuilder)
831   Вызывает TextKeyUtil::SaveKeyString(Ar, *StrBuilder)
```

<a id="sym-1196502"></a>

## FTextKey::SerializeDiscardHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 835 · function

```
void FTextKey::SerializeDiscardHash(FArchive & Ar)
```

AST · строки 835–863

```
837 Если (Ar.IsLoading())
839   Объявляет — uint32 DiscardedHash = 0;
840   Операция — Ar << DiscardedHash
842   Объявляет — TextKeyUtil::FInlineStringBuffer StrBuffer;
843   Вызывает TextKeyUtil::LoadKeyString(Ar, StrBuffer)
845   Если (StrBuffer.Num() <= 1)
847     Вызывает Reset()
849   Иначе
851     Вызывает FTextKeyState::GetState().FindOrAdd(FStringView(StrBuffer.GetData(), StrBuffer.Num() - 1), *this)
854 Иначе
856   Объявляет — uint32 TmpStrHash = GetTypeHash(*this);
857   Операция — Ar << TmpStrHash
859   Объявляет — TextKeyUtil::FInlineStringBuilder StrBuilder;
860   Вызывает AppendString(StrBuilder)
861   Вызывает TextKeyUtil::SaveKeyString(Ar, *StrBuilder)
```

<a id="sym-1196503"></a>

## FTextKey::SerializeAsString

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 865 · function

```
void FTextKey::SerializeAsString(FStructuredArchiveSlot Slot)
```

AST · строки 865–894

```
867 Если (Slot.GetArchiveState().IsTextFormat())
869   Если (Slot.GetUnderlyingArchive().IsLoading())
871     Объявляет — FString TmpStr;
872     Операция — Slot << TmpStr
874     Если (TmpStr.IsEmpty())
876       Вызывает Reset()
878     Иначе
880       Вызывает FTextKeyState::GetState().FindOrAdd(TmpStr, *this)
883   Иначе
885     Объявляет — FString TmpStr = ToString();
886     Операция — Slot << TmpStr
889 Иначе
891   Вызывает Slot.EnterStream()
892   Вызывает SerializeAsString(Slot.GetUnderlyingArchive())
```

<a id="sym-1196504"></a>

## FTextKey::SerializeWithHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 896 · function

```
void FTextKey::SerializeWithHash(FStructuredArchiveSlot Slot)
```

AST · строки 896–933

```
898 Если (Slot.GetArchiveState().IsTextFormat())
900   Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
902   Если (Slot.GetUnderlyingArchive().IsLoading())
904     Объявляет — uint32 TmpStrHash = 0;
905     Операция — Record << SA_VALUE(TEXT("Hash"), TmpStrHash)
907     Объявляет — FString TmpStr;
908     Операция — Record << SA_VALUE(TEXT("Str"), TmpStr)
910     Если (TmpStr.IsEmpty())
912       Вызывает Reset()
914     Иначе
916       Вызывает FTextKeyState::GetState().FindOrAdd(TmpStr, TmpStrHash, *this)
919   Иначе
921     Объявляет — uint32 TmpStrHash = GetTypeHash(*this);
922     Операция — Record << SA_VALUE(TEXT("Hash"), TmpStrHash)
924     Объявляет — FString TmpStr = ToString();
925     Операция — Record << SA_VALUE(TEXT("Str"), TmpStr)
928 Иначе
930   Вызывает Slot.EnterStream()
931   Вызывает SerializeWithHash(Slot.GetUnderlyingArchive())
```

<a id="sym-1196505"></a>

## FTextKey::SerializeDiscardHash

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 935 · function

```
void FTextKey::SerializeDiscardHash(FStructuredArchiveSlot Slot)
```

AST · строки 935–972

```
937 Если (Slot.GetArchiveState().IsTextFormat())
939   Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
941   Если (Slot.GetUnderlyingArchive().IsLoading())
943     Объявляет — uint32 DiscardedHash = 0;
944     Операция — Record << SA_VALUE(TEXT("Hash"), DiscardedHash)
946     Объявляет — FString TmpStr;
947     Операция — Record << SA_VALUE(TEXT("Str"), TmpStr)
949     Если (TmpStr.IsEmpty())
951       Вызывает Reset()
953     Иначе
955       Вызывает FTextKeyState::GetState().FindOrAdd(TmpStr, *this)
958   Иначе
960     Объявляет — uint32 TmpStrHash = GetTypeHash(*this);
961     Операция — Record << SA_VALUE(TEXT("Hash"), TmpStrHash)
963     Объявляет — FString TmpStr = ToString();
964     Операция — Record << SA_VALUE(TEXT("Str"), TmpStr)
967 Иначе
969   Вызывает Slot.EnterStream()
970   Вызывает SerializeDiscardHash(Slot.GetUnderlyingArchive())
```

<a id="sym-1196506"></a>

## FTextKey::CompactDataStructures

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 974 · function

```
void FTextKey::CompactDataStructures()
```

AST · строки 974–977

```
976 Вызывает FTextKeyState::GetState().Shrink()
```

<a id="sym-1196507"></a>

## FTextKey::TearDown

Source/Runtime/Core/Private/Internationalization/TextKey.cpp, строка 979 · function

```
void FTextKey::TearDown()
```

Передаёт управление FTextKeyState::TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 979–982

```
981 Вызывает FTextKeyState::TearDown()
```

<a id="sym-1196508"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextLocalizationManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1196509"></a>

## TextLocalizationManager::__anon76bd8ef90102

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 80 · function

```
TextLocalizationManager::__anon76bd8ef90102(const TArray<FString>& Args)
```

Лямбда AST · строки 80–125

```
79 Захват лямбды — []
82 Объявляет — const FString Arguments = FString::Join(Args, TEXT(" "));
84 Объявляет — auto ParseOptionalStringArg = [](const TCHAR* Arg, const TCHAR* TokenName, TOptional<FString>& OutResult) { FString TmpResult; if (FParse::Value(Arg, TokenName, TmpResult)) { OutResult = MoveTemp(TmpResult); return true; } return false; };
95 Объявляет — TOptional<FString> NamespaceFilter;
96 Объявляет — TOptional<FString> KeyFilter;
97 Объявляет — TOptional<FString> DisplayStringFilter;
98 Объявляет — TOptional<FString> DumpFile;
100 Если (!ParseOptionalStringArg(*Arguments, TEXT("Namespace="), NamespaceFilter) && !ParseOptionalStringArg(*Arguments, TEXT("Key="), KeyFilter) && !ParseOptionalStringArg(*Arguments, TEXT("DisplayString="), DisplayStringFilter) && !ParseOptionalStringArg(*Arguments, TEXT("DumpFile="), DumpFile))
105   Вызывает UE_LOGF(LogLocalization, Warning, "Unknown argument passed to Localization.DumpLiveTable!")
109 Если (!NamespaceFilter.IsSet() && !KeyFilter.IsSet() && !DisplayStringFilter.IsSet() && !DumpFile.IsSet())
111   Вызывает UE_LOGF(LogLocalization, Display, "No arguments provided, this would dump every string. Consider dumping to a file instead, or providing filter(s) for Namespace, Key, or DisplayString")
112   Завершает вызов без значения
115 Если (DumpFile.IsSet())
117   Вызывает FTextLocalizationManager::Get().DumpLiveTable(DumpFile.GetValue(), NamespaceFilter.GetPtrOrNull(), KeyFilter.GetPtrOrNull(), DisplayStringFilter.GetPtrOrNull())
119 Иначе
121   Ветка препроцессора — #if !NO_LOGGING
122     Вызывает FTextLocalizationManager::Get().DumpLiveTable(NamespaceFilter.GetPtrOrNull(), KeyFilter.GetPtrOrNull(), DisplayStringFilter.GetPtrOrNull(), &LogConsoleResponse)
```

<a id="sym-1196510"></a>

## TextLocalizationManager::__anon76bd8ef90102::__anon76bd8ef90202

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 85 · function

```
TextLocalizationManager::__anon76bd8ef90102::__anon76bd8ef90202(const TCHAR* Arg, const TCHAR* TokenName, TOptional<FString>& OutResult)
```

Лямбда AST · строки 85–93

```
84 Захват лямбды — []
86 Объявляет — FString TmpResult;
87 Если (FParse::Value(Arg, TokenName, TmpResult))
89   Записывает в OutResult значение MoveTemp(TmpResult)
90   Возвращает true
92 Возвращает false
```

<a id="sym-1196511"></a>

## TextLocalizationManager::__anon76bd8ef90302

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 131 · function

```
TextLocalizationManager::__anon76bd8ef90302(const TArray<FString>& Args)
```

Лямбда AST · строки 131–181

```
130 Захват лямбды — []
133 Объявляет — const FString Arguments = FString::Join(Args, TEXT(" "));
135 Объявляет — FString Namespace;
136 Объявляет — TOptional<FString> Key;
137 Объявляет — TOptional<FString> DisplayString;
138 Объявляет — TOptional<FString> SourceString;
140 Объявляет — FString Tmp;
141 Если (FParse::Value(*Arguments, TEXT("Namespace="), Tmp))
143   Записывает в Namespace значение MoveTemp(Tmp)
146 Если (FParse::Value(*Arguments, TEXT("Key="), Tmp))
148   Записывает в Key значение MoveTemp(Tmp)
151 Если (FParse::Value(*Arguments, TEXT("DisplayString="), Tmp))
153   Записывает в DisplayString значение MoveTemp(Tmp)
156 Если (FParse::Value(*Arguments, TEXT("SourceString="), Tmp))
158   Записывает в SourceString значение MoveTemp(Tmp)
162 Если (!Key.IsSet() || !DisplayString.IsSet())
164   Вызывает UE_LOGF(LogLocalization, Display, "Missing argument(s): Key and/or DisplayString")
165   Завершает вызов без значения
168 Если (Key.GetValue().IsEmpty())
170   Вызывает UE_LOGF(LogLocalization, Display, "Empty argument: Key")
171   Завершает вызов без значения
174 Вызывает FTextLocalizationManager::Get().AddOrUpdateDisplayStringInLiveTable(Namespace, Key.GetValue(), DisplayString.GetValue(), SourceString.GetPtrOrNull())
177 Если (IConsoleObject* CObj = IConsoleManager::Get().FindConsoleObject(TEXT("Slate.TriggerInvalidate")))
179   Вызывает CObj->AsCommand()->Execute(/*Args=*/TArray<FString>(), /*InWorld=*/nullptr, *GLog)
```

<a id="sym-1196512"></a>

## TextLocalizationManager::KeyifyTextId

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 184 · function

```
FString TextLocalizationManager::KeyifyTextId(const FTextId & TextId)
```

AST · строки 184–189

```
188 Возвращает FString::Printf(TEXT("%s, %s"), *TextId.GetKey().ToString(), *TextId.GetNamespace().ToString())
```

<a id="sym-1196513"></a>

## TextLocalizationManager::ConditionDisplayStringForLog

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 191 · function

```
FString TextLocalizationManager::ConditionDisplayStringForLog(const FString & DisplayString)
```

AST · строки 191–195

```
193 Объявляет — static const TArray<TCHAR> CharsToReplace = { TEXT('\n'), TEXT('\r'), TEXT('\t'), TEXT('"'), TEXT('\\') };
194 Возвращает DisplayString.ReplaceCharWithEscapedChar(&CharsToReplace)
```

<a id="sym-1196514"></a>

## IsLocalizationLockedByConfig

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 209 · function

```
bool IsLocalizationLockedByConfig()
```

AST · строки 209–217

```
211 Объявляет — bool bIsLocalizationLocked = false;
212 Если (!GConfig->GetBool(TEXT("Internationalization"), TEXT("LockLocalization"), bIsLocalizationLocked, GGameIni))
214   Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("LockLocalization"), bIsLocalizationLocked, GEngineIni)
216 Возвращает bIsLocalizationLocked
```

<a id="sym-1196515"></a>

## GetRequestedCulture

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 219 · function

```
FString GetRequestedCulture(const TCHAR * InCommandLineKey,const TCHAR * InConfigKey,const TCHAR * InDefaultCulture,ERequestedCultureOverrideLevel & OutOverrideLevel)
```

AST · строки 219–303

```
221 Объявляет — FString RequestedCulture;
223 Объявляет — auto ReadSettingsFromCommandLine = [&RequestedCulture, &InCommandLineKey, &InConfigKey, &OutOverrideLevel]() { #if ENABLE_LOC_TESTING if (RequestedCulture.IsEmpty() && FParse::Param(FCommandLine::Get(), *FLeetCulture::StaticGetName())) { RequestedCulture = FLeetCulture::StaticGetName(); OutOverrideLevel = ERequestedCultureOverrideLevel::CommandLine; } else if (RequestedCulture.IsEmpty() && FParse::Param(FCommandLine::Get(), *FKeysCulture::StaticGetName())) { RequestedCulture = FKeysCulture::StaticGetName(); OutOverrideLevel = ERequestedCultureOverrideLevel::CommandLine; } #endif if (RequestedCulture.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("CULTUREFORCOOKING="), RequestedCulture)) { OutOverrideLevel = ERequestedCultureOverrideLevel::CommandLine; // Write the culture passed in if first install... if (FParse::Param(FCommandLine::Get(), TEXT("firstinstall")) && InConfigKey) { GConfig->SetString(TEXT("Internationalization"), InConfigKey, *RequestedCulture, GEngineIni); } } if (RequestedCulture.IsEmpty() && InCommandLineKey && FParse::Value(FCommandLine::Get(), InCommandLineKey, RequestedCulture)) { OutOverrideLevel = ERequestedCultureOverrideLevel::CommandLine; } if (RequestedCulture.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("CULTURE="), RequestedCulture)) { OutOverrideLevel = ERequestedCultureOverrideLevel::CommandLine; } };
260 Объявляет — auto ReadSettingsFromConfig = [&RequestedCulture, &InConfigKey, &OutOverrideLevel](const FString& InConfigFilename, const ERequestedCultureOverrideLevel InConfigOverrideLevel) { if (RequestedCulture.IsEmpty() && InConfigKey && GConfig->GetString(TEXT("Internationalization"), InConfigKey, RequestedCulture, InConfigFilename)) { OutOverrideLevel = InConfigOverrideLevel; } if (RequestedCulture.IsEmpty() && GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), RequestedCulture, InConfigFilename)) { OutOverrideLevel = InConfigOverrideLevel; } };
273 Объявляет — auto ReadSettingsFromDefaults = [&RequestedCulture, &InDefaultCulture, &OutOverrideLevel]() { if (RequestedCulture.IsEmpty() && InDefaultCulture) { RequestedCulture = InDefaultCulture; OutOverrideLevel = ERequestedCultureOverrideLevel::Defaults; } };
283 Вызывает ReadSettingsFromCommandLine()
284 Ветка препроцессора — #if WITH_EDITOR
286   Если (GIsEditor)
288     Вызывает ReadSettingsFromConfig(GEditorSettingsIni, ERequestedCultureOverrideLevel::EditorSettings)
292 Если (!GIsEditor)
294   Вызывает ReadSettingsFromConfig(GGameUserSettingsIni, ERequestedCultureOverrideLevel::GameUserSettings)
295   Вызывает ReadSettingsFromConfig(GGameIni, ERequestedCultureOverrideLevel::GameSettings)
298 Вызывает ReadSettingsFromConfig(GEngineIni, ERequestedCultureOverrideLevel::EngineSettings)
300 Вызывает ReadSettingsFromDefaults()
302 Возвращает RequestedCulture
```

<a id="sym-1196516"></a>

## GetRequestedCulture::__anon76bd8ef90402

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 224 · function

```
GetRequestedCulture::__anon76bd8ef90402()
```

Лямбда AST · строки 224–258

```
223 Захват лямбды — [&RequestedCulture, &InCommandLineKey, &InConfigKey, &OutOverrideLevel]
225 Ветка препроцессора — #if ENABLE_LOC_TESTING
226   Если (RequestedCulture.IsEmpty() && FParse::Param(FCommandLine::Get(), *FLeetCulture::StaticGetName()))
228     Записывает в RequestedCulture значение FLeetCulture::StaticGetName()
229     Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::CommandLine
231   Иначе
231     Если (RequestedCulture.IsEmpty() && FParse::Param(FCommandLine::Get(), *FKeysCulture::StaticGetName()))
233       Записывает в RequestedCulture значение FKeysCulture::StaticGetName()
234       Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::CommandLine
238 Если (RequestedCulture.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("CULTUREFORCOOKING="), RequestedCulture))
240   Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::CommandLine
243   Если (FParse::Param(FCommandLine::Get(), TEXT("firstinstall")) && InConfigKey)
245     Вызывает GConfig->SetString(TEXT("Internationalization"), InConfigKey, *RequestedCulture, GEngineIni)
249 Если (RequestedCulture.IsEmpty() && InCommandLineKey && FParse::Value(FCommandLine::Get(), InCommandLineKey, RequestedCulture))
251   Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::CommandLine
254 Если (RequestedCulture.IsEmpty() && FParse::Value(FCommandLine::Get(), TEXT("CULTURE="), RequestedCulture))
256   Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::CommandLine
```

<a id="sym-1196517"></a>

## GetRequestedCulture::__anon76bd8ef90502

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 261 · function

```
GetRequestedCulture::__anon76bd8ef90502(const FString& InConfigFilename, const ERequestedCultureOverrideLevel InConfigOverrideLevel)
```

Лямбда AST · строки 261–271

```
260 Захват лямбды — [&RequestedCulture, &InConfigKey, &OutOverrideLevel]
262 Если (RequestedCulture.IsEmpty() && InConfigKey && GConfig->GetString(TEXT("Internationalization"), InConfigKey, RequestedCulture, InConfigFilename))
264   Записывает в OutOverrideLevel значение InConfigOverrideLevel
267 Если (RequestedCulture.IsEmpty() && GConfig->GetString(TEXT("Internationalization"), TEXT("Culture"), RequestedCulture, InConfigFilename))
269   Записывает в OutOverrideLevel значение InConfigOverrideLevel
```

<a id="sym-1196518"></a>

## GetRequestedCulture::__anon76bd8ef90602

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 274 · function

```
GetRequestedCulture::__anon76bd8ef90602()
```

Лямбда AST · строки 274–280

```
273 Захват лямбды — [&RequestedCulture, &InDefaultCulture, &OutOverrideLevel]
275 Если (RequestedCulture.IsEmpty() && InDefaultCulture)
277   Записывает в RequestedCulture значение InDefaultCulture
278   Записывает в OutOverrideLevel значение ERequestedCultureOverrideLevel::Defaults
```

<a id="sym-1196519"></a>

## GetRequestedLanguage

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 305 · function

```
FString GetRequestedLanguage(ERequestedCultureOverrideLevel & OutOverrideLevel)
```

AST · строки 305–308

```
307 Возвращает GetRequestedCulture(TEXT("LANGUAGE="), TEXT("Language"), *FInternationalization::Get().GetDefaultLanguage()->GetName(), OutOverrideLevel)
```

<a id="sym-1196520"></a>

## GetRequestedLocale

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 310 · function

```
FString GetRequestedLocale(ERequestedCultureOverrideLevel & OutOverrideLevel)
```

AST · строки 310–313

```
312 Возвращает GetRequestedCulture(TEXT("LOCALE="), TEXT("Locale"), *FInternationalization::Get().GetDefaultLocale()->GetName(), OutOverrideLevel)
```

<a id="sym-1196521"></a>

## GetRequestedAssetGroups

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 315 · function

```
TArray<TTuple<FName,FString>> GetRequestedAssetGroups(const ERequestedCultureOverrideLevel InLanguageOverrideLevel)
```

AST · строки 315–359

```
317 Объявляет — TArray<TTuple<FName, FString>> RequestedAssetGroups;
319 Объявляет — auto ReadSettingsFromConfig = [&RequestedAssetGroups, &InLanguageOverrideLevel](const FString& InConfigFilename, const ERequestedCultureOverrideLevel InConfigOverrideLevel) { // Once the language has been overridden we stop parsing out new asset groups if (InLanguageOverrideLevel <= InConfigOverrideLevel) { if (const FConfigSection* AssetGroupCulturesSection = GConfig->GetSection(TEXT("Internationalization.AssetGroupCultures"), false, InConfigFilename)) { for (const auto& SectionEntryPair : *AssetGroupCulturesSection) { const bool bAlreadyExists = RequestedAssetGroups.ContainsByPredicate([&](const TTuple<FName, FString>& InRequestedAssetGroup) { return InRequestedAssetGroup.Key == SectionEntryPair.Key; }); if (!bAlreadyExists) { RequestedAssetGroups.Add(MakeTuple(SectionEntryPair.Key, SectionEntryPair.Value.GetValue())); } } } } };
342 Ветка препроцессора — #if WITH_EDITOR
344   Если (GIsEditor)
346     Вызывает ReadSettingsFromConfig(GEditorSettingsIni, ERequestedCultureOverrideLevel::EditorSettings)
350 Если (!GIsEditor)
352   Вызывает ReadSettingsFromConfig(GGameUserSettingsIni, ERequestedCultureOverrideLevel::GameUserSettings)
353   Вызывает ReadSettingsFromConfig(GGameIni, ERequestedCultureOverrideLevel::GameSettings)
356 Вызывает ReadSettingsFromConfig(GEngineIni, ERequestedCultureOverrideLevel::EngineSettings)
358 Возвращает RequestedAssetGroups
```

<a id="sym-1196522"></a>

## GetRequestedAssetGroups::__anon76bd8ef90702

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 320 · function

```
GetRequestedAssetGroups::__anon76bd8ef90702(const FString& InConfigFilename, const ERequestedCultureOverrideLevel InConfigOverrideLevel)
```

Лямбда AST · строки 320–340

```
319 Захват лямбды — [&RequestedAssetGroups, &InLanguageOverrideLevel]
322 Если (InLanguageOverrideLevel <= InConfigOverrideLevel)
324   Если (const FConfigSection* AssetGroupCulturesSection = GConfig->GetSection(TEXT("Internationalization.AssetGroupCultures"), false, InConfigFilename))
326     Перебор — for (const auto& SectionEntryPair : *AssetGroupCulturesSection)
328       Объявляет — const bool bAlreadyExists = RequestedAssetGroups.ContainsByPredicate([&](const TTuple<FName, FString>& InRequestedAssetGroup) { return InRequestedAssetGroup.Key == SectionEntryPair.Key; });
333       Если (!bAlreadyExists)
335         Вызывает RequestedAssetGroups.Add(MakeTuple(SectionEntryPair.Key, SectionEntryPair.Value.GetValue()))
```

<a id="sym-1196523"></a>

## GetRequestedAssetGroups::__anon76bd8ef90702::__anon76bd8ef90802

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 329 · function

```
GetRequestedAssetGroups::__anon76bd8ef90702::__anon76bd8ef90802(const TTuple<FName, FString>& InRequestedAssetGroup)
```

Лямбда AST · строки 329–331

```
328 Захват лямбды — [&]
330 Возвращает InRequestedAssetGroup.Key == SectionEntryPair.Key
```

<a id="sym-1196524"></a>

## ApplyDefaultCultureSettings

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 361 · function

```
void ApplyDefaultCultureSettings(const ELocalizationLoadFlags LocLoadFlags)
```

AST с фрагментами · строки 361–488

```
363 Объявляет — FInternationalization& I18N = FInternationalization::Get();
365 Объявляет — auto LogCultureOverride = [](const TCHAR* InResult, const TCHAR* InOptionDisplayName, const ERequestedCultureOverrideLevel InOverrideLevel) { switch (InOverrideLevel) { case ERequestedCultureOverrideLevel::CommandLine: UE_LOGF(LogInit, Log, "Overriding %ls with command-line option (%ls).", InOptionDisplayName, InResult); break; case ERequestedCultureOverrideLevel::EditorSettings: UE_LOGF(LogInit, Log, "Overriding language with editor %ls configuration option (%ls).", InOptionDisplayName, InResult); break; case ERequestedCultureOverrideLevel::GameUserSettings: UE_LOGF(LogInit, Log, "Overriding language with game user settings %ls configuration option (%ls).", InOptionDisplayName, InResult); break; case ERequestedCultureOverrideLevel::GameSettings: UE_LOGF(LogInit, Log, "Overriding language with game %ls configuration option (%ls).", InOptionDisplayName, InResult); break; case ERequestedCultureOverrideLevel::EngineSettings: UE_LOGF(LogInit, Log, "Overriding language with engine %ls configuration option (%ls).", InOptionDisplayName, InResult); break; case ERequestedCultureOverrideLevel::Defaults: UE_LOGF(LogInit, Log, "Using OS detected %ls (%ls).", InOptionDisplayName, InResult); break; } };
390 Объявляет — auto ValidateRequestedCulture = [LocLoadFlags, &I18N](const FString& InRequestedCulture, const FString& InFallbackCulture, const TCHAR* InLogDesc, const bool bRequireExactMatch) -> FString { FString TargetCultureName = InRequestedCulture; #if ENABLE_LOC_TESTING bool bIsTargetCultureDebugCulture = (TargetCultureName == FLeetCulture::StaticGetName()) || (TargetCultureName == FKeysCulture::StaticGetName()); if (!bIsTargetCultureDebugCulture) #endif { // Validate the locale has data or fallback to one that does. const TArray<FString> AvailableCultureNames = FTextLocalizationManager::Get().GetLocalizedCultureNames(LocLoadFlags); auto ValidateCultureName = [&AvailableCultureNames, &I18N](const FString& InCultureToValidate) -> FString { const TArray<FString> PrioritizedCultureNames = I18N.GetPrioritizedCultureNames(InCultureToValidate); for (const FString& CultureName : PrioritizedCultureNames) { if (AvailableCultureNames.Contains(CultureName)) { return CultureName; } } return FString(); }; const FString ValidCultureName = ValidateCultureName(InRequestedCulture); const FString ValidFallbackCultureName = ValidateCultureName(InFallbackCulture); if (!ValidCultureName.IsEmpty()) { if (bRequireExactMatch && InRequestedCulture != ValidCultureName) { TargetCultureName = ValidCultureName; UE_LOGF(LogTextLocalizationManager, Log, "No specific localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc); } } else if (!ValidFallbackCultureName.IsEmpty()) { TargetCultureName = ValidFallbackCultureName; UE_LOGF(LogTextLocalizationManager, Log, "No localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc); } else { TargetCultureName = AvailableCultureNames.Num() > 0 ? AvailableCultureNames[0] : InFallbackCulture; UE_LOGF(LogTextLocalizationManager, Log, "No localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc); } } return TargetCultureName; };
440 Объявляет — FString FallbackLanguage = "en";
441 Если (EnumHasAnyFlags(LocLoadFlags, ELocalizationLoadFlags::Game))
444   Объявляет — FString NativeGameCulture = FTextLocalizationManager::Get().GetNativeCultureName(ELocalizedTextSourceCategory::Game);
445   Если (!NativeGameCulture.IsEmpty())
447     Записывает в FallbackLanguage значение MoveTemp(NativeGameCulture)
451 Объявляет — FString RequestedLanguage;
452 Объявляет — FString RequestedLocale;
453 Объявляет — TArray<TTuple<FName, FString>> RequestedAssetGroups;
455 Объявляет — ERequestedCultureOverrideLevel LanguageOverrideLevel = ERequestedCultureOverrideLevel::Defaults;
456 Записывает в RequestedLanguage значение GetRequestedLanguage(LanguageOverrideLevel)
457 Вызывает LogCultureOverride(*RequestedLanguage, TEXT("language"), LanguageOverrideLevel)
459 Объявляет — ERequestedCultureOverrideLevel LocaleOverrideLevel = ERequestedCultureOverrideLevel::Defaults;
460 Записывает в RequestedLocale значение GetRequestedLocale(LocaleOverrideLevel)
461 Вызывает LogCultureOverride(*RequestedLocale, TEXT("locale"), LocaleOverrideLevel)
463 Записывает в RequestedAssetGroups значение GetRequestedAssetGroups(LanguageOverrideLevel)
468 Объявляет — const FString TargetLanguage = ValidateRequestedCulture(RequestedLanguage, FallbackLanguage, TEXT("language"), true);
469 Объявляет — const FString TargetLocale = GIsEditor ? RequestedLocale : ValidateRequestedCulture(RequestedLocale, TargetLanguage, TEXT("locale"), false);
470 Если (TargetLanguage == TargetLocale)
472   Вызывает I18N.SetCurrentLanguageAndLocale(TargetLanguage)
474 Иначе
476   Вызывает I18N.SetCurrentLanguage(TargetLanguage)
477   Вызывает I18N.SetCurrentLocale(TargetLocale)
480 Перебор — for (const auto& RequestedAssetGroupPair : RequestedAssetGroups)
482   Объявляет — const FString TargetAssetGroupCulture = ValidateRequestedCulture(RequestedAssetGroupPair.Value, TargetLanguage, *FString::Printf(TEXT("'%s' asset group"), *RequestedAssetGroupPair.Key.ToString()), false);
483   Если (TargetAssetGroupCulture != TargetLanguage)
485     Вызывает I18N.SetCurrentAssetGroupCulture(RequestedAssetGroupPair.Key, TargetAssetGroupCulture)
```

<a id="sym-1196525"></a>

## ApplyDefaultCultureSettings::__anon76bd8ef90902

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 366 · function

```
ApplyDefaultCultureSettings::__anon76bd8ef90902(const TCHAR* InResult, const TCHAR* InOptionDisplayName, const ERequestedCultureOverrideLevel InOverrideLevel)
```

Лямбда AST · строки 366–388

```
365 Захват лямбды — []
367 Выбор ветви — switch (InOverrideLevel)
369   Ветка ERequestedCultureOverrideLevel::CommandLine
370     Вызывает UE_LOGF(LogInit, Log, "Overriding %ls with command-line option (%ls).", InOptionDisplayName, InResult)
371     Выходит из ближайшего цикла или switch — break;
372   Ветка ERequestedCultureOverrideLevel::EditorSettings
373     Вызывает UE_LOGF(LogInit, Log, "Overriding language with editor %ls configuration option (%ls).", InOptionDisplayName, InResult)
374     Выходит из ближайшего цикла или switch — break;
375   Ветка ERequestedCultureOverrideLevel::GameUserSettings
376     Вызывает UE_LOGF(LogInit, Log, "Overriding language with game user settings %ls configuration option (%ls).", InOptionDisplayName, InResult)
377     Выходит из ближайшего цикла или switch — break;
378   Ветка ERequestedCultureOverrideLevel::GameSettings
379     Вызывает UE_LOGF(LogInit, Log, "Overriding language with game %ls configuration option (%ls).", InOptionDisplayName, InResult)
380     Выходит из ближайшего цикла или switch — break;
381   Ветка ERequestedCultureOverrideLevel::EngineSettings
382     Вызывает UE_LOGF(LogInit, Log, "Overriding language with engine %ls configuration option (%ls).", InOptionDisplayName, InResult)
383     Выходит из ближайшего цикла или switch — break;
384   Ветка ERequestedCultureOverrideLevel::Defaults
385     Вызывает UE_LOGF(LogInit, Log, "Using OS detected %ls (%ls).", InOptionDisplayName, InResult)
386     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1196526"></a>

## ApplyDefaultCultureSettings::__anon76bd8ef90a02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 391 · function

```
FString ApplyDefaultCultureSettings::__anon76bd8ef90a02(const FString& InRequestedCulture, const FString& InFallbackCulture, const TCHAR* InLogDesc, const bool bRequireExactMatch)
```

Лямбда AST с фрагментами · строки 391–438

```
390 Захват лямбды — [LocLoadFlags, &I18N]
392 Объявляет — FString TargetCultureName = InRequestedCulture;
394 Ветка препроцессора — #if ENABLE_LOC_TESTING
395   Объявляет — bool bIsTargetCultureDebugCulture = (TargetCultureName == FLeetCulture::StaticGetName()) || (TargetCultureName == FKeysCulture::StaticGetName());
396   Если (!bIsTargetCultureDebugCulture)
396     Операция — 
400 Объявляет — const TArray<FString> AvailableCultureNames = FTextLocalizationManager::Get().GetLocalizedCultureNames(LocLoadFlags);
401 Объявляет — auto ValidateCultureName = [&AvailableCultureNames, &I18N](const FString& InCultureToValidate) -> FString { const TArray<FString> PrioritizedCultureNames = I18N.GetPrioritizedCultureNames(InCultureToValidate); for (const FString& CultureName : PrioritizedCultureNames) { if (AvailableCultureNames.Contains(CultureName)) { return CultureName; } } return FString(); };
414 Объявляет — const FString ValidCultureName = ValidateCultureName(InRequestedCulture);
415 Объявляет — const FString ValidFallbackCultureName = ValidateCultureName(InFallbackCulture);
417 Если (!ValidCultureName.IsEmpty())
419   Если (bRequireExactMatch && InRequestedCulture != ValidCultureName)
421     Записывает в TargetCultureName значение ValidCultureName
422     Вызывает UE_LOGF(LogTextLocalizationManager, Log, "No specific localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc)
425 Иначе
425   Если (!ValidFallbackCultureName.IsEmpty())
427     Записывает в TargetCultureName значение ValidFallbackCultureName
428     Вызывает UE_LOGF(LogTextLocalizationManager, Log, "No localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc)
430   Иначе
432     Записывает в TargetCultureName значение AvailableCultureNames.Num() > 0 ? AvailableCultureNames[0] : InFallbackCulture
433     Вызывает UE_LOGF(LogTextLocalizationManager, Log, "No localization for '%ls' exists, so '%ls' will be used for the %ls.", *InRequestedCulture, *TargetCultureName, InLogDesc)
437 Возвращает TargetCultureName
```

<a id="sym-1196527"></a>

## ApplyDefaultCultureSettings::__anon76bd8ef90a02::__anon76bd8ef90b02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 402 · function

```
FString ApplyDefaultCultureSettings::__anon76bd8ef90a02::__anon76bd8ef90b02(const FString& InCultureToValidate)
```

Лямбда AST · строки 402–412

```
401 Захват лямбды — [&AvailableCultureNames, &I18N]
403 Объявляет — const TArray<FString> PrioritizedCultureNames = I18N.GetPrioritizedCultureNames(InCultureToValidate);
404 Перебор — for (const FString& CultureName : PrioritizedCultureNames)
406   Если (AvailableCultureNames.Contains(CultureName))
408     Возвращает CultureName
411 Возвращает FString()
```

<a id="sym-1196528"></a>

## BeginPreInitTextLocalization

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 490 · function

```
void BeginPreInitTextLocalization()
```

AST · строки 490–499

```
492 Вызывает LLM_SCOPE(ELLMTag::Localization)
494 Вызывает SCOPED_BOOT_TIMING("BeginPreInitTextLocalization")
495 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("BeginPreInitTextLocalization"), STAT_BeginPreInitTextLocalization, STATGROUP_LoadTime)
498 Вызывает FCoreDelegates::GetOnPakFileMounted2().AddRaw(&FTextLocalizationManager::Get(), &FTextLocalizationManager::OnPakFileMounted)
```

<a id="sym-1196529"></a>

## BeginInitTextLocalization

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 501 · function

```
void BeginInitTextLocalization()
```

AST · строки 501–512

```
503 Вызывает LLM_SCOPE(ELLMTag::Localization)
505 Вызывает SCOPED_BOOT_TIMING("BeginInitTextLocalization")
506 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("BeginInitTextLocalization"), STAT_BeginInitTextLocalization, STATGROUP_LoadTime)
510 Вызывает FInternationalization::Get()
511 Вызывает FInternationalization::Get().OnCultureChanged().AddRaw(&FTextLocalizationManager::Get(), &FTextLocalizationManager::OnCultureChanged)
```

<a id="sym-1196530"></a>

## InitEngineTextLocalization

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 514 · function

```
void InitEngineTextLocalization()
```

AST · строки 514–568

```
516 Вызывает LLM_SCOPE(ELLMTag::Localization)
517 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Initializing Localization"))
518 Вызывает SCOPED_BOOT_TIMING("InitEngineTextLocalization")
519 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("InitEngineTextLocalization"), STAT_InitEngineTextLocalization, STATGROUP_LoadTime)
522 Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
525 Вызывает FStringTableRegistry::Get()
526 Вызывает FStringTableRedirects::InitStringTableRedirects()
530 Вызывает FInternationalization::Get().RefreshCultureDisplayNames(FInternationalization::Get().GetCurrentLanguage()->GetPrioritizedParentCultureNames())
532 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::None;
533 Обновляет LocLoadFlags операцией |= с (WITH_EDITOR ? ELocalizationLoadFlags::Editor : ELocalizationLoadFlags::None)
534 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Engine
535 Обновляет LocLoadFlags операцией |= с TextLocalizationManager::AlwaysLoadNativeLocalizationDataDuringInitialization ? ELocalizationLoadFlags::Native : ELocalizationLoadFlags::None
536 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Additional
538 Объявляет — ELocalizationLoadFlags ApplyLocLoadFlags = LocLoadFlags;
539 Обновляет ApplyLocLoadFlags операцией |= с FApp::IsGame() ? ELocalizationLoadFlags::Game : ELocalizationLoadFlags::None
544 Объявляет — ETextLocalizationManagerInitializedFlags OldFlags = FTextLocalizationManager::Get().InitializedFlags.exchange(ETextLocalizationManagerInitializedFlags::None);
545 Вызывает ApplyDefaultCultureSettings(ApplyLocLoadFlags)
546 Записывает в FTextLocalizationManager::Get().InitializedFlags значение OldFlags
549 Ветка препроцессора — #if WITH_EDITOR
550   Записывает в FTextLocalizationManager::Get().GameLocalizationPreviewAutoEnableCount значение 0
551   Записывает в FTextLocalizationManager::Get().bIsGameLocalizationPreviewEnabled значение false
552   Записывает в FTextLocalizationManager::Get().bIsLocalizationLocked значение IsLocalizationLockedByConfig()
556 Вызывает TextLocalizationResourceUtil::ClearNativeEngineCultureName()
557 Ветка препроцессора — #if WITH_EDITOR
558   Вызывает TextLocalizationResourceUtil::ClearNativeEditorCultureName()
561 Вызывает FTextLocalizationManager::Get().CacheLocalizedLanguageName(LocLoadFlags)
563 Вызывает FTextLocalizationManager::Get().QueueAsyncTask([LocLoadFlags, AvailableTextSources = FTextLocalizationManager::Get().LocalizedTextSources]() { FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, FInternationalization::Get().GetCurrentLanguage()->GetName(), LocLoadFlags); FTextLocalizationManager::Get().InitializedFlags = FTextLocalizationManager::Get().InitializedFlags.load() | ETextLocalizationManagerInitializedFlags::Engine; })
```

<a id="sym-1196531"></a>

## InitEngineTextLocalization::__anon76bd8ef90c02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 564 · function

```
InitEngineTextLocalization::__anon76bd8ef90c02()
```

Лямбда AST · строки 564–567

```
563 Захват лямбды — [LocLoadFlags, AvailableTextSources = FTextLocalizationManager::Get().LocalizedTextSources]
565 Вызывает FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, FInternationalization::Get().GetCurrentLanguage()->GetName(), LocLoadFlags)
566 Записывает в FTextLocalizationManager::Get().InitializedFlags значение FTextLocalizationManager::Get().InitializedFlags.load() | ETextLocalizationManagerInitializedFlags::Engine
```

<a id="sym-1196532"></a>

## InitGameTextLocalization

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 570 · function

```
void InitGameTextLocalization()
```

AST · строки 570–623

```
572 Если (!FApp::IsGame())
575   Завершает вызов без значения
578 Вызывает LLM_SCOPE(ELLMTag::Localization)
579 Вызывает SCOPED_BOOT_TIMING("InitGameTextLocalization")
580 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("InitGameTextLocalization"), STAT_InitGameTextLocalization, STATGROUP_LoadTime)
583 Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
586 Вызывает FInternationalization::Get().RefreshCachedConfigData()
590 Объявляет — const FString PreviousLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
592 Объявляет — ETextLocalizationManagerInitializedFlags OldFlags = FTextLocalizationManager::Get().InitializedFlags.exchange(ETextLocalizationManagerInitializedFlags::None);
593 Вызывает ApplyDefaultCultureSettings(ELocalizationLoadFlags::Game)
594 Записывает в FTextLocalizationManager::Get().InitializedFlags значение OldFlags
596 Объявляет — const FString CurrentLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
599 Вызывает TextLocalizationResourceUtil::ClearNativeProjectCultureName()
601 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::Game;
602 Обновляет LocLoadFlags операцией |= с TextLocalizationManager::AlwaysLoadNativeLocalizationDataDuringInitialization ? ELocalizationLoadFlags::Native : ELocalizationLoadFlags::None
603 Если (PreviousLanguage != CurrentLanguage)
607   Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Engine
608   Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Additional
611 Вызывает FTextLocalizationManager::Get().CacheLocalizedLanguageName(LocLoadFlags)
613 Вызывает FTextLocalizationManager::Get().QueueAsyncTask([LocLoadFlags, AvailableTextSources = FTextLocalizationManager::Get().LocalizedTextSources]() { FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, FInternationalization::Get().GetCurrentLanguage()->GetName(), LocLoadFlags); FTextLocalizationManager::Get().InitializedFlags = FTextLocalizationManager::Get().InitializedFlags.load() | ETextLocalizationManagerInitializedFlags::Game; //FTextLocalizationManager::Get().DumpMemoryInfo(); //Worse when Compacting because we remove growth space and force new growth space to be reallocated the next time an entry is added which is going to be bigger than what we removed anyway... //FTextLocalizationManager::Get().CompactDataStructures(); //FTextLocalizationManager::Get().DumpMemoryInfo(); })
```

<a id="sym-1196533"></a>

## InitGameTextLocalization::__anon76bd8ef90d02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 614 · function

```
InitGameTextLocalization::__anon76bd8ef90d02()
```

Лямбда AST · строки 614–622

```
613 Захват лямбды — [LocLoadFlags, AvailableTextSources = FTextLocalizationManager::Get().LocalizedTextSources]
615 Вызывает FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, FInternationalization::Get().GetCurrentLanguage()->GetName(), LocLoadFlags)
616 Записывает в FTextLocalizationManager::Get().InitializedFlags значение FTextLocalizationManager::Get().InitializedFlags.load() | ETextLocalizationManagerInitializedFlags::Game
```

<a id="sym-1196534"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::FindOrAdd

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 625 · function

```
FTextLocalizationManager::FDisplayStringsForLocalizationTarget & FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::FindOrAdd(FStringView InLocalizationTargetPath,int32 * OutLocalizationTargetPathId)
```

Границы Ctags · строки 625–646

```
627 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStringsByTarget"))
629 Вызывает check(!InLocalizationTargetPath.IsEmpty())
631 Объявляет — FString NormalizedLocalizationTargetPath = FPaths::ConvertRelativePathToFull(FString(InLocalizationTargetPath));
632 Вызывает FPaths::NormalizeDirectoryName(NormalizedLocalizationTargetPath)
634 Объявляет — int32 LocalizationTargetPathId = LocalizationTargetPathsToIds.FindRef(NormalizedLocalizationTargetPath, INDEX_NONE);
635 Если (LocalizationTargetPathId == INDEX_NONE)
637   Записывает в LocalizationTargetPathId значение LocalizationTargets.Emplace(FDisplayStringsForLocalizationTarget{ MoveTemp(NormalizedLocalizationTargetPath) })
638   Вызывает LocalizationTargetPathsToIds.Add(LocalizationTargets[LocalizationTargetPathId].LocalizationTargetPath, LocalizationTargetPathId)
641 Если (OutLocalizationTargetPathId)
643   Записывает в *OutLocalizationTargetPathId значение LocalizationTargetPathId
645 Возвращает LocalizationTargets[LocalizationTargetPathId]
```

<a id="sym-1196535"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::Find

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 648 · function

```
FTextLocalizationManager::FDisplayStringsForLocalizationTarget * FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::Find(const int32 InLocalizationTargetPathId)
```

Границы Ctags · строки 648–653

```
650 Возвращает LocalizationTargets.IsValidIndex(InLocalizationTargetPathId) ? &LocalizationTargets[InLocalizationTargetPathId] : nullptr
```

<a id="sym-1196536"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::TrackTextId

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 655 · function

```
void FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::TrackTextId(const int32 InCurrentLocalizationPathId,const int32 InNewLocalizationPathId,const FTextId & InTextId)
```

Границы Ctags · строки 655–675

```
657 Если (InCurrentLocalizationPathId == InNewLocalizationPathId)
659   Завершает вызов без значения
662 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStringsByTarget"))
664 Если (FDisplayStringsForLocalizationTarget* DisplayStringsForCurrentLocalizationTarget = Find(InCurrentLocalizationPathId); DisplayStringsForCurrentLocalizationTarget && DisplayStringsForCurrentLocalizationTarget->bIsMounted)
667   Вызывает DisplayStringsForCurrentLocalizationTarget->TextIds.Remove(InTextId)
670 Если (FDisplayStringsForLocalizationTarget* DisplayStringsForNewLocalizationTarget = Find(InNewLocalizationPathId); DisplayStringsForNewLocalizationTarget && DisplayStringsForNewLocalizationTarget->bIsMounted)
673   Вызывает DisplayStringsForNewLocalizationTarget->TextIds.Add(InTextId)
```

<a id="sym-1196537"></a>

## FTextLocalizationManager::Get

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 677 · function

```
FTextLocalizationManager & FTextLocalizationManager::Get()
```

Границы Ctags · строки 677–680

```
679 Возвращает TLazySingleton<FTextLocalizationManager>::Get()
```

<a id="sym-1196538"></a>

## FTextLocalizationManager::TearDown

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 682 · function

```
void FTextLocalizationManager::TearDown()
```

AST · строки 682–689

```
684 Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
686 Вызывает FTextCache::TearDown()
687 Вызывает TLazySingleton<FTextLocalizationManager>::TearDown()
688 Вызывает FTextKey::TearDown()
```

<a id="sym-1196539"></a>

## FTextLocalizationManager::IsDisplayStringSupportEnabled

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 691 · function

```
bool FTextLocalizationManager::IsDisplayStringSupportEnabled()
```

AST · строки 691–710

```
693 Выбор ветви — switch (static_cast<TextLocalizationManager::EDisplayStringSupport>(TextLocalizationManager::DisplayStringSupport))
695   Ветка TextLocalizationManager::EDisplayStringSupport::Auto
696   Ветка препроцессора — #if UE_EDITOR
697     Возвращает true
698     Ветка препроцессора — #else
699       Возвращает !IsRunningDedicatedServer()
701   Ветка TextLocalizationManager::EDisplayStringSupport::Enabled
702     Возвращает true
703   Ветка TextLocalizationManager::EDisplayStringSupport::Disabled
704     Возвращает false
705   Ветка default
706     Вызывает checkf(false, TEXT("Unknown EDisplayStringSupport!"))
707     Выходит из ближайшего цикла или switch — break;
709 Возвращает true
```

<a id="sym-1196540"></a>

## FTextLocalizationManager::FTextLocalizationManager

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 712 · function

```
FTextLocalizationManager::FTextLocalizationManager()
```

AST · строки 712–720

```
713 Инициализирует — : TextRevisionCounter(1) // Default to 1 as 0 is considered unset , LocResTextSource(MakeShared<FLocalizationResourceTextSource>()) , PolyglotTextSource(MakeShared<FPolyglotTextSource>())
717 Объявляет — const bool bRefreshResources = false;
718 Вызывает RegisterTextSource(LocResTextSource.ToSharedRef(), bRefreshResources)
719 Вызывает RegisterTextSource(PolyglotTextSource.ToSharedRef(), bRefreshResources)
```

<a id="sym-1196541"></a>

## FTextLocalizationManager::~FTextLocalizationManager

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 722 · function

```
FTextLocalizationManager::~FTextLocalizationManager()
```

AST · строки 722–725

```
723 Пустое тело функции.
```

<a id="sym-1196542"></a>

## FTextLocalizationManager::DumpMemoryInfo

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 727 · function

```
void FTextLocalizationManager::DumpMemoryInfo() const
```

AST с фрагментами · строки 727–737

```
730 Объявляет — FReadScopeLock ScopeLock(DisplayStringTableRW);
731 Вызывает UE_LOG(LogTextLocalizationManager, Log, TEXT("DisplayStringLookupTable.GetAllocatedSize()=%" SIZE_T_FMT " elems=%d"), DisplayStringLookupTable.GetAllocatedSize(), DisplayStringLookupTable.Num())
734 Объявляет — FReadScopeLock ScopeLock(TextRevisionRW);
735 Вызывает UE_LOG(LogTextLocalizationManager, Log, TEXT("LocalTextRevisions.GetAllocatedSize()=%" SIZE_T_FMT " elems=%d"), LocalTextRevisions.GetAllocatedSize(), LocalTextRevisions.Num())
```

<a id="sym-1196543"></a>

## FTextLocalizationManager::CompactDataStructures

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 739 · function

```
void FTextLocalizationManager::CompactDataStructures()
```

AST · строки 739–755

```
741 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::CompactDataStructures)
742 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
744 Объявляет — double StartTime = FPlatformTime::Seconds();
746 Объявляет — FWriteScopeLock ScopeLock(DisplayStringTableRW);
747 Вызывает DisplayStringLookupTable.Shrink()
750 Объявляет — FWriteScopeLock ScopeLock(TextRevisionRW);
751 Вызывает LocalTextRevisions.Shrink()
753 Вызывает FTextKey::CompactDataStructures()
754 Вызывает UE_LOGF(LogTextLocalizationManager, Log, "Compacting localization data took %6.2fms", 1000.0 * (FPlatformTime::Seconds() - StartTime))
```

<a id="sym-1196544"></a>

## FTextLocalizationManager::DumpLiveTableImpl

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 758 · function

```
void FTextLocalizationManager::DumpLiveTableImpl(const FString * NamespaceFilter,const FString * KeyFilter,const FString * DisplayStringFilter,TFunctionRef<void (const FTextId & Id,const FTextConstDisplayStringRef & DisplayString)> Callback) const
```

AST · строки 758–796

```
760 Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
762 Объявляет — FDisplayStringLookupTable DisplayStringLookupTableToDump;
764 Объявляет — auto PassesFilter = [](const FString& Str, const FString* Filter) { return !Filter || Str.MatchesWildcard(*Filter, ESearchCase::IgnoreCase); // Note: This is case insensitive since its used from a debug command };
769 Объявляет — FReadScopeLock ScopeLock(DisplayStringTableRW);
770 Вызывает DisplayStringLookupTableToDump.Reserve(DisplayStringLookupTable.Num())
771 Перебор — for (const auto& DisplayStringPair : DisplayStringLookupTable)
773   Если (PassesFilter(DisplayStringPair.Key.GetNamespace().ToString(), NamespaceFilter) && PassesFilter(DisplayStringPair.Key.GetKey().ToString(), KeyFilter) && PassesFilter(**DisplayStringPair.Value.DisplayString, DisplayStringFilter))
777     Вызывает DisplayStringLookupTableToDump.Add(DisplayStringPair.Key, DisplayStringPair.Value)
782 Вызывает DisplayStringLookupTableToDump.KeySort([](const FTextId& A, const FTextId& B) { const int32 NamespaceResult = FCString::Strcmp(*A.GetNamespace().ToString(), *B.GetNamespace().ToString()); if (NamespaceResult != 0) { return NamespaceResult < 0; } return FCString::Strcmp(*A.GetKey().ToString(), *B.GetKey().ToString()) < 0; })
792 Перебор — for (const auto& DisplayStringPair : DisplayStringLookupTableToDump)
794   Вызывает Callback(DisplayStringPair.Key, DisplayStringPair.Value.DisplayString)
```

<a id="sym-1196545"></a>

## FTextLocalizationManager::DumpLiveTableImpl::__anon76bd8ef90e02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 765 · function

```
FTextLocalizationManager::DumpLiveTableImpl::__anon76bd8ef90e02(const FString& Str, const FString* Filter)
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — []
766 Возвращает !Filter || Str.MatchesWildcard(*Filter, ESearchCase::IgnoreCase)
```

<a id="sym-1196546"></a>

## FTextLocalizationManager::DumpLiveTableImpl::__anon76bd8ef90f02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 783 · function

```
FTextLocalizationManager::DumpLiveTableImpl::__anon76bd8ef90f02(const FTextId& A, const FTextId& B)
```

Лямбда AST · строки 783–790

```
782 Захват лямбды — []
784 Объявляет — const int32 NamespaceResult = FCString::Strcmp(*A.GetNamespace().ToString(), *B.GetNamespace().ToString());
785 Если (NamespaceResult != 0)
787   Возвращает NamespaceResult < 0
789 Возвращает FCString::Strcmp(*A.GetKey().ToString(), *B.GetKey().ToString()) < 0
```

<a id="sym-1196547"></a>

## FTextLocalizationManager::DumpLiveTable

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 798 · function

```
void FTextLocalizationManager::DumpLiveTable(const FString * NamespaceFilter,const FString * KeyFilter,const FString * DisplayStringFilter,const FLogCategoryBase * CategoryOverride) const
```

AST · строки 798–812

```
800 Ветка препроцессора — #if !NO_LOGGING
801   Объявляет — const FLogCategoryBase& Category = CategoryOverride ? *CategoryOverride : LogLocalization;
803   Вызывает UE_LOG_REF(Category, Display, TEXT("----------------------------------------------------------------------"))
805   Вызывает DumpLiveTableImpl(NamespaceFilter, KeyFilter, DisplayStringFilter, [&Category](const FTextId& Id, const FTextConstDisplayStringRef& DisplayString) { UE_LOG_REF(Category, Display, TEXT("LiveTableEntry: Namespace: '%s', Key: '%s', DisplayString: '%s'"), *Id.GetNamespace().ToString(), *Id.GetKey().ToString(), *TextLocalizationManager::ConditionDisplayStringForLog(*DisplayString)); })
810   Вызывает UE_LOG_REF(Category, Display, TEXT("----------------------------------------------------------------------"))
```

<a id="sym-1196548"></a>

## FTextLocalizationManager::DumpLiveTable::__anon76bd8ef91002

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 806 · function

```
FTextLocalizationManager::DumpLiveTable::__anon76bd8ef91002(const FTextId& Id, const FTextConstDisplayStringRef& DisplayString)
```

Лямбда AST · строки 806–808

```
805 Захват лямбды — [&Category]
807 Вызывает UE_LOG_REF(Category, Display, TEXT("LiveTableEntry: Namespace: '%s', Key: '%s', DisplayString: '%s'"), *Id.GetNamespace().ToString(), *Id.GetKey().ToString(), *TextLocalizationManager::ConditionDisplayStringForLog(*DisplayString))
```

<a id="sym-1196549"></a>

## FTextLocalizationManager::DumpLiveTable

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 814 · function

```
void FTextLocalizationManager::DumpLiveTable(const FString & OutputFilename,const FString * NamespaceFilter,const FString * KeyFilter,const FString * DisplayStringFilter) const
```

AST · строки 814–825

```
816 Объявляет — FString DumpString;
818 Вызывает DumpLiveTableImpl(NamespaceFilter, KeyFilter, DisplayStringFilter, [&DumpString](const FTextId& Id, const FTextConstDisplayStringRef& DisplayString) { DumpString += FString::Printf(TEXT("LiveTableEntry: Namespace: '%s', Key: '%s', DisplayString: '%s'"), *Id.GetNamespace().ToString(), *Id.GetKey().ToString(), *TextLocalizationManager::ConditionDisplayStringForLog(*DisplayString)); DumpString += LINE_TERMINATOR; })
824 Вызывает FFileHelper::SaveStringToFile(DumpString, *OutputFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-1196550"></a>

## FTextLocalizationManager::DumpLiveTable::__anon76bd8ef91102

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 819 · function

```
FTextLocalizationManager::DumpLiveTable::__anon76bd8ef91102(const FTextId& Id, const FTextConstDisplayStringRef& DisplayString)
```

Лямбда AST · строки 819–822

```
818 Захват лямбды — [&DumpString]
820 Обновляет DumpString операцией += с FString::Printf(TEXT("LiveTableEntry: Namespace: '%s', Key: '%s', DisplayString: '%s'"), *Id.GetNamespace().ToString(), *Id.GetKey().ToString(), *TextLocalizationManager::ConditionDisplayStringForLog(*DisplayString))
821 Обновляет DumpString операцией += с LINE_TERMINATOR
```

<a id="sym-1196551"></a>

## FTextLocalizationManager::AddOrUpdateDisplayStringInLiveTable

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 827 · function

```
void FTextLocalizationManager::AddOrUpdateDisplayStringInLiveTable(const FString & Namespace,const FString & Key,const FString & DisplayString,const FString * const SourceStringPtr)
```

AST · строки 827–865

```
829 Объявляет — const FTextId TextId(Namespace, Key);
832 Объявляет — FWriteScopeLock ScopeLock(DisplayStringTableRW);
834 Если (FDisplayStringEntry* LiveEntry = DisplayStringLookupTable.Find(TextId))
836   Если (SourceStringPtr)
838     Записывает в LiveEntry->SourceStringHash значение FTextLocalizationResource::HashString(*SourceStringPtr)
840   Записывает в LiveEntry->DisplayString значение MakeTextDisplayString(CopyTemp(DisplayString))
841   Вызывает DirtyLocalRevisionForTextId(TextId)
843   Вызывает UE_LOGF(LogConsoleResponse, Display, "Updated string for Namespace='%ls', Key='%ls' to DisplayString='%ls'", *Namespace, *Key, *TextLocalizationManager::ConditionDisplayStringForLog(DisplayString))
845 Иначе
845   Если (SourceStringPtr)
849     Объявляет — FDisplayStringEntry NewLiveEntry( FTextKey(), /*LocResID*/ INDEX_NONE, /*LocalizationTargetPathId*/ FTextLocalizationResource::HashString(*SourceStringPtr), /*SourceStringHash*/ MakeTextDisplayString(CopyTemp(DisplayString)) /*String*/ );
856     Вызывает DisplayStringLookupTable.Add(TextId, MoveTemp(NewLiveEntry))
859     Вызывает UE_LOGF(LogConsoleResponse, Display, "Added string for Namespace='%ls', Key='%ls' to DisplayString='%ls'", *Namespace, *Key, *TextLocalizationManager::ConditionDisplayStringForLog(DisplayString))
861   Иначе
863     Вызывает UE_LOGF(LogConsoleResponse, Display, "String not found for Namespace='%ls', Key='%ls'", *Namespace, *Key)
```

<a id="sym-1196552"></a>

## FTextLocalizationManager::GetRequestedLanguageName

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 869 · function

```
FString FTextLocalizationManager::GetRequestedLanguageName() const
```

AST · строки 869–873

```
871 Объявляет — ERequestedCultureOverrideLevel LanguageOverrideLevel = ERequestedCultureOverrideLevel::Defaults;
872 Возвращает GetRequestedLanguage(LanguageOverrideLevel)
```

<a id="sym-1196553"></a>

## FTextLocalizationManager::GetRequestedLocaleName

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 875 · function

```
FString FTextLocalizationManager::GetRequestedLocaleName() const
```

AST · строки 875–879

```
877 Объявляет — ERequestedCultureOverrideLevel LocaleOverrideLevel = ERequestedCultureOverrideLevel::Defaults;
878 Возвращает GetRequestedLocale(LocaleOverrideLevel)
```

<a id="sym-1196554"></a>

## FTextLocalizationManager::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 881 · function

```
FString FTextLocalizationManager::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory) const
```

AST · строки 881–892

```
883 Объявляет — FString NativeCultureName;
884 Перебор — for (const TSharedPtr<ILocalizedTextSource>& LocalizedTextSource : LocalizedTextSources)
886   Если (LocalizedTextSource->GetNativeCultureName(InCategory, NativeCultureName))
888     Выходит из ближайшего цикла или switch — break;
891 Возвращает NativeCultureName
```

<a id="sym-1196555"></a>

## FTextLocalizationManager::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 894 · function

```
TArray<FString> FTextLocalizationManager::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags) const
```

AST · строки 894–913

```
896 Объявляет — TSet<FString> LocalizedCultureNameSet;
897 Перебор — for (const TSharedPtr<ILocalizedTextSource>& LocalizedTextSource : LocalizedTextSources)
899   Вызывает LocalizedTextSource->GetLocalizedCultureNames(InLoadFlags, LocalizedCultureNameSet)
902 Объявляет — TArray<FString> LocalizedCultureNames = LocalizedCultureNameSet.Array();
903 Вызывает LocalizedCultureNames.Sort()
906 Объявляет — FInternationalization& I18N = FInternationalization::Get();
907 Вызывает LocalizedCultureNames.RemoveAll([&I18N](const FString& InCultureName) { return !I18N.IsCultureAllowed(InCultureName); })
912 Возвращает LocalizedCultureNames
```

<a id="sym-1196556"></a>

## FTextLocalizationManager::GetLocalizedCultureNames::__anon76bd8ef91202

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 908 · function

```
FTextLocalizationManager::GetLocalizedCultureNames::__anon76bd8ef91202(const FString& InCultureName)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [&I18N]
909 Возвращает !I18N.IsCultureAllowed(InCultureName)
```

<a id="sym-1196557"></a>

## FTextLocalizationManager::GetLocalizedLanguageName

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 915 · function

```
FString FTextLocalizationManager::GetLocalizedLanguageName() const
```

AST · строки 915–918

```
917 Возвращает LocalizedLanguageName
```

<a id="sym-1196558"></a>

## FTextLocalizationManager::GetLocalizationTargetPathId

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 920 · function

```
int32 FTextLocalizationManager::GetLocalizationTargetPathId(FStringView InLocalizationTargetPath)
```

AST · строки 920–927

```
922 Объявляет — FWriteScopeLock ScopeLock(DisplayStringTableRW);
924 Объявляет — int32 LocalizationTargetPathId = INDEX_NONE;
925 Вызывает DisplayStringsByLocalizationTargetId.FindOrAdd(InLocalizationTargetPath, &LocalizationTargetPathId)
926 Возвращает LocalizationTargetPathId
```

<a id="sym-1196559"></a>

## FTextLocalizationManager::RegisterTextSource

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 929 · function

```
void FTextLocalizationManager::RegisterTextSource(const TSharedRef<ILocalizedTextSource> & InLocalizedTextSource,const bool InRefreshResources)
```

AST · строки 929–941

```
931 Вызывает LocalizedTextSources.Add(InLocalizedTextSource)
932 Вызывает LocalizedTextSources.StableSort([](const TSharedPtr<ILocalizedTextSource>& InLocalizedTextSourceOne, const TSharedPtr<ILocalizedTextSource>& InLocalizedTextSourceTwo) { return InLocalizedTextSourceOne->GetPriority() > InLocalizedTextSourceTwo->GetPriority(); })
937 Если (InRefreshResources)
939   Вызывает RefreshResources()
```

<a id="sym-1196560"></a>

## FTextLocalizationManager::RegisterTextSource::__anon76bd8ef91302

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 933 · function

```
FTextLocalizationManager::RegisterTextSource::__anon76bd8ef91302(const TSharedPtr<ILocalizedTextSource>& InLocalizedTextSourceOne, const TSharedPtr<ILocalizedTextSource>& InLocalizedTextSourceTwo)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — []
934 Возвращает InLocalizedTextSourceOne->GetPriority() > InLocalizedTextSourceTwo->GetPriority()
```

<a id="sym-1196561"></a>

## FTextLocalizationManager::RegisterPolyglotTextData

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 943 · function

```
void FTextLocalizationManager::RegisterPolyglotTextData(const FPolyglotTextData & InPolyglotTextData,const bool InAddDisplayString)
```

AST · строки 943–947

```
945 Вызывает check(PolyglotTextSource.IsValid())
946 Вызывает RegisterPolyglotTextData(TArrayView<const FPolyglotTextData>(&InPolyglotTextData, 1), InAddDisplayString)
```

<a id="sym-1196562"></a>

## FTextLocalizationManager::RegisterPolyglotTextData

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 949 · function

```
void FTextLocalizationManager::RegisterPolyglotTextData(TArrayView<const FPolyglotTextData> InPolyglotTextDataArray,const bool InAddDisplayStrings)
```

AST с фрагментами · строки 949–1031

```
951 Перебор — for (const FPolyglotTextData& PolyglotTextData : InPolyglotTextDataArray)
953   Если (PolyglotTextData.IsValid())
955     Вызывает PolyglotTextSource->RegisterPolyglotTextData(PolyglotTextData)
959 Если (InAddDisplayStrings)
961   Объявляет — auto GetLocalizedStringForPolyglotData = [this](const FPolyglotTextData& PolyglotTextData, FString& OutLocalizedString) -> bool { // Work out which culture to use - this is typically the current language unless we're in the // editor where the game localization preview affects the language we use for game text FString CultureName; #if WITH_EDITOR if (PolyglotTextData.GetCategory() == ELocalizedTextSourceCategory::Game) { if (bIsGameLocalizationPreviewEnabled) { CultureName = GetConfiguredGameLocalizationPreviewLanguage(); } else if (!GIsEditor || ShouldForceLoadGameLocalization()) { CultureName = FInternationalization::Get().GetCurrentLanguage()->GetName(); } } else #endif { CultureName = FInternationalization::Get().GetCurrentLanguage()->GetName(); } if (!CultureName.IsEmpty()) { const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(CultureName); for (const FString& PrioritizedCultureName : PrioritizedCultureNames) { if (PolyglotTextData.GetLocalizedString(PrioritizedCultureName, OutLocalizedString)) { return true; } } } if (PolyglotTextData.IsMinimalPatch()) { return false; } OutLocalizedString = PolyglotTextData.GetNativeString(); return true; };
1005   Объявляет — FTextLocalizationResource TextLocalizationResource;
1006   Перебор — for (const FPolyglotTextData& PolyglotTextData : InPolyglotTextDataArray)
1008     Если (!PolyglotTextData.IsValid())
1010       Переходит к следующей итерации — continue;
1013     Объявляет — FString LocalizedString;
1014     Если (GetLocalizedStringForPolyglotData(PolyglotTextData, LocalizedString))
1016       Вызывает TextLocalizationResource.AddEntry( PolyglotTextData.GetNamespace(), PolyglotTextData.GetKey(), PolyglotTextData.GetNativeString(), LocalizedString, 0 )
1026   Если (!TextLocalizationResource.IsEmpty())
1028     Вызывает UpdateLiveTable(MoveTemp(TextLocalizationResource))
```

<a id="sym-1196563"></a>

## FTextLocalizationManager::RegisterPolyglotTextData::__anon76bd8ef91402

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 962 · function

```
bool FTextLocalizationManager::RegisterPolyglotTextData::__anon76bd8ef91402(const FPolyglotTextData& PolyglotTextData, FString& OutLocalizedString)
```

Лямбда AST с фрагментами · строки 962–1003

```
961 Захват лямбды — [this]
965 Объявляет — FString CultureName;
966 Ветка препроцессора — #if WITH_EDITOR
967   Если (PolyglotTextData.GetCategory() == ELocalizedTextSourceCategory::Game)
969     Если (bIsGameLocalizationPreviewEnabled)
971       Записывает в CultureName значение GetConfiguredGameLocalizationPreviewLanguage()
973     Иначе
973       Если (!GIsEditor || ShouldForceLoadGameLocalization())
975         Записывает в CultureName значение FInternationalization::Get().GetCurrentLanguage()->GetName()
978   Фрагмент с неоднозначным синтаксисом — else
981 Записывает в CultureName значение FInternationalization::Get().GetCurrentLanguage()->GetName()
984 Если (!CultureName.IsEmpty())
986   Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(CultureName);
987   Перебор — for (const FString& PrioritizedCultureName : PrioritizedCultureNames)
989     Если (PolyglotTextData.GetLocalizedString(PrioritizedCultureName, OutLocalizedString))
991       Возвращает true
996 Если (PolyglotTextData.IsMinimalPatch())
998   Возвращает false
1001 Записывает в OutLocalizedString значение PolyglotTextData.GetNativeString()
1002 Возвращает true
```

<a id="sym-1196564"></a>

## FTextLocalizationManager::FindDisplayString_Internal

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1033 · function

```
FTextConstDisplayStringPtr FTextLocalizationManager::FindDisplayString_Internal(const FTextId & TextId,const FString & SourceString) const
```

AST · строки 1033–1067

```
1035 Если (!IsInitialized())
1037   Возвращает nullptr
1040 Ветка препроцессора — #if ENABLE_LOC_TESTING
1042   Объявляет — FInternationalization& I18N = FInternationalization::Get();
1043   Если (I18N.GetCurrentLanguage()->GetName() == FLeetCulture::StaticGetName())
1045     Объявляет — FTextDisplayStringRef TmpDisplayString = MakeTextDisplayString(CopyTemp(SourceString));
1046     Вызывает FInternationalization::Leetify(*TmpDisplayString)
1047     Возвращает TmpDisplayString
1049   Если (I18N.GetCurrentLanguage()->GetName() == FKeysCulture::StaticGetName())
1051     Возвращает MakeTextDisplayString(TextLocalizationManager::KeyifyTextId(TextId))
1056 Объявляет — FReadScopeLock ScopeLock(DisplayStringTableRW);
1058 Если (const FDisplayStringEntry* LiveEntry = DisplayStringLookupTable.Find(TextId))
1060   Если (SourceString.IsEmpty() || LiveEntry->SourceStringHash == FTextLocalizationResource::HashString(SourceString))
1062     Возвращает LiveEntry->DisplayString
1066 Возвращает nullptr
```

<a id="sym-1196565"></a>

## FTextLocalizationManager::FindDisplayString

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1069 · function

```
FTextConstDisplayStringPtr FTextLocalizationManager::FindDisplayString(const FTextKey & Namespace,const FTextKey & Key,const FString * const SourceStringPtr) const
```

AST · строки 1069–1090

```
1071 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::FindDisplayString)
1073 Если (Key.IsEmpty() || !FTextLocalizationManager::IsDisplayStringSupportEnabled())
1075   Возвращает nullptr
1078 Объявляет — auto GetSourceStringRef = [SourceStringPtr]() -> const FString& { if (SourceStringPtr) { return *SourceStringPtr; } static const FString EmptyString; return EmptyString; };
1089 Возвращает FindDisplayString_Internal(FTextId(Namespace, Key), GetSourceStringRef())
```

<a id="sym-1196566"></a>

## FTextLocalizationManager::FindDisplayString::__anon76bd8ef91502

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1079 · function

```
const FString & FTextLocalizationManager::FindDisplayString::__anon76bd8ef91502()
```

Лямбда AST · строки 1079–1087

```
1078 Захват лямбды — [SourceStringPtr]
1080 Если (SourceStringPtr)
1082   Возвращает *SourceStringPtr
1085 Объявляет — static const FString EmptyString;
1086 Возвращает EmptyString
```

<a id="sym-1196567"></a>

## FTextLocalizationManager::GetDisplayString

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1092 · function

```
FTextConstDisplayStringPtr FTextLocalizationManager::GetDisplayString(const FTextKey & Namespace,const FTextKey & Key,const FString * const SourceStringPtr) const
```

AST · строки 1092–1147

```
1094 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::GetDisplayString)
1096 Если (Key.IsEmpty() || !FTextLocalizationManager::IsDisplayStringSupportEnabled())
1098   Возвращает nullptr
1101 Объявляет — FTextId TextId(Namespace, Key);
1104 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
1106   Объявляет — const FString FullNamespace = TextId.GetNamespace().ToString();
1107   Объявляет — const FString DisplayNamespace = TextNamespaceUtil::StripPackageNamespace(FullNamespace);
1108   Если (!DisplayNamespace.Equals(FullNamespace, ESearchCase::CaseSensitive))
1110     Записывает в TextId значение FTextId(DisplayNamespace, TextId.GetKey())
1115 Объявляет — auto GetSourceStringRef = [SourceStringPtr]() -> const FString& { if (SourceStringPtr) { return *SourceStringPtr; } static const FString EmptyString; return EmptyString; };
1126 Объявляет — const FString& SourceString = GetSourceStringRef();
1128 Если (FTextConstDisplayStringPtr DisplayString = FindDisplayString_Internal(TextId, SourceString))
1130   Возвращает DisplayString
1133 Ветка препроцессора — #if ENABLE_LOC_TESTING
1134   Если (FCommandLine::IsInitialized())
1136     Объявляет — static const bool bShouldLEETIFYUnlocalizedString = FParse::Param(FCommandLine::Get(), TEXT("LEETIFYUnlocalized"));
1137     Если (bShouldLEETIFYUnlocalizedString)
1139       Объявляет — FTextDisplayStringRef TmpDisplayString = MakeTextDisplayString(CopyTemp(SourceString));
1140       Вызывает FInternationalization::Leetify(*TmpDisplayString)
1141       Возвращает TmpDisplayString
1146 Возвращает nullptr
```

<a id="sym-1196568"></a>

## FTextLocalizationManager::GetDisplayString::__anon76bd8ef91602

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1116 · function

```
const FString & FTextLocalizationManager::GetDisplayString::__anon76bd8ef91602()
```

Лямбда AST · строки 1116–1124

```
1115 Захват лямбды — [SourceStringPtr]
1117 Если (SourceStringPtr)
1119   Возвращает *SourceStringPtr
1122 Объявляет — static const FString EmptyString;
1123 Возвращает EmptyString
```

<a id="sym-1196569"></a>

## FTextLocalizationManager::GetLocResID

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1150 · function

```
bool FTextLocalizationManager::GetLocResID(const FTextKey & Namespace,const FTextKey & Key,FString & OutLocResId) const
```

AST · строки 1150–1165

```
1152 Объявляет — FReadScopeLock ScopeLock(DisplayStringTableRW);
1154 Объявляет — const FTextId TextId(Namespace, Key);
1156 Объявляет — const FDisplayStringEntry* LiveEntry = DisplayStringLookupTable.Find(TextId);
1158 Если (LiveEntry != nullptr && !LiveEntry->LocResID.IsEmpty())
1160   Вызывает LiveEntry->LocResID.ToString(OutLocResId)
1161   Возвращает true
1164 Возвращает false
```

<a id="sym-1196570"></a>

## FTextLocalizationManager::GetTextRevision

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1169 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint16 FTextLocalizationManager::GetTextRevision() const
```

AST · строки 1169–1173

```
1171 Объявляет — FReadScopeLock ScopeLock(TextRevisionRW);
1172 Возвращает TextRevisionCounter
```

<a id="sym-1196571"></a>

## FTextLocalizationManager::GetLocalRevisionForTextId

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1175 · function

```
uint16 FTextLocalizationManager::GetLocalRevisionForTextId(const FTextId & InTextId) const
```

AST · строки 1175–1186

```
1177 Если (!InTextId.IsEmpty())
1179   Объявляет — FReadScopeLock ScopeLock(TextRevisionRW);
1180   Если (const uint16* FoundLocalRevision = LocalTextRevisions.Find(InTextId))
1182     Возвращает *FoundLocalRevision
1185 Возвращает 0
```

<a id="sym-1196572"></a>

## FTextLocalizationManager::GetTextRevisions

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1189 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FTextLocalizationManager::GetTextRevisions(const FTextId & InTextId,uint16 & OutGlobalTextRevision,uint16 & OutLocalTextRevision) const
```

AST · строки 1189–1202

```
1191 Объявляет — FReadScopeLock ScopeLock(TextRevisionRW);
1193 Записывает в OutGlobalTextRevision значение TextRevisionCounter
1194 Если (const uint16* FoundLocalRevision = InTextId.IsEmpty() ? nullptr : LocalTextRevisions.Find(InTextId))
1196   Записывает в OutLocalTextRevision значение *FoundLocalRevision
1198 Иначе
1200   Записывает в OutLocalTextRevision значение 0
```

<a id="sym-1196573"></a>

## FTextLocalizationManager::UpdateFromLocalizationResource

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1204 · function

```
void FTextLocalizationManager::UpdateFromLocalizationResource(const FString & LocalizationResourceFilePath)
```

AST · строки 1204–1209

```
1206 Объявляет — FTextLocalizationResource TextLocalizationResource;
1207 Вызывает TextLocalizationResource.LoadFromFile(LocalizationResourceFilePath, 0)
1208 Вызывает UpdateLiveTable(MoveTemp(TextLocalizationResource))
```

<a id="sym-1196574"></a>

## FTextLocalizationManager::UpdateFromLocalizationResource

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1211 · function

```
void FTextLocalizationManager::UpdateFromLocalizationResource(const FTextLocalizationResource & TextLocalizationResource)
```

AST · строки 1211–1214

```
1213 Вызывает UpdateLiveTable(CopyTemp(TextLocalizationResource))
```

<a id="sym-1196575"></a>

## FTextLocalizationManager::WaitForAsyncTasks

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1216 · function

```
void FTextLocalizationManager::WaitForAsyncTasks()
```

AST · строки 1216–1229

```
1218 Вызывает SCOPED_BOOT_TIMING("FTextLocalizationManager::WaitForAsyncTasks")
1219 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTextLocalizationManager::WaitForAsyncTasks"), STAT_WaitForAsyncLocalizationTasks, STATGROUP_LoadTime)
1221 Если (AsyncLocalizationTask)
1223   Если (FTaskGraphInterface::IsRunning())
1225     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(AsyncLocalizationTask)
1227   Вызывает AsyncLocalizationTask.SafeRelease()
```

<a id="sym-1196576"></a>

## FTextLocalizationManager::NotifyWhenAsyncTasksCompleted

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1231 · function

```
void FTextLocalizationManager::NotifyWhenAsyncTasksCompleted(TUniqueFunction<void ()> && Notification)
```

AST · строки 1231–1241

```
1233 Если (AsyncLocalizationTask)
1235   Вызывает QueueAsyncTask(MoveTemp(Notification))
1237 Иначе
1239   Вызывает Notification()
```

<a id="sym-1196577"></a>

## FTextLocalizationManager::RefreshResources

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1243 · function

```
void FTextLocalizationManager::RefreshResources(TUniqueFunction<void ()> && Notification)
```

AST · строки 1243–1255

```
1245 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::None;
1246 Обновляет LocLoadFlags операцией |= с (WITH_EDITOR ? ELocalizationLoadFlags::Editor : ELocalizationLoadFlags::None)
1247 Обновляет LocLoadFlags операцией |= с (FApp::IsGame() ? ELocalizationLoadFlags::Game : ELocalizationLoadFlags::None)
1248 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Engine
1249 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Native
1250 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Additional
1252 Вызывает CacheLocalizedLanguageName(LocLoadFlags)
1254 Вызывает LoadLocalizationResourcesForCulture_Async(FInternationalization::Get().GetCurrentLanguage()->GetName(), LocLoadFlags, MoveTemp(Notification))
```

<a id="sym-1196578"></a>

## FTextLocalizationManager::HandleLocalizationTargetsMounted

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1257 · function

```
void FTextLocalizationManager::HandleLocalizationTargetsMounted(TArrayView<const FString> LocalizationTargetPaths,TUniqueFunction<void ()> && Notification)
```

AST · строки 1257–1321

```
1259 Если (!IsInitialized() || LocalizationTargetPaths.IsEmpty())
1262   Если (Notification)
1264     Вызывает Notification()
1266   Завершает вызов без значения
1270 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled())
1272   Если (Notification)
1274     Вызывает Notification()
1276   Завершает вызов без значения
1281 Объявляет — FWriteScopeLock ScopeLock(DisplayStringTableRW);
1282 Перебор — for (const FString& LocalizationTargetPath : LocalizationTargetPaths)
1284   Объявляет — FDisplayStringsForLocalizationTarget& DisplayStringsForLocalizationTarget = DisplayStringsByLocalizationTargetId.FindOrAdd(LocalizationTargetPath);
1285   Записывает в DisplayStringsForLocalizationTarget.bIsMounted значение true
1289 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::None;
1290 Обновляет LocLoadFlags операцией |= с (WITH_EDITOR ? ELocalizationLoadFlags::Editor : ELocalizationLoadFlags::None)
1291 Обновляет LocLoadFlags операцией |= с (FApp::IsGame() ? ELocalizationLoadFlags::Game : ELocalizationLoadFlags::None)
1292 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Engine
1293 Обновляет LocLoadFlags операцией |= с ELocalizationLoadFlags::Native
1295 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(FInternationalization::Get().GetCurrentLanguage()->GetName());
1297 Вызывает QueueAsyncTask([AvailableTextSources = LocalizedTextSources, LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]() { for (const FString& LocalizationTargetPath : LocalizationTargetPaths) { if (!IFileManager::Get().DirectoryExists(*LocalizationTargetPath)) { continue; } FTextLocalizationMetaDataResource LocMetaResource; { const FString LocMetaFilename = FPaths::GetBaseFilename(LocalizationTargetPath) + TEXT(".locmeta"); LocMetaResource.LoadFromFile(LocalizationTargetPath / LocMetaFilename); } // We don't allow dynamically loaded UGC localization data to replace any existing data const ELocalizationLoadFlags FinalLocLoadFlags = LocLoadFlags | (LocMetaResource.bIsUGC ? ELocalizationLoadFlags::SkipExisting : ELocalizationLoadFlags::None); FTextLocalizationManager::Get().LoadLocalizationTargetsForPrioritizedCultures_Sync(AvailableTextSources, MakeArrayView(&LocalizationTargetPath, 1), PrioritizedCultureNames, FinalLocLoadFlags); } if (Notification) { Notification(); } })
```

<a id="sym-1196579"></a>

## FTextLocalizationManager::HandleLocalizationTargetsMounted::__anon76bd8ef91702

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1298 · function

```
FTextLocalizationManager::HandleLocalizationTargetsMounted::__anon76bd8ef91702()
```

Лямбда AST · строки 1298–1320

```
1297 Захват лямбды — [AvailableTextSources = LocalizedTextSources, LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]
1299 Перебор — for (const FString& LocalizationTargetPath : LocalizationTargetPaths)
1301   Если (!IFileManager::Get().DirectoryExists(*LocalizationTargetPath))
1303     Переходит к следующей итерации — continue;
1306   Объявляет — FTextLocalizationMetaDataResource LocMetaResource;
1308   Объявляет — const FString LocMetaFilename = FPaths::GetBaseFilename(LocalizationTargetPath) + TEXT(".locmeta");
1309   Вызывает LocMetaResource.LoadFromFile(LocalizationTargetPath / LocMetaFilename)
1313   Объявляет — const ELocalizationLoadFlags FinalLocLoadFlags = LocLoadFlags | (LocMetaResource.bIsUGC ? ELocalizationLoadFlags::SkipExisting : ELocalizationLoadFlags::None);
1314   Вызывает FTextLocalizationManager::Get().LoadLocalizationTargetsForPrioritizedCultures_Sync(AvailableTextSources, MakeArrayView(&LocalizationTargetPath, 1), PrioritizedCultureNames, FinalLocLoadFlags)
1316 Если (Notification)
1318   Вызывает Notification()
```

<a id="sym-1196580"></a>

## FTextLocalizationManager::HandleLocalizationTargetsUnmounted

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1323 · function

```
void FTextLocalizationManager::HandleLocalizationTargetsUnmounted(TArrayView<const FString> LocalizationTargetPaths,TUniqueFunction<void ()> && Notification)
```

AST · строки 1323–1382

```
1325 Если (!IsInitialized() || LocalizationTargetPaths.IsEmpty())
1328   Если (Notification)
1330     Вызывает Notification()
1332   Завершает вызов без значения
1336 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled())
1338   Если (Notification)
1340     Вызывает Notification()
1342   Завершает вызов без значения
1346 Вызывает QueueAsyncTask([LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), Notification = MoveTemp(Notification)]() { TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::HandleLocalizationTargetsUnmounted); LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings")); FTextLocalizationManager& TLM = FTextLocalizationManager::Get(); FTextCache& TextCache = FTextCache::Get(); // Lock while updating the tables FWriteScopeLock ScopeLock(TLM.DisplayStringTableRW); // Discard the data for each localization target that was unmounted, and mark the target as no longer mounted so that we no longer track its text IDs for (const FString& LocalizationTargetPath : LocalizationTargetPaths) { FDisplayStringsForLocalizationTarget& DisplayStringsForLocalizationTarget = TLM.DisplayStringsByLocalizationTargetId.FindOrAdd(LocalizationTargetPath); if (DisplayStringsForLocalizationTarget.bIsMounted) { for (const FTextId& TextId : DisplayStringsForLocalizationTarget.TextIds) { TLM.DisplayStringLookupTable.Remove(TextId); } TextCache.RemoveCache(DisplayStringsForLocalizationTarget.TextIds); DisplayStringsForLocalizationTarget.TextIds.Empty(); DisplayStringsForLocalizationTarget.bIsMounted = false; } } // Allow any lingering texts that were referencing the unloaded display strings to release their references TLM.DirtyTextRevision(); if (Notification) { Notification(); } })
```

<a id="sym-1196581"></a>

## FTextLocalizationManager::HandleLocalizationTargetsUnmounted::__anon76bd8ef91802

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1347 · function

```
FTextLocalizationManager::HandleLocalizationTargetsUnmounted::__anon76bd8ef91802()
```

Лямбда AST · строки 1347–1381

```
1346 Захват лямбды — [LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), Notification = MoveTemp(Notification)]
1348 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::HandleLocalizationTargetsUnmounted)
1349 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1351 Объявляет — FTextLocalizationManager& TLM = FTextLocalizationManager::Get();
1352 Объявляет — FTextCache& TextCache = FTextCache::Get();
1355 Объявляет — FWriteScopeLock ScopeLock(TLM.DisplayStringTableRW);
1358 Перебор — for (const FString& LocalizationTargetPath : LocalizationTargetPaths)
1360   Объявляет — FDisplayStringsForLocalizationTarget& DisplayStringsForLocalizationTarget = TLM.DisplayStringsByLocalizationTargetId.FindOrAdd(LocalizationTargetPath);
1361   Если (DisplayStringsForLocalizationTarget.bIsMounted)
1363     Перебор — for (const FTextId& TextId : DisplayStringsForLocalizationTarget.TextIds)
1365       Вызывает TLM.DisplayStringLookupTable.Remove(TextId)
1367     Вызывает TextCache.RemoveCache(DisplayStringsForLocalizationTarget.TextIds)
1369     Вызывает DisplayStringsForLocalizationTarget.TextIds.Empty()
1370     Записывает в DisplayStringsForLocalizationTarget.bIsMounted значение false
1375 Вызывает TLM.DirtyTextRevision()
1377 Если (Notification)
1379   Вызывает Notification()
```

<a id="sym-1196582"></a>

## FTextLocalizationManager::OnPakFileMounted

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1384 · function

```
void FTextLocalizationManager::OnPakFileMounted(const IPakFile & PakFile)
```

AST · строки 1384–1397

```
1386 Вызывает SCOPED_BOOT_TIMING("FTextLocalizationManager::OnPakFileMounted")
1387 Вызывает LLM_SCOPE(ELLMTag::Localization)
1389 Объявляет — int32 ChunkId = PakFile.PakGetPakchunkIndex();
1390 Если (ChunkId == INDEX_NONE || ChunkId == 0 || PakFile.GetNumFiles() == 0)
1393   Завершает вызов без значения
1396 Вызывает LoadChunkedLocalizationResources_Async(ChunkId, PakFile.PakGetPakFilename())
```

<a id="sym-1196583"></a>

## FTextLocalizationManager::OnCultureChanged

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1399 · function

```
void FTextLocalizationManager::OnCultureChanged()
```

AST · строки 1399–1431

```
1401 Если (!IsInitialized())
1405   Завершает вызов без значения
1408 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled())
1411   Вызывает DirtyTextRevision()
1412   Завершает вызов без значения
1415 Ветка препроцессора — #if ENABLE_LOC_TESTING
1416   Если (FInternationalization::Get().GetCurrentLanguage()->GetName() == FLeetCulture::StaticGetName() || FInternationalization::Get().GetCurrentLanguage()->GetName() == FKeysCulture::StaticGetName())
1419     Вызывает DirtyTextRevision()
1420     Завершает вызов без значения
1424 Вызывает RefreshResources()
1426 Если (!TextLocalizationManager::AsyncLoadLocalizationDataOnLanguageChange)
1428   Объявляет — FSlowHeartBeatScope SuspendHeartBeat;
1429   Вызывает WaitForAsyncTasks()
```

<a id="sym-1196584"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForCulture_Sync

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1433 · function

```
void FTextLocalizationManager::LoadLocalizationResourcesForCulture_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,const FString & CultureName,const ELocalizationLoadFlags LocLoadFlags)
```

AST · строки 1433–1451

```
1435 Вызывает LLM_SCOPE(ELLMTag::Localization)
1438 Если (CultureName.IsEmpty())
1440   Завершает вызов без значения
1444 Объявляет — const FCulturePtr Culture = FInternationalization::Get().GetCulture(CultureName);
1445 Если (!Culture.IsValid())
1447   Завершает вызов без значения
1450 Вызывает LoadLocalizationResourcesForPrioritizedCultures_Sync(AvailableTextSources, FInternationalization::Get().GetPrioritizedCultureNames(CultureName), LocLoadFlags)
```

<a id="sym-1196585"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1453 · function

```
void FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async(const FString & CultureName,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

AST · строки 1453–1463

```
1455 Вызывает QueueAsyncTask([AvailableTextSources = LocalizedTextSources, CultureName, LocLoadFlags, Notification = MoveTemp(Notification)]() { FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, CultureName, LocLoadFlags); if (Notification) { Notification(); } })
```

<a id="sym-1196586"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async::__anon76bd8ef91902

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1456 · function

```
FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async::__anon76bd8ef91902()
```

Лямбда AST · строки 1456–1462

```
1455 Захват лямбды — [AvailableTextSources = LocalizedTextSources, CultureName, LocLoadFlags, Notification = MoveTemp(Notification)]
1457 Вызывает FTextLocalizationManager::Get().LoadLocalizationResourcesForCulture_Sync(AvailableTextSources, CultureName, LocLoadFlags)
1458 Если (Notification)
1460   Вызывает Notification()
```

<a id="sym-1196587"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Sync

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1465 · function

```
void FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags)
```

AST · строки 1465–1493

```
1467 Вызывает LLM_SCOPE(ELLMTag::Localization)
1468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures)
1471 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled() || PrioritizedCultureNames.Num() == 0)
1473   Завершает вызов без значения
1476 Объявляет — const ELocalizationLoadFlags FinalLocLoadFlags = LocLoadFlags | (ShouldForceLoadGameLocalization() ? ELocalizationLoadFlags::ForceLocalizedGame : ELocalizationLoadFlags::None);
1479 Объявляет — FTextLocalizationResource TextLocalizationResource;
1480 Перебор — for (const TSharedPtr<ILocalizedTextSource>& LocalizedTextSource : AvailableTextSources)
1482   Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1483   Вызывает LocalizedTextSource->LoadLocalizedResources(FinalLocLoadFlags, PrioritizedCultureNames, TextLocalizationResource, TextLocalizationResource)
1488 Объявляет — FUpdateLiveTableOptions UpdateOptions;
1489 Записывает в UpdateOptions.bReplaceExisting значение !EnumHasAnyFlags(FinalLocLoadFlags, ELocalizationLoadFlags::SkipExisting)
1491 Вызывает UpdateLiveTable(MoveTemp(TextLocalizationResource), UpdateOptions)
```

<a id="sym-1196588"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1495 · function

```
void FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async(TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

AST · строки 1495–1505

```
1497 Вызывает QueueAsyncTask([AvailableTextSources = LocalizedTextSources, PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]() { FTextLocalizationManager::Get().LoadLocalizationResourcesForPrioritizedCultures_Sync(AvailableTextSources, PrioritizedCultureNames, LocLoadFlags); if (Notification) { Notification(); } })
```

<a id="sym-1196589"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async::__anon76bd8ef91a02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1498 · function

```
FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async::__anon76bd8ef91a02()
```

Лямбда AST · строки 1498–1504

```
1497 Захват лямбды — [AvailableTextSources = LocalizedTextSources, PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]
1499 Вызывает FTextLocalizationManager::Get().LoadLocalizationResourcesForPrioritizedCultures_Sync(AvailableTextSources, PrioritizedCultureNames, LocLoadFlags)
1500 Если (Notification)
1502   Вызывает Notification()
```

<a id="sym-1196590"></a>

## FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Sync

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1507 · function

```
void FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,TArrayView<const FString> LocalizationTargetPaths,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags)
```

AST · строки 1507–1575

```
1509 Вызывает LLM_SCOPE(ELLMTag::Localization)
1510 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures)
1513 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled() || PrioritizedCultureNames.Num() == 0 || LocalizationTargetPaths.Num() == 0)
1515   Завершает вызов без значения
1519 Объявляет — FTextLocalizationResource TextLocalizationResource;
1520 Перебор — for (const FString& LocalizationTargetPath : LocalizationTargetPaths)
1522   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Loading LocRes data from '%ls'", *LocalizationTargetPath)
1525 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1526 Вызывает LocResTextSource->LoadLocalizedResourcesFromPaths(LocalizationTargetPaths, LocalizationTargetPaths, TArrayView<FString>(), LocLoadFlags, PrioritizedCultureNames, TextLocalizationResource, TextLocalizationResource)
1531 Объявляет — bool bNeedsFullRefresh = false;
1534 Объявляет — TArray<FTextId> NewTextIds;
1535 Вызывает TextLocalizationResource.Entries.GenerateKeyArray(NewTextIds)
1537 Перебор — for (const TSharedPtr<ILocalizedTextSource>& LocalizedTextSource : AvailableTextSources)
1539   Если (LocalizedTextSource->GetPriority() <= LocResTextSource->GetPriority())
1541     Переходит к следующей итерации — continue;
1544   Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1545   Перебор — for (const FTextId& NewTextId : NewTextIds)
1547     Если (LocalizedTextSource->QueryLocalizedResource(LocLoadFlags, PrioritizedCultureNames, NewTextId, TextLocalizationResource, TextLocalizationResource) == EQueryLocalizedResourceResult::NotImplemented)
1549       Записывает в bNeedsFullRefresh значение true
1550       Выходит из ближайшего цикла или switch — break;
1554   Если (bNeedsFullRefresh)
1556     Выходит из ближайшего цикла или switch — break;
1562 Если (bNeedsFullRefresh)
1564   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Patching LocRes data failed, performing full refresh")
1565   Вызывает LoadLocalizationResourcesForPrioritizedCultures_Sync(AvailableTextSources, PrioritizedCultureNames, LocLoadFlags)
1567 Иначе
1569   Объявляет — FUpdateLiveTableOptions UpdateOptions;
1570   Записывает в UpdateOptions.bReplaceExisting значение !EnumHasAnyFlags(LocLoadFlags, ELocalizationLoadFlags::SkipExisting)
1572   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Patching LocRes data for %d entries", TextLocalizationResource.Entries.Num())
1573   Вызывает UpdateLiveTable(MoveTemp(TextLocalizationResource), UpdateOptions)
```

<a id="sym-1196591"></a>

## FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1577 · function

```
void FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async(TArrayView<const FString> LocalizationTargetPaths,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

AST · строки 1577–1587

```
1579 Вызывает QueueAsyncTask([AvailableTextSources = LocalizedTextSources, LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]() { FTextLocalizationManager::Get().LoadLocalizationTargetsForPrioritizedCultures_Sync(AvailableTextSources, LocalizationTargetPaths, PrioritizedCultureNames, LocLoadFlags); if (Notification) { Notification(); } })
```

<a id="sym-1196592"></a>

## FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async::__anon76bd8ef91b02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1580 · function

```
FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async::__anon76bd8ef91b02()
```

Лямбда AST · строки 1580–1586

```
1579 Захват лямбды — [AvailableTextSources = LocalizedTextSources, LocalizationTargetPaths = TArray<FString>(LocalizationTargetPaths), PrioritizedCultureNames = TArray<FString>(PrioritizedCultureNames), LocLoadFlags, Notification = MoveTemp(Notification)]
1581 Вызывает FTextLocalizationManager::Get().LoadLocalizationTargetsForPrioritizedCultures_Sync(AvailableTextSources, LocalizationTargetPaths, PrioritizedCultureNames, LocLoadFlags)
1582 Если (Notification)
1584   Вызывает Notification()
```

<a id="sym-1196593"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Sync

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1589 · function

```
void FTextLocalizationManager::LoadChunkedLocalizationResources_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,const int32 ChunkId,const FString & PakFilename)
```

AST · строки 1589–1687

```
1591 Вызывает LLM_SCOPE(ELLMTag::Localization)
1592 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::LoadChunkedLocalizationResources)
1594 Вызывает check(ChunkId != INDEX_NONE)
1596 Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Request to load localization data for chunk %d (from PAK '%ls')", ChunkId, *PakFilename)
1599 Если (LocResTextSource->HasRegisteredChunkId(ChunkId))
1601   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as this chunk has already been processed", ChunkId, *PakFilename)
1602   Завершает вызов без значения
1606 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled())
1608   Вызывает LocResTextSource->RegisterChunkId(ChunkId)
1610   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as display strings are disabled", ChunkId, *PakFilename)
1611   Завершает вызов без значения
1615 Если (!IsInitialized())
1618   Вызывает LocResTextSource->RegisterChunkId(ChunkId)
1620   Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as the localization manager isn't ready", ChunkId, *PakFilename)
1621   Завершает вызов без значения
1624 Объявляет — TArray<FString> GameLocalizationPaths;
1625 Обновляет GameLocalizationPaths операцией += с FPaths::GetGameLocalizationPaths()
1628 Объявляет — TArray<FString> ChunkedLocalizationTargets = FLocalizationResourceTextSource::GetChunkedLocalizationTargets();
1629 Вызывает ChunkedLocalizationTargets.RemoveAll([&GameLocalizationPaths](const FString& LocalizationTarget) { return !GameLocalizationPaths.Contains(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTarget); })
1636 Объявляет — TArray<FString> PrioritizedLocalizationPaths;
1637 Перебор — for (const FString& LocalizationTarget : ChunkedLocalizationTargets)
1639   Объявляет — const FString ChunkedLocalizationTargetName = TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId(LocalizationTarget, ChunkId);
1641   Объявляет — FString ChunkedLocalizationTargetPath = FPaths::ProjectContentDir() / TEXT("Localization") / ChunkedLocalizationTargetName;
1642   Если (!IFileManager::Get().DirectoryExists(*ChunkedLocalizationTargetPath))
1644     Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as the localization directory for '%ls' was not yet available", ChunkId, *PakFilename, *ChunkedLocalizationTargetName)
1645     Завершает вызов без значения
1648   Объявляет — FTextLocalizationMetaDataResource LocMetaResource;
1650   Объявляет — const FString LocMetaFilename = ChunkedLocalizationTargetPath / FString::Printf(TEXT("%s.locmeta"), *ChunkedLocalizationTargetName);
1651   Если (!IFileManager::Get().FileExists(*LocMetaFilename))
1653     Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as the LocMeta file for '%ls' was not yet available", ChunkId, *PakFilename, *ChunkedLocalizationTargetName)
1654     Завершает вызов без значения
1656   Если (!LocMetaResource.LoadFromFile(LocMetaFilename))
1658     Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as the LocMeta file for '%ls' failed to load", ChunkId, *PakFilename, *ChunkedLocalizationTargetName)
1659     Завершает вызов без значения
1663   Перебор — for (const FString& CompiledCulture : LocMetaResource.CompiledCultures)
1665     Объявляет — const FString LocResFilename = ChunkedLocalizationTargetPath / CompiledCulture / FString::Printf(TEXT("%s.locres"), *ChunkedLocalizationTargetName);
1666     Если (!IFileManager::Get().FileExists(*LocResFilename))
1668       Вызывает UE_LOGF(LogTextLocalizationManager, Verbose, "Skipped loading localization data for chunk %d (from PAK '%ls') as the '%ls' LocRes file for '%ls' was not yet available", ChunkId, *PakFilename, *CompiledCulture, *ChunkedLocalizationTargetName)
1669       Завершает вызов без значения
1673   Вызывает PrioritizedLocalizationPaths.Add(MoveTemp(ChunkedLocalizationTargetPath))
1677 Вызывает LocResTextSource->RegisterChunkId(ChunkId)
1679 Если (!EnumHasAnyFlags(InitializedFlags.load(), ETextLocalizationManagerInitializedFlags::Game))
1682   Завершает вызов без значения
1685 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(FInternationalization::Get().GetCurrentLanguage()->GetName());
1686 Вызывает LoadLocalizationTargetsForPrioritizedCultures_Sync(AvailableTextSources, PrioritizedLocalizationPaths, PrioritizedCultureNames, ELocalizationLoadFlags::Native | ELocalizationLoadFlags::Game)
```

<a id="sym-1196594"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Sync::__anon76bd8ef91c02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1630 · function

```
FTextLocalizationManager::LoadChunkedLocalizationResources_Sync::__anon76bd8ef91c02(const FString& LocalizationTarget)
```

Лямбда AST · строки 1630–1632

```
1629 Захват лямбды — [&GameLocalizationPaths]
1631 Возвращает !GameLocalizationPaths.Contains(FPaths::ProjectContentDir() / TEXT("Localization") / LocalizationTarget)
```

<a id="sym-1196595"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Async

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1689 · function

```
void FTextLocalizationManager::LoadChunkedLocalizationResources_Async(const int32 ChunkId,const FString & PakFilename)
```

AST · строки 1689–1695

```
1691 Вызывает QueueAsyncTask([AvailableTextSources = LocalizedTextSources, ChunkId, PakFilename]() { FTextLocalizationManager::Get().LoadChunkedLocalizationResources_Sync(AvailableTextSources, ChunkId, PakFilename); })
```

<a id="sym-1196596"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Async::__anon76bd8ef91d02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1692 · function

```
FTextLocalizationManager::LoadChunkedLocalizationResources_Async::__anon76bd8ef91d02()
```

Лямбда AST · строки 1692–1694

```
1691 Захват лямбды — [AvailableTextSources = LocalizedTextSources, ChunkId, PakFilename]
1693 Вызывает FTextLocalizationManager::Get().LoadChunkedLocalizationResources_Sync(AvailableTextSources, ChunkId, PakFilename)
```

<a id="sym-1196597"></a>

## FTextLocalizationManager::QueueAsyncTask

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1697 · function

```
void FTextLocalizationManager::QueueAsyncTask(TUniqueFunction<void ()> && Task)
```

AST · строки 1697–1714

```
1699 Если (TextLocalizationManager::AsyncLoadLocalizationData && FTaskGraphInterface::IsRunning())
1701   Если (AsyncLocalizationTask)
1703     Записывает в AsyncLocalizationTask значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId(), AsyncLocalizationTask)
1705   Иначе
1707     Записывает в AsyncLocalizationTask значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId())
1710 Иначе
1712   Вызывает Task()
```

<a id="sym-1196598"></a>

## FTextLocalizationManager::UpdateLiveTable

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1716 · function

```
void FTextLocalizationManager::UpdateLiveTable(FTextLocalizationResource && TextLocalizationResource,const FUpdateLiveTableOptions & UpdateOptions)
```

AST · строки 1716–1774

```
1718 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::UpdateLiveTable)
1719 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1722 Если (!FTextLocalizationManager::IsDisplayStringSupportEnabled() || TextLocalizationResource.IsEmpty())
1724   Завершает вызов без значения
1729 Объявляет — FWriteScopeLock ScopeLock(DisplayStringTableRW);
1731 Вызывает DisplayStringLookupTable.Reserve(TextLocalizationResource.Entries.Num())
1734 Перебор — for (auto& EntryPair : TextLocalizationResource.Entries)
1736   Объявляет — const FTextId& TextId = EntryPair.Key;
1737   Объявляет — FTextLocalizationResource::FEntry& NewEntry = EntryPair.Value;
1739   Объявляет — FDisplayStringEntry* LiveEntry = DisplayStringLookupTable.Find(TextId);
1740   Если (!LiveEntry)
1743     Объявляет — FDisplayStringEntry NewLiveEntry( NewEntry.LocResID, /*LocResID*/ NewEntry.LocalizationTargetPathId, /*LocalizationTargetPathId*/ NewEntry.SourceStringHash, /*SourceStringHash*/ NewEntry.LocalizedString.ToSharedRef() /*String*/ );
1750     Вызывает DisplayStringLookupTable.Emplace(TextId, NewLiveEntry)
1751     Вызывает DisplayStringsByLocalizationTargetId.TrackTextId(INDEX_NONE, NewEntry.LocalizationTargetPathId, TextId)
1753   Иначе
1753     Если (UpdateOptions.bReplaceExisting)
1756       Записывает в LiveEntry->SourceStringHash значение NewEntry.SourceStringHash
1757       Записывает в LiveEntry->DisplayString значение NewEntry.LocalizedString.ToSharedRef()
1758       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1759         Записывает в LiveEntry->LocResID значение NewEntry.LocResID
1761       Вызывает DisplayStringsByLocalizationTargetId.TrackTextId(LiveEntry->LocalizationTargetPathId, NewEntry.LocalizationTargetPathId, TextId)
1762       Записывает в LiveEntry->LocalizationTargetPathId значение NewEntry.LocalizationTargetPathId
1767 Вызывает TextLocalizationResource.Entries.Reset()
1770 Если (UpdateOptions.bDirtyTextRevision)
1772   Вызывает DirtyTextRevision()
```

<a id="sym-1196599"></a>

## FTextLocalizationManager::DirtyLocalRevisionForTextId

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1776 · function

```
void FTextLocalizationManager::DirtyLocalRevisionForTextId(const FTextId & InTextId)
```

AST · строки 1776–1792

```
1778 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::DirtyLocalRevisionForTextId)
1779 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1781 Объявляет — FWriteScopeLock ScopeLock(TextRevisionRW);
1783 Объявляет — uint16* FoundLocalRevision = LocalTextRevisions.Find(InTextId);
1784 Если (FoundLocalRevision)
1786   Цикл с условием — while (++(*FoundLocalRevision) == 0)
1788 Иначе
1790   Вызывает LocalTextRevisions.Add(InTextId, 1)
```

<a id="sym-1196600"></a>

## FTextLocalizationManager::DirtyTextRevision

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1794 · function

```
void FTextLocalizationManager::DirtyTextRevision()
```

AST · строки 1794–1818

```
1796 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::DirtyTextRevision)
1797 Вызывает LLM_SCOPE_BYNAME(TEXT("Localization/DisplayStrings"))
1801 Объявляет — FWriteScopeLock ScopeLock(TextRevisionRW);
1803 Цикл с условием — while (++TextRevisionCounter == 0)
1804 Вызывает LocalTextRevisions.Empty()
1807 Если (IsInGameThread())
1809   Вызывает OnTextRevisionChangedEvent.Broadcast()
1811 Иначе
1813   Вызывает ExecuteOnGameThread(TEXT("OnTextRevisionChangedEventBroadcastGT"), []() { FTextLocalizationManager::Get().OnTextRevisionChangedEvent.Broadcast(); })
```

<a id="sym-1196601"></a>

## FTextLocalizationManager::DirtyTextRevision::__anon76bd8ef91e02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1814 · function

```
FTextLocalizationManager::DirtyTextRevision::__anon76bd8ef91e02()
```

Лямбда AST · строки 1814–1816

```
1813 Захват лямбды — []
1815 Вызывает FTextLocalizationManager::Get().OnTextRevisionChangedEvent.Broadcast()
```

<a id="sym-1196602"></a>

## FTextLocalizationManager::CacheLocalizedLanguageName

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1820 · function

```
void FTextLocalizationManager::CacheLocalizedLanguageName(const ELocalizationLoadFlags InLoadFlags)
```

AST · строки 1820–1848

```
1822 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTextLocalizationManager::CacheLocalizedLanguageName)
1825 Объявляет — const TArray<FString> AvailableCultures = GetLocalizedCultureNames(InLoadFlags);
1826 Объявляет — const TArray<FString> PrioritizedCulturesToMatch = FInternationalization::Get().GetPrioritizedCultureNames(FInternationalization::Get().GetCurrentLanguage()->GetName());
1827 Перебор — for (const FString& PrioritizedCulture : PrioritizedCulturesToMatch)
1829   Если (AvailableCultures.Contains(PrioritizedCulture))
1831     Записывает в LocalizedLanguageName значение PrioritizedCulture
1832     Завершает вызов без значения
1837 Если (EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Game))
1840   Записывает в LocalizedLanguageName значение GetNativeCultureName(ELocalizedTextSourceCategory::Game)
1841   Если (!LocalizedLanguageName.IsEmpty())
1843     Завершает вызов без значения
1847 Записывает в LocalizedLanguageName значение TEXT("en")
```

<a id="sym-1196603"></a>

## FTextLocalizationManager::EnableGameLocalizationPreview

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1851 · function

```
void FTextLocalizationManager::EnableGameLocalizationPreview()
```

AST · строки 1851–1854

```
1853 Вызывает EnableGameLocalizationPreview(GetConfiguredGameLocalizationPreviewLanguage())
```

<a id="sym-1196604"></a>

## FTextLocalizationManager::EnableGameLocalizationPreview

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1856 · function

```
void FTextLocalizationManager::EnableGameLocalizationPreview(const FString & CultureName)
```

AST · строки 1856–1896

```
1859 Если (!GIsEditor)
1861   Завершает вызов без значения
1865 Объявляет — const FString NativeGameCulture = GetNativeCultureName(ELocalizedTextSourceCategory::Game);
1866 Если (NativeGameCulture.IsEmpty())
1868   Завершает вызов без значения
1871 Объявляет — const FString PreviewCulture = CultureName.IsEmpty() ? NativeGameCulture : CultureName;
1872 Объявляет — const bool bWillGameLocalizationPreviewBeEnabled = PreviewCulture != NativeGameCulture;
1875 Записывает в bIsGameLocalizationPreviewEnabled значение true
1876 Записывает в bIsLocalizationLocked значение IsLocalizationLockedByConfig() || bWillGameLocalizationPreviewBeEnabled
1878 Объявляет — TArray<FString> PrioritizedCultureNames;
1879 Если (bWillGameLocalizationPreviewBeEnabled)
1881   Записывает в PrioritizedCultureNames значение FInternationalization::Get().GetPrioritizedCultureNames(PreviewCulture)
1883 Иначе
1885   Вызывает PrioritizedCultureNames.Add(PreviewCulture)
1888 Объявляет — ELocalizationLoadFlags LocLoadFlags = ELocalizationLoadFlags::Game | ELocalizationLoadFlags::Additional;
1889 Обновляет LocLoadFlags операцией |= с (bWillGameLocalizationPreviewBeEnabled ? ELocalizationLoadFlags::Native : ELocalizationLoadFlags::None)
1891 Вызывает LoadLocalizationResourcesForPrioritizedCultures_Async(PrioritizedCultureNames, LocLoadFlags, [bWillGameLocalizationPreviewBeEnabled]() { FTextLocalizationManager::Get().bIsGameLocalizationPreviewEnabled = bWillGameLocalizationPreviewBeEnabled; })
```

<a id="sym-1196605"></a>

## FTextLocalizationManager::EnableGameLocalizationPreview::__anon76bd8ef91f02

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1893 · function

```
FTextLocalizationManager::EnableGameLocalizationPreview::__anon76bd8ef91f02()
```

Лямбда AST · строки 1893–1895

```
1892 Захват лямбды — [bWillGameLocalizationPreviewBeEnabled]
1894 Записывает в FTextLocalizationManager::Get().bIsGameLocalizationPreviewEnabled значение bWillGameLocalizationPreviewBeEnabled
```

<a id="sym-1196606"></a>

## FTextLocalizationManager::DisableGameLocalizationPreview

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1898 · function

```
void FTextLocalizationManager::DisableGameLocalizationPreview()
```

AST · строки 1898–1901

```
1900 Вызывает EnableGameLocalizationPreview(GetNativeCultureName(ELocalizedTextSourceCategory::Game))
```

<a id="sym-1196607"></a>

## FTextLocalizationManager::IsGameLocalizationPreviewEnabled

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1903 · function

```
bool FTextLocalizationManager::IsGameLocalizationPreviewEnabled() const
```

AST · строки 1903–1906

```
1905 Возвращает bIsGameLocalizationPreviewEnabled
```

<a id="sym-1196608"></a>

## FTextLocalizationManager::PushAutoEnableGameLocalizationPreview

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1908 · function

```
void FTextLocalizationManager::PushAutoEnableGameLocalizationPreview()
```

AST · строки 1908–1911

```
1910 Операция — ++GameLocalizationPreviewAutoEnableCount
```

<a id="sym-1196609"></a>

## FTextLocalizationManager::PopAutoEnableGameLocalizationPreview

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1913 · function

```
void FTextLocalizationManager::PopAutoEnableGameLocalizationPreview()
```

AST · строки 1913–1917

```
1915 Вызывает checkf(GameLocalizationPreviewAutoEnableCount > 0, TEXT("Call to PopAutoEnableGameLocalizationPreview missing corresponding call to PushAutoEnableGameLocalizationPreview!"))
1916 Операция — --GameLocalizationPreviewAutoEnableCount
```

<a id="sym-1196610"></a>

## FTextLocalizationManager::ShouldGameLocalizationPreviewAutoEnable

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1919 · function

```
bool FTextLocalizationManager::ShouldGameLocalizationPreviewAutoEnable() const
```

Результат определяет оператор > для левого операнда GameLocalizationPreviewAutoEnableCount и правого операнда 0.

AST · строки 1919–1922

```
1921 Возвращает GameLocalizationPreviewAutoEnableCount > 0
```

<a id="sym-1196611"></a>

## FTextLocalizationManager::ConfigureGameLocalizationPreviewLanguage

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1924 · function

```
void FTextLocalizationManager::ConfigureGameLocalizationPreviewLanguage(const FString & CultureName)
```

AST · строки 1924–1928

```
1926 Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("PreviewGameLanguage"), *CultureName, GEditorPerProjectIni)
1927 Вызывает GConfig->Flush(false, GEditorPerProjectIni)
```

<a id="sym-1196612"></a>

## FTextLocalizationManager::GetConfiguredGameLocalizationPreviewLanguage

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1930 · function

```
FString FTextLocalizationManager::GetConfiguredGameLocalizationPreviewLanguage() const
```

AST · строки 1930–1933

```
1932 Возвращает GConfig->GetStr(TEXT("Internationalization"), TEXT("PreviewGameLanguage"), GEditorPerProjectIni)
```

<a id="sym-1196613"></a>

## FTextLocalizationManager::IsLocalizationLocked

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1935 · function

```
bool FTextLocalizationManager::IsLocalizationLocked() const
```

AST · строки 1935–1938

```
1937 Возвращает bIsLocalizationLocked
```

<a id="sym-1196614"></a>

## FTextLocalizationManager::ShouldForceLoadGameLocalization

Source/Runtime/Core/Private/Internationalization/TextLocalizationManager.cpp, строка 1941 · function

```
bool FTextLocalizationManager::ShouldForceLoadGameLocalization() const
```

AST · строки 1941–1956

```
1943 Ветка препроцессора — #if WITH_EDITOR
1944   Если (GIsEditor)
1946     Ветка препроцессора — #if UE_IS_COOKED_EDITOR
1947       Возвращает true
1948       Ветка препроцессора — #else // UE_IS_COOKED_EDITOR
1949         Возвращает bIsGameLocalizationPreviewEnabled || TextLocalizationManager::ForceLoadGameLocalizationInEditor
1952   Возвращает false
1953   Ветка препроцессора — #else // WITH_EDITOR
1954     Возвращает false
```

<a id="sym-1196615"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextLocalizationResource,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1196616"></a>

## TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 35 · function

```
int32 TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId(const FTextKey & InLocResID)
```

AST · строки 35–48

```
37 Объявляет — int32 LocalizationTargetPathId = INDEX_NONE;
38 Если (!InLocResID.IsEmpty())
41   Объявляет — const FString LocalizationTargetPathStr = InLocResID.ToString();
42   Объявляет — FStringView LocalizationTargetPath = LocalizationTargetPathStr;
43   Записывает в LocalizationTargetPath значение FPathViews::GetPath(LocalizationTargetPath)
44   Записывает в LocalizationTargetPath значение FPathViews::GetPath(LocalizationTargetPath)
45   Записывает в LocalizationTargetPathId значение FTextLocalizationManager::Get().GetLocalizationTargetPathId(LocalizationTargetPath)
47 Возвращает LocalizationTargetPathId
```

<a id="sym-1196617"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 52 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,LoadTextLocalizationMetaDataResourceFromFile,NoSync)
```

Границы Ctags · строки 52–82

```
58 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
59   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, LoadTextLocalizationMetaDataResourceFromFile, CpuChannel) << LoadTextLocalizationMetaDataResourceFromFile.Path(*FilePath)
63 Объявляет — TUniquePtr<FArchive> Reader;
64 Ветка препроцессора — #if PRELOAD_LOCMETA_FILES
65   Объявляет — TArray<uint8> FileBytes;
66   Если (FFileHelper::LoadFileToArray(FileBytes, *FilePath, FILEREAD_Silent))
68     Записывает в Reader значение MakeUnique<FMemoryReader>(FileBytes)
70   Ветка препроцессора — #else
71     Записывает в Reader значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FilePath))
73 Если (!Reader)
75   Вызывает UE_LOGF(LogTextLocalizationResource, Log, "LocMeta '%ls' could not be opened for reading!", *FilePath)
76   Возвращает false
79 Объявляет — bool Success = LoadFromArchive(*Reader, FilePath);
80 Обновляет Success операцией &= с Reader->Close()
81 Возвращает Success
```

<a id="sym-1196618"></a>

## FTextLocalizationMetaDataResource::LoadFromArchive

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 84 · function

```
bool FTextLocalizationMetaDataResource::LoadFromArchive(FArchive & Archive,const FString & LocMetaID)
```

AST · строки 84–131

```
86 Объявляет — FTextLocalizationResourceVersion::ELocMetaVersion VersionNumber = FTextLocalizationResourceVersion::ELocMetaVersion::Initial;
90 Объявляет — FGuid MagicNumber;
91 Операция — Archive << MagicNumber
93 Если (MagicNumber != FTextLocalizationResourceVersion::LocMetaMagic)
95   Вызывает UE_LOGF(LogTextLocalizationResource, Warning, "LocMeta '%ls' failed the magic number check!", *LocMetaID)
96   Возвращает false
99 Операция — Archive << VersionNumber
103 Если (VersionNumber > FTextLocalizationResourceVersion::ELocMetaVersion::Latest)
105   Вызывает UE_LOGF(LogTextLocalizationResource, Error, "LocMeta '%ls' is too new to be loaded (File Version: %d, Loader Version: %d)", *LocMetaID, (int32)VersionNumber, (int32)FTextLocalizationResourceVersion::ELocMetaVersion::Latest)
106   Возвращает false
109 Операция — Archive << NativeCulture
110 Операция — Archive << NativeLocRes
112 Если (VersionNumber >= FTextLocalizationResourceVersion::ELocMetaVersion::AddedCompiledCultures)
114   Операция — Archive << CompiledCultures
116 Иначе
118   Вызывает CompiledCultures.Reset()
121 Если (VersionNumber >= FTextLocalizationResourceVersion::ELocMetaVersion::AddedIsUGC)
123   Операция — Archive << bIsUGC
125 Иначе
127   Записывает в bIsUGC значение false
130 Возвращает true
```

<a id="sym-1196619"></a>

## FTextLocalizationMetaDataResource::SaveToFile

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 133 · function

```
bool FTextLocalizationMetaDataResource::SaveToFile(const FString & FilePath)
```

AST · строки 133–145

```
135 Объявляет — TUniquePtr<FArchive> Writer(IFileManager::Get().CreateFileWriter(*FilePath));
136 Если (!Writer)
138   Вызывает UE_LOGF(LogTextLocalizationResource, Log, "LocMeta '%ls' could not be opened for writing!", *FilePath)
139   Возвращает false
142 Объявляет — bool bSaved = SaveToArchive(*Writer, FilePath);
143 Обновляет bSaved операцией &= с Writer->Close()
144 Возвращает bSaved
```

<a id="sym-1196620"></a>

## FTextLocalizationMetaDataResource::SaveToArchive

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 147 · function

```
bool FTextLocalizationMetaDataResource::SaveToArchive(FArchive & Archive,const FString & LocMetaID)
```

AST · строки 147–171

```
151 Объявляет — FGuid MagicNumber = FTextLocalizationResourceVersion::LocMetaMagic;
152 Операция — Archive << MagicNumber
154 Объявляет — uint8 VersionNumber = (uint8)FTextLocalizationResourceVersion::ELocMetaVersion::Latest;
155 Операция — Archive << VersionNumber
160 Операция — Archive << NativeCulture
161 Операция — Archive << NativeLocRes
164 Операция — Archive << CompiledCultures
167 Операция — Archive << bIsUGC
170 Возвращает true
```

<a id="sym-1196621"></a>

## FTextLocalizationResourceString::FTextLocalizationResourceString

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 176 · function

```
FTextLocalizationResourceString::FTextLocalizationResourceString()
```

AST · строки 176–179

```
177 Инициализирует — : String(MakeTextDisplayString(FString()))
178 Пустое тело функции.
```

<a id="sym-1196622"></a>

## FTextLocalizationResourceString::FTextLocalizationResourceString

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 181 · function

```
FTextLocalizationResourceString::FTextLocalizationResourceString(FString && InString,int32 InRefCount=0)
```

AST · строки 181–185

```
182 Инициализирует — : String(MakeTextDisplayString(MoveTemp(InString))) , RefCount(InRefCount)
184 Пустое тело функции.
```

<a id="sym-1196623"></a>

## operator <<

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 190 · function

```
FArchive & operator <<(FArchive & Ar,FTextLocalizationResourceString & A)
```

Границы Ctags · строки 190–195

```
192 Операция — Ar << *A.String
193 Операция — Ar << A.RefCount
194 Возвращает Ar
```

<a id="sym-1196624"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 198 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID)
```

AST · строки 198–201

```
200 Вызывает AddEntry(InNamespace, InKey, HashString(InSourceString), InLocalizedString, InPriority, InLocResID)
```

<a id="sym-1196625"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 203 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID)
```

AST · строки 203–206

```
205 Вызывает AddEntry(InNamespace, InKey, HashString(InSourceString), InLocalizedString, InPriority, InLocResID)
```

<a id="sym-1196626"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 208 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID)
```

AST · строки 208–211

```
210 Вызывает AddEntry(InNamespace, InKey, InSourceStringHash, MakeTextDisplayString(CopyTemp(InLocalizedString)), InPriority, InLocResID)
```

<a id="sym-1196627"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 213 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID)
```

AST · строки 213–216

```
215 Вызывает AddEntry(InNamespace, InKey, InSourceStringHash, InLocalizedString, InPriority, InLocResID, TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId(InLocResID))
```

<a id="sym-1196628"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 218 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID,const int32 InLocalizationTargetPathID)
```

AST · строки 218–221

```
220 Вызывает AddEntry(InNamespace, InKey, HashString(InSourceString), MakeTextDisplayString(CopyTemp(InLocalizedString)), InPriority, InLocResID, InLocalizationTargetPathID)
```

<a id="sym-1196629"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 223 · function

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID,const int32 InLocalizationTargetPathID)
```

AST · строки 223–243

```
225 Объявляет — FEntry NewEntry;
226 Записывает в NewEntry.LocResID значение InLocResID
227 Записывает в NewEntry.LocalizationTargetPathId значение InLocalizationTargetPathID
228 Записывает в NewEntry.SourceStringHash значение InSourceStringHash
229 Записывает в NewEntry.LocalizedString значение InLocalizedString
230 Записывает в NewEntry.Priority значение InPriority
232 Если (FEntry* ExistingEntry = Entries.Find(FTextId(InNamespace, InKey)))
234   Если (ShouldReplaceEntry(InNamespace, InKey, *ExistingEntry, NewEntry))
236     Записывает в *ExistingEntry значение MoveTemp(NewEntry)
239 Иначе
241   Вызывает Entries.Emplace(FTextId(InNamespace, InKey), MoveTemp(NewEntry))
```

<a id="sym-1196630"></a>

## FTextLocalizationResource::IsEmpty

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 245 · function

```
bool FTextLocalizationResource::IsEmpty() const
```

AST · строки 245–248

```
247 Возвращает Entries.Num() == 0
```

<a id="sym-1196631"></a>

## FTextLocalizationResource::LoadFromDirectory

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 250 · function

```
void FTextLocalizationResource::LoadFromDirectory(const FString & DirectoryPath,const int32 Priority)
```

AST · строки 250–263

```
253 Объявляет — TArray<FString> ResourceFileNames;
254 Если (IFileManager::Get().DirectoryExists(*DirectoryPath))
256   Вызывает IFileManager::Get().FindFiles(ResourceFileNames, *(DirectoryPath / TEXT("*.locres")), true, false)
259 Перебор — for (const FString& ResourceFileName : ResourceFileNames)
261   Вызывает LoadFromFile(FPaths::ConvertRelativePathToFull(DirectoryPath / ResourceFileName), Priority)
```

<a id="sym-1196632"></a>

## FTextLocalizationResource::LoadFromFile

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 265 · function

```
bool FTextLocalizationResource::LoadFromFile(const FString & FilePath,const int32 Priority)
```

AST · строки 265–286

```
267 Объявляет — TUniquePtr<FArchive> Reader;
268 Ветка препроцессора — #if PRELOAD_LOCRES_FILES
269   Объявляет — TArray<uint8> FileBytes;
270   Если (FFileHelper::LoadFileToArray(FileBytes, *FilePath, FILEREAD_Silent))
272     Записывает в Reader значение MakeUnique<FMemoryReader>(FileBytes)
274   Ветка препроцессора — #else
275     Записывает в Reader значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FilePath))
277 Если (!Reader)
279   Вызывает UE_LOGF(LogTextLocalizationResource, Log, "LocRes '%ls' could not be opened for reading!", *FilePath)
280   Возвращает false
283 Объявляет — bool Success = LoadFromArchive(*Reader, FTextKey(FilePath), Priority);
284 Обновляет Success операцией &= с Reader->Close()
285 Возвращает Success
```

<a id="sym-1196633"></a>

## FTextLocalizationResource::LoadFromArchive

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 288 · function

```
bool FTextLocalizationResource::LoadFromArchive(FArchive & Archive,const FTextKey & LocResID,const int32 Priority)
```

AST · строки 288–442

```
291 Объявляет — FGuid MagicNumber;
293 Если (Archive.TotalSize() >= sizeof(FGuid))
295   Операция — Archive << MagicNumber
298 Объявляет — FTextLocalizationResourceVersion::ELocResVersion VersionNumber = FTextLocalizationResourceVersion::ELocResVersion::Legacy;
299 Если (MagicNumber == FTextLocalizationResourceVersion::LocResMagic)
301   Операция — Archive << VersionNumber
303 Иначе
306   Вызывает Archive.Seek(0)
307   Вызывает UE_LOGF(LogTextLocalizationResource, Warning, "LocRes '%ls' failed the magic number check! Assuming this is a legacy resource (please re-generate your localization resources!)", *LocResID.ToString())
311 Если (VersionNumber > FTextLocalizationResourceVersion::ELocResVersion::Latest)
313   Вызывает UE_LOGF(LogTextLocalizationResource, Error, "LocRes '%ls' is too new to be loaded (File Version: %d, Loader Version: %d)", *LocResID.ToString(), (int32)VersionNumber, (int32)FTextLocalizationResourceVersion::ELocResVersion::Latest)
314   Возвращает false
318 Объявляет — TArray<FTextLocalizationResourceString> LocalizedStringArray;
319 Если (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Compact)
321   Объявляет — int64 LocalizedStringArrayOffset = INDEX_NONE;
322   Операция — Archive << LocalizedStringArrayOffset
324   Если (LocalizedStringArrayOffset != INDEX_NONE)
326     Объявляет — const int64 CurrentFileOffset = Archive.Tell();
327     Вызывает Archive.Seek(LocalizedStringArrayOffset)
328     Вызывает Archive.Precache(LocalizedStringArrayOffset, 0)
329     Если (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Optimized_CRC32)
331       Операция — Archive << LocalizedStringArray
333     Иначе
335       Объявляет — TArray<FString> TmpLocalizedStringArray;
336       Операция — Archive << TmpLocalizedStringArray
337       Вызывает LocalizedStringArray.Reserve(TmpLocalizedStringArray.Num())
338       Перебор — for (FString& LocalizedString : TmpLocalizedStringArray)
340         Вызывает LocalizedStringArray.Emplace(MoveTemp(LocalizedString), INDEX_NONE)
343     Вызывает Archive.Seek(CurrentFileOffset)
344     Вызывает Archive.Precache(CurrentFileOffset, 0)
349 Если (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Optimized_CRC32)
351   Объявляет — uint32 EntriesCount;
352   Операция — Archive << EntriesCount
353   Вызывает Entries.Reserve(Entries.Num() + FMath::Max(0, (int32)EntriesCount))
357 Объявляет — uint32 NamespaceCount;
358 Операция — Archive << NamespaceCount
360 Объявляет — auto SerializeTextKey = [&VersionNumber, &Archive](FTextKey& InOutTextKey) { if (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Optimized_CityHash64_UTF16) { InOutTextKey.SerializeWithHash(Archive); } else if (VersionNumber == FTextLocalizationResourceVersion::ELocResVersion::Optimized_CRC32) { InOutTextKey.SerializeDiscardHash(Archive); } else { InOutTextKey.SerializeAsString(Archive); } };
376 Объявляет — const int32 LocalizationTargetPathId = TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId(LocResID);
377 Цикл — for (uint32 i = 0; i < NamespaceCount; ++i)
380   Объявляет — FTextKey Namespace;
381   Вызывает SerializeTextKey(Namespace)
384   Объявляет — uint32 KeyCount;
385   Операция — Archive << KeyCount
387   Цикл — for (uint32 j = 0; j < KeyCount; ++j)
390     Объявляет — FTextKey Key;
391     Вызывает SerializeTextKey(Key)
393     Объявляет — FEntry NewEntry;
394     Записывает в NewEntry.LocResID значение LocResID
395     Записывает в NewEntry.LocalizationTargetPathId значение LocalizationTargetPathId
396     Записывает в NewEntry.Priority значение Priority
398     Операция — Archive << NewEntry.SourceStringHash
400     Если (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Compact)
402       Объявляет — int32 LocalizedStringIndex = INDEX_NONE;
403       Операция — Archive << LocalizedStringIndex
405       Если (LocalizedStringArray.IsValidIndex(LocalizedStringIndex))
407         Объявляет — FTextLocalizationResourceString& LocalizedString = LocalizedStringArray[LocalizedStringIndex];
408         Вызывает checkSlow(LocalizedString.RefCount != 0)
409         Записывает в NewEntry.LocalizedString значение LocalizedString.String
410         Если (LocalizedString.RefCount != INDEX_NONE)
412           Операция — --LocalizedString.RefCount
415       Иначе
417         Вызывает UE_LOGF(LogTextLocalizationResource, Warning, "LocRes '%ls' has an invalid localized string index for namespace '%ls' and key '%ls'. This entry will have no translation.", *LocResID.ToString(), *Namespace.ToString(), *Key.ToString())
420     Иначе
422       Объявляет — FString LocalizedString;
423       Операция — Archive << LocalizedString
424       Записывает в NewEntry.LocalizedString значение MakeTextDisplayString(MoveTemp(LocalizedString))
427     Если (FEntry* ExistingEntry = Entries.Find(FTextId(Namespace, Key)))
429       Если (ShouldReplaceEntry(Namespace, Key, *ExistingEntry, NewEntry))
431         Записывает в *ExistingEntry значение MoveTemp(NewEntry)
434     Иначе
436       Вызывает Entries.Emplace(FTextId(Namespace, Key), MoveTemp(NewEntry))
441 Возвращает true
```

<a id="sym-1196634"></a>

## FTextLocalizationResource::LoadFromArchive::__anon80bd6f260102

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 361 · function

```
FTextLocalizationResource::LoadFromArchive::__anon80bd6f260102(FTextKey& InOutTextKey)
```

Лямбда AST · строки 361–374

```
360 Захват лямбды — [&VersionNumber, &Archive]
362 Если (VersionNumber >= FTextLocalizationResourceVersion::ELocResVersion::Optimized_CityHash64_UTF16)
364   Вызывает InOutTextKey.SerializeWithHash(Archive)
366 Иначе
366   Если (VersionNumber == FTextLocalizationResourceVersion::ELocResVersion::Optimized_CRC32)
368     Вызывает InOutTextKey.SerializeDiscardHash(Archive)
370   Иначе
372     Вызывает InOutTextKey.SerializeAsString(Archive)
```

<a id="sym-1196635"></a>

## FTextLocalizationResource::SaveToFile

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 444 · function

```
bool FTextLocalizationResource::SaveToFile(const FString & FilePath) const
```

AST · строки 444–456

```
446 Объявляет — TUniquePtr<FArchive> Writer(IFileManager::Get().CreateFileWriter(*FilePath));
447 Если (!Writer)
449   Вызывает UE_LOGF(LogTextLocalizationResource, Log, "LocRes '%ls' could not be opened for writing!", *FilePath)
450   Возвращает false
453 Объявляет — bool bSaved = SaveToArchive(*Writer, FTextKey(FilePath));
454 Обновляет bSaved операцией &= с Writer->Close()
455 Возвращает bSaved
```

<a id="sym-1196636"></a>

## FTextLocalizationResource::SaveToArchive

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 458 · function

```
bool FTextLocalizationResource::SaveToArchive(FArchive & Archive,const FTextKey & LocResID) const
```

AST · строки 458–556

```
462 Объявляет — FGuid MagicNumber = FTextLocalizationResourceVersion::LocResMagic;
463 Операция — Archive << MagicNumber
465 Объявляет — uint8 VersionNumber = (uint8)FTextLocalizationResourceVersion::ELocResVersion::Latest;
466 Операция — Archive << VersionNumber
470 Объявляет — const int64 LocalizedStringArrayOffset = Archive.Tell();
472 Объявляет — int64 DummyOffsetValue = INDEX_NONE;
473 Операция — Archive << DummyOffsetValue
477 Объявляет — TArray<FTextLocalizationResourceString> LocalizedStringArray;
478 Объявляет — TMap<FString, int32, FDefaultSetAllocator, FLocKeyMapFuncs<int32>> LocalizedStringMap;
480 Объявляет — auto GetLocalizedStringIndex = [&LocalizedStringArray, &LocalizedStringMap](const FString& InString) -> int32 { if (const int32* FoundIndex = LocalizedStringMap.Find(InString)) { ++LocalizedStringArray[*FoundIndex].RefCount; return *FoundIndex; } const int32 NewIndex = LocalizedStringArray.Num(); LocalizedStringArray.Emplace(CopyTemp(InString), 1); LocalizedStringMap.Emplace(InString, NewIndex); return NewIndex; };
495 Операция — typedef TMap<FTextKey, const FEntry*> FKeysTable;
496 Операция — typedef TMap<FTextKey, FKeysTable> FNamespacesTable;
497 Объявляет — FNamespacesTable Namespaces;
498 Перебор — for (const auto& EntryPair : Entries)
500   Объявляет — FKeysTable& KeysTable = Namespaces.FindOrAdd(EntryPair.Key.GetNamespace());
501   Вызывает KeysTable.Emplace(EntryPair.Key.GetKey(), &EntryPair.Value)
505 Объявляет — uint32 EntriesCount = Entries.Num();
506 Операция — Archive << EntriesCount
509 Объявляет — uint32 NamespaceCount = Namespaces.Num();
510 Операция — Archive << NamespaceCount
513 Перебор — for (const auto& NamespaceEntryPair : Namespaces)
515   Объявляет — const FTextKey Namespace = NamespaceEntryPair.Key;
516   Объявляет — const FKeysTable& KeysTable = NamespaceEntryPair.Value;
519   Объявляет — FTextKey NamespaceTmp = Namespace;
520   Вызывает NamespaceTmp.SerializeWithHash(Archive)
523   Объявляет — uint32 KeyCount = KeysTable.Num();
524   Операция — Archive << KeyCount
527   Перебор — for (const auto& KeyEntryPair : KeysTable)
529     Объявляет — const FTextKey Key = KeyEntryPair.Key;
530     Объявляет — const FEntry* Value = KeyEntryPair.Value;
531     Вызывает check(Value)
534     Объявляет — FTextKey KeyTmp = Key;
535     Вызывает KeyTmp.SerializeWithHash(Archive)
538     Объявляет — uint32 SourceStringHash = Value->SourceStringHash;
539     Операция — Archive << SourceStringHash
541     Объявляет — int32 LocalizedStringIndex = GetLocalizedStringIndex(*Value->LocalizedString);
542     Операция — Archive << LocalizedStringIndex
548 Объявляет — int64 CurrentFileOffset = Archive.Tell();
549 Вызывает Archive.Seek(LocalizedStringArrayOffset)
550 Операция — Archive << CurrentFileOffset
551 Вызывает Archive.Seek(CurrentFileOffset)
552 Операция — Archive << LocalizedStringArray
555 Возвращает true
```

<a id="sym-1196637"></a>

## FTextLocalizationResource::SaveToArchive::__anon80bd6f260202

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 481 · function

```
int32 FTextLocalizationResource::SaveToArchive::__anon80bd6f260202(const FString& InString)
```

Лямбда AST · строки 481–492

```
480 Захват лямбды — [&LocalizedStringArray, &LocalizedStringMap]
482 Если (const int32* FoundIndex = LocalizedStringMap.Find(InString))
484   Операция — ++LocalizedStringArray[*FoundIndex].RefCount
485   Возвращает *FoundIndex
488 Объявляет — const int32 NewIndex = LocalizedStringArray.Num();
489 Вызывает LocalizedStringArray.Emplace(CopyTemp(InString), 1)
490 Вызывает LocalizedStringMap.Emplace(InString, NewIndex)
491 Возвращает NewIndex
```

<a id="sym-1196638"></a>

## FTextLocalizationResource::ShouldReplaceEntry

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 558 · function

```
bool FTextLocalizationResource::ShouldReplaceEntry(const FTextKey & Namespace,const FTextKey & Key,const FEntry & CurrentEntry,const FEntry & NewEntry)
```

AST · строки 558–613

```
563 Если (NewEntry.Priority < CurrentEntry.Priority)
565   Возвращает true
569 Если (NewEntry.Priority > CurrentEntry.Priority)
571   Возвращает false
574 Ветка препроцессора — #if !NO_LOGGING && !UE_BUILD_SHIPPING
577   Объявляет — const bool bDidConflict = CurrentEntry.SourceStringHash != NewEntry.SourceStringHash || !CurrentEntry.LocalizedString->Equals(*NewEntry.LocalizedString, ESearchCase::CaseSensitive);
578   Если (bDidConflict)
580     Объявляет — const FString SummaryMessage = FString::Printf(TEXT("Text translation conflict for namespace \"%s\" and key \"%s\"."), *Namespace.ToString(), *Key.ToString());
582     Объявляет — const FString DetailsMessage = FString::Printf(TEXT("The current translation is \"%s\" (from \"%s\" and source hash 0x%08x) and the conflicting translation of \"%s\" (from \"%s\" and source hash 0x%08x) will be ignored."), **CurrentEntry.LocalizedString, *CurrentEntry.LocResID.ToString(), CurrentEntry.SourceStringHash, **NewEntry.LocalizedString, *NewEntry.LocResID.ToString(), NewEntry.SourceStringHash );
591     Объявляет — static const bool bLoggingConflictsRequested = FParse::Param(FCommandLine::Get(), TEXT("LogLocalizationConflicts"));
592     Если (bLoggingConflictsRequested)
595       Вызывает UE_LOGF(LogTextLocalizationResource, Warning, "%ls", *(SummaryMessage + TEXT(" ") + DetailsMessage))
597     Иначе
597       Если (!GIsBuildMachine)
600         Вызывает UE_LOGF(LogTextLocalizationResource, Warning, "%ls", *SummaryMessage)
601         Вызывает UE_LOGF(LogTextLocalizationResource, Log, "%ls", *DetailsMessage)
603       Иначе
606         Вызывает UE_LOGF(LogTextLocalizationResource, Log, "%ls", *(SummaryMessage + TEXT(" ") + DetailsMessage))
612 Возвращает false
```

<a id="sym-1196639"></a>

## TextLocalizationResourceUtil::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 627 · function

```
FString TextLocalizationResourceUtil::GetNativeCultureName(const TArray<FString> & InLocalizationPaths)
```

AST · строки 627–647

```
630 Перебор — for (const FString& LocalizationPath : InLocalizationPaths)
632   Если (!IFileManager::Get().DirectoryExists(*LocalizationPath))
634     Переходит к следующей итерации — continue;
637   Объявляет — const FString LocMetaFilename = FPaths::GetBaseFilename(LocalizationPath) + TEXT(".locmeta");
639   Объявляет — FTextLocalizationMetaDataResource LocMetaResource;
640   Если (LocMetaResource.LoadFromFile(LocalizationPath / LocMetaFilename))
642     Возвращает LocMetaResource.NativeCulture
646 Возвращает FString()
```

<a id="sym-1196640"></a>

## TextLocalizationResourceUtil::GetNativeCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 649 · function

```
FString TextLocalizationResourceUtil::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory)
```

AST · строки 649–668

```
651 Выбор ветви — switch (InCategory)
653   Ветка ELocalizedTextSourceCategory::Game
654     Возвращает GetNativeProjectCultureName()
655   Ветка ELocalizedTextSourceCategory::Engine
656     Возвращает GetNativeEngineCultureName()
657   Ветка ELocalizedTextSourceCategory::Editor
658   Ветка препроцессора — #if WITH_EDITOR
659     Возвращает GetNativeEditorCultureName()
660     Ветка препроцессора — #else
661       Выходит из ближайшего цикла или switch — break;
663   Ветка default
664     Вызывает checkf(false, TEXT("Unknown ELocalizedTextSourceCategory!"))
665     Выходит из ближайшего цикла или switch — break;
667 Возвращает FString()
```

<a id="sym-1196641"></a>

## TextLocalizationResourceUtil::GetNativeProjectCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 670 · function

```
FString TextLocalizationResourceUtil::GetNativeProjectCultureName(const bool bSkipCache)
```

AST · строки 670–677

```
672 Если (!NativeProjectCultureName.IsSet() || bSkipCache)
674   Записывает в NativeProjectCultureName значение TextLocalizationResourceUtil::GetNativeCultureName(FPaths::GetGameLocalizationPaths())
676 Возвращает NativeProjectCultureName.GetValue()
```

<a id="sym-1196642"></a>

## TextLocalizationResourceUtil::ClearNativeProjectCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 679 · function

```
void TextLocalizationResourceUtil::ClearNativeProjectCultureName()
```

Передаёт управление NativeProjectCultureName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает NativeProjectCultureName.Reset()
```

<a id="sym-1196643"></a>

## TextLocalizationResourceUtil::GetNativeEngineCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 684 · function

```
FString TextLocalizationResourceUtil::GetNativeEngineCultureName(const bool bSkipCache)
```

AST · строки 684–691

```
686 Если (!NativeEngineCultureName.IsSet() || bSkipCache)
688   Записывает в NativeEngineCultureName значение TextLocalizationResourceUtil::GetNativeCultureName(FPaths::GetEngineLocalizationPaths())
690 Возвращает NativeEngineCultureName.GetValue()
```

<a id="sym-1196644"></a>

## TextLocalizationResourceUtil::ClearNativeEngineCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 693 · function

```
void TextLocalizationResourceUtil::ClearNativeEngineCultureName()
```

Передаёт управление NativeEngineCultureName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 693–696

```
695 Вызывает NativeEngineCultureName.Reset()
```

<a id="sym-1196645"></a>

## TextLocalizationResourceUtil::GetNativeEditorCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 699 · function

```
FString TextLocalizationResourceUtil::GetNativeEditorCultureName(const bool bSkipCache)
```

AST · строки 699–706

```
701 Если (!NativeEditorCultureName.IsSet() || bSkipCache)
703   Записывает в NativeEditorCultureName значение TextLocalizationResourceUtil::GetNativeCultureName(FPaths::GetEditorLocalizationPaths())
705 Возвращает NativeEditorCultureName.GetValue()
```

<a id="sym-1196646"></a>

## TextLocalizationResourceUtil::ClearNativeEditorCultureName

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 708 · function

```
void TextLocalizationResourceUtil::ClearNativeEditorCultureName()
```

Передаёт управление NativeEditorCultureName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 708–711

```
710 Вызывает NativeEditorCultureName.Reset()
```

<a id="sym-1196647"></a>

## TextLocalizationResourceUtil::GetLocalizedCultureNames

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 714 · function

```
TArray<FString> TextLocalizationResourceUtil::GetLocalizedCultureNames(const TArray<FString> & InLocalizationPaths)
```

AST · строки 714–748

```
716 Объявляет — TArray<FString> CultureNames;
719 Объявляет — const FString PlatformFolderName = FPaths::GetPlatformLocalizationFolderName();
720 Перебор — for (const FString& LocalizationPath : InLocalizationPaths)
722   Объявляет — const FString LocResFilename = FPaths::GetBaseFilename(LocalizationPath) + TEXT(".locres");
723   Вызывает IFileManager::Get().IterateDirectory(*LocalizationPath, [&CultureNames, &PlatformFolderName, &LocResFilename](const TCHAR* FilenameOrDirectory, bool bIsDirectory) -> bool { if (bIsDirectory && FCString::Stricmp(FilenameOrDirectory, *PlatformFolderName) != 0) { const FString LocResPath = FilenameOrDirectory / LocResFilename; if (FPaths::FileExists(LocResPath)) { // UE localization resource folders use "en-US" style while ICU uses "en_US" const FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory); const FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder); CultureNames.AddUnique(CanonicalName); } } return true; })
741 Объявляет — FInternationalization& I18N = FInternationalization::Get();
742 Вызывает CultureNames.RemoveAll([&](const FString& InCultureName) -> bool { return !I18N.IsCultureAllowed(InCultureName); })
747 Возвращает CultureNames
```

<a id="sym-1196648"></a>

## TextLocalizationResourceUtil::GetLocalizedCultureNames::__anon80bd6f260302

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 724 · function

```
bool TextLocalizationResourceUtil::GetLocalizedCultureNames::__anon80bd6f260302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 724–737

```
723 Захват лямбды — [&CultureNames, &PlatformFolderName, &LocResFilename]
725 Если (bIsDirectory && FCString::Stricmp(FilenameOrDirectory, *PlatformFolderName) != 0)
727   Объявляет — const FString LocResPath = FilenameOrDirectory / LocResFilename;
728   Если (FPaths::FileExists(LocResPath))
731     Объявляет — const FString LocalizationFolder = FPaths::GetCleanFilename(FilenameOrDirectory);
732     Объявляет — const FString CanonicalName = FCulture::GetCanonicalName(LocalizationFolder);
733     Вызывает CultureNames.AddUnique(CanonicalName)
736 Возвращает true
```

<a id="sym-1196649"></a>

## TextLocalizationResourceUtil::GetLocalizedCultureNames::__anon80bd6f260402

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 743 · function

```
bool TextLocalizationResourceUtil::GetLocalizedCultureNames::__anon80bd6f260402(const FString& InCultureName)
```

Лямбда AST · строки 743–745

```
742 Захват лямбды — [&]
744 Возвращает !I18N.IsCultureAllowed(InCultureName)
```

<a id="sym-1196650"></a>

## TextLocalizationResourceUtil::GetDisabledLocalizationTargets

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 750 · function

```
const TArray<FString> & TextLocalizationResourceUtil::GetDisabledLocalizationTargets()
```

Границы Ctags · строки 750–782

```
752 Объявляет — static TArray<FString> DisabledLocalizationTargets;
753 Объявляет — static bool bHasInitializedDisabledLocalizationTargets = false;
755 Если (!bHasInitializedDisabledLocalizationTargets)
757   Вызывает check(GConfig && GConfig->IsReadyForUse())
759   Объявляет — const bool bShouldLoadEditor = GIsEditor;
760   Объявляет — const bool bShouldLoadGame = FApp::IsGame();
762   Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("DisabledLocalizationTargets"), DisabledLocalizationTargets, GEngineIni)
764   Если (bShouldLoadEditor)
766     Объявляет — TArray<FString> EditorArray;
767     Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("DisabledLocalizationTargets"), EditorArray, GEditorIni)
768     Вызывает DisabledLocalizationTargets.Append(MoveTemp(EditorArray))
771   Если (bShouldLoadGame)
773     Объявляет — TArray<FString> GameArray;
774     Вызывает GConfig->GetArray(TEXT("Internationalization"), TEXT("DisabledLocalizationTargets"), GameArray, GGameIni)
775     Вызывает DisabledLocalizationTargets.Append(MoveTemp(GameArray))
778   Записывает в bHasInitializedDisabledLocalizationTargets значение true
781 Возвращает DisabledLocalizationTargets
```

<a id="sym-1196651"></a>

## TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId

Source/Runtime/Core/Private/Internationalization/TextLocalizationResource.cpp, строка 784 · function

```
FString TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId(const FString & InLocalizationTargetName,const int32 InChunkId)
```

AST · строки 784–789

```
786 Возвращает InChunkId == INDEX_NONE || InChunkId == 0 ? InLocalizationTargetName : FString::Printf(TEXT("%s_locchunk%d"), *InLocalizationTargetName, InChunkId)
```

<a id="sym-1196652"></a>

## TextNamespaceUtil::BuildFullNamespace

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 6 · function

```
FString TextNamespaceUtil::BuildFullNamespace(const FString & InTextNamespace,const FString & InPackageNamespace,const bool bAlwaysApplyPackageNamespace)
```

AST · строки 6–32

```
8 Объявляет — int32 StartMarkerIndex = INDEX_NONE;
9 Объявляет — int32 EndMarkerIndex = InTextNamespace.Len() - 1;
10 Если (InTextNamespace.Len() > 0 && InTextNamespace[EndMarkerIndex] == PackageNamespaceEndMarker && InTextNamespace.FindLastChar(PackageNamespaceStartMarker, StartMarkerIndex))
12   Объявляет — FString FullNamespace = InTextNamespace;
14   Вызывает FullNamespace.RemoveAt(StartMarkerIndex + 1, EndMarkerIndex - StartMarkerIndex - 1, EAllowShrinking::No)
15   Вызывает FullNamespace.InsertAt(StartMarkerIndex + 1, InPackageNamespace)
17   Возвращает FullNamespace
19 Иначе
19   Если (bAlwaysApplyPackageNamespace)
21     Если (InTextNamespace.IsEmpty())
23       Возвращает FString::Printf(TEXT("%c%s%c"), PackageNamespaceStartMarker, *InPackageNamespace, PackageNamespaceEndMarker)
25     Иначе
27       Возвращает FString::Printf(TEXT("%s %c%s%c"), *InTextNamespace, PackageNamespaceStartMarker, *InPackageNamespace, PackageNamespaceEndMarker)
31 Возвращает InTextNamespace
```

<a id="sym-1196653"></a>

## TextNamespaceUtil::ExtractPackageNamespace

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 34 · function

```
FString TextNamespaceUtil::ExtractPackageNamespace(const FString & InTextNamespace)
```

AST · строки 34–44

```
36 Объявляет — int32 StartMarkerIndex = INDEX_NONE;
37 Объявляет — int32 EndMarkerIndex = InTextNamespace.Len() - 1;
38 Если (InTextNamespace.Len() > 0 && InTextNamespace[EndMarkerIndex] == PackageNamespaceEndMarker && InTextNamespace.FindLastChar(PackageNamespaceStartMarker, StartMarkerIndex))
40   Возвращает InTextNamespace.Mid(StartMarkerIndex + 1, EndMarkerIndex - StartMarkerIndex - 1)
43 Возвращает FString()
```

<a id="sym-1196654"></a>

## TextNamespaceUtil::StripPackageNamespace

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 46 · function

```
FString TextNamespaceUtil::StripPackageNamespace(const FString & InTextNamespace)
```

AST · строки 46–51

```
48 Объявляет — FString StrippedNamespace = InTextNamespace;
49 Вызывает StripPackageNamespaceInline(StrippedNamespace)
50 Возвращает StrippedNamespace
```

<a id="sym-1196655"></a>

## TextNamespaceUtil::StripPackageNamespaceInline

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 53 · function

```
void TextNamespaceUtil::StripPackageNamespaceInline(FString & InOutTextNamespace)
```

AST · строки 53–62

```
55 Объявляет — int32 StartMarkerIndex = INDEX_NONE;
56 Объявляет — int32 EndMarkerIndex = InOutTextNamespace.Len() - 1;
57 Если (InOutTextNamespace.Len() > 0 && InOutTextNamespace[EndMarkerIndex] == PackageNamespaceEndMarker && InOutTextNamespace.FindLastChar(PackageNamespaceStartMarker, StartMarkerIndex))
59   Вызывает InOutTextNamespace.RemoveAt(StartMarkerIndex, (EndMarkerIndex - StartMarkerIndex) + 1, EAllowShrinking::No)
60   Вызывает InOutTextNamespace.TrimEndInline()
```

<a id="sym-1196656"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 64 · function

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,const FString & InPackageNamespace,const ETextCopyMethod InCopyMethod,const bool bAlwaysApplyPackageNamespace)
```

AST · строки 64–90

```
66 Если (InText.IsEmpty() || InText.IsCultureInvariant() || InText.IsFromStringTable())
69   Возвращает InText
72 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
73   Если (!InPackageNamespace.IsEmpty() && (InCopyMethod == ETextCopyMethod::NewKey || InCopyMethod == ETextCopyMethod::PreserveKey))
75     Объявляет — const TOptional<FString> TextNamespace = FTextInspector::GetNamespace(InText);
76     Объявляет — const TOptional<FString> TextKey = FTextInspector::GetKey(InText);
78     Если (TextNamespace.IsSet() && TextKey.IsSet())
80       Объявляет — const FString FullNamespace = BuildFullNamespace(TextNamespace.GetValue(), InPackageNamespace, bAlwaysApplyPackageNamespace);
81       Если (!TextNamespace.GetValue().Equals(FullNamespace, ESearchCase::CaseSensitive))
83         Возвращает FText::ChangeKey(FullNamespace, InCopyMethod == ETextCopyMethod::NewKey ? FGuid::NewGuid().ToString() : TextKey.GetValue(), InText)
89 Возвращает InText
```

<a id="sym-1196657"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/Core/Private/Internationalization/TextNamespaceUtil.cpp, строка 94 · function

```
FString TextNamespaceUtil::GetPackageNamespace(FArchive & InArchive)
```

Возвращает результат InArchive.GetLocalizationNamespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает InArchive.GetLocalizationNamespace()
```

<a id="sym-1196658"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Linux/LinuxPlatformFile.cpp, строка 5 · function

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FUnixPlatformFile Singleton;
8 Возвращает Singleton
```

<a id="sym-1196659"></a>

## FLinuxPlatformMisc::PlatformInit

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 24 · function

```
void FLinuxPlatformMisc::PlatformInit()
```

AST · строки 24–28

```
26 Вызывает FUnixPlatformMisc::PlatformInit()
27 Вызывает StartNetworkConnectionMonitoring()
```

<a id="sym-1196660"></a>

## FLinuxPlatformMisc::PlatformTearDown

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 30 · function

```
void FLinuxPlatformMisc::PlatformTearDown()
```

AST · строки 30–34

```
32 Вызывает StopNetworkConnectionMonitoring()
33 Вызывает FUnixPlatformMisc::PlatformTearDown()
```

<a id="sym-1196661"></a>

## FLinuxPlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 36 · function

```
ENetworkConnectionType FLinuxPlatformMisc::GetNetworkConnectionType()
```

AST · строки 36–79

```
38 Объявляет — struct ifaddrs* InterfaceAddrs = nullptr;
39 Если (getifaddrs(&InterfaceAddrs) != 0)
41   Возвращает ENetworkConnectionType::Unknown
44 Объявляет — ENetworkConnectionType Result = ENetworkConnectionType::None;
46 Цикл — for (struct ifaddrs* CurrentAddr = InterfaceAddrs; CurrentAddr != nullptr; CurrentAddr = CurrentAddr->ifa_next)
49   Если ((CurrentAddr->ifa_flags & (IFF_UP | IFF_RUNNING)) != (IFF_UP | IFF_RUNNING))
51     Переходит к следующей итерации — continue;
55   Если (CurrentAddr->ifa_flags & IFF_LOOPBACK)
57     Переходит к следующей итерации — continue;
61   Если (CurrentAddr->ifa_addr == nullptr)
63     Переходит к следующей итерации — continue;
66   Объявляет — int Family = CurrentAddr->ifa_addr->sa_family;
67   Если (Family != AF_INET && Family != AF_INET6)
69     Переходит к следующей итерации — continue;
73   Записывает в Result значение ENetworkConnectionType::Ethernet
74   Выходит из ближайшего цикла или switch — break;
77 Вызывает freeifaddrs(InterfaceAddrs)
78 Возвращает Result
```

<a id="sym-1196662"></a>

## FLinuxPlatformMisc::StartNetworkConnectionMonitoring

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 81 · function

```
void FLinuxPlatformMisc::StartNetworkConnectionMonitoring()
```

AST · строки 81–108

```
83 Вызывает check(GNetlinkSocket == -1)
85 Записывает в GNetlinkSocket значение socket(AF_NETLINK, SOCK_DGRAM | SOCK_NONBLOCK | SOCK_CLOEXEC, NETLINK_ROUTE)
86 Если (GNetlinkSocket == -1)
88   Вызывает UE_LOGF(LogInit, Warning, "Failed to create netlink socket for network monitoring (errno=%d)", errno)
89   Завершает вызов без значения
92 Объявляет — struct sockaddr_nl Addr;
93 Вызывает FMemory::Memzero(Addr)
94 Записывает в Addr.nl_family значение AF_NETLINK
95 Записывает в Addr.nl_groups значение RTMGRP_LINK | RTMGRP_IPV4_IFADDR | RTMGRP_IPV6_IFADDR
97 Если (bind(GNetlinkSocket, (struct sockaddr*)&Addr, sizeof(Addr)) < 0)
99   Вызывает UE_LOGF(LogInit, Warning, "Failed to bind netlink socket for network monitoring (errno=%d)", errno)
100   Вызывает close(GNetlinkSocket)
101   Записывает в GNetlinkSocket значение -1
102   Завершает вызов без значения
106 Записывает в GLastReportedNetworkType значение GetNetworkConnectionType()
107 Вызывает SetNetworkConnectionStatus(NetworkConnectionTypeToStatus(GLastReportedNetworkType))
```

<a id="sym-1196663"></a>

## FLinuxPlatformMisc::StopNetworkConnectionMonitoring

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 110 · function

```
void FLinuxPlatformMisc::StopNetworkConnectionMonitoring()
```

AST · строки 110–117

```
112 Если (GNetlinkSocket != -1)
114   Вызывает close(GNetlinkSocket)
115   Записывает в GNetlinkSocket значение -1
```

<a id="sym-1196664"></a>

## FLinuxPlatformMisc::CheckNetworkConnectionEvents

Source/Runtime/Core/Private/Linux/LinuxPlatformMisc.cpp, строка 119 · function

```
void FLinuxPlatformMisc::CheckNetworkConnectionEvents()
```

AST · строки 119–180

```
121 Если (GNetlinkSocket == -1)
123   Завершает вызов без значения
128 Объявляет — char Buffer[4096];
129 Объявляет — bool bHasEvents = false;
131 Цикл с условием — while (true)
133   Объявляет — ssize_t BytesRead = recv(GNetlinkSocket, Buffer, sizeof(Buffer), MSG_DONTWAIT);
135   Если (BytesRead > 0)
137     Записывает в bHasEvents значение true
138     Переходит к следующей итерации — continue;
141   Если (BytesRead == 0 || errno == EAGAIN || errno == EWOULDBLOCK)
144     Выходит из ближайшего цикла или switch — break;
147   Если (errno == EINTR)
150     Переходит к следующей итерации — continue;
153   Если (errno == ENOBUFS || errno == EMSGSIZE)
158     Записывает в bHasEvents значение true
159     Выходит из ближайшего цикла или switch — break;
163   Вызывает UE_LOGF(LogInit, Warning, "Netlink recv() failed (errno=%d). Disabling network connection monitoring.", errno)
164   Вызывает close(GNetlinkSocket)
165   Записывает в GNetlinkSocket значение -1
166   Завершает вызов без значения
169 Если (bHasEvents)
171   Объявляет — const ENetworkConnectionType ConnectionType = GetNetworkConnectionType();
173   Если (ConnectionType != GLastReportedNetworkType)
175     Записывает в GLastReportedNetworkType значение ConnectionType
176     Вызывает FCoreDelegates::OnNetworkConnectionChanged.Broadcast(ConnectionType)
177     Вызывает SetNetworkConnectionStatus(NetworkConnectionTypeToStatus(ConnectionType))
```

<a id="sym-1196665"></a>

## FLinuxPlatformProcess::BaseDir

Source/Runtime/Core/Private/Linux/LinuxPlatformProcess.cpp, строка 12 · function

```
const TCHAR * FLinuxPlatformProcess::BaseDir()
```

AST · строки 12–87

```
14 Объявляет — static bool bHaveResult = false;
15 Объявляет — static TCHAR CachedResult[UNIX_MAX_PATH];
16 Если (!bHaveResult)
18   Объявляет — char SelfPath[UNIX_MAX_PATH] = {0};
20   Объявляет — FILE* CmdLineFile = fopen("/proc/self/cmdline", "r");
22   Если (!CmdLineFile)
24     Объявляет — int ErrNo = errno;
25     Вызывает UE_LOGF(LogHAL, Fatal, "fopen() for cmdline failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
28     Возвращает CachedResult
32   Объявляет — char* Arg = nullptr;
33   Объявляет — size_t Size = 0;
34   Объявляет — const char BaseDirCmdArg[] = "-basedir=";
35   Цикл с условием — while(getdelim(&Arg, &Size, 0, CmdLineFile) != -1)
37     Объявляет — int Length = strlen(Arg);
38     Если (FCStringAnsi::Strnicmp(Arg, BaseDirCmdArg, sizeof(BaseDirCmdArg)-1) == 0)
40       Объявляет — char* Value = Arg + sizeof(BaseDirCmdArg)-1;
41       Обновляет Length операцией -= с sizeof(BaseDirCmdArg)-1
43       Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(Value), UE_ARRAY_COUNT(CachedResult))
44       Вызывает FCString::StrncatTruncateDest(CachedResult, UE_ARRAY_COUNT(CachedResult), TEXT("/"))
45       Выходит из ближайшего цикла или switch — break;
48   Вызывает free(Arg)
49   Записывает в Arg значение nullptr
50   Записывает в Size значение 0
51   Вызывает fclose(CmdLineFile)
54   Если (*CachedResult == '\0')
56     Если (readlink( "/proc/self/exe", SelfPath, UE_ARRAY_COUNT(SelfPath) - 1) == -1)
58       Объявляет — int ErrNo = errno;
59       Вызывает UE_LOGF(LogHAL, Fatal, "readlink() failed with errno = %d (%ls)", ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
62       Возвращает CachedResult
64     Записывает в SelfPath[UE_ARRAY_COUNT(SelfPath) - 1] значение 0
66     Вызывает FCString::Strncpy(CachedResult, UTF8_TO_TCHAR(dirname(SelfPath)), UE_ARRAY_COUNT(CachedResult))
67     Вызывает FCString::StrncatTruncateDest(CachedResult, UE_ARRAY_COUNT(CachedResult), TEXT("/"))
70   Ветка препроцессора — #ifdef UE_RELATIVE_BASE_DIR
71     Объявляет — FString CollapseResult(CachedResult);
75     Если (IFileManager::Get().DirectoryExists(*FPaths::Combine(CollapseResult, UE_RELATIVE_BASE_DIR)))
77       Обновляет CollapseResult операцией /= с UE_RELATIVE_BASE_DIR
80     Вызывает FPaths::CollapseRelativeDirectories(CollapseResult)
81     Вызывает FCString::Strncpy(CachedResult, *CollapseResult, UNIX_MAX_PATH)
84   Записывает в bHaveResult значение true
86 Возвращает CachedResult
```

<a id="sym-1196666"></a>

## FLinuxPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Private/Linux/LinuxPlatformProcess.cpp, строка 89 · function

```
const TCHAR * FLinuxPlatformProcess::GetBinariesSubdirectory()
```

AST · строки 89–97

```
91 Если (PLATFORM_CPU_ARM_FAMILY)
93   Возвращает TEXT("LinuxArm64")
96 Возвращает TEXT("Linux")
```

<a id="sym-1196667"></a>

## FLinuxPlatformProcess::WaitAndFork

Source/Runtime/Core/Private/Linux/LinuxPlatformProcess.cpp, строка 99 · function

```
FGenericPlatformProcess::EWaitAndForkResult FLinuxPlatformProcess::WaitAndFork()
```

AST · строки 99–109

```
101 Объявляет — EWaitAndForkResult RetVal = FUnixPlatformProcess::WaitAndFork();
102 Если (RetVal == EWaitAndForkResult::Child)
104   Объявляет — extern void UELinuxKernelToolsConnection_Init();
105   Вызывает UELinuxKernelToolsConnection_Init()
108 Возвращает RetVal
```

<a id="sym-1196668"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogLinuxUEKernelTools,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1196669"></a>

## LinuxUEKernelToolsIPCReceiver::LinuxUEKernelToolsIPCReceiver

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 39 · function

```
LinuxUEKernelToolsIPCReceiver::LinuxUEKernelToolsIPCReceiver(const char * InBasePath)
```

AST · строки 39–63

```
40 Инициализирует — : LinuxUEKernelToolsIPC() , Address()
43 Если (Fd != INVALID_FD)
45   Вызывает fcntl(Fd, F_SETFL, O_NONBLOCK)
47   Вызывает FillSockAddrUn(&Address, InBasePath, getpid())
50   Если (mkdir(InBasePath, S_IRWXU) && errno != EEXIST)
52     Вызывает UE_LOGF(LogLinuxUEKernelTools, Error, "mkdir call failed, errno = %i (%hs)", errno, strerror(errno))
56   Вызывает UE_LOGF(LogLinuxUEKernelTools, Verbose, "Binding to %hs", Address.sun_path)
57   Если (bind(Fd, (const struct sockaddr *) &Address, sizeof(Address)) != 0)
59     Вызывает UE_LOGF(LogLinuxUEKernelTools, Error, "Failed to bind socket AF_UNIX, errno = %i (%hs)", errno, strerror(errno))
```

<a id="sym-1196670"></a>

## LinuxUEKernelToolsIPCReceiver::~LinuxUEKernelToolsIPCReceiver

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 65 · function

```
LinuxUEKernelToolsIPCReceiver::~LinuxUEKernelToolsIPCReceiver()
```

Передаёт управление unlink с аргументами Address.sun_path. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает unlink(Address.sun_path)
```

<a id="sym-1196671"></a>

## LinuxUEKernelToolsIPCReceiver::Receive

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 70 · function

```
int LinuxUEKernelToolsIPCReceiver::Receive(BPFEvent * EventBuffer,size_t MaxEventCount)
```

AST · строки 70–85

```
72 Если (Fd != INVALID_FD && EventBuffer != nullptr && MaxEventCount)
74   Объявляет — const int Result = recvfrom(Fd, EventBuffer, MaxEventCount * sizeof(BPFEvent), 0, nullptr, nullptr);
75   Если (Result >= 0)
77     Возвращает Result / sizeof(BPFEvent)
79   Если (errno != EAGAIN && errno != EWOULDBLOCK)
81     Вызывает UE_LOGF(LogLinuxUEKernelTools, Error, "recvfrom failed, %d:%s", errno, strerror(errno))
84 Возвращает 0
```

<a id="sym-1196672"></a>

## FLinuxUEKernelToolsClient::FLinuxUEKernelToolsClient

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 91 · function

```
FLinuxUEKernelToolsClient::FLinuxUEKernelToolsClient()
```

AST · строки 91–97

```
92 Инициализирует — : IPC(StringCast<ANSICHAR>(*LinuxUEKernelToolsClient::CVarLinuxKernelToolsIPCBasePath.GetValueOnGameThread()).Get()) , StopFd(eventfd(0, EFD_NONBLOCK)) , PageSize(getpagesize())
96 Вызывает UE_LOGF(LogLinuxUEKernelTools, Log, "Creating FLinuxUEKernelToolsClient")
```

<a id="sym-1196673"></a>

## FLinuxUEKernelToolsClient::Init

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 99 · function

```
bool FLinuxUEKernelToolsClient::Init()
```

Результат определяет оператор != для левого операнда IPC.Fd и правого операнда INVALID_FD.

AST · строки 99–102

```
101 Возвращает IPC.Fd != INVALID_FD
```

<a id="sym-1196674"></a>

## FLinuxUEKernelToolsClient::Run

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 104 · function

```
uint32 FLinuxUEKernelToolsClient::Run()
```

AST · строки 104–141

```
106 Объявляет — pollfd PollFds[2] = { { .fd = IPC.Fd, .events = POLLIN }, { .fd = StopFd, .events = POLLIN } };
111 Цикл с условием — while (true)
113   Если (poll(PollFds, 2, -1) > 0)
115     Если (PollFds[0].revents & POLLIN)
117       Цикл с условием — while (true)
119         Объявляет — const int EventCount = IPC.Receive(EventBuffer, LinuxUEKernelToolsIPC::MAX_EVENTS_PER_PACKET);
120         Цикл — for (int I = 0; I < EventCount; ++I)
122           Вызывает HandleEvent(EventBuffer[I])
124         Если (EventCount < LinuxUEKernelToolsIPC::MAX_EVENTS_PER_PACKET)
126           Выходит из ближайшего цикла или switch — break;
131     Если (PollFds[1].revents & POLLIN)
134       Вызывает close(StopFd)
135       Выходит из ближайшего цикла или switch — break;
140 Возвращает 0
```

<a id="sym-1196675"></a>

## FLinuxUEKernelToolsClient::Tick

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 143 · function

```
void FLinuxUEKernelToolsClient::Tick()
```

AST · строки 143–157

```
145 Цикл с условием — while (true)
147   Объявляет — const int EventCount = IPC.Receive(EventBuffer, LinuxUEKernelToolsIPC::MAX_EVENTS_PER_PACKET);
148   Цикл — for (int I = 0; I < EventCount; ++I)
150     Вызывает HandleEvent(EventBuffer[I])
152   Если (EventCount < LinuxUEKernelToolsIPC::MAX_EVENTS_PER_PACKET)
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1196676"></a>

## FLinuxUEKernelToolsClient::Stop

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 159 · function

```
void FLinuxUEKernelToolsClient::Stop()
```

AST · строки 159–166

```
161 Объявляет — uint64 Value = 1;
162 Если (write(StopFd, &Value, 8) == -1)
164   Вызывает UE_LOGF(LogLinuxUEKernelTools, Error, "write to StopFd failed, %d:%s", errno, strerror(errno))
```

<a id="sym-1196677"></a>

## FLinuxUEKernelToolsClient::GetSingleThreadInterface

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 168 · function

```
class:FSingleThreadRunnable * FLinuxUEKernelToolsClient::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 168–168

```
168 Возвращает this
```

<a id="sym-1196678"></a>

## FLinuxUEKernelToolsClient::HandleEvent

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 176 · function

```
void FLinuxUEKernelToolsClient::HandleEvent(const BPFEvent & Event)
```

AST · строки 176–186

```
178 Выбор ветви — switch (Event.Type)
180   Ветка BPFEventCOW
181     Вызывает FPlatformMemory::IncSharedMemoryCOWBytes(PageSize)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка default
184     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1196679"></a>

## UELinuxKernelToolsConnection_Init

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 191 · function

```
void UELinuxKernelToolsConnection_Init()
```

AST · строки 191–201

```
193 Если (!LinuxUEKernelToolsClient::CVarEnableLinuxKernelToolsIPC.GetValueOnGameThread())
195   Завершает вызов без значения
198 Вызывает ensure(ClientThread == nullptr)
200 Записывает в ClientThread значение FRunnableThread::Create(new FLinuxUEKernelToolsClient(), TEXT("FLinuxUEKernelToolsClient"), 0, TPri_Normal)
```

<a id="sym-1196680"></a>

## UELinuxKernelToolsConnection_Init

Source/Runtime/Core/Private/Linux/LinuxUEKernelToolsClient.cpp, строка 203 · function

```
void UELinuxKernelToolsConnection_Init()
```

AST · строки 203–206

```
204 Пустое тело функции.
```

<a id="sym-1196681"></a>

## FLogCategoryBase::FLogCategoryBase

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 15 · function

```
FLogCategoryBase::FLogCategoryBase(const FLogCategoryName & InCategoryName,ELogVerbosity::Type InDefaultVerbosity,ELogVerbosity::Type InCompileTimeVerbosity)
```

AST · строки 15–27

```
16 Инициализирует — : DefaultVerbosity(InDefaultVerbosity) , CompileTimeVerbosity(InCompileTimeVerbosity) , CategoryName(InCategoryName)
20 Вызывает TRACE_LOG_CATEGORY(this, *FName(CategoryName).ToString(), InDefaultVerbosity)
21 Вызывает ResetFromDefault()
22 Если (CompileTimeVerbosity > ELogVerbosity::NoLogging)
24   Вызывает FLogSuppressionInterface::Get().AssociateSuppress(this)
26 Вызывает checkSlow(!(Verbosity & ELogVerbosity::BreakOnLog))
```

<a id="sym-1196682"></a>

## FLogCategoryBase::FLogCategoryBase

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 29 · function

```
FLogCategoryBase::FLogCategoryBase(const TCHAR * InCategoryName,ELogVerbosity::Type InDefaultVerbosity,ELogVerbosity::Type InCompileTimeVerbosity)
```

AST · строки 29–32

```
30 Инициализирует — : FLogCategoryBase(FLogCategoryName{InCategoryName}, InDefaultVerbosity, InCompileTimeVerbosity)
31 Пустое тело функции.
```

<a id="sym-1196683"></a>

## FLogCategoryBase::~FLogCategoryBase

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 34 · function

```
FLogCategoryBase::~FLogCategoryBase()
```

AST · строки 34–44

```
36 Вызывает checkSlow(!(Verbosity & ELogVerbosity::BreakOnLog))
37 Если (CompileTimeVerbosity > ELogVerbosity::NoLogging)
39   Если (FLogSuppressionInterface* Singleton = FLogSuppressionInterface::TryGet())
41     Вызывает Singleton->DisassociateSuppress(this)
```

<a id="sym-1196684"></a>

## FLogCategoryBase::SetVerbosity

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 46 · function

```
void FLogCategoryBase::SetVerbosity(ELogVerbosity::Type InNewVerbosity)
```

AST · строки 46–66

```
48 Объявляет — const ELogVerbosity::Type OldVerbosity = Verbosity;
49 Объявляет — const ELogVerbosity::Type NewVerbosity = (ELogVerbosity::Type)(InNewVerbosity & ELogVerbosity::VerbosityMask);
51 Если (ensureMsgf(NewVerbosity <= CompileTimeVerbosity, TEXT("Log category '%s' tried to set verbosity (%s) higher than its compile-time verbosity level (%s)"), *GetCategoryName().ToString(), ToString(NewVerbosity), ToString(CompileTimeVerbosity)))
53   Записывает в Verbosity значение NewVerbosity
55 Иначе
57   Записывает в Verbosity значение CompileTimeVerbosity
59 Записывает в DebugBreakOnLog значение !!(InNewVerbosity & ELogVerbosity::BreakOnLog)
60 Вызывает checkSlow(!(Verbosity & ELogVerbosity::BreakOnLog))
62 Если (OldVerbosity != Verbosity)
64   Вызывает FCoreDelegates::OnLogVerbosityChanged.Broadcast(GetCategoryName(), OldVerbosity, Verbosity)
```

<a id="sym-1196685"></a>

## FLogCategoryBase::ResetFromDefault

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 68 · function

```
void FLogCategoryBase::ResetFromDefault()
```

AST · строки 68–72

```
71 Вызывает SetVerbosity(ELogVerbosity::Type(DefaultVerbosity))
```

<a id="sym-1196686"></a>

## FLogCategoryBase::PostTrigger

Source/Runtime/Core/Private/Logging/LogCategory.cpp, строка 75 · function

```
void FLogCategoryBase::PostTrigger(ELogVerbosity::Type VerbosityLevel)
```

AST · строки 75–85

```
77 Вызывает checkSlow(!(Verbosity & ELogVerbosity::BreakOnLog))
78 Вызывает check(VerbosityLevel <= CompileTimeVerbosity)
79 Если (DebugBreakOnLog || (VerbosityLevel & ELogVerbosity::BreakOnLog))
81   Вызывает GLog->FlushThreadedLogs()
82   Записывает в DebugBreakOnLog значение false
83   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1196687"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 15 · prototype

```
void StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * DescriptionFormat,va_list DescriptionArgs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1199.md#sym-1198313)

<a id="sym-1196688"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 17 · prototype

```
CSV_DEFINE_CATEGORY(FMsgLogf,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1196689"></a>

## FMsg::LogfImplV

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 20 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FMsg::LogfImplV(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,void * ReturnAddress,const TCHAR * Fmt,va_list Args)
```

AST · строки 20–55

```
23 Если (LIKELY(Verbosity != ELogVerbosity::Fatal))
27   Объявляет — FOutputDevice* LogOverride = nullptr;
28   Выбор ветви — switch (Verbosity)
30     Ветка ELogVerbosity::Error
31     Ветка ELogVerbosity::Warning
32     Ветка ELogVerbosity::Display
33     Ветка ELogVerbosity::SetColor
34       Записывает в LogOverride значение GWarn
35       Выходит из ближайшего цикла или switch — break;
36     Ветка default
37       Выходит из ближайшего цикла или switch — break;
40   Вызывает GrowableLogfV(Fmt, Args, [&](const TCHAR* Buffer) { LogOverride ? LogOverride->Log(Category, Verbosity, Buffer) : GLog->RedirectLog(Category, Verbosity, Buffer); })
46 Иначе
48   Объявляет — va_list ArgsCopy;
49   Вызывает va_copy(ArgsCopy, Args)
50   Вызывает StaticFailDebugV(TEXT("Fatal error:"), File, Line, ReturnAddress, Fmt, ArgsCopy)
51   Вызывает va_end(ArgsCopy)
53   Вызывает FDebug::AssertFailedV("", File, Line, Fmt, Args)
```

<a id="sym-1196690"></a>

## FMsg::LogfImplV::__anonc01ad9480102

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 41 · function

```
FMsg::LogfImplV::__anonc01ad9480102(const TCHAR* Buffer)
```

Лямбда AST · строки 41–44

```
40 Захват лямбды — [&]
42 Операция — LogOverride ? LogOverride->Log(Category, Verbosity, Buffer) : GLog->RedirectLog(Category, Verbosity, Buffer)
```

<a id="sym-1196691"></a>

## FMsg::LogfImpl

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 57 · function

```
void FMsg::LogfImpl(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

AST · строки 57–65

```
59 Ветка препроцессора — #if !NO_LOGGING
60   Объявляет — va_list Args;
61   Вызывает va_start(Args, Fmt)
62   Вызывает LogfImplV(File, Line, Category, Verbosity, PLATFORM_RETURN_ADDRESS(), Fmt, Args)
63   Вызывает va_end(Args)
```

<a id="sym-1196692"></a>

## FMsg::LogV

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 67 · function

```
void FMsg::LogV(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,va_list Args)
```

AST с фрагментами · строки 67–113

```
69 Ветка препроцессора — #if !NO_LOGGING
70   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMsgLogf)
72   Если (LIKELY(Verbosity != ELogVerbosity::Fatal))
74     Объявляет — TStringBuilder<512> Buffer;
75     Вызывает Buffer.AppendV(Fmt, Args)
76     Объявляет — const TCHAR* Message = *Buffer;
77     Объявляет — FOutputDevice* OutputDevice = GLog;
78     Выбор ветви — switch (Verbosity)
80       Ветка ELogVerbosity::Error
81       Ветка ELogVerbosity::Warning
82       Ветка ELogVerbosity::Display
83       Ветка ELogVerbosity::SetColor
84         Если (GWarn != nullptr)
86           Записывает в OutputDevice значение GWarn
88         Выходит из ближайшего цикла или switch — break;
89       Ветка default
90         Выходит из ближайшего цикла или switch — break;
94     Операция — UE_AUTORTFM_OPEN { OutputDevice->Serialize(Message, Verbosity, Category); }
99     Ветка препроцессора — #if CSV_PROFILER_STATS
101       Если (LIKELY(!FPlatformMallocCrash::IsActive()))
103         Вызывает CSV_CUSTOM_STAT(FMsgLogf, FMsgLogfCount, 1, ECsvCustomStatOp::Accumulate)
108   Иначе
110     Вызывает StaticFailDebugV(TEXT("Fatal error:"), File, Line, PLATFORM_RETURN_ADDRESS(), Fmt, Args)
```

<a id="sym-1196693"></a>

## FMsg::Logf_InternalImpl

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 115 · function

```
void FMsg::Logf_InternalImpl(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

AST · строки 115–123

```
117 Ветка препроцессора — #if !NO_LOGGING
118   Объявляет — va_list Args;
119   Вызывает va_start(Args, Fmt)
120   Вызывает LogV(File, Line, Category, Verbosity, Fmt, Args)
121   Вызывает va_end(Args)
```

<a id="sym-1196694"></a>

## FMsg::SendNotificationStringfImpl

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 126 · function

```
void VARARGS FMsg::SendNotificationStringfImpl(const TCHAR * Fmt,...)
```

AST · строки 126–129

```
128 Вызывает GROWABLE_LOGF(SendNotificationString(Buffer))
```

<a id="sym-1196695"></a>

## FMsg::SendNotificationString

Source/Runtime/Core/Private/Logging/LogMacros.cpp, строка 131 · function

```
void FMsg::SendNotificationString(const TCHAR * Message)
```

Передаёт управление FPlatformMisc::LowLevelOutputDebugString с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает FPlatformMisc::LowLevelOutputDebugString(Message)
```

<a id="sym-1196696"></a>

## FLogScopedCategoryAndVerbosityOverride::FLogScopedCategoryAndVerbosityOverride

Source/Runtime/Core/Private/Logging/LogScopedCategoryAndVerbosityOverride.cpp, строка 9 · function

```
FLogScopedCategoryAndVerbosityOverride::FLogScopedCategoryAndVerbosityOverride(FName Category,ELogVerbosity::Type Verbosity)
```

AST · строки 9–14

```
11 Объявляет — FOverride* TLS = GetTLSCurrent();
12 Записывает в Backup значение *TLS
13 Записывает в *TLS значение FOverride(Category, Verbosity)
```

<a id="sym-1196697"></a>

## FLogScopedCategoryAndVerbosityOverride::~FLogScopedCategoryAndVerbosityOverride

Source/Runtime/Core/Private/Logging/LogScopedCategoryAndVerbosityOverride.cpp, строка 16 · function

```
FLogScopedCategoryAndVerbosityOverride::~FLogScopedCategoryAndVerbosityOverride()
```

AST · строки 16–20

```
18 Объявляет — FOverride* TLS = GetTLSCurrent();
19 Записывает в *TLS значение Backup
```

<a id="sym-1196698"></a>

## GetOverrideTLSID

Source/Runtime/Core/Private/Logging/LogScopedCategoryAndVerbosityOverride.cpp, строка 25 · function

```
uint32 GetOverrideTLSID()
```

AST · строки 25–30

```
27 Объявляет — static uint32 OverrrideTLSID = FPlatformTLS::AllocTlsSlot();
29 Возвращает OverrrideTLSID
```

<a id="sym-1196699"></a>

## FLogScopedCategoryAndVerbosityOverride::GetTLSCurrent

Source/Runtime/Core/Private/Logging/LogScopedCategoryAndVerbosityOverride.cpp, строка 33 · function

```
UE_AUTORTFM_ALWAYS_OPEN FLogScopedCategoryAndVerbosityOverride::FOverride * FLogScopedCategoryAndVerbosityOverride::GetTLSCurrent()
```

AST · строки 33–42

```
35 Объявляет — FOverride* TLS = (FOverride*)FPlatformTLS::GetTlsValue(GetOverrideTLSID());
36 Если (!TLS)
38   Записывает в TLS значение new FOverride
39   Вызывает FPlatformTLS::SetTlsValue(GetOverrideTLSID(), TLS)
41 Возвращает TLS
```

<a id="sym-1196700"></a>

## FLogScopedVerbosityOverride::FLogScopedVerbosityOverride

Source/Runtime/Core/Private/Logging/LogScopedVerbosityOverride.cpp, строка 8 · function

```
FLogScopedVerbosityOverride::FLogScopedVerbosityOverride(FLogCategoryBase * Category,ELogVerbosity::Type Verbosity)
```

AST · строки 8–14

```
9 Инициализирует — : SavedCategory(Category)
11 Вызывает check (SavedCategory)
12 Записывает в SavedVerbosity значение SavedCategory->GetVerbosity()
13 Вызывает SavedCategory->SetVerbosity(Verbosity)
```

<a id="sym-1196701"></a>

## FLogScopedVerbosityOverride::~FLogScopedVerbosityOverride

Source/Runtime/Core/Private/Logging/LogScopedVerbosityOverride.cpp, строка 17 · function

```
FLogScopedVerbosityOverride::~FLogScopedVerbosityOverride()
```

Передаёт управление SavedCategory->SetVerbosity с аргументами SavedVerbosity. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает SavedCategory->SetVerbosity(SavedVerbosity)
```

<a id="sym-1196702"></a>

## __anon667bc05f0111::FLogCategoryPtrs::FLogCategoryPtrs

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 25 · function

```
__anon667bc05f0111::FLogCategoryPtrs::FLogCategoryPtrs(const FString & InName,ELogVerbosity::Type InVerbosity,bool InPostfix)
```

AST · строки 25–30

```
26 Инициализирует — : Name (InName) , Verbosity(InVerbosity) , Postfix (InPostfix)
29 Пустое тело функции.
```

<a id="sym-1196703"></a>

## __anon667bc05f0111::operator <

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 36 · function

```
bool __anon667bc05f0111::operator <(const FLogCategoryPtrs & Lhs,const FLogCategoryPtrs & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Name и правого операнда Rhs.Name.

AST · строки 36–39

```
38 Возвращает Lhs.Name < Rhs.Name
```

<a id="sym-1196704"></a>

## GetGlobalVerbosity

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 45 · function

```
const FLogCategoryBase & GetGlobalVerbosity()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FLogCategoryBase GlobalVerbosity(TEXT("Global"), ELogVerbosity::All, ELogVerbosity::All);
48 Возвращает GlobalVerbosity
```

<a id="sym-1196705"></a>

## GetBootGlobalVerbosity

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 51 · function

```
const FLogCategoryBase & GetBootGlobalVerbosity()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static FLogCategoryBase BootGlobalVerbosity(TEXT("BootGlobal"), ELogVerbosity::All, ELogVerbosity::All);
54 Возвращает BootGlobalVerbosity
```

<a id="sym-1196706"></a>

## FLogSuppressionImplementation::ProcessLogOnly

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 80 · function

```
bool FLogSuppressionImplementation::ProcessLogOnly(const FString & CmdString,FOutputDevice & Ar)
```

AST · строки 80–115

```
82 Объявляет — TArray<FString> CommandParts;
83 Вызывает CmdString.ParseIntoArrayWS(CommandParts)
84 Если (CommandParts.Num() <= 1)
86   Возвращает false
89 Объявляет — static FName NAME_Only("only");
90 Если (NAME_Only != FName(*CommandParts[1]))
92   Возвращает false
95 Объявляет — FName LogCategory = FName(*CommandParts[0]);
96 Объявляет — static const FString OffString = FString(" off");
97 Объявляет — static const FString OnString = FString(" Verbose");
98 Перебор — for (TPair<FName, FLogCategoryBase*> It : ReverseAssociations)
100   Объявляет — FName Name = It.Key;
101   Если (Name == LogCategory)
103     Вызывает ProcessCmdString(Name.ToString() + OnString)
104     Объявляет — FLogCategoryBase* Verb = It.Value;
105     Вызывает Ar.Logf(TEXT("%s is now %s"), *CommandParts[0], ToString(Verb ? ELogVerbosity::Type(Verb->Verbosity) : ELogVerbosity::Verbose))
107   Иначе
109     Вызывает ProcessCmdString(Name.ToString() + OffString)
113 Вызывает Ar.Logf(TEXT("Disabling other logs finished"))
114 Возвращает true
```

<a id="sym-1196707"></a>

## FLogSuppressionImplementation::ProcessCmdString

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 122 · function

```
void FLogSuppressionImplementation::ProcessCmdString(const FString & CmdString,bool FromBoot=false)
```

AST · строки 122–353

```
129 Объявляет — static FName NAME_BootGlobal("BootGlobal");
130 Объявляет — static FName NAME_Reset("Reset");
131 Объявляет — FString Cmds = CmdString;
132 Записывает в Cmds значение Cmds.TrimStart().TrimQuotes().TrimStart()
133 Объявляет — TArray<FString> SubCmds;
134 Вызывает Cmds.ParseIntoArray(SubCmds, TEXT(","), true)
135 Цикл — for (int32 Index = 0; Index < SubCmds.Num(); Index++)
137   Объявляет — static const auto& LogString = TEXT("Log ");
138   Объявляет — FString Command = SubCmds[Index].TrimStart();
139   Если (Command.StartsWith(LogString))
141     Вызывает Command.RightInline(Command.Len() - (UE_ARRAY_COUNT(LogString) - 1), EAllowShrinking::No)
143   Объявляет — TArray<FString> CommandParts;
144   Вызывает Command.ParseIntoArrayWS(CommandParts)
145   Если (CommandParts.Num() < 1)
147     Переходит к следующей итерации — continue;
149   Объявляет — FName Category(*CommandParts[0]);
150   Если (Category == NAME_Global && FromBoot)
152     Записывает в Category значение NAME_BootGlobal
154   Объявляет — TArray<FLogCategoryBase*> CategoryVerbosities;
155   Объявляет — uint8 Value = 0;
156   Если (FromBoot)
159     Объявляет — uint8* Boot = BootAssociations.Find(Category);
160     Если (Boot)
162       Записывает в Value значение *Boot
164     Иначе
167       Записывает в Boot значение BootAssociations.Find(NAME_BootGlobal)
168       Если (Boot)
170         Записывает в Value значение *Boot
174   Иначе
176     Цикл — for (TMultiMap<FName, FLogCategoryBase*>::TKeyIterator It(ReverseAssociations, Category); It; ++It)
178       Вызывает checkSlow(!(It.Value()->Verbosity & ELogVerbosity::BreakOnLog))
179       Записывает в Value значение It.Value()->Verbosity | (It.Value()->DebugBreakOnLog ? ELogVerbosity::BreakOnLog : 0)
180       Вызывает CategoryVerbosities.Add(It.Value())
184   Объявляет — const uint8 OriginalVerbosityLevel = Value & ELogVerbosity::VerbosityMask;
185   Если (CommandParts.Num() == 1)
188     Если (!FromBoot)
190       Если (Category == NAME_Reset)
192         Перебор — for (TPair<FName, FLogCategoryBase*> It : ReverseAssociations)
194           Объявляет — FLogCategoryBase* Verb = It.Value;
195           Вызывает Verb->ResetFromDefault()
197           Вызывает checkSlow(!(Verb->Verbosity & ELogVerbosity::BreakOnLog))
198           Если (Verb->Verbosity)
201             Вызывает ToggleAssociations.Add(Category, Verb->Verbosity)
205       Иначе
207         Если (Value & ELogVerbosity::VerbosityMask)
210           Записывает в Value значение Value & ~ELogVerbosity::VerbosityMask
212         Иначе
215           Объявляет — uint8* Toggle = ToggleAssociations.Find(Category);
216           Если (Toggle && *Toggle)
218             Обновляет Value операцией |= с *Toggle
220           Иначе
222             Обновляет Value операцией |= с ELogVerbosity::All
228   Иначе
231     Цикл — for (int32 PartIndex = 1; PartIndex < CommandParts.Num(); PartIndex++)
233       Объявляет — FName CmdToken = FName(*CommandParts[PartIndex]);
234       Объявляет — static FName NAME_Verbose("Verbose");
235       Объявляет — static FName NAME_VeryVerbose("VeryVerbose");
236       Объявляет — static FName NAME_On("On");
237       Объявляет — static FName NAME_Off("Off");
238       Объявляет — static FName NAME_Break("Break");
239       Объявляет — static FName NAME_Fatal("Fatal");
240       Объявляет — static FName NAME_Log("Log");
241       Объявляет — static FName NAME_Display("Display");
242       Если (CmdToken == NAME_None)
244         Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
245         Обновляет Value операцией |= с ELogVerbosity::Fatal
247       Иначе
247         Если (CmdToken == NAME_Fatal)
249           Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
250           Обновляет Value операцией |= с ELogVerbosity::Fatal
252         Иначе
252           Если (CmdToken == NAME_Error)
254             Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
255             Обновляет Value операцией |= с ELogVerbosity::Error
257           Иначе
257             Если (CmdToken == NAME_Warning)
259               Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
260               Обновляет Value операцией |= с ELogVerbosity::Warning
262             Иначе
262               Если (CmdToken == NAME_Log)
264                 Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
265                 Обновляет Value операцией |= с ELogVerbosity::Log
267               Иначе
267                 Если (CmdToken == NAME_Display)
269                   Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
270                   Обновляет Value операцией |= с ELogVerbosity::Display
272                 Иначе
272                   Если (CmdToken == NAME_Verbose)
274                     Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
275                     Обновляет Value операцией |= с ELogVerbosity::Verbose
277                   Иначе
277                     Если (CmdToken == NAME_VeryVerbose || CmdToken == NAME_All)
279                       Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
280                       Обновляет Value операцией |= с ELogVerbosity::VeryVerbose
282                     Иначе
282                       Если (CmdToken == NAME_Default)
284                         Если (CategoryVerbosities.Num() && !FromBoot)
286                           Записывает в Value значение CategoryVerbosities[0]->DefaultVerbosity
289                       Иначе
289                         Если (CmdToken == NAME_Off)
291                           Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
292                           Обновляет Value операцией |= с ELogVerbosity::Fatal
294                         Иначе
294                           Если (CmdToken == NAME_On)
296                             Обновляет Value операцией &= с ~ELogVerbosity::VerbosityMask
298                             Объявляет — uint8* Toggle = ToggleAssociations.Find(Category);
299                             Если (Toggle && *Toggle)
301                               Обновляет Value операцией |= с *Toggle
303                             Иначе
305                               Обновляет Value операцией |= с ELogVerbosity::All
308                           Иначе
308                             Если (CmdToken == NAME_Break)
310                               Обновляет Value операцией ^= с ELogVerbosity::BreakOnLog
314   Если (Category != NAME_Reset)
316     Если (FromBoot)
318       Если (Category == NAME_BootGlobal)
321         Вызывает BootAssociations.Empty()
323       Вызывает BootAssociations.Add(Category, Value)
325     Иначе
327       Цикл — for (int32 CategoryIndex = 0; CategoryIndex < CategoryVerbosities.Num(); CategoryIndex++)
329         Объявляет — FLogCategoryBase* Verb = CategoryVerbosities[CategoryIndex];
330         Вызывает Verb->SetVerbosity(ELogVerbosity::Type(Value))
332       Если (Category == NAME_Global)
335         Вызывает ApplyGlobalChanges()
339     Объявляет — const uint8 VerbosityLevel = Value & ELogVerbosity::VerbosityMask;
340     Если (VerbosityLevel)
343       Вызывает ToggleAssociations.Add(Category, VerbosityLevel)
346       Если ((OriginalVerbosityLevel < ELogVerbosity::Verbose) && (VerbosityLevel >= ELogVerbosity::Verbose))
348         Вызывает UE_LOGF(LogHAL, Log, "Log category %ls verbosity has been raised to %ls.", *Category.ToString(), ToString(static_cast<ELogVerbosity::Type>(VerbosityLevel)))
```

<a id="sym-1196708"></a>

## FLogSuppressionImplementation::ApplyGlobalChanges

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 355 · function

```
void FLogSuppressionImplementation::ApplyGlobalChanges()
```

AST · строки 355–396

```
357 Объявляет — const FLogCategoryBase& GlobalVerbosity = GetGlobalVerbosity();
359 Объявляет — static ELogVerbosity::Type LastGlobalVerbosity = ELogVerbosity::All;
360 Объявляет — bool bVerbosityGoingUp = GlobalVerbosity.Verbosity > LastGlobalVerbosity;
361 Объявляет — bool bVerbosityGoingDown = GlobalVerbosity.Verbosity < LastGlobalVerbosity;
362 Вызывает checkSlow(!(GlobalVerbosity.Verbosity & ELogVerbosity::BreakOnLog))
363 Записывает в LastGlobalVerbosity значение GlobalVerbosity.Verbosity
365 Объявляет — static bool bOldGlobalBreakValue = false;
366 Объявляет — bool bForceBreak = (!GlobalVerbosity.DebugBreakOnLog) != !bOldGlobalBreakValue;
367 Записывает в bOldGlobalBreakValue значение GlobalVerbosity.DebugBreakOnLog
368 Перебор — for (TPair<FName, FLogCategoryBase*> It : ReverseAssociations)
370   Объявляет — FLogCategoryBase* Verb = It.Value;
371   Объявляет — ELogVerbosity::Type NewVerbosity = Verb->Verbosity;
372   Вызывает checkSlow(!(NewVerbosity & ELogVerbosity::BreakOnLog))
374   Если (bVerbosityGoingDown)
376     Записывает в NewVerbosity значение FMath::Min<ELogVerbosity::Type>(GlobalVerbosity.Verbosity, Verb->Verbosity)
378   Если (bVerbosityGoingUp)
380     Записывает в NewVerbosity значение FMath::Max<ELogVerbosity::Type>(GlobalVerbosity.Verbosity, Verb->Verbosity)
381     Записывает в NewVerbosity значение FMath::Min<ELogVerbosity::Type>(Verb->CompileTimeVerbosity, NewVerbosity)
384   Если (NewVerbosity)
387     Вызывает ToggleAssociations.Add(It.Key, NewVerbosity)
389   Записывает в Verb->Verbosity значение NewVerbosity
390   Если (bForceBreak)
392     Записывает в Verb->DebugBreakOnLog значение GlobalVerbosity.DebugBreakOnLog
394   Вызывает checkSlow(!(Verb->Verbosity & ELogVerbosity::BreakOnLog))
```

<a id="sym-1196709"></a>

## FLogSuppressionImplementation::SetupSuppress

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 402 · function

```
void FLogSuppressionImplementation::SetupSuppress(FLogCategoryBase * Destination,FName NameFName)
```

AST · строки 402–429

```
405 Объявляет — uint8* Boot = BootAssociations.Find(NameFName);
406 Если (Boot)
408   Записывает в Destination->DefaultVerbosity значение *Boot
409   Вызывает Destination->ResetFromDefault()
411 Иначе
414   Объявляет — static FName NAME_BootGlobal("BootGlobal");
415   Записывает в Boot значение BootAssociations.Find(NAME_BootGlobal)
416   Если (Boot)
418     Записывает в Destination->DefaultVerbosity значение FMath::Min<uint8>(*Boot, Destination->GetCompileTimeVerbosity())
419     Вызывает Destination->ResetFromDefault()
423 Вызывает checkSlow(!(Destination->Verbosity & ELogVerbosity::BreakOnLog))
424 Если (Destination->Verbosity)
427   Вызывает ToggleAssociations.Add(NameFName, Destination->Verbosity)
```

<a id="sym-1196710"></a>

## FLogSuppressionImplementation::AssociateSuppress

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 431 · function

```
void FLogSuppressionImplementation::AssociateSuppress(FLogCategoryBase * Destination)
```

AST · строки 431–442

```
433 Вызывает check(Destination)
434 Если (bInitialized)
436   Вызывает AssociateSuppressImpl(Destination)
438 Иначе
440   Вызывает PendingAssociations.Add(Destination)
```

<a id="sym-1196711"></a>

## FLogSuppressionImplementation::AssociateSuppressImpl

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 444 · function

```
void FLogSuppressionImplementation::AssociateSuppressImpl(FLogCategoryBase * Destination)
```

AST · строки 444–475

```
446 Объявляет — FName NameFName(Destination->CategoryName);
447 Объявляет — bool bFoundExisting = false;
448 Цикл — for (TMultiMap<FName, FLogCategoryBase*>::TKeyIterator It(ReverseAssociations, NameFName); It; ++It)
450   Если (It.Value() == Destination)
452     Если (!IsReloadActive())
454       Вызывает UE_LOGF(LogHAL, Fatal,"Log suppression category %ls was somehow declared twice with the same data.", *NameFName.ToString())
458   Если (It.Value()->CompileTimeVerbosity != Destination->CompileTimeVerbosity)
460     Вызывает UE_LOGF(LogHAL, Fatal,"Log suppression category %ls is defined multiple times with different compile time verbosity.", *NameFName.ToString())
463   Вызывает checkSlow(!(It.Value()->Verbosity & ELogVerbosity::BreakOnLog))
464   Записывает в Destination->Verbosity значение It.Value()->Verbosity
465   Записывает в Destination->DebugBreakOnLog значение It.Value()->DebugBreakOnLog
466   Записывает в Destination->DefaultVerbosity значение It.Value()->DefaultVerbosity
467   Записывает в bFoundExisting значение true
469 Вызывает ReverseAssociations.Add(NameFName, Destination)
470 Если (bFoundExisting)
472   Завершает вызов без значения
474 Вызывает SetupSuppress(Destination, NameFName)
```

<a id="sym-1196712"></a>

## FLogSuppressionImplementation::DisassociateSuppress

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 477 · function

```
void FLogSuppressionImplementation::DisassociateSuppress(FLogCategoryBase * Destination)
```

AST · строки 477–488

```
479 Объявляет — int32 PendingIndex = PendingAssociations.FindLast(Destination);
480 Если (PendingIndex != INDEX_NONE)
482   Вызывает PendingAssociations.RemoveAt(PendingIndex)
484 Иначе
486   Вызывает verify(ReverseAssociations.Remove(Destination->GetCategoryName(), Destination) == 1)
```

<a id="sym-1196713"></a>

## FLogSuppressionImplementation::OnConfigSectionsChanged

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 490 · function

```
void FLogSuppressionImplementation::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 490–496

```
492 Если (IniFilename == GEngineIni && SectionNames.Contains(TEXT("Core.Log")))
494   Вызывает ProcessConfigAndCommandLine()
```

<a id="sym-1196714"></a>

## FLogSuppressionImplementation::ProcessConfigAndCommandLine

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 498 · function

```
void FLogSuppressionImplementation::ProcessConfigAndCommandLine()
```

AST · строки 498–586

```
500 Вызывает ReverseAssociations.Reserve(PendingAssociations.Num())
501 Перебор — for (FLogCategoryBase* Category : PendingAssociations)
503   Вызывает AssociateSuppressImpl(Category)
505 Вызывает PendingAssociations.Empty()
508 Объявляет — const FConfigSection* RefTypes = GConfig->GetSection(TEXT("Core.Log"), false, GEngineIni);
509 Если (RefTypes != NULL)
511   Цикл — for( FConfigSectionMap::TConstIterator It(*RefTypes); It; ++It )
513     Вызывает ProcessCmdString(It.Key().ToString() + TEXT(" ") + It.Value().GetValue(), true)
516 Ветка препроцессора — #if !UE_BUILD_SHIPPING
518   Объявляет — FString CmdLine(FCommandLine::Get());
519   Объявляет — FString LogCmds("-LogCmds=");
520   Объявляет — int32 IndexOfEnv = CmdLine.Find(TEXT("-EnvAfterHere"));
521   Если (IndexOfEnv != INDEX_NONE)
524     Объявляет — FString CmdLineEnv = CmdLine.Mid(IndexOfEnv);
525     Цикл с условием — while (1)
527       Объявляет — FString Cmds;
528       Если (!FParse::Value(*CmdLineEnv, *LogCmds, Cmds, false))
530         Выходит из ближайшего цикла или switch — break;
532       Вызывает ProcessCmdString(Cmds, true)
534       Объявляет — int32 Index = CmdLineEnv.Find(*LogCmds);
535       Вызывает ensure(Index >= 0)
536       Если (Index == INDEX_NONE)
538         Выходит из ближайшего цикла или switch — break;
540       Вызывает CmdLineEnv.MidInline(Index + LogCmds.Len(), MAX_int32, EAllowShrinking::No)
543     Вызывает CmdLine.MidInline(0, IndexOfEnv, EAllowShrinking::No)
545   Цикл с условием — while (1)
547     Объявляет — FString Cmds;
548     Если (!FParse::Value(*CmdLine, *LogCmds, Cmds, false))
550       Выходит из ближайшего цикла или switch — break;
552     Вызывает ProcessCmdString(Cmds, true)
554     Объявляет — int32 Index = CmdLine.Find(*LogCmds);
555     Вызывает ensure(Index >= 0)
556     Если (Index == INDEX_NONE)
558       Выходит из ближайшего цикла или switch — break;
560     Вызывает CmdLine.MidInline(Index + LogCmds.Len(), MAX_int32, EAllowShrinking::No)
565 Цикл — for (TMultiMap<FName, FLogCategoryBase*>::TIterator It(ReverseAssociations); It; ++It)
567   Вызывает SetupSuppress(It.Value(), It.Key())
570 Если (!bInitialized)
572   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddLambda([this](const FString& IniFilename, const TSet<FString>& SectionNames) { if (auto* LogSuppressionImplementation = static_cast<FLogSuppressionImplementation*>(FLogSuppressionInterface::TryGet())) { LogSuppressionImplementation->OnConfigSectionsChanged(IniFilename, SectionNames); } else { FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this); } })
585 Записывает в bInitialized значение true
```

<a id="sym-1196715"></a>

## FLogSuppressionImplementation::ProcessConfigAndCommandLine::__anon667bc05f0302

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 573 · function

```
FLogSuppressionImplementation::ProcessConfigAndCommandLine::__anon667bc05f0302(const FString& IniFilename, const TSet<FString>& SectionNames)
```

Лямбда AST · строки 573–582

```
572 Захват лямбды — [this]
574 Если (auto* LogSuppressionImplementation = static_cast<FLogSuppressionImplementation*>(FLogSuppressionInterface::TryGet()))
576   Вызывает LogSuppressionImplementation->OnConfigSectionsChanged(IniFilename, SectionNames)
578 Иначе
580   Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
```

<a id="sym-1196716"></a>

## FLogSuppressionImplementation::Exec_Runtime

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 589 · function

```
bool FLogSuppressionImplementation::Exec_Runtime(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 589–680

```
591 Если (FParse::Command(&Cmd,TEXT("LOG")))
593   Если (FParse::Command(&Cmd,TEXT("LIST")))
595     Объявляет — TArray<FLogCategoryPtrs> Found;
597     Объявляет — FString Cat(FParse::Token(Cmd, 0));
598     Перебор — for (TPair<FName, FLogCategoryBase*> It : ReverseAssociations)
600       Объявляет — FLogCategoryBase* Verb = It.Value;
601       Объявляет — FString Name = It.Key.ToString();
602       Если (!Cat.Len() || Name.Contains(Cat) )
604         Вызывает Found.Add(FLogCategoryPtrs(Name, ELogVerbosity::Type(Verb->Verbosity), Verb->DebugBreakOnLog))
608     Вызывает Found.Sort()
610     Цикл — for (TArray<FLogCategoryPtrs>::TConstIterator It = Found.CreateConstIterator(); It; ++It)
612       Вызывает Ar.Logf(TEXT("%-40s  %-12s  %s"), *It->Name, ToString(It->Verbosity), It->Postfix ? TEXT(" - DebugBreak") : TEXT(""))
615     Возвращает true
617   Иначе
617     Если (Cmd[0] != '.')
619       Объявляет — FString Rest(Cmd);
620       Вызывает Rest.TrimStartInline()
621       Если (Rest.Len())
623         Если (ProcessLogOnly(Rest, Ar))
625           Возвращает true
628         Объявляет — TMap<FName, uint8> OldValues;
629         Вызывает OldValues.Reserve(ReverseAssociations.Num())
630         Перебор — for (TPair<FName, FLogCategoryBase*> Pair : ReverseAssociations)
632           Объявляет — FLogCategoryBase* Verb = Pair.Value;
633           Объявляет — FName Name = Pair.Key;
634           Вызывает OldValues.Add(Name, Verb->Verbosity)
636         Вызывает ProcessCmdString(Rest)
637         Перебор — for (TPair<FName, FLogCategoryBase*> Pair : ReverseAssociations)
639           Объявляет — FLogCategoryBase* Verb = Pair.Value;
640           Объявляет — FName Name = Pair.Key;
641           Объявляет — uint8 OldValue = OldValues.FindRef(Name);
642           Если (Verb->Verbosity != OldValue)
644             Вызывает Ar.Logf(TEXT("%-40s  %-12s  %s"), *Name.ToString(), ToString(ELogVerbosity::Type(Verb->Verbosity)), Verb->DebugBreakOnLog ? TEXT(" - DebugBreak") : TEXT(""))
648       Иначе
650         Вызывает Ar.Logf( TEXT("------- Log conventions") )
651         Вызывает Ar.Logf( TEXT("[cat]   = a category for the command to operate on, or 'global' for all categories.") )
652         Вызывает Ar.Logf( TEXT("[level] = verbosity level, one of: none, error, warning, display, log, verbose, all, default") )
653         Вызывает Ar.Logf( TEXT("At boot time, compiled in default is overridden by ini files setting, which is overridden by command line") )
654         Вызывает Ar.Logf( TEXT("------- Log console command usage") )
655         Вызывает Ar.Logf( TEXT("Log list            - list all log categories") )
656         Вызывает Ar.Logf( TEXT("Log list [string]   - list all log categories containing a substring") )
657         Вызывает Ar.Logf( TEXT("Log reset           - reset all log categories to their boot-time default") )
658         Вызывает Ar.Logf( TEXT("Log [cat]           - toggle the display of the category [cat]") )
659         Вызывает Ar.Logf( TEXT("Log [cat] off       - disable display of the category [cat]") )
660         Вызывает Ar.Logf( TEXT("Log [cat] on        - resume display of the category [cat]") )
661         Вызывает Ar.Logf( TEXT("Log [cat] only      - enables [cat] and disables all other categories"))
662         Вызывает Ar.Logf( TEXT("Log [cat] [level]   - set the verbosity level of the category [cat]") )
663         Вызывает Ar.Logf( TEXT("Log [cat] break     - toggle the debug break on display of the category [cat]") )
664         Вызывает Ar.Logf( TEXT("------- Log command line") )
665         Вызывает Ar.Logf( TEXT("-LogCmds=\"[arguments],[arguments]...\"           - applies a list of console commands at boot time") )
666         Вызывает Ar.Logf( TEXT("-LogCmds=\"foo verbose, bar off\"         - turns on the foo category and turns off the bar category") )
667         Вызывает Ar.Logf( TEXT("------- Environment variables") )
668         Вызывает Ar.Logf( TEXT("Any command line option can be set via the environment variable UE-CmdLineArgs") )
669         Вызывает Ar.Logf( TEXT("set UE-CmdLineArgs=\"-LogCmds=foo verbose breakon, bar off\"") )
670         Вызывает Ar.Logf( TEXT("------- Config file") )
671         Вызывает Ar.Logf( TEXT("[Core.Log]") )
672         Вызывает Ar.Logf( TEXT("global=[default verbosity for things not listed later]") )
673         Вызывает Ar.Logf( TEXT("[cat]=[level]") )
674         Вызывает Ar.Logf( TEXT("foo=verbose break") )
676       Возвращает true
679 Возвращает false
```

<a id="sym-1196717"></a>

## FLogSuppressionInterface::Get

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 683 · function

```
FLogSuppressionInterface & FLogSuppressionInterface::Get()
```

Границы Ctags · строки 683–686

```
685 Возвращает TLazySingleton<FLogSuppressionImplementation>::Get()
```

<a id="sym-1196718"></a>

## FLogSuppressionInterface::TryGet

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 688 · function

```
FLogSuppressionInterface * FLogSuppressionInterface::TryGet()
```

AST · строки 688–691

```
690 Возвращает TLazySingleton<FLogSuppressionImplementation>::TryGet()
```

<a id="sym-1196719"></a>

## FLogSuppressionInterface::TearDown

Source/Runtime/Core/Private/Logging/LogSuppressionInterface.cpp, строка 693 · function

```
void FLogSuppressionInterface::TearDown()
```

AST · строки 693–696

```
695 Вызывает TLazySingleton<FLogSuppressionImplementation>::TearDown()
```

<a id="sym-1196720"></a>

## UE_TRACE_EVENT_FIELD

Source/Runtime/Core/Private/Logging/LogTrace.cpp, строка 18 · function

```
UE_TRACE_EVENT_FIELD(const void *,CategoryPointer)
```

Границы Ctags · строки 18–45

```
40 Объявляет — uint16 NameLen = uint16(FCString::Strlen(Name));
41 Операция — UE_TRACE_LOG(Logging, LogCategory, LogChannel, NameLen * sizeof(ANSICHAR)) << LogCategory.CategoryPointer(Category) << LogCategory.DefaultVerbosity(DefaultVerbosity) << LogCategory.Name(Name, NameLen)
```

<a id="sym-1196721"></a>

## FLogTrace::OutputLogMessageSpec

Source/Runtime/Core/Private/Logging/LogTrace.cpp, строка 47 · function

```
void FLogTrace::OutputLogMessageSpec(const void * LogPoint,const FLogCategoryBase * Category,ELogVerbosity::Type Verbosity,const ANSICHAR * File,int32 Line,const TCHAR * Format)
```

AST · строки 47–59

```
49 Объявляет — uint16 FileNameLen = uint16(strlen(File));
50 Объявляет — uint16 FormatStringLen = uint16(FCString::Strlen(Format));
51 Объявляет — uint32 DataSize = (FileNameLen * sizeof(ANSICHAR)) + (FormatStringLen * sizeof(TCHAR));
52 Операция — UE_TRACE_LOG(Logging, LogMessageSpec, LogChannel, DataSize) << LogMessageSpec.LogPoint(LogPoint) << LogMessageSpec.CategoryPointer(Category) << LogMessageSpec.Line(Line) << LogMessageSpec.Verbosity(Verbosity) << LogMessageSpec.FileName(File, FileNameLen) << LogMessageSpec.FormatString(Format, FormatStringLen)
```

<a id="sym-1196722"></a>

## FLogTrace::OutputLogMessageInternal

Source/Runtime/Core/Private/Logging/LogTrace.cpp, строка 61 · function

```
void FLogTrace::OutputLogMessageInternal(const void * LogPoint,int32 EncodedFormatArgsSize,const uint8 * EncodedFormatArgs)
```

AST · строки 61–67

```
63 Операция — UE_TRACE_LOG(Logging, LogMessage, LogChannel) << LogMessage.LogPoint(LogPoint) << LogMessage.Cycle(FPlatformTime::Cycles64()) << LogMessage.FormatArgs(EncodedFormatArgs, EncodedFormatArgsSize)
```

<a id="sym-1196723"></a>

## GetLogTraceStaticBufferGuard

Source/Runtime/Core/Private/Logging/LogTrace.cpp, строка 70 · function

```
FCriticalSection * GetLogTraceStaticBufferGuard()
```

AST · строки 70–74

```
72 Объявляет — static FCriticalSection CS;
73 Возвращает &CS
```

<a id="sym-1196724"></a>

## FLogTrace::OutputLogMessageSimple

Source/Runtime/Core/Private/Logging/LogTrace.cpp, строка 78 · function

```
void FLogTrace::OutputLogMessageSimple(const void * LogPoint,const TCHAR * Fmt,...)
```

AST · строки 78–83

```
80 Объявляет — FScopeLock MsgLock(GetLogTraceStaticBufferGuard());
81 Вызывает GET_TYPED_VARARGS(TCHAR, LogTraceStaticBuffer, UE_ARRAY_COUNT(LogTraceStaticBuffer), UE_ARRAY_COUNT(LogTraceStaticBuffer) - 1, Fmt, Fmt)
82 Вызывает FLogTrace::OutputLogMessage(LogPoint, LogTraceStaticBuffer)
```

<a id="sym-1196725"></a>

## ToString

Source/Runtime/Core/Private/Logging/LogVerbosity.cpp, строка 6 · function

```
const TCHAR * ToString(ELogVerbosity::Type Verbosity)
```

AST · строки 6–28

```
8 Выбор ветви — switch (Verbosity & ELogVerbosity::VerbosityMask)
10   Ветка ELogVerbosity::NoLogging
11     Возвращает TEXT("NoLogging")
12   Ветка ELogVerbosity::Fatal
13     Возвращает TEXT("Fatal")
14   Ветка ELogVerbosity::Error
15     Возвращает TEXT("Error")
16   Ветка ELogVerbosity::Warning
17     Возвращает TEXT("Warning")
18   Ветка ELogVerbosity::Display
19     Возвращает TEXT("Display")
20   Ветка ELogVerbosity::Log
21     Возвращает TEXT("Log")
22   Ветка ELogVerbosity::Verbose
23     Возвращает TEXT("Verbose")
24   Ветка ELogVerbosity::VeryVerbose
25     Возвращает TEXT("VeryVerbose")
27 Возвращает TEXT("UnknownVerbosity")
```

<a id="sym-1196726"></a>

## ParseLogVerbosityFromString

Source/Runtime/Core/Private/Logging/LogVerbosity.cpp, строка 30 · function

```
ELogVerbosity::Type ParseLogVerbosityFromString(const FString & VerbosityString)
```

Границы Ctags · строки 30–69

```
32 Если (VerbosityString == TEXT("NoLogging"))
34   Возвращает ELogVerbosity::NoLogging
36 Иначе
36   Если (VerbosityString == TEXT("Fatal"))
38     Возвращает ELogVerbosity::Fatal
40   Иначе
40     Если (VerbosityString == TEXT("Error"))
42       Возвращает ELogVerbosity::Error
44     Иначе
44       Если (VerbosityString == TEXT("Warning"))
46         Возвращает ELogVerbosity::Warning
48       Иначе
48         Если (VerbosityString == TEXT("Display"))
50           Возвращает ELogVerbosity::Display
52         Иначе
52           Если (VerbosityString == TEXT("Log"))
54             Возвращает ELogVerbosity::Log
56           Иначе
56             Если (VerbosityString == TEXT("Verbose"))
58               Возвращает ELogVerbosity::Verbose
60             Иначе
60               Если (VerbosityString == TEXT("VeryVerbose"))
62                 Возвращает ELogVerbosity::VeryVerbose
64               Иначе
67                 Возвращает ELogVerbosity::Log
```

<a id="sym-1196727"></a>

## LLM_DEFINE_TAG

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 17 · prototype

```
LLM_DEFINE_TAG(EngineMisc_MessageLog)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1196728"></a>

## UE::MessageLog::Private::GetOverrideStack

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 31 · function

```
FOverrideStackMap & UE::MessageLog::Private::GetOverrideStack()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FOverrideStackMap OverrideStack;
34 Возвращает OverrideStack
```

<a id="sym-1196729"></a>

## UE::MessageLog::Private::GetOverride

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 38 · function

```
const FMessageLogScopedOverride * UE::MessageLog::Private::GetOverride(const FName LogName)
```

AST · строки 38–46

```
40 Если (TArray<const FMessageLogScopedOverride*>* NamedOverrideStack = GetOverrideStack().Find(LogName); NamedOverrideStack && NamedOverrideStack->Num() > 0)
43   Возвращает NamedOverrideStack->Top()
45 Возвращает nullptr
```

<a id="sym-1196730"></a>

## FBasicMessageLog::FBasicMessageLog

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 52 · function

```
FBasicMessageLog::FBasicMessageLog(const FName & InLogName)
```

AST · строки 52–55

```
53 Инициализирует — : LogName( InLogName )
54 Пустое тело функции.
```

<a id="sym-1196731"></a>

## FBasicMessageLog::AddMessage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 58 · function

```
void FBasicMessageLog::AddMessage(const TSharedRef<FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog)
```

Передаёт управление AddMessageInternal с аргументами NewMessage, bMirrorToOutputLog. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает AddMessageInternal(NewMessage, bMirrorToOutputLog)
```

<a id="sym-1196732"></a>

## FBasicMessageLog::AddMessages

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 63 · function

```
void FBasicMessageLog::AddMessages(const TArray<TSharedRef<FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog)
```

AST · строки 63–69

```
65 Цикл — for(TArray< TSharedRef<FTokenizedMessage> >::TConstIterator It = NewMessages.CreateConstIterator(); It; It++)
67   Вызывает AddMessageInternal(*It, bMirrorToOutputLog)
```

<a id="sym-1196733"></a>

## FBasicMessageLog::NewPage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 71 · function

```
void FBasicMessageLog::NewPage(const FText & Title)
```

AST · строки 71–76

```
73 Объявляет — FFormatNamedArguments Arguments;
74 Вызывает Arguments.Add(TEXT("PageTitle"), Title)
75 Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, ELogVerbosity::Log, TEXT("%s"), *FText::Format(LOCTEXT("BasicMessageLog_NewPage", "New Page: {PageTitle}"), Arguments).ToString())
```

<a id="sym-1196734"></a>

## FBasicMessageLog::SetCurrentPage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 78 · function

```
void FBasicMessageLog::SetCurrentPage(const FText & Title)
```

AST · строки 78–83

```
80 Объявляет — FFormatNamedArguments Arguments;
81 Вызывает Arguments.Add(TEXT("PageTitle"), Title)
82 Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, ELogVerbosity::Log, TEXT("%s"), *FText::Format(LOCTEXT("BasicMessageLog_SetCurrentPageTitle", "Set Current Page: {PageTitle}"), Arguments).ToString())
```

<a id="sym-1196735"></a>

## FBasicMessageLog::SetCurrentPage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 85 · function

```
void FBasicMessageLog::SetCurrentPage(const uint32 PageIndex)
```

AST · строки 85–90

```
87 Объявляет — FFormatNamedArguments Arguments;
88 Вызывает Arguments.Add(TEXT("PageIndex"), PageIndex)
89 Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, ELogVerbosity::Log, TEXT("%s"), *FText::Format(LOCTEXT("BasicMessageLog_SetCurrentPageIndex", "Set Current Page: {PageIndex}"), Arguments).ToString())
```

<a id="sym-1196736"></a>

## FBasicMessageLog::NotifyIfAnyMessages

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 92 · function

```
void FBasicMessageLog::NotifyIfAnyMessages(const FText & Message,EMessageSeverity::Type SeverityFilter,bool bForce)
```

AST · строки 92–97

```
94 Объявляет — FFormatNamedArguments Arguments;
95 Вызывает Arguments.Add(TEXT("Message"), Message)
96 Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, ELogVerbosity::Log, TEXT("%s"), *FText::Format(LOCTEXT("BasicMessageLog_Notify", "Notify: {Message}"), Arguments).ToString())
```

<a id="sym-1196737"></a>

## FBasicMessageLog::Open

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 99 · function

```
void FBasicMessageLog::Open()
```

AST · строки 99–102

```
101 Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, ELogVerbosity::Log, TEXT("%s"), *LOCTEXT("BasicMessageLog_Open", "Open Log").ToString())
```

<a id="sym-1196738"></a>

## FBasicMessageLog::NumMessages

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 104 · function

```
int32 FBasicMessageLog::NumMessages(EMessageSeverity::Type SeverityFilter)
```

AST · строки 104–107

```
106 Возвращает 0
```

<a id="sym-1196739"></a>

## FBasicMessageLog::AddMessageInternal

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 111 · function

```
void FBasicMessageLog::AddMessageInternal(const TSharedRef<FTokenizedMessage> & Message,bool bMirrorToOutputLog)
```

AST · строки 111–123

```
113 Если (bMirrorToOutputLog)
115   Объявляет — const TCHAR* const LogColor = FMessageLog::GetLogColor(Message->GetSeverity());
116   Если (LogColor)
118     Вызывает SET_WARN_COLOR(LogColor)
120   Вызывает FMsg::Logf(__FILE__, __LINE__, LogName, FMessageLog::GetLogVerbosity(Message->GetSeverity()), TEXT("%s"), *Message->ToText().ToString())
121   Вызывает CLEAR_WARN_COLOR()
```

<a id="sym-1196740"></a>

## FMessageLog::FMessageLog

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 130 · function

```
FMessageLog::FMessageLog(const FName & InLogName)
```

AST · строки 130–144

```
131 Инициализирует — : LogName(InLogName) , bSuppressLoggingToOutputLog(false)
134 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
136 Если (GetLog.IsBound())
138   Записывает в MessageLog значение GetLog.Execute(InLogName)
140 Иначе
142   Записывает в MessageLog значение MakeShareable( new FBasicMessageLog(InLogName) )
```

<a id="sym-1196741"></a>

## FMessageLog::~FMessageLog

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 146 · function

```
FMessageLog::~FMessageLog()
```

AST · строки 146–151

```
148 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
150 Вызывает Flush()
```

<a id="sym-1196742"></a>

## FMessageLog::AddMessage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 153 · function

```
const TSharedRef<FTokenizedMessage> & FMessageLog::AddMessage(const TSharedRef<FTokenizedMessage> & InMessage)
```

Границы Ctags · строки 153–160

```
155 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
157 Вызывает Messages.Add(InMessage)
159 Возвращает InMessage
```

<a id="sym-1196743"></a>

## FMessageLog::AddMessages

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 162 · function

```
void FMessageLog::AddMessages(const TArray<TSharedRef<FTokenizedMessage>> & InMessages)
```

AST · строки 162–167

```
164 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
166 Вызывает Messages.Append(InMessages)
```

<a id="sym-1196744"></a>

## FMessageLog::Message

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 169 · function

```
TSharedRef<FTokenizedMessage> FMessageLog::Message(EMessageSeverity::Type InSeverity,const FText & InMessage)
```

AST · строки 169–176

```
171 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
173 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity, InMessage);
174 Вызывает Messages.Add(Message)
175 Возвращает Message
```

<a id="sym-1196745"></a>

## FMessageLog::Error

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 178 · function

```
TSharedRef<FTokenizedMessage> FMessageLog::Error(const FText & InMessage)
```

AST · строки 178–185

```
180 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
182 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Error, InMessage);
183 Вызывает Messages.Add(Message)
184 Возвращает Message
```

<a id="sym-1196746"></a>

## FMessageLog::PerformanceWarning

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 187 · function

```
TSharedRef<FTokenizedMessage> FMessageLog::PerformanceWarning(const FText & InMessage)
```

AST · строки 187–194

```
189 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
191 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::PerformanceWarning, InMessage);
192 Вызывает Messages.Add(Message)
193 Возвращает Message
```

<a id="sym-1196747"></a>

## FMessageLog::Warning

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 196 · function

```
TSharedRef<FTokenizedMessage> FMessageLog::Warning(const FText & InMessage)
```

AST · строки 196–203

```
198 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
200 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Warning, InMessage);
201 Вызывает Messages.Add(Message)
202 Возвращает Message
```

<a id="sym-1196748"></a>

## FMessageLog::Info

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 205 · function

```
TSharedRef<FTokenizedMessage> FMessageLog::Info(const FText & InMessage)
```

AST · строки 205–212

```
207 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
209 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(EMessageSeverity::Info, InMessage);
210 Вызывает Messages.Add(Message)
211 Возвращает Message
```

<a id="sym-1196749"></a>

## FMessageLog::NumMessages

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 214 · function

```
int32 FMessageLog::NumMessages(EMessageSeverity::Type InSeverityFilter)
```

AST · строки 214–220

```
216 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
218 Вызывает Flush()
219 Возвращает MessageLog->NumMessages(InSeverityFilter)
```

<a id="sym-1196750"></a>

## FMessageLog::Open

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 222 · function

```
void FMessageLog::Open(EMessageSeverity::Type InSeverityFilter,bool bOpenEvenIfEmpty)
```

AST · строки 222–235

```
224 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
226 Вызывает Flush()
227 Если (bOpenEvenIfEmpty)
229   Вызывает MessageLog->Open()
231 Иначе
231   Если (MessageLog->NumMessages(InSeverityFilter) > 0)
233     Вызывает MessageLog->Open()
```

<a id="sym-1196751"></a>

## FMessageLog::Notify

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 237 · function

```
void FMessageLog::Notify(const FText & InMessage,EMessageSeverity::Type InSeverityFilter,bool bForce)
```

AST · строки 237–243

```
239 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
241 Вызывает Flush()
242 Вызывает MessageLog->NotifyIfAnyMessages(InMessage, InSeverityFilter, bForce)
```

<a id="sym-1196752"></a>

## FMessageLog::NewPage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 245 · function

```
void FMessageLog::NewPage(const FText & InLabel)
```

AST · строки 245–251

```
247 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
249 Вызывает Flush()
250 Вызывает MessageLog->NewPage(InLabel)
```

<a id="sym-1196753"></a>

## FMessageLog::SetCurrentPage

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 253 · function

```
void FMessageLog::SetCurrentPage(const FText & InLabel)
```

AST · строки 253–259

```
255 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
257 Вызывает Flush()
258 Вызывает MessageLog->SetCurrentPage(InLabel)
```

<a id="sym-1196754"></a>

## FMessageLog::SuppressLoggingToOutputLog

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 261 · function

```
FMessageLog & FMessageLog::SuppressLoggingToOutputLog(bool bShouldSuppress)
```

Границы Ctags · строки 261–265

```
263 Записывает в bSuppressLoggingToOutputLog значение bShouldSuppress
264 Возвращает *this
```

<a id="sym-1196755"></a>

## FMessageLog::Flush

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 267 · function

```
void FMessageLog::Flush()
```

AST · строки 267–326

```
269 Если (Messages.Num() > 0)
271   Объявляет — bool bMirrorToOutputLog = !bSuppressLoggingToOutputLog;
275   Если (const FMessageLogScopedOverride* LogOverride = IsInGameThread() ? UE::MessageLog::Private::GetOverride(LogName) : nullptr)
277     Записывает в bMirrorToOutputLog значение !LogOverride->bSuppressLoggingToOutputLog.Get(bSuppressLoggingToOutputLog)
279     Если (LogOverride->MessageSeverityRemapping.Num() > 0)
281       Объявляет — auto ResolveMessageSeverity = [LogOverride](const EMessageSeverity::Type BaseSeverity) -> EMessageSeverity::Type { EMessageSeverity::Type ResolvedSeverity = BaseSeverity; { TArray<EMessageSeverity::Type, TInlineAllocator<4>> CycleDetector; EMessageSeverity::Type DemotedSeverity = BaseSeverity; for (;;) { CycleDetector.Add(ResolvedSeverity); if (const EMessageSeverity::Type* MessageSeverityOverride = LogOverride->MessageSeverityRemapping.Find(ResolvedSeverity)) { if (CycleDetector.Contains(*MessageSeverityOverride)) { // Remapping cycle! // Since we can't tell whether the intent was to promote or demote this severity, // we pessimistically assume the intent was to demote and use the most demoted value ResolvedSeverity = DemotedSeverity; break; } ResolvedSeverity = *MessageSeverityOverride; DemotedSeverity = FMath::Max(DemotedSeverity, ResolvedSeverity); // Bigger numbers are lower severity continue; } break; } } return ResolvedSeverity; };
310       Перебор — for (TSharedRef<FTokenizedMessage>& Message : Messages)
312         Объявляет — const EMessageSeverity::Type ResolvedSeverity = ResolveMessageSeverity(Message->GetSeverity());
313         Если (ResolvedSeverity != Message->GetSeverity())
316           Записывает в Message значение Message->Clone()
317           Вызывает Message->SetSeverity(ResolvedSeverity)
323   Вызывает MessageLog->AddMessages(Messages, bMirrorToOutputLog)
324   Вызывает Messages.Empty()
```

<a id="sym-1196756"></a>

## FMessageLog::Flush::__anon432456880102

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 282 · function

```
EMessageSeverity::Type FMessageLog::Flush::__anon432456880102(const EMessageSeverity::Type BaseSeverity)
```

Лямбда AST · строки 282–308

```
281 Захват лямбды — [LogOverride]
283 Объявляет — EMessageSeverity::Type ResolvedSeverity = BaseSeverity;
285 Объявляет — TArray<EMessageSeverity::Type, TInlineAllocator<4>> CycleDetector;
286 Объявляет — EMessageSeverity::Type DemotedSeverity = BaseSeverity;
287 Цикл — for (;;)
289   Вызывает CycleDetector.Add(ResolvedSeverity)
290   Если (const EMessageSeverity::Type* MessageSeverityOverride = LogOverride->MessageSeverityRemapping.Find(ResolvedSeverity))
292     Если (CycleDetector.Contains(*MessageSeverityOverride))
297       Записывает в ResolvedSeverity значение DemotedSeverity
298       Выходит из ближайшего цикла или switch — break;
300     Записывает в ResolvedSeverity значение *MessageSeverityOverride
301     Записывает в DemotedSeverity значение FMath::Max(DemotedSeverity, ResolvedSeverity)
302     Переходит к следующей итерации — continue;
304   Выходит из ближайшего цикла или switch — break;
307 Возвращает ResolvedSeverity
```

<a id="sym-1196757"></a>

## FMessageLog::GetLogVerbosity

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 328 · function

```
ELogVerbosity::Type FMessageLog::GetLogVerbosity(EMessageSeverity::Type InSeverity)
```

AST · строки 328–342

```
330 Выбор ветви — switch(InSeverity)
332   Ветка EMessageSeverity::Error
333     Возвращает ELogVerbosity::Error
334   Ветка EMessageSeverity::PerformanceWarning
335   Ветка EMessageSeverity::Warning
336     Возвращает ELogVerbosity::Warning
337   Ветка EMessageSeverity::Info
338     Возвращает UE::MessageLog::Private::LogInfoMessagesAtDisplayVerbosity ? ELogVerbosity::Display : ELogVerbosity::Log
339   Ветка default
340     Возвращает ELogVerbosity::Log
```

<a id="sym-1196758"></a>

## FMessageLog::GetLogColor

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 344 · function

```
const TCHAR * const FMessageLog::GetLogColor(EMessageSeverity::Type InSeverity)
```

AST · строки 344–361

```
346 Ветка препроцессора — #if !PLATFORM_SUPPORTS_COLORIZED_OUTPUT_DEVICE
347   Возвращает NULL
348   Ветка препроцессора — #else
349     Выбор ветви — switch(InSeverity)
351       Ветка EMessageSeverity::Error
352         Возвращает OutputDeviceColor::COLOR_RED
353       Ветка EMessageSeverity::PerformanceWarning
354       Ветка EMessageSeverity::Warning
355         Возвращает OutputDeviceColor::COLOR_YELLOW
356       Ветка EMessageSeverity::Info
357       Ветка default
358         Возвращает nullptr
```

<a id="sym-1196759"></a>

## FMessageLogScopedOverride::FMessageLogScopedOverride

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 364 · function

```
FMessageLogScopedOverride::FMessageLogScopedOverride(const FName InLogName)
```

AST · строки 364–379

```
365 Инициализирует — : LogName(InLogName)
367 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
369 Вызывает checkf(IsInGameThread(), TEXT("FMessageLogScopedOverride should only be pushed from the game-thread!"))
370 Объявляет — TArray<const FMessageLogScopedOverride*>& NamedOverrideStack = UE::MessageLog::Private::GetOverrideStack().FindOrAdd(LogName);
371 Если (NamedOverrideStack.Num() > 0)
374   Объявляет — const FMessageLogScopedOverride* CurrentOverride = NamedOverrideStack.Top();
375   Записывает в bSuppressLoggingToOutputLog значение CurrentOverride->bSuppressLoggingToOutputLog
376   Записывает в MessageSeverityRemapping значение CurrentOverride->MessageSeverityRemapping
378 Вызывает NamedOverrideStack.Push(this)
```

<a id="sym-1196760"></a>

## FMessageLogScopedOverride::~FMessageLogScopedOverride

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 381 · function

```
FMessageLogScopedOverride::~FMessageLogScopedOverride()
```

AST · строки 381–395

```
383 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
385 Вызывает checkf(IsInGameThread(), TEXT("FMessageLogScopedOverride should only be popped from the game-thread!"))
386 Если (TArray<const FMessageLogScopedOverride*>* NamedOverrideStack = UE::MessageLog::Private::GetOverrideStack().Find(LogName))
388   Объявляет — const FMessageLogScopedOverride* This = NamedOverrideStack->Pop();
389   Вызывает checkf(this == This, TEXT("FMessageLogScopedOverride popped an unexpected override off the stack! Out of order destruction of FMessageLogScopedOverride!"))
391 Иначе
393   Вызывает checkf(false, TEXT("FMessageLogScopedOverride popped an unexpected log name off the stack! Out of order destruction of FMessageLogScopedOverride!"))
```

<a id="sym-1196761"></a>

## FMessageLogScopedOverride::SuppressLoggingToOutputLog

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 397 · function

```
FMessageLogScopedOverride & FMessageLogScopedOverride::SuppressLoggingToOutputLog(const bool bShouldSuppress)
```

Границы Ctags · строки 397–401

```
399 Записывает в bSuppressLoggingToOutputLog значение bShouldSuppress
400 Возвращает *this
```

<a id="sym-1196762"></a>

## FMessageLogScopedOverride::RemapMessageSeverity

Source/Runtime/Core/Private/Logging/MessageLog.cpp, строка 403 · function

```
FMessageLogScopedOverride & FMessageLogScopedOverride::RemapMessageSeverity(const EMessageSeverity::Type SrcSeverity,const EMessageSeverity::Type DestSeverity)
```

Границы Ctags · строки 403–409

```
405 Вызывает LLM_SCOPE_BYTAG(EngineMisc_MessageLog)
407 Вызывает MessageSeverityRemapping.Add(SrcSeverity, DestSeverity)
408 Возвращает *this
```

<a id="sym-1196763"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 44 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(FMsgLogf)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1196764"></a>

## StaticFailDebug

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 46 · prototype

```
void StaticFailDebug(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * Message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196765"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 47 · prototype

```
void StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const TCHAR * DescriptionFormat,va_list DescriptionArgs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1199.md#sym-1198313)

<a id="sym-1196766"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 48 · prototype

```
void StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const ANSICHAR * DescriptionFormat,va_list DescriptionArgs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1199.md#sym-1198313)

<a id="sym-1196767"></a>

## StaticFailDebugV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 49 · prototype

```
void StaticFailDebugV(const TCHAR * Error,const ANSICHAR * File,int32 Line,void * ProgramCounter,const UTF8CHAR * DescriptionFormat,va_list DescriptionArgs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1199.md#sym-1198313)

<a id="sym-1196768"></a>

## UE::Serialization::Private::AppendQuotedJsonString

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 54 · prototype

```
void UE::Serialization::Private::AppendQuotedJsonString(TStringBuilderBase<CharType> & Builder,FUtf8StringView Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202580)

<a id="sym-1196769"></a>

## UE::Logging::Private::FLogTemplateOp::GetSkipSize

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 84 · function

```
int32 UE::Logging::Private::FLogTemplateOp::GetSkipSize() const
```

AST · строки 84–87

```
86 Возвращает Code == OpIndex || Code == OpLocalized ? 0 : Value
```

<a id="sym-1196770"></a>

## UE::Logging::Private::FLogTemplateOp::Load

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 89 · prototype

```
FLogTemplateOp UE::Logging::Private::FLogTemplateOp::Load(const uint8 * & Data)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196775)

<a id="sym-1196771"></a>

## UE::Logging::Private::FLogTemplateOp::SaveSize

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 90 · function

```
uint32 UE::Logging::Private::FLogTemplateOp::SaveSize(const FLogTemplateOp & Op)
```

AST · строки 90–90

```
90 Возвращает MeasureVarUInt(Encode(Op))
```

<a id="sym-1196772"></a>

## UE::Logging::Private::FLogTemplateOp::Save

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 91 · prototype

```
void UE::Logging::Private::FLogTemplateOp::Save(const FLogTemplateOp & Op,uint8 * & Data)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196776)

<a id="sym-1196773"></a>

## UE::Logging::Private::FLogTemplateOp::Encode

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 92 · function

```
uint64 UE::Logging::Private::FLogTemplateOp::Encode(const FLogTemplateOp & Op)
```

AST · строки 92–92

```
92 Возвращает uint64(Op.Code) | (uint64(Op.Value) << ValueShift)
```

<a id="sym-1196774"></a>

## UE::Logging::Private::FLogTemplateOp::Decode

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 93 · function

```
FLogTemplateOp UE::Logging::Private::FLogTemplateOp::Decode(uint64 Value)
```

AST · строки 93–93

```
93 Возвращает {EOpCode(Value & ((1 << ValueShift) - 1)), int32(Value >> ValueShift)}
```

<a id="sym-1196775"></a>

## UE::Logging::Private::FLogTemplateOp::Load

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 99 · function

```
FLogTemplateOp UE::Logging::Private::FLogTemplateOp::Load(const uint8 * & Data)
```

AST с фрагментами · строки 99–104

```
101 Объявляет — uint32 ByteCount = 0;
102 Операция — ON_SCOPE_EXIT { Data += ByteCount; }
103 Возвращает Decode(ReadVarUInt(Data, ByteCount))
```

<a id="sym-1196776"></a>

## UE::Logging::Private::FLogTemplateOp::Save

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 106 · function

```
void UE::Logging::Private::FLogTemplateOp::Save(const FLogTemplateOp & Op,uint8 * & Data)
```

AST · строки 106–109

```
108 Обновляет Data операцией += с WriteVarUInt(Encode(Op), Data)
```

<a id="sym-1196777"></a>

## UE::Logging::Private::LogFieldValue

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 133 · function

```
void UE::Logging::Private::LogFieldValue(TStringBuilderBase<CharType> & Out,const FCbFieldView & Field)
```

AST · строки 133–269

```
135 Операция — using FConstants = TLogFieldValueConstants<CharType>;
136 Выбор ветви — switch (FCbValue Accessor = Field.GetValue(); Accessor.GetType())
138   Ветка ECbFieldType::Null
139     Вызывает Out.Append(FConstants::Null)
140     Выходит из ближайшего цикла или switch — break;
141   Ветка ECbFieldType::Object
142   Ветка ECbFieldType::UniformObject
144     Объявляет — FCbObjectView Object = Accessor.AsObjectView();
147     Если (FCbFieldView TextField = Object.FindViewIgnoreCase(ANSITEXTVIEW("$text")); TextField.IsString())
149       Вызывает Out.Append(TextField.AsString())
150       Выходит из ближайшего цикла или switch — break;
154     Если (FCbFieldView FormatField = Object.FindViewIgnoreCase(ANSITEXTVIEW("$format")); FormatField.IsString())
156       Объявляет — TUtf8StringBuilder<128> Format(InPlace, FormatField.AsString());
157       Объявляет — FInlineLogTemplate Template(*Format, {.bAllowSubObjectReferences = true});
158       Вызывает Template.FormatTo(Out, Object.CreateViewIterator())
159       Выходит из ближайшего цикла или switch — break;
163     Объявляет — FCbFieldView LocFormatField = Object.FindViewIgnoreCase(ANSITEXTVIEW("$locformat"));
164     Объявляет — FCbFieldView LocNamespaceField = Object.FindViewIgnoreCase(ANSITEXTVIEW("$locns"));
165     Объявляет — FCbFieldView LocKeyField = Object.FindViewIgnoreCase(ANSITEXTVIEW("$lockey"));
166     Если (LocFormatField.IsString() && LocNamespaceField.IsString() && LocKeyField.IsString())
168       Объявляет — TStringBuilder<32> Namespace(InPlace, LocNamespaceField.AsString());
169       Объявляет — TStringBuilder<32> Key(InPlace, LocKeyField.AsString());
170       Объявляет — TUtf8StringBuilder<128> Format(InPlace, LocFormatField.AsString());
171       Объявляет — FInlineLogTemplate Template(*Namespace, *Key, *Format, {.bAllowSubObjectReferences = true});
172       Вызывает Template.FormatTo(Out, Object.CreateViewIterator())
173       Выходит из ближайшего цикла или switch — break;
177     Вызывает Out.AppendChar('{')
178     Объявляет — bool bNeedsComma = false;
179     Перебор — for (FCbFieldView It : Field)
181       Если (bNeedsComma)
183         Вызывает Out.AppendChar(',').AppendChar(' ')
185       Записывает в bNeedsComma значение true
186       Вызывает Serialization::Private::AppendQuotedJsonString(Out, It.GetName())
187       Вызывает Out.AppendChar(':').AppendChar(' ')
188       Вызывает LogFieldValue(Out, It)
190     Вызывает Out.AppendChar('}')
192     Выходит из ближайшего цикла или switch — break;
193   Ветка ECbFieldType::Array
194   Ветка ECbFieldType::UniformArray
196     Вызывает Out.AppendChar('[')
197     Объявляет — bool bNeedsComma = false;
198     Перебор — for (FCbFieldView It : Field)
200       Если (bNeedsComma)
202         Вызывает Out.AppendChar(',').AppendChar(' ')
204       Записывает в bNeedsComma значение true
205       Вызывает LogFieldValue(Out, It)
207     Вызывает Out.AppendChar(']')
209     Выходит из ближайшего цикла или switch — break;
210   Ветка ECbFieldType::Binary
211     Вызывает CompactBinaryToCompactJson(Field.RemoveName(), Out)
212     Выходит из ближайшего цикла или switch — break;
213   Ветка ECbFieldType::String
214     Вызывает Out.Append(Accessor.AsString())
215     Выходит из ближайшего цикла или switch — break;
216   Ветка ECbFieldType::IntegerPositive
217     Операция — Out << Accessor.AsIntegerPositive()
218     Выходит из ближайшего цикла или switch — break;
219   Ветка ECbFieldType::IntegerNegative
220     Операция — Out << Accessor.AsIntegerNegative()
221     Выходит из ближайшего цикла или switch — break;
222   Ветка ECbFieldType::Float32
223   Ветка ECbFieldType::Float64
224     Вызывает CompactBinaryToCompactJson(Field.RemoveName(), Out)
225     Выходит из ближайшего цикла или switch — break;
226   Ветка ECbFieldType::BoolFalse
227     Вызывает Out.Append(FConstants::False)
228     Выходит из ближайшего цикла или switch — break;
229   Ветка ECbFieldType::BoolTrue
230     Вызывает Out.Append(FConstants::True)
231     Выходит из ближайшего цикла или switch — break;
232   Ветка ECbFieldType::ObjectAttachment
233   Ветка ECbFieldType::BinaryAttachment
234     Операция — Out << Accessor.AsAttachment()
235     Выходит из ближайшего цикла или switch — break;
236   Ветка ECbFieldType::Hash
237     Операция — Out << Accessor.AsHash()
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ECbFieldType::Uuid
240     Операция — Out << Accessor.AsUuid()
241     Выходит из ближайшего цикла или switch — break;
242   Ветка ECbFieldType::DateTime
243     Операция — Out << FDateTime(Accessor.AsDateTimeTicks()).ToIso8601()
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ECbFieldType::TimeSpan
247     Объявляет — const FTimespan Span(Accessor.AsTimeSpanTicks());
248     Если (Span.GetDays() == 0)
250       Операция — Out << Span.ToString(TEXT("%h:%m:%s.%n"))
252     Иначе
254       Операция — Out << Span.ToString(TEXT("%d.%h:%m:%s.%n"))
256     Выходит из ближайшего цикла или switch — break;
258   Ветка ECbFieldType::ObjectId
259     Операция — Out << Accessor.AsObjectId()
260     Выходит из ближайшего цикла или switch — break;
261   Ветка ECbFieldType::CustomById
262   Ветка ECbFieldType::CustomByName
263     Вызывает CompactBinaryToCompactJson(Field.RemoveName(), Out)
264     Выходит из ближайшего цикла или switch — break;
265   Ветка default
266     Вызывает checkNoEntry()
267     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1196778"></a>

## UE::Logging::Private::AddFieldValue

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 271 · function

```
void UE::Logging::Private::AddFieldValue(FFormatNamedArguments & Out,FUtf8StringView FieldPath,const FCbFieldView & Field)
```

AST · строки 271–297

```
273 Объявляет — FString FieldName(FieldPath);
275 Выбор ветви — switch (FCbValue Accessor = Field.GetValue(); Accessor.GetType())
277   Ветка ECbFieldType::IntegerPositive
278     Вызывает Out.Emplace(MoveTemp(FieldName), Accessor.AsIntegerPositive())
279     Завершает вызов без значения
280   Ветка ECbFieldType::IntegerNegative
281     Вызывает Out.Emplace(MoveTemp(FieldName), Accessor.AsIntegerNegative())
282     Завершает вызов без значения
283   Ветка ECbFieldType::Float32
284     Вызывает Out.Emplace(MoveTemp(FieldName), Accessor.AsFloat32())
285     Завершает вызов без значения
286   Ветка ECbFieldType::Float64
287     Вызывает Out.Emplace(MoveTemp(FieldName), Accessor.AsFloat64())
288     Завершает вызов без значения
289   Ветка default
290     Выходит из ближайшего цикла или switch — break;
294 Объявляет — TStringBuilder<128> Text;
295 Вызывает LogFieldValue(Text, Field)
296 Вызывает Out.Emplace(MoveTemp(FieldName), FText::FromString(FString(Text)))
```

<a id="sym-1196779"></a>

## UE::Logging::Private::TFieldFinder::TFieldFinder

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 303 · function

```
UE::Logging::Private::TFieldFinder::TFieldFinder(const FormatCharType * InFormat,const FCbFieldViewIterator & InFields)
```

AST · строки 303–307

```
304 Инициализирует — : Format(InFormat) , Fields(InFields)
306 Пустое тело функции.
```

<a id="sym-1196780"></a>

## UE::Logging::Private::TFieldFinder::Find

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 309 · function

```
const FCbFieldView & UE::Logging::Private::TFieldFinder::Find(FUtf8StringView Name,int32 IndexHint=-1)
```

Границы Ctags · строки 309–345

```
311 Если (IndexHint >= 0)
313   Цикл — for (; Index < IndexHint && It; ++Index, ++It)
316   Если (IndexHint < Index)
318     Записывает в It значение Fields
319     Цикл — for (Index = 0; Index < IndexHint && It; ++Index, ++It)
319       Операция — ;
321   Если (IndexHint == Index && Name.Equals(It.GetName()))
323     Возвращает It
326 Объявляет — const int32 PrevIndex = Index;
327 Цикл — for (; It; ++Index, ++It)
329   Если (Name.Equals(It.GetName()))
331     Возвращает It
334 Записывает в It значение Fields
335 Цикл — for (Index = 0; Index < PrevIndex && It; ++Index, ++It)
337   Если (Name.Equals(It.GetName()))
339     Возвращает It
342 Вызывает checkf(false, TEXT("Log format requires field '%s' which was not provided. [[%s]]"), *WriteToString<32>(Name), StringCast<TCHAR>(Format).Get())
344 Возвращает It
```

<a id="sym-1196781"></a>

## UE::Logging::Private::TFieldFinder::FindByPath

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 347 · function

```
FCbFieldView UE::Logging::Private::TFieldFinder::FindByPath(FUtf8StringView Path,int32 IndexHint=-1)
```

AST · строки 347–391

```
349 Объявляет — FUtf8StringView Name = Path;
350 Объявляет — FUtf8StringView IndexDigits;
351 Объявляет — bool bMore = String::SplitFirstChar(Path, UTF8CHAR(GFieldPathDelimiter), Name, Path);
352 Объявляет — bool bArray = Name.EndsWith(']') && String::SplitLastChar(Name, UTF8CHAR('['), Name, IndexDigits);
353 Объявляет — FCbFieldView Field = Find(Name, IndexHint);
354 Цикл — for (;;)
356   Если (UNLIKELY(bArray))
358     Вызывает IndexDigits.RemoveSuffix(1)
359     Вызывает checkf(String::IsNumericOnlyDigits(IndexDigits), TEXT("Log format has non-numeric array index '%s'. [[%s]]"), *WriteToString<32>(IndexDigits), StringCast<TCHAR>(Format).Get())
361     Объявляет — FCbArrayView Array = Field.AsArrayView();
362     Вызывает checkf(!Field.HasError(), TEXT("Log format requires field '%s' but the corresponding field is not an array. [[%s]]"), *WriteToString<32>(Name, '[', IndexDigits, ']'), StringCast<TCHAR>(Format).Get())
364     Объявляет — int32 ArrayIndex = 0;
365     Вызывает LexFromString(ArrayIndex, IndexDigits)
366     Вызывает checkf(ArrayIndex < Array.Num(), TEXT("Log format requires item at index %d in array '%s' but the array only contains %lld items. [[%s]]"), ArrayIndex, *WriteToString<32>(Name), Array.Num(), StringCast<TCHAR>(Format).Get())
368     Перебор — for (FCbFieldView ArrayIt : Array)
370       Если (ArrayIndex-- == 0)
372         Записывает в Field значение ArrayIt
373         Выходит из ближайшего цикла или switch — break;
378   Если (!bMore)
380     Выходит из ближайшего цикла или switch — break;
383   Записывает в Name значение Path
384   Записывает в bMore значение String::SplitFirstChar(Path, UTF8CHAR(GFieldPathDelimiter), Name, Path)
385   Записывает в bArray значение Name.EndsWith(']') && String::SplitLastChar(Name, UTF8CHAR('['), Name, IndexDigits)
386   Записывает в Field значение Field.AsObjectView().FindView(Name)
387   Вызывает checkf(Field, TEXT("Log format requires field '%s' which was not provided. [[%s]]"), *WriteToString<32>(Path), StringCast<TCHAR>(Format).Get())
390 Возвращает Field
```

<a id="sym-1196782"></a>

## UE::Logging::Private::FLocalizedLogFormatTable::Add

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 408 · function

```
int32 UE::Logging::Private::FLocalizedLogFormatTable::Add(FTextFormat && Format)
```

AST · строки 408–412

```
410 Объявляет — TUniqueLock Lock(Mutex);
411 Возвращает Table.Emplace(MoveTemp(Format))
```

<a id="sym-1196783"></a>

## UE::Logging::Private::FLocalizedLogFormatTable::RemoveAt

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 414 · function

```
void UE::Logging::Private::FLocalizedLogFormatTable::RemoveAt(int32 Index)
```

AST · строки 414–418

```
416 Объявляет — TUniqueLock Lock(Mutex);
417 Вызывает Table.RemoveAt(Index)
```

<a id="sym-1196784"></a>

## UE::Logging::Private::FLocalizedLogFormatTable::Get

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 420 · function

```
FTextFormat UE::Logging::Private::FLocalizedLogFormatTable::Get(int32 Index) const
```

AST · строки 420–424

```
422 Объявляет — TUniqueLock Lock(Mutex);
423 Возвращает Table[Index]
```

<a id="sym-1196785"></a>

## UE::Logging::Private::GetLocalizedLogFormatTable

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 431 · function

```
FLocalizedLogFormatTable & UE::Logging::Private::GetLocalizedLogFormatTable()
```

Границы Ctags · строки 431–435

```
433 Объявляет — static FLocalizedLogFormatTable Table;
434 Возвращает Table
```

<a id="sym-1196786"></a>

## UE::FLogTemplate::Create

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 450 · prototype

```
FLogTemplate * UE::FLogTemplate::Create(const FormatCharType * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196804)

<a id="sym-1196787"></a>

## UE::FLogTemplate::CreateLocalized

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 458 · prototype

```
FLogTemplate * UE::FLogTemplate::CreateLocalized(const FText & FormatText,const FormatCharType * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196806)

<a id="sym-1196788"></a>

## UE::FLogTemplate::Destroy

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 466 · prototype

```
void UE::FLogTemplate::Destroy(FLogTemplate * Template)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196808)

<a id="sym-1196789"></a>

## UE::FLogTemplate::GetFormat

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 468 · function

```
const TCHAR * UE::FLogTemplate::GetFormat() const
```

AST · строки 468–468

```
468 Возвращает StaticFormat
```

<a id="sym-1196790"></a>

## UE::FLogTemplate::GetUtf8Format

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 469 · function

```
const UTF8CHAR * UE::FLogTemplate::GetUtf8Format() const
```

AST · строки 469–469

```
469 Возвращает StaticFormatUtf8
```

<a id="sym-1196791"></a>

## UE::FLogTemplate::GetOpData

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 471 · function

```
uint8 * UE::FLogTemplate::GetOpData()
```

AST · строки 471–471

```
471 Возвращает (uint8*)(this + 1)
```

<a id="sym-1196792"></a>

## UE::FLogTemplate::GetOpData

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 472 · function

```
const uint8 * UE::FLogTemplate::GetOpData() const
```

AST · строки 472–472

```
472 Возвращает (const uint8*)(this + 1)
```

<a id="sym-1196793"></a>

## UE::FLogTemplate::FormatTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 475 · prototype

```
void UE::FLogTemplate::FormatTo(TStringBuilderBase<CharType> & Out,const FCbFieldViewIterator & Fields) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196809)

<a id="sym-1196794"></a>

## UE::FLogTemplate::FormatTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 478 · prototype

```
void UE::FLogTemplate::FormatTo(const FormatCharType * Format,TStringBuilderBase<OutputCharType> & Out,const FCbFieldViewIterator & Fields,const uint8 * FirstOp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 865](symbols-1197.md#sym-1196811)

<a id="sym-1196795"></a>

## UE::FLogTemplate::FormatToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 484 · prototype

```
FText UE::FLogTemplate::FormatToText(const FCbFieldViewIterator & Fields) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196811)

<a id="sym-1196796"></a>

## UE::FLogTemplate::FormatLocalizedTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 488 · prototype

```
void UE::FLogTemplate::FormatLocalizedTo(TStringBuilderBase<CharType> & Out,const FCbFieldViewIterator & Fields) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 825](symbols-1197.md#sym-1196810)

<a id="sym-1196797"></a>

## UE::FLogTemplate::FormatLocalizedTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 491 · prototype

```
void UE::FLogTemplate::FormatLocalizedTo(const FormatCharType * const Format,TStringBuilderBase<OutputCharType> & Out,const FCbFieldViewIterator & Fields,const uint8 * const FirstOp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 825](symbols-1197.md#sym-1196810)

<a id="sym-1196798"></a>

## UE::FLogTemplate::FormatLocalizedToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 497 · prototype

```
FText UE::FLogTemplate::FormatLocalizedToText(const FCbFieldViewIterator & Fields) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196814)

<a id="sym-1196799"></a>

## UE::FLogTemplate::FormatLocalizedToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 500 · prototype

```
FText UE::FLogTemplate::FormatLocalizedToText(const FormatCharType * Format,const FCbFieldViewIterator & Fields,const uint8 * FirstOp)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 860](symbols-1197.md#sym-1196811)

<a id="sym-1196800"></a>

## UE::FLogTemplate::FLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 505 · function

```
UE::FLogTemplate::FLogTemplate(const TCHAR * Format)
```

AST · строки 505–508

```
506 Инициализирует — : StaticFormat(Format)
507 Пустое тело функции.
```

<a id="sym-1196801"></a>

## UE::FLogTemplate::FLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 510 · function

```
UE::FLogTemplate::FLogTemplate(const UTF8CHAR * Format)
```

AST · строки 510–513

```
511 Инициализирует — : StaticFormatUtf8(Format)
512 Пустое тело функции.
```

<a id="sym-1196802"></a>

## UE::FLogTemplate::FLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 515 · prototype

```
UE::FLogTemplate::FLogTemplate(const FLogTemplate &)
```

Явное объявление · строки 515–515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1196803"></a>

## UE::FLogTemplate::operator =

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 516 · prototype

```
FLogTemplate & UE::FLogTemplate::operator =(const FLogTemplate &)
```

Явное объявление · строки 516–516

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1196804"></a>

## UE::FLogTemplate::Create

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 525 · function

```
FLogTemplate * UE::FLogTemplate::Create(const FormatCharType * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

AST · строки 525–652

```
532 Объявляет — using namespace Logging::Private;
534 Объявляет — const TConstArrayView<FLogField> FieldsView(Fields, FieldCount);
535 Объявляет — const bool bFindFields = !!Fields;
536 Объявляет — const bool bPositional = !FieldCount || Algo::NoneOf(FieldsView, &FLogField::Name);
537 Вызывает checkf(bPositional || Algo::AllOf(FieldsView, &FLogField::Name), TEXT("Log fields must be entirely named or entirely anonymous. [[%s]]"), StringCast<TCHAR>(Format).Get())
539 Вызывает checkf(bPositional || Algo::AllOf(FieldsView, [](const FLogField& Field) { return *Field.Name && *Field.Name != '_' && FAsciiSet::HasOnly(Field.Name, GValidLogFieldName); }), TEXT("Log field names must match \"[A-Za-z0-9][A-Za-z0-9_]*\" in [[%s]]."), StringCast<TCHAR>(Format).Get())
543 Объявляет — TArray<FLogTemplateOp, TInlineAllocator<16>> Ops;
545 Объявляет — TAnsiStringBuilder<256> FieldPathData;
546 Объявляет — TArray<int32, TInlineAllocator<16>> FieldPathSizes;
548 Объявляет — int32 FieldSearchIndex = -1;
549 Объявляет — int32 FormatFieldCount = 0;
550 Объявляет — int32 SymbolSearchOffset = 0;
551 Цикл — for (const FormatCharType* TextStart = Format;;)
553   Объявляет — constexpr FAsciiSet Brackets("{}");
554   Объявляет — const FormatCharType* const TextEnd = FAsciiSet::FindFirstOrEnd(TextStart + SymbolSearchOffset, Brackets);
555   Записывает в SymbolSearchOffset значение 0
558   Если ((TextEnd[0] == '{' && TextEnd[1] == '{') || (TextEnd[0] == '}' && TextEnd[1] == '}'))
562     Если (TextStart == TextEnd)
564       Вызывает Ops.Add({FLogTemplateOp::OpSkip, 1})
565       Записывает в TextStart значение TextEnd + 1
566       Записывает в SymbolSearchOffset значение 1
569     Иначе
571       Вызывает Ops.Add({FLogTemplateOp::OpText, UE_PTRDIFF_TO_INT32(1 + TextEnd - TextStart)})
572       Вызывает Ops.Add({FLogTemplateOp::OpSkip, 1})
573       Записывает в TextStart значение TextEnd + 2
575     Переходит к следующей итерации — continue;
579   Если (TextStart != TextEnd)
581     Вызывает Ops.Add({FLogTemplateOp::OpText, UE_PTRDIFF_TO_INT32(TextEnd - TextStart)})
585   Если (!*TextEnd)
587     Вызывает Ops.Add({FLogTemplateOp::OpEnd})
588     Выходит из ближайшего цикла или switch — break;
592   Объявляет — const FormatCharType* const FieldStart = TextEnd;
593   Вызывает checkf(*FieldStart == '{', TEXT("Log format has an unexpected '%c' character. Use '%c%c' to escape it. [[%s]]"), *FieldStart, *FieldStart, *FieldStart, StringCast<TCHAR>(Format).Get())
595   Объявляет — const FormatCharType* const FieldPathEnd = FAsciiSet::Skip(FieldStart + 1, GValidLogFieldPath);
596   Вызывает checkf(*FieldPathEnd, TEXT("Log format has an unterminated field reference. Use '{{' to escape '{' if needed. [[%s]]"), StringCast<TCHAR>(Format).Get())
598   Вызывает checkf(*FieldPathEnd == '}', TEXT("Log format has invalid character '%c' in field name. " "Use '{{' to escape '{' if needed. Names must match \"[A-Za-z0-9][A-Za-z0-9_]*\". [[%s]]"), *FieldPathEnd, StringCast<TCHAR>(Format).Get())
601   Объявляет — const FormatCharType* const FieldEnd = FieldPathEnd + 1;
602   Объявляет — const int32 FieldLen = UE_PTRDIFF_TO_INT32(FieldEnd - FieldStart);
603   Вызывает checkf(FieldStart[1] != '_', TEXT("Log format uses reserved field name '%s' with leading '_'. " "Names must match \"[A-Za-z0-9][A-Za-z0-9_]*\". [[%s]]"), *WriteToString<32>(MakeStringView(FieldStart + 1, FieldLen - 2)), StringCast<TCHAR>(Format).Get())
607   Объявляет — const int32 FieldPathIndex = FieldPathData.Len();
608   Вызывает FieldPathData.Append(FieldStart + 1, FieldLen - 2)
609   Объявляет — const FAnsiStringView FieldPath = FieldPathData.ToView().RightChop(FieldPathIndex);
610   Вызывает FieldPathSizes.Add(FieldPath.Len())
612   Объявляет — const bool bHasSubObjectReference = FAsciiSet::HasAny(FieldPath, GValidLogFieldPath & ~GValidLogFieldName);
613   Вызывает checkf(!bHasSubObjectReference || Options.bAllowSubObjectReferences, TEXT("Log format has a sub-object reference (%c or []) in a context that does not allow them. [[%s]]"), GFieldPathDelimiter, StringCast<TCHAR>(Format).Get())
617   Если (bFindFields && !bPositional)
619     Объявляет — bool bFoundField = false;
620     Цикл — for (int32 SearchCount = FieldCount; SearchCount > 0; --SearchCount)
622       Записывает в FieldSearchIndex значение (FieldSearchIndex + 1) % FieldCount
623       Если (FieldPath.Equals(Fields[FieldSearchIndex].Name))
625         Вызывает Ops.Add({FLogTemplateOp::OpIndex, FieldSearchIndex})
626         Записывает в bFoundField значение true
627         Выходит из ближайшего цикла или switch — break;
630     Вызывает checkf(bFoundField, TEXT("Log format requires field '%.*hs' which was not provided. [[%s]]"), FieldPath.Len(), FieldPath.GetData(), StringCast<TCHAR>(Format).Get())
634   Вызывает Ops.Add({bHasSubObjectReference ? FLogTemplateOp::OpPath : FLogTemplateOp::OpName, FieldLen})
635   Операция — ++FormatFieldCount
637   Записывает в TextStart значение FieldEnd
640 Вызывает checkf(!bFindFields || !bPositional || FormatFieldCount == FieldCount, TEXT("Log format requires %d fields and %d were provided. [[%s]]"), FormatFieldCount, FieldCount, StringCast<TCHAR>(Format).Get())
644 Объявляет — const uint32 TotalSize = sizeof(FLogTemplate) + Algo::TransformAccumulate(Ops, FLogTemplateOp::SaveSize, 0);
645 Объявляет — FLogTemplate* const Template = new(Allocate(TotalSize)) FLogTemplate(Format);
646 Объявляет — uint8* Data = Template->GetOpData();
647 Перебор — for (const FLogTemplateOp& Op : Ops)
649   Вызывает FLogTemplateOp::Save(Op, Data)
651 Возвращает Template
```

<a id="sym-1196805"></a>

## UE::FLogTemplate::Create::__anon24e927180102

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 540 · function

```
UE::FLogTemplate::Create::__anon24e927180102(const FLogField& Field)
```

Лямбда AST · строки 540–540

```
540 Захват лямбды — []
540 Возвращает *Field.Name && *Field.Name != '_' && FAsciiSet::HasOnly(Field.Name, GValidLogFieldName)
```

<a id="sym-1196806"></a>

## UE::FLogTemplate::CreateLocalized

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 655 · function

```
FLogTemplate * UE::FLogTemplate::CreateLocalized(const FText & FormatText,const FormatCharType * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

AST с фрагментами · строки 655–780

```
667 Объявляет — using namespace Logging::Private;
669 Объявляет — const bool bFindFields = !!Fields;
670 Вызывает checkf(!bFindFields || !Options.bAllowSubObjectReferences, TEXT("Validation of field names is not compatible with sub-object references. [[%s]]"), StringCast<TCHAR>(Format).Get())
673 Объявляет — TArray<FLogTemplateOp, TInlineAllocator<16>> Ops;
674 Вызывает Ops.Add({FLogTemplateOp::OpLocalized, GetLocalizedLogFormatTable().Add(FTextFormat(FormatText))})
677 Объявляет — TAnsiStringBuilder<256> FieldPathData;
678 Объявляет — TArray<int32, TInlineAllocator<16>> FieldPathSizes;
681 Объявляет — int32 FieldSearchIndex = -1;
682 Объявляет — int32 SymbolSearchOffset = 0;
683 Цикл — for (const FormatCharType* TextStart = Format;;)
685   Объявляет — constexpr FAsciiSet Symbols("`{}");
686   Объявляет — const FormatCharType* const TextEnd = FAsciiSet::FindFirstOrEnd(TextStart + SymbolSearchOffset, Symbols);
687   Записывает в SymbolSearchOffset значение 0
690   Если (TextEnd[0] == '`' && (TextEnd[1] == '`' || TextEnd[1] == '{' || TextEnd[1] == '}'))
693     Записывает в SymbolSearchOffset значение UE_PTRDIFF_TO_INT32(2 + TextEnd - TextStart)
694     Переходит к следующей итерации — continue;
698   Если (!*TextEnd)
700     Вызывает Ops.Add({FLogTemplateOp::OpEnd})
701     Выходит из ближайшего цикла или switch — break;
705   Объявляет — const FormatCharType* const FieldStart = TextEnd;
706   Вызывает checkf(*FieldStart == '{', TEXT("Log format has an unexpected '%c' character. Use '`%c' to escape it. [[%s]]"), *FieldStart, *FieldStart, StringCast<TCHAR>(Format).Get())
708   Объявляет — const FormatCharType* const FieldPathEnd = FAsciiSet::Skip(FieldStart + 1, GValidLogFieldPath);
709   Вызывает checkf(*FieldPathEnd, TEXT("Log format has an unterminated field reference. Use '`{' to escape '{' if needed. [[%s]]"), StringCast<TCHAR>(Format).Get())
711   Вызывает checkf(*FieldPathEnd == '}', TEXT("Log format has invalid character '%c' in field name. " "Use '`{' to escape '{' if needed. Names must match \"[A-Za-z0-9][A-Za-z0-9_]*\". [[%s]]"), *FieldPathEnd, StringCast<TCHAR>(Format).Get())
714   Объявляет — const FormatCharType* const FieldEnd = FieldPathEnd + 1;
715   Объявляет — const int32 FieldLen = UE_PTRDIFF_TO_INT32(FieldEnd - FieldStart);
716   Вызывает checkf(FieldStart[1] != '_', TEXT("Log format uses reserved field name '%s' with leading '_'. " "Names must match \"[A-Za-z0-9][A-Za-z0-9_]*\". [[%s]]"), *WriteToString<32>(MakeStringView(FieldStart + 1, FieldLen - 2)), StringCast<TCHAR>(Format).Get())
720   Объявляет — const int32 FieldPathIndex = FieldPathData.Len();
721   Вызывает FieldPathData.Append(FieldStart + 1, FieldLen - 2)
722   Объявляет — const FAnsiStringView FieldPath = FieldPathData.ToView().RightChop(FieldPathIndex);
724   Объявляет — const bool bHasSubObjectReference = FAsciiSet::HasAny(FieldPath, GValidLogFieldPath & ~GValidLogFieldName);
725   Вызывает checkf(!bHasSubObjectReference || Options.bAllowSubObjectReferences, TEXT("Log format has a sub-object reference (%c or []) in a context that does not allow them. [[%s]]"), GFieldPathDelimiter, StringCast<TCHAR>(Format).Get())
730   Объявляет — const bool bExistingField = !!Algo::FindByPredicate(FieldPathSizes, [FieldPath, Data = FieldPathData.GetData()](int32 Size) mutable { ON_SCOPE_EXIT { Data += Size; }; return FieldPath.Equals(MakeStringView(Data, Size)); });
735   Если (bExistingField)
738     Записывает в SymbolSearchOffset значение UE_PTRDIFF_TO_INT32(FieldEnd - TextStart)
739     Вызывает FieldPathData.RemoveSuffix(FieldPath.Len())
740     Переходит к следующей итерации — continue;
742   Вызывает FieldPathSizes.Add(FieldPath.Len())
745   Если (TextStart != TextEnd)
747     Вызывает Ops.Add({FLogTemplateOp::OpSkip, UE_PTRDIFF_TO_INT32(TextEnd - TextStart)})
750   Если (bFindFields)
752     Объявляет — bool bFoundField = false;
753     Цикл — for (int32 SearchCount = FieldCount; SearchCount > 0; --SearchCount)
755       Записывает в FieldSearchIndex значение (FieldSearchIndex + 1) % FieldCount
756       Если (FieldPath.Equals(Fields[FieldSearchIndex].Name))
758         Вызывает Ops.Add({FLogTemplateOp::OpIndex, FieldSearchIndex})
759         Записывает в bFoundField значение true
760         Выходит из ближайшего цикла или switch — break;
763     Вызывает checkf(bFoundField, TEXT("Log format requires field '%.*hs' which was not provided. [[%s]]"), FieldPath.Len(), FieldPath.GetData(), StringCast<TCHAR>(Format).Get())
767   Вызывает Ops.Add({bHasSubObjectReference ? FLogTemplateOp::OpPath : FLogTemplateOp::OpName, FieldLen})
769   Записывает в TextStart значение FieldEnd
772 Объявляет — const uint32 TotalSize = sizeof(FLogTemplate) + Algo::TransformAccumulate(Ops, FLogTemplateOp::SaveSize, 0);
773 Объявляет — FLogTemplate* const Template = new(Allocate(TotalSize)) FLogTemplate(Format);
774 Объявляет — uint8* Data = Template->GetOpData();
775 Перебор — for (const FLogTemplateOp& Op : Ops)
777   Вызывает FLogTemplateOp::Save(Op, Data)
779 Возвращает Template
```

<a id="sym-1196807"></a>

## UE::FLogTemplate::CreateLocalized::__anon24e927180202

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 731 · function

```
UE::FLogTemplate::CreateLocalized::__anon24e927180202(int32 Size)
```

Лямбда AST с фрагментами · строки 731–734

```
730 Захват лямбды — [FieldPath, Data = FieldPathData.GetData()]
732 Операция — ON_SCOPE_EXIT { Data += Size; }
733 Возвращает FieldPath.Equals(MakeStringView(Data, Size))
```

<a id="sym-1196808"></a>

## UE::FLogTemplate::Destroy

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 782 · function

```
void UE::FLogTemplate::Destroy(FLogTemplate * Template)
```

AST · строки 782–791

```
784 Объявляет — using namespace Logging::Private;
786 Объявляет — const uint8* NextOp = Template->GetOpData();
787 Если (FLogTemplateOp Op = FLogTemplateOp::Load(NextOp); Op.Code == FLogTemplateOp::OpLocalized)
789   Вызывает GetLocalizedLogFormatTable().RemoveAt(Op.Value)
```

<a id="sym-1196809"></a>

## UE::FLogTemplate::FormatTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 794 · function

```
void UE::FLogTemplate::FormatTo(TStringBuilderBase<CharType> & Out,const FCbFieldViewIterator & Fields) const
```

AST · строки 794–804

```
796 Если (StaticFormatUtf8)
798   Вызывает FormatTo(StaticFormatUtf8, Out, Fields, GetOpData())
800 Иначе
802   Вызывает FormatTo(StaticFormat, Out, Fields, GetOpData())
```

<a id="sym-1196810"></a>

## UE::FLogTemplate::FormatTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 807 · function

```
void UE::FLogTemplate::FormatTo(const FormatCharType * const Format,TStringBuilderBase<OutputCharType> & Out,const FCbFieldViewIterator & Fields,const uint8 * const FirstOp)
```

AST · строки 807–851

```
813 Объявляет — using namespace Logging::Private;
815 Объявляет — int32 FieldIndexHint = -1;
816 Объявляет — const uint8* NextOp = FirstOp;
817 Объявляет — const FormatCharType* NextFormat = Format;
818 Объявляет — TFieldFinder FieldFinder(Format, Fields);
819 Цикл — for (;;)
821   Объявляет — const FLogTemplateOp Op = FLogTemplateOp::Load(NextOp);
822   Выбор ветви — switch (Op.Code)
824     Ветка FLogTemplateOp::OpLocalized
825       Возвращает FormatLocalizedTo(Format, Out, Fields, FirstOp)
826     Ветка FLogTemplateOp::OpEnd
827       Завершает вызов без значения
828     Ветка FLogTemplateOp::OpText
829       Вызывает Out.Append(NextFormat, Op.Value)
830       Выходит из ближайшего цикла или switch — break;
831     Ветка FLogTemplateOp::OpIndex
832       Записывает в FieldIndexHint значение Op.Value
833       Выходит из ближайшего цикла или switch — break;
834     Ветка FLogTemplateOp::OpName
836       Объявляет — const auto Name = StringCast<UTF8CHAR, 32>(NextFormat + 1, Op.Value - 2);
837       Вызывает LogFieldValue(Out, FieldFinder.Find(Name, FieldIndexHint))
838       Записывает в FieldIndexHint значение -1
840       Выходит из ближайшего цикла или switch — break;
841     Ветка FLogTemplateOp::OpPath
843       Объявляет — const auto Path = StringCast<UTF8CHAR, 32>(NextFormat + 1, Op.Value - 2);
844       Вызывает LogFieldValue(Out, FieldFinder.FindByPath(Path, FieldIndexHint))
845       Записывает в FieldIndexHint значение -1
847       Выходит из ближайшего цикла или switch — break;
849   Обновляет NextFormat операцией += с Op.GetSkipSize()
```

<a id="sym-1196811"></a>

## UE::FLogTemplate::FormatToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 853 · function

```
FText UE::FLogTemplate::FormatToText(const FCbFieldViewIterator & Fields) const
```

AST · строки 853–868

```
855 Объявляет — using namespace Logging::Private;
857 Объявляет — const uint8* NextOp = GetOpData();
858 Если (FLogTemplateOp::Load(NextOp).Code == FLogTemplateOp::OpLocalized)
860   Возвращает FormatLocalizedToText(Fields)
862 Иначе
864   Объявляет — TStringBuilder<512> Builder;
865   Вызывает FormatTo(Builder, Fields)
866   Возвращает FText::FromStringView(Builder)
```

<a id="sym-1196812"></a>

## UE::FLogTemplate::FormatLocalizedTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 871 · function

```
FORCENOINLINE void UE::FLogTemplate::FormatLocalizedTo(TStringBuilderBase<CharType> & Out,const FCbFieldViewIterator & Fields) const
```

AST · строки 871–874

```
873 Вызывает Out.Append(FormatLocalizedToText(Fields).ToString())
```

<a id="sym-1196813"></a>

## UE::FLogTemplate::FormatLocalizedTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 877 · function

```
FORCENOINLINE void UE::FLogTemplate::FormatLocalizedTo(const FormatCharType * const Format,TStringBuilderBase<OutputCharType> & Out,const FCbFieldViewIterator & Fields,const uint8 * const FirstOp)
```

AST · строки 877–884

```
883 Вызывает Out.Append(FormatLocalizedToText(Format, Fields, FirstOp).ToString())
```

<a id="sym-1196814"></a>

## UE::FLogTemplate::FormatLocalizedToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 886 · function

```
FText UE::FLogTemplate::FormatLocalizedToText(const FCbFieldViewIterator & Fields) const
```

AST · строки 886–896

```
888 Если (StaticFormatUtf8)
890   Возвращает FormatLocalizedToText(StaticFormatUtf8, Fields, GetOpData())
892 Иначе
894   Возвращает FormatLocalizedToText(StaticFormat, Fields, GetOpData())
```

<a id="sym-1196815"></a>

## UE::FLogTemplate::FormatLocalizedToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 899 · function

```
FText UE::FLogTemplate::FormatLocalizedToText(const FormatCharType * const Format,const FCbFieldViewIterator & Fields,const uint8 * const FirstOp)
```

AST · строки 899–947

```
904 Объявляет — using namespace Logging::Private;
906 Объявляет — TOptional<FTextFormat> TextFormat;
907 Объявляет — FFormatNamedArguments TextFormatArguments;
909 Объявляет — int32 FieldIndexHint = -1;
910 Объявляет — const uint8* NextOp = FirstOp;
911 Объявляет — const FormatCharType* NextFormat = Format;
912 Объявляет — TFieldFinder FieldFinder(Format, Fields);
913 Цикл с условием — while (NextOp)
915   Объявляет — const FLogTemplateOp Op = FLogTemplateOp::Load(NextOp);
916   Выбор ветви — switch (Op.Code)
918     Ветка FLogTemplateOp::OpLocalized
919       Записывает в TextFormat значение GetLocalizedLogFormatTable().Get(Op.Value)
920       Выходит из ближайшего цикла или switch — break;
921     Ветка FLogTemplateOp::OpEnd
922       Записывает в NextOp значение nullptr
923       Выходит из ближайшего цикла или switch — break;
924     Ветка FLogTemplateOp::OpIndex
925       Записывает в FieldIndexHint значение Op.Value
926       Выходит из ближайшего цикла или switch — break;
927     Ветка FLogTemplateOp::OpName
929       Объявляет — const auto Name = StringCast<UTF8CHAR, 32>(NextFormat + 1, Op.Value - 2);
930       Вызывает AddFieldValue(TextFormatArguments, Name, FieldFinder.Find(Name, FieldIndexHint))
931       Записывает в FieldIndexHint значение -1
933       Выходит из ближайшего цикла или switch — break;
934     Ветка FLogTemplateOp::OpPath
936       Объявляет — const auto Path = StringCast<UTF8CHAR, 32>(NextFormat + 1, Op.Value - 2);
937       Вызывает AddFieldValue(TextFormatArguments, Path, FieldFinder.FindByPath(Path, FieldIndexHint))
938       Записывает в FieldIndexHint значение -1
940       Выходит из ближайшего цикла или switch — break;
942   Обновляет NextFormat операцией += с Op.GetSkipSize()
945 Вызывает checkf(TextFormat, TEXT("Missing text format when formatting localized template. [[%s]]"), StringCast<TCHAR>(Format).Get())
946 Возвращает FText::Format(*TextFormat, TextFormatArguments)
```

<a id="sym-1196816"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 951 · function

```
void UE::Logging::Private::CreateLogTemplate(const TCHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

Передаёт управление FLogTemplate::Create с аргументами Format, Options, Fields, FieldCount, Allocate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 951–954

```
953 Вызывает FLogTemplate::Create(Format, Options, Fields, FieldCount, Allocate)
```

<a id="sym-1196817"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 956 · function

```
void UE::Logging::Private::CreateLogTemplate(const UTF8CHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

Передаёт управление FLogTemplate::Create с аргументами Format, Options, Fields, FieldCount, Allocate. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 956–959

```
958 Вызывает FLogTemplate::Create(Format, Options, Fields, FieldCount, Allocate)
```

<a id="sym-1196818"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 961 · function

```
void UE::Logging::Private::CreateLocalizedLogTemplate(const FText & Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

Границы Ctags · строки 961–964

```
963 Вызывает FLogTemplate::CreateLocalized(Format, *Format.ToString(), Options, Fields, FieldCount, Allocate)
```

<a id="sym-1196819"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 966 · function

```
void UE::Logging::Private::CreateLocalizedLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const TCHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

Границы Ctags · строки 966–970

```
968 Объявляет — const FText FormatText = FText::AsLocalizable_Advanced(TextNamespace, TextKey, Format);
969 Вызывает FLogTemplate::CreateLocalized(FormatText, Format, Options, Fields, FieldCount, Allocate)
```

<a id="sym-1196820"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 972 · function

```
void UE::Logging::Private::CreateLocalizedLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const UTF8CHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,const int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

Границы Ctags · строки 972–976

```
974 Объявляет — const FText FormatText = FText::AsLocalizable_Advanced(TextNamespace, TextKey, Format);
975 Вызывает FLogTemplate::CreateLocalized(FormatText, Format, Options, Fields, FieldCount, Allocate)
```

<a id="sym-1196821"></a>

## UE::Logging::Private::DestroyLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 978 · function

```
void UE::Logging::Private::DestroyLogTemplate(FLogTemplate * Template)
```

Границы Ctags · строки 978–984

```
980 Если (Template)
982   Вызывает FLogTemplate::Destroy(Template)
```

<a id="sym-1196822"></a>

## UE::FormatLogTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 986 · function

```
void UE::FormatLogTo(FUtf8StringBuilderBase & Out,const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

Передаёт управление Template->FormatTo с аргументами Out, Fields. Сам вызов записан как отдельная инструкция.

AST · строки 986–989

```
988 Вызывает Template->FormatTo(Out, Fields)
```

<a id="sym-1196823"></a>

## UE::FormatLogTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 991 · function

```
void UE::FormatLogTo(FWideStringBuilderBase & Out,const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

Передаёт управление Template->FormatTo с аргументами Out, Fields. Сам вызов записан как отдельная инструкция.

AST · строки 991–994

```
993 Вызывает Template->FormatTo(Out, Fields)
```

<a id="sym-1196824"></a>

## UE::FormatLogToText

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 996 · function

```
FText UE::FormatLogToText(const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

Возвращает результат Template->FormatToText с аргументами Fields. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 996–999

```
998 Возвращает Template->FormatToText(Fields)
```

<a id="sym-1196825"></a>

## UE::SerializeLogFormat

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1001 · function

```
void UE::SerializeLogFormat(FCbWriter & Writer,const FText & Format)
```

AST · строки 1001–1010

```
1003 Объявляет — const TOptional<FString> Namespace = FTextInspector::GetNamespace(Format);
1004 Объявляет — const TOptional<FString> Key = FTextInspector::GetKey(Format);
1005 Объявляет — const FString* Source = FTextInspector::GetSourceString(Format);
1006 Вызывает checkf(Namespace && Key && Source, TEXT("Serializing a localized format string requires a namespace, key, and source string. [[%s]]"), *Format.ToString())
1007 Вызывает Writer.AddString(ANSITEXTVIEW("$locformat"), *Source)
1008 Вызывает Writer.AddString(ANSITEXTVIEW("$locns"), *Namespace)
1009 Вызывает Writer.AddString(ANSITEXTVIEW("$lockey"), *Key)
```

<a id="sym-1196826"></a>

## UE::FLogTime::Now

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1014 · function

```
FLogTime UE::FLogTime::Now()
```

AST · строки 1014–1019

```
1016 Объявляет — FLogTime Time;
1017 Записывает в Time.UtcTicks значение FDateTime::UtcNow().GetTicks()
1018 Возвращает Time
```

<a id="sym-1196827"></a>

## UE::FLogTime::FromUtcTime

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1021 · function

```
FLogTime UE::FLogTime::FromUtcTime(const FDateTime & UtcTime)
```

AST · строки 1021–1026

```
1023 Объявляет — FLogTime Time;
1024 Записывает в Time.UtcTicks значение UtcTime.GetTicks()
1025 Возвращает Time
```

<a id="sym-1196828"></a>

## UE::FLogTime::GetUtcTime

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1028 · function

```
FDateTime UE::FLogTime::GetUtcTime() const
```

Возвращает результат FDateTime с аргументами UtcTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает FDateTime(UtcTicks)
```

<a id="sym-1196829"></a>

## UE::FormatDynamicRecordMessageTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1036 · function

```
FORCENOINLINE void UE::FormatDynamicRecordMessageTo(TStringBuilderBase<CharType> & Out,const FLogRecord & Record)
```

AST · строки 1036–1063

```
1038 Объявляет — const UTF8CHAR* Utf8Format = Record.GetUtf8Format();
1039 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1040 Объявляет — const TCHAR* Format = Record.GetFormat();
1041 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1042 Если (UNLIKELY(!Utf8Format && !Format))
1044   Завершает вызов без значения
1047 Объявляет — const TCHAR* TextNamespace = Record.GetTextNamespace();
1048 Объявляет — const TCHAR* TextKey = Record.GetTextKey();
1049 Вызывает checkf(!TextNamespace == !TextKey, TEXT("Log record must have both or neither of the text namespace and text key. [[%s]]"), Utf8Format ? StringCast<TCHAR>(Utf8Format).Get() : Format)
1053 Объявляет — TOptional<FInlineLogTemplate> LocalTemplate;
1054 Если (LIKELY(Utf8Format))
1056   Операция — TextKey ? LocalTemplate.Emplace(TextNamespace, TextKey, Utf8Format) : LocalTemplate.Emplace(Utf8Format)
1058 Иначе
1060   Операция — TextKey ? LocalTemplate.Emplace(TextNamespace, TextKey, Format) : LocalTemplate.Emplace(Format)
1062 Вызывает LocalTemplate->FormatTo(Out, Record.GetFields().CreateViewIterator())
```

<a id="sym-1196830"></a>

## UE::FormatRecordMessageTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1066 · function

```
void UE::FormatRecordMessageTo(TStringBuilderBase<CharType> & Out,const FLogRecord & Record)
```

AST · строки 1066–1097

```
1068 Объявляет — using namespace Logging::Private;
1070 Если (GPrependLogContextToLogMessage)
1072   Объявляет — const FCbObject& Fields = Record.GetFields();
1073   Перебор — for (FCbFieldView NameField : Fields[GLogContextsFieldName])
1075     Объявляет — const FUtf8StringView NameView = NameField.AsString();
1076     Если (FCbFieldView ContextField = Fields[NameView])
1078       Вызывает Out.Append(NameView)
1079       Если (!ContextField.IsNull())
1081         Вызывает Out.AppendChar('(')
1082         Вызывает CompactBinaryToCompactJson(ContextField.RemoveName(), Out)
1083         Вызывает Out.AppendChar(')')
1085       Вызывает Out.AppendChar(':')
1086       Вызывает Out.AppendChar(' ')
1091 Объявляет — const FLogTemplate* Template = Record.GetTemplate();
1092 Если (LIKELY(Template))
1094   Возвращает Template->FormatTo(Out, Record.GetFields().CreateViewIterator())
1096 Вызывает FormatDynamicRecordMessageTo(Out, Record)
```

<a id="sym-1196831"></a>

## UE::FLogRecord::FormatMessageTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1099 · function

```
void UE::FLogRecord::FormatMessageTo(FUtf8StringBuilderBase & Out) const
```

Передаёт управление FormatRecordMessageTo с аргументами Out, *this. Сам вызов записан как отдельная инструкция.

AST · строки 1099–1102

```
1101 Вызывает FormatRecordMessageTo(Out, *this)
```

<a id="sym-1196832"></a>

## UE::FLogRecord::FormatMessageTo

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1104 · function

```
void UE::FLogRecord::FormatMessageTo(FWideStringBuilderBase & Out) const
```

Передаёт управление FormatRecordMessageTo с аргументами Out, *this. Сам вызов записан как отдельная инструкция.

AST · строки 1104–1107

```
1106 Вызывает FormatRecordMessageTo(Out, *this)
```

<a id="sym-1196833"></a>

## UE::FLogRecord::ConvertToCommonLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1109 · function

```
void UE::FLogRecord::ConvertToCommonLog(FUtf8StringBuilderBase & OutFormat,FCbWriter & OutFields) const
```

AST · строки 1109–1152

```
1111 Объявляет — using namespace Logging::Private;
1113 Перебор — for (FCbField& Field : Fields)
1115   Вызывает OutFields.SetName(Field.GetName())
1116   Если (FCbArray Array = Field.AsArray(); !Field.HasError())
1118     Вызывает OutFields.BeginObject()
1119     Вызывает OutFields.AddArray(ANSITEXTVIEW("$value"), Array)
1120     Объявляет — TUtf8StringBuilder<256> Text;
1121     Вызывает LogFieldValue(Text, Field)
1122     Вызывает OutFields.AddString(ANSITEXTVIEW("$text"), Text)
1123     Вызывает OutFields.EndObject()
1125   Иначе
1125     Если (FCbObject Object = Field.AsObject(); !Field.HasError() && !Object.FindView(ANSITEXTVIEW("$text")))
1127       Вызывает OutFields.BeginObject()
1128       Перебор — for (FCbField& Child : Object)
1130         Вызывает OutFields.AddField(Child.GetName(), Child)
1132       Объявляет — TUtf8StringBuilder<256> Text;
1133       Вызывает LogFieldValue(Text, Field)
1134       Вызывает OutFields.AddString(ANSITEXTVIEW("$text"), Text)
1135       Вызывает OutFields.EndObject()
1137     Иначе
1139       Вызывает OutFields.AddField(Field)
1144 Если (LIKELY(Utf8Format))
1146   Вызывает OutFormat.Append(Utf8Format)
1148 Иначе
1148   Если (Format)
1150     Вызывает OutFormat.Append(Format)
```

<a id="sym-1196834"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1168 · function

```
UE::Logging::Private::FLogContext::FLogContext(const ANSICHAR * InName)
```

AST · строки 1168–1171

```
1169 Инициализирует — : FLogContext(InName, nullptr, nullptr)
1170 Пустое тело функции.
```

<a id="sym-1196835"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1173 · function

```
UE::Logging::Private::FLogContext::FLogContext(const ANSICHAR * InName,const void * InValue,FLogField::FWriteFn * InWriteValue)
```

AST · строки 1173–1200

```
1174 Инициализирует — : Name(InName) , Prev(LogContextTail)
1177 Записывает в (Prev ? Prev->Next : LogContextHead) значение this
1178 Записывает в LogContextTail значение this
1180 Объявляет — TCbWriter<256> Writer;
1181 Если (InWriteValue)
1183   Вызывает InWriteValue(Writer, InValue)
1185 Иначе
1187   Вызывает Writer.AddNull()
1189 Вызывает Value.SetNumUninitialized((int32)Writer.GetSaveSize())
1190 Вызывает Writer.Save(MakeMemoryView(Value))
1192 Цикл — for (FLogContext* Node = Prev; Node; Node = Node->Prev)
1194   Если (FCStringAnsi::Strcmp(Name, Node->Name) == 0)
1196     Записывает в Node->bDisabledByNewerContext значение true
1197     Записывает в bDisabledOlderContext значение true
```

<a id="sym-1196836"></a>

## UE::Logging::Private::FLogContext::~FLogContext

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1202 · function

```
UE::Logging::Private::FLogContext::~FLogContext()
```

AST · строки 1202–1217

```
1204 Записывает в (Prev ? Prev->Next : LogContextHead) значение Next
1205 Записывает в (Next ? Next->Prev : LogContextTail) значение Prev
1207 Если (bDisabledOlderContext)
1209   Цикл — for (FLogContext* Node = Prev; Node; Node = Node->Prev)
1211     Если (FCStringAnsi::Strcmp(Name, Node->Name) == 0)
1213       Записывает в Node->bDisabledByNewerContext значение false
```

<a id="sym-1196837"></a>

## UE::Logging::Private::FLogTemplateFieldIterator::FLogTemplateFieldIterator

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1224 · function

```
UE::Logging::Private::FLogTemplateFieldIterator::FLogTemplateFieldIterator(const FLogTemplate & Template)
```

AST · строки 1224–1229

```
1225 Инициализирует — : NextOp(Template.GetOpData()) , NextFormat(Template.GetUtf8Format())
1228 Операция — ++*this
```

<a id="sym-1196838"></a>

## UE::Logging::Private::FLogTemplateFieldIterator::operator ++

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1231 · prototype

```
FLogTemplateFieldIterator & UE::Logging::Private::FLogTemplateFieldIterator::operator ++()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196841)

<a id="sym-1196839"></a>

## UE::Logging::Private::FLogTemplateFieldIterator::operator bool

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1232 · function

```
UE::Logging::Private::FLogTemplateFieldIterator::operator bool() const
```

Границы Ctags · строки 1232–1232

```
1232 Возвращает !!NextOp
```

<a id="sym-1196840"></a>

## UE::Logging::Private::FLogTemplateFieldIterator::GetName

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1233 · function

```
const FUtf8StringView & UE::Logging::Private::FLogTemplateFieldIterator::GetName() const
```

Границы Ctags · строки 1233–1233

```
1233 Возвращает Name
```

<a id="sym-1196841"></a>

## UE::Logging::Private::FLogTemplateFieldIterator::operator ++

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1241 · function

```
FLogTemplateFieldIterator & UE::Logging::Private::FLogTemplateFieldIterator::operator ++()
```

Границы Ctags · строки 1241–1264

```
1243 Объявляет — using namespace Logging::Private;
1245 Цикл с условием — while (NextOp)
1247   Объявляет — FLogTemplateOp Op = FLogTemplateOp::Load(NextOp);
1248   Если (Op.Code == FLogTemplateOp::OpName)
1250     Записывает в Name значение FUtf8StringView(NextFormat + 1, Op.Value - 2)
1251     Обновляет NextFormat операцией += с Op.GetSkipSize()
1252     Возвращает *this
1254   Если (Op.Code == FLogTemplateOp::OpEnd)
1256     Выходит из ближайшего цикла или switch — break;
1258   Обновляет NextFormat операцией += с Op.GetSkipSize()
1261 Записывает в NextOp значение nullptr
1262 Вызывает Name.Reset()
1263 Возвращает *this
```

<a id="sym-1196842"></a>

## UE::Logging::Private::EnsureLogMessageSpec

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1270 · function

```
FORCENOINLINE void UE::Logging::Private::EnsureLogMessageSpec(const FLogCategoryBase & Category,const StaticLogRecordType & Log,ELogVerbosity::Type Verbosity)
```

AST · строки 1270–1277

```
1272 Если (!Log.DynamicData.bInitializedTrace.load(std::memory_order_acquire))
1274   Вызывает FLogTrace::OutputLogMessageSpec(&Log, &Category, Verbosity, Log.File, Log.Line, TEXT("%s"))
1275   Вызывает Log.DynamicData.bInitializedTrace.store(true, std::memory_order_release)
```

<a id="sym-1196843"></a>

## UE::Logging::Private::LogToTrace

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1281 · function

```
FORCENOINLINE void UE::Logging::Private::LogToTrace(const void * LogPoint,const FLogRecord & Record)
```

AST · строки 1281–1286

```
1283 Объявляет — TStringBuilder<1024> Message;
1284 Вызывает Record.FormatMessageTo(Message)
1285 Вызывает FLogTrace::OutputLogMessage(LogPoint, *Message)
```

<a id="sym-1196844"></a>

## UE::Logging::Private::BasicLogToTrace

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1290 · function

```
FORCENOINLINE void UE::Logging::Private::BasicLogToTrace(const void * LogPoint,const TCHAR * Format,va_list Args)
```

AST · строки 1290–1295

```
1292 Объявляет — TStringBuilder<1024> Message;
1293 Вызывает Message.AppendV(Format, Args)
1294 Вызывает FLogTrace::OutputLogMessage(LogPoint, *Message)
```

<a id="sym-1196845"></a>

## UE::Logging::Private::SerializeLogFields

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1302 · function

```
FORCENOINLINE FCbObject UE::Logging::Private::SerializeLogFields(const FLogTemplate & Template,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1302–1385

```
1307 Объявляет — const bool bHasContext = !!LogContextHead;
1308 Если (FieldCount == 0 && !bHasContext)
1310   Возвращает FCbObject()
1313 Объявляет — TCbWriter<1024> Writer;
1314 Вызывает Writer.BeginObject()
1316 Объявляет — TArray<FUtf8StringView, TInlineAllocator<16>> FieldNames;
1319 Если (!Fields->Name)
1321   Объявляет — FLogTemplateFieldIterator It(Template);
1322   Цикл — for (const FLogField* FieldsEnd = Fields + FieldCount; Fields != FieldsEnd; ++Fields, ++It)
1324     Вызывает check(It)
1325     Вызывает Fields->WriteValue(Writer.SetName(It.GetName()), Fields->Value)
1326     Если (bHasContext)
1328       Вызывает FieldNames.Emplace(It.GetName())
1331   Вызывает check(!It)
1334 Иначе
1336   Цикл — for (const FLogField* FieldsEnd = Fields + FieldCount; Fields != FieldsEnd; ++Fields)
1338     Вызывает Fields->WriteValue(Writer.SetName(Fields->Name), Fields->Value)
1339     Если (bHasContext)
1341       Вызывает FieldNames.Emplace(Fields->Name)
1346 Если (bHasContext)
1348   Объявляет — TBitArray<> ActiveContext;
1349   Объявляет — int32 ContextIndex = 0;
1352   Цикл — for (FLogContext* Node = LogContextTail; Node; Node = Node->Prev)
1354     Если (!Node->bDisabledByNewerContext)
1356       Объявляет — const FAnsiStringView NodeName = Node->Name;
1357       Вызывает ActiveContext.Add(!FieldNames.FindByPredicate([NodeName](FUtf8StringView Name) { return NodeName.Equals(Name); }))
1358       Операция — ++ContextIndex
1363   Цикл — for (FLogContext* Node = LogContextHead; Node; Node = Node->Next)
1365     Если (!Node->bDisabledByNewerContext && ActiveContext[--ContextIndex])
1367       Вызывает Writer.AddField(Node->Name, FCbFieldView(Node->Value.GetData()))
1372   Вызывает Writer.BeginArray(GLogContextsFieldName)
1373   Цикл — for (FLogContext* Node = LogContextHead; Node; Node = Node->Next)
1375     Если (!Node->bDisabledByNewerContext)
1377       Вызывает Writer.AddString(Node->Name)
1380   Вызывает Writer.EndArray()
1383 Вызывает Writer.EndObject()
1384 Возвращает Writer.Save().AsObject()
```

<a id="sym-1196846"></a>

## UE::Logging::Private::SerializeLogFields::__anon24e927180302

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1357 · function

```
UE::Logging::Private::SerializeLogFields::__anon24e927180302(FUtf8StringView Name)
```

Лямбда AST · строки 1357–1357

```
1357 Захват лямбды — [NodeName]
1357 Возвращает NodeName.Equals(Name)
```

<a id="sym-1196847"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1387 · function

```
FInlineLogTemplate UE::Logging::Private::CreateLogTemplate(const FStaticLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

Возвращает результат FInlineLogTemplate с аргументами Log.Format, {}, Fields, FieldCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1387–1390

```
1389 Возвращает FInlineLogTemplate(Log.Format, {}, Fields, FieldCount)
```

<a id="sym-1196848"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1392 · function

```
FInlineLogTemplate UE::Logging::Private::CreateLogTemplate(const FStaticLocalizedLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

Возвращает результат FInlineLogTemplate с аргументами Log.TextNamespace, Log.TextKey, Log.Format, {}, Fields, FieldCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает FInlineLogTemplate(Log.TextNamespace, Log.TextKey, Log.Format, {}, Fields, FieldCount)
```

<a id="sym-1196849"></a>

## UE::Logging::Private::CreateLogRecord

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1398 · function

```
FLogRecord UE::Logging::Private::CreateLogRecord(const FLogCategoryBase & Category,const StaticLogRecordType & Log,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1398–1418

```
1400 Ветка препроцессора — #if LOGTRACE_ENABLED
1401   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LogChannel))
1403     Вызывает EnsureLogMessageSpec(Category, Log, Log.Verbosity)
1407 Объявляет — const FInlineLogTemplate Template = CreateLogTemplate(Log, Fields, FieldCount);
1409 Объявляет — FLogRecord Record;
1410 Вызывает Record.SetUtf8Format(Log.Format)
1411 Вызывает Record.SetFields(SerializeLogFields(*Template.Get(), Fields, FieldCount))
1412 Вызывает Record.SetFile(Log.File)
1413 Вызывает Record.SetLine(Log.Line)
1414 Вызывает Record.SetCategory(Category.GetCategoryName())
1415 Вызывает Record.SetVerbosity(Log.Verbosity)
1416 Вызывает Record.SetTime(FLogTime::Now())
1417 Возвращает Record
```

<a id="sym-1196850"></a>

## UE::Logging::Private::DispatchLogRecord

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1420 · function

```
void UE::Logging::Private::DispatchLogRecord(const FLogRecord & Record)
```

AST · строки 1420–1445

```
1422 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FMsgLogf)
1424 Объявляет — FOutputDevice* OutputDevice = nullptr;
1425 Выбор ветви — switch (Record.GetVerbosity())
1427   Ветка ELogVerbosity::Error
1428   Ветка ELogVerbosity::Warning
1429   Ветка ELogVerbosity::Display
1430   Ветка ELogVerbosity::SetColor
1431     Записывает в OutputDevice значение GWarn
1432     Выходит из ближайшего цикла или switch — break;
1433   Ветка default
1434     Выходит из ближайшего цикла или switch — break;
1436 Вызывает (OutputDevice ? OutputDevice : GLog)->SerializeRecord(Record)
1438 Ветка препроцессора — #if CSV_PROFILER_STATS
1440   Если (LIKELY(!FPlatformMallocCrash::IsActive()))
1442     Вызывает CSV_CUSTOM_STAT(FMsgLogf, FMsgLogfCount, 1, ECsvCustomStatOp::Accumulate)
```

<a id="sym-1196851"></a>

## UE::Logging::Private::DispatchStaticLogRecord

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1450 · function

```
void UE::Logging::Private::DispatchStaticLogRecord(const StaticLogRecordType & Log,const FLogRecord & Record)
```

AST · строки 1450–1460

```
1452 Ветка препроцессора — #if LOGTRACE_ENABLED
1453   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LogChannel))
1455     Вызывает LogToTrace(&Log, Record)
1459 Вызывает DispatchLogRecord(Record)
```

<a id="sym-1196852"></a>

## UE::Logging::Private::LogWithFieldArray

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1463 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::LogWithFieldArray(const FLogCategoryBase & Category,const FStaticLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1463–1466

```
1465 Вызывает DispatchStaticLogRecord(Log, CreateLogRecord(Category, Log, Fields, FieldCount))
```

<a id="sym-1196853"></a>

## UE::Logging::Private::LogWithNoFields

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1468 · function

```
void UE::Logging::Private::LogWithNoFields(const FLogCategoryBase & Category,const FStaticLogRecord & Log)
```

AST · строки 1468–1473

```
1471 Объявляет — static constexpr FLogField EmptyField{};
1472 Вызывает LogWithFieldArray(Category, Log, &EmptyField, 0)
```

<a id="sym-1196854"></a>

## UE::Logging::Private::LogWithFieldArray

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1476 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::LogWithFieldArray(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1476–1482

```
1478 Объявляет — FLogRecord Record = CreateLogRecord(Category, Log, Fields, FieldCount);
1479 Вызывает Record.SetTextNamespace(Log.TextNamespace)
1480 Вызывает Record.SetTextKey(Log.TextKey)
1481 Вызывает DispatchStaticLogRecord(Log, Record)
```

<a id="sym-1196855"></a>

## UE::Logging::Private::LogWithNoFields

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1484 · function

```
void UE::Logging::Private::LogWithNoFields(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log)
```

AST · строки 1484–1489

```
1487 Объявляет — static constexpr FLogField EmptyField{};
1488 Вызывает LogWithFieldArray(Category, Log, &EmptyField, 0)
```

<a id="sym-1196856"></a>

## UE::Logging::Private::FatalLogWithFieldArray

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1494 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::FatalLogWithFieldArray(const FLogCategoryBase & Category,const FStaticLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1494–1506

```
1496 Объявляет — FLogRecord Record = CreateLogRecord(Category, Log, Fields, FieldCount);
1497 Объявляет — TStringBuilder<512> Message;
1498 Вызывает Record.FormatMessageTo(Message)
1500 Вызывает StaticFailDebug(TEXT("Fatal error:"), Log.File, Log.Line, PLATFORM_RETURN_ADDRESS(), *Message)
1502 Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
1503 Вызывает FDebug::ProcessFatalError(PLATFORM_RETURN_ADDRESS())
1505 Цикл — for (;;)
1505   Операция — ;
```

<a id="sym-1196857"></a>

## UE::Logging::Private::FatalLogWithNoFields

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1508 · function

```
void UE::Logging::Private::FatalLogWithNoFields(const FLogCategoryBase & Category,const FStaticLogRecord & Log)
```

AST · строки 1508–1513

```
1511 Объявляет — static constexpr FLogField EmptyField{};
1512 Вызывает FatalLogWithFieldArray(Category, Log, &EmptyField, 0)
```

<a id="sym-1196858"></a>

## UE::Logging::Private::FatalLogWithFieldArray

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1516 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::FatalLogWithFieldArray(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log,const FLogField * Fields,const int32 FieldCount)
```

AST · строки 1516–1528

```
1518 Объявляет — FLogRecord Record = CreateLogRecord(Category, Log, Fields, FieldCount);
1519 Объявляет — TStringBuilder<512> Message;
1520 Вызывает Record.FormatMessageTo(Message)
1522 Вызывает StaticFailDebug(TEXT("Fatal error:"), Log.File, Log.Line, PLATFORM_RETURN_ADDRESS(), *Message)
1524 Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
1525 Вызывает FDebug::ProcessFatalError(PLATFORM_RETURN_ADDRESS())
1527 Цикл — for (;;)
1527   Операция — ;
```

<a id="sym-1196859"></a>

## UE::Logging::Private::FatalLogWithNoFields

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1530 · function

```
void UE::Logging::Private::FatalLogWithNoFields(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log)
```

AST · строки 1530–1535

```
1533 Объявляет — static constexpr FLogField EmptyField{};
1534 Вызывает FatalLogWithFieldArray(Category, Log, &EmptyField, 0)
```

<a id="sym-1196860"></a>

## UE::Logging::Private::GetStaticBasicLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1546 · function

```
FLogTemplate * UE::Logging::Private::GetStaticBasicLogTemplate()
```

AST · строки 1546–1550

```
1548 Объявляет — static FInlineLogTemplate Template(GStaticBasicLogFormat);
1549 Возвращает Template.Get()
```

<a id="sym-1196861"></a>

## UE::Logging::Private::AddContextsToBasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1552 · function

```
void UE::Logging::Private::AddContextsToBasicLog(TCbWriter<512> & Writer,FAnsiStringView Ignore1,FAnsiStringView Ignore2={})
```

AST · строки 1552–1577

```
1554 Если (LogContextHead)
1557   Цикл — for (FLogContext* Node = LogContextHead; Node; Node = Node->Next)
1559     Объявляет — const FAnsiStringView Name = Node->Name;
1560     Если (!Node->bDisabledByNewerContext && !Name.Equals(Ignore1) && !Name.Equals(Ignore2))
1562       Вызывает Writer.AddField(Name, FCbFieldView(Node->Value.GetData()))
1567   Вызывает Writer.BeginArray(GLogContextsFieldName)
1568   Цикл — for (FLogContext* Node = LogContextHead; Node; Node = Node->Next)
1570     Если (!Node->bDisabledByNewerContext)
1572       Вызывает Writer.AddString(Node->Name)
1575   Вызывает Writer.EndArray()
```

<a id="sym-1196862"></a>

## UE::Logging::Private::SerializeBasicLogMessage

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1582 · function

```
FORCENOINLINE FCbObject UE::Logging::Private::SerializeBasicLogMessage(TStaticBasicLogRecordParam<FormatCharType> Log,va_list Args)
```

AST · строки 1582–1597

```
1584 Объявляет — TStringBuilderWithBuffer<FormatCharType, 512> Message;
1585 Вызывает Message.AppendV(Log.Format, Args)
1587 Объявляет — TCbWriter<512> Writer;
1588 Вызывает Writer.BeginObject()
1590 Объявляет — const FAnsiStringView MessageName = ANSITEXTVIEW("Message");
1591 Вызывает Writer.AddString(MessageName, Message)
1593 Вызывает AddContextsToBasicLog(Writer, MessageName)
1595 Вызывает Writer.EndObject()
1596 Возвращает Writer.Save().AsObject()
```

<a id="sym-1196863"></a>

## UE::Logging::Private::BasicLogV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1600 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::BasicLogV(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,va_list Args)
```

AST · строки 1600–1640

```
1602 Ветка препроцессора — #if !NO_LOGGING
1603   Ветка препроцессора — #if LOGTRACE_ENABLED
1604     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LogChannel))
1606       Вызывает EnsureLogMessageSpec(Category, Log, Verbosity)
1610   Если (GConvertBasicLogToLogRecord)
1612     Объявляет — FCbObject Fields = SerializeBasicLogMessage(Log, Args);
1614     Объявляет — FLogRecord Record;
1615     Вызывает Record.SetUtf8Format(GStaticBasicLogFormat)
1616     Вызывает Record.SetTemplate(GetStaticBasicLogTemplate())
1617     Вызывает Record.SetFields(MoveTemp(Fields))
1618     Вызывает Record.SetFile(Log.File)
1619     Вызывает Record.SetLine(Log.Line)
1620     Вызывает Record.SetCategory(Category.GetCategoryName())
1621     Вызывает Record.SetVerbosity(Verbosity)
1622     Вызывает Record.SetTime(FLogTime::Now())
1624     Вызывает DispatchStaticLogRecord(Log, Record)
1626   Иначе
1628     Ветка препроцессора — #if LOGTRACE_ENABLED
1629       Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LogChannel))
1631         Объявляет — va_list Args2;
1632         Вызывает va_copy(Args2, Args)
1633         Вызывает BasicLogToTrace(&Log, Log.Format, Args2)
1634         Вызывает va_end(Args2)
1637     Вызывает FMsg::LogV(Log.File, Log.Line, Category.GetCategoryName(), Verbosity, Log.Format, Args)
```

<a id="sym-1196864"></a>

## UE::Logging::Private::BasicLogV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1645 · function

```
requires TIsCharEncodingCompatibleWith_V<FormatCharType,UTF8CHAR> UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::BasicLogV(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase & Category,ELogVerbosity::Type Verbosity,va_list Args)
```

AST · строки 1645–1669

```
1647 Ветка препроцессора — #if !NO_LOGGING
1648   Ветка препроцессора — #if LOGTRACE_ENABLED
1649     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(LogChannel))
1651       Вызывает EnsureLogMessageSpec(Category, Log, Verbosity)
1655   Объявляет — FCbObject Fields = SerializeBasicLogMessage(Log, Args);
1657   Объявляет — FLogRecord Record;
1658   Вызывает Record.SetUtf8Format(GStaticBasicLogFormat)
1659   Вызывает Record.SetTemplate(GetStaticBasicLogTemplate())
1660   Вызывает Record.SetFields(MoveTemp(Fields))
1661   Вызывает Record.SetFile(Log.File)
1662   Вызывает Record.SetLine(Log.Line)
1663   Вызывает Record.SetCategory(Category.GetCategoryName())
1664   Вызывает Record.SetVerbosity(Verbosity)
1665   Вызывает Record.SetTime(FLogTime::Now())
1667   Вызывает DispatchStaticLogRecord(Log, Record)
```

<a id="sym-1196865"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1672 · function

```
FORCENOINLINE void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,...)
```

AST · строки 1672–1680

```
1674 Ветка препроцессора — #if !NO_LOGGING
1675   Объявляет — va_list Args;
1676   Вызывает va_start(Args, Category)
1677   Вызывает BasicLogV(Log, *Category, Verbosity, Args)
1678   Вызывает va_end(Args)
```

<a id="sym-1196866"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1682 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196867"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1683 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196868"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1684 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196869"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1685 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196870"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1686 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196871"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1687 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196872"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1688 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<TCHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196873"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1690 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196874"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1691 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196875"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1692 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196876"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1693 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196877"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1694 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196878"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1695 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196879"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1696 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<ANSICHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196880"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1698 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196881"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1699 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196882"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1700 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196883"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1701 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196884"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1702 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196885"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1703 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196886"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1704 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<UTF8CHAR> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1196887"></a>

## UE::Logging::Private::BasicFatalLogV

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1708 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::BasicFatalLogV(TStaticBasicLogRecordParam<FormatCharType> Log,void * ProgramCounter,va_list Args)
```

AST · строки 1708–1715

```
1710 Ветка препроцессора — #if !NO_LOGGING
1711   Вызывает StaticFailDebugV(TEXT("Fatal error:"), Log.File, Log.Line, ProgramCounter, Log.Format, Args)
1712   Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
1713   Вызывает FDebug::ProcessFatalError(ProgramCounter)
```

<a id="sym-1196888"></a>

## UE::Logging::Private::BasicFatalLog

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1718 · function

```
FORCENOINLINE void UE::Logging::Private::BasicFatalLog(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,...)
```

AST · строки 1718–1726

```
1720 Ветка препроцессора — #if !NO_LOGGING
1721   Объявляет — va_list Args;
1722   Вызывает va_start(Args, Category)
1723   Вызывает BasicFatalLogV(Log, PLATFORM_RETURN_ADDRESS(), Args)
1724   Вызывает va_end(Args)
```

<a id="sym-1196889"></a>

## UE::Logging::Private::BasicFatalLogWithProgramCounter

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1733 · function

```
FORCENOINLINE void UE::Logging::Private::BasicFatalLogWithProgramCounter(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,void * ProgramCounter,...)
```

AST · строки 1733–1741

```
1735 Ветка препроцессора — #if !NO_LOGGING
1736   Объявляет — va_list Args;
1737   Вызывает va_start(Args, ProgramCounter)
1738   Вызывает BasicFatalLogV(Log, ProgramCounter, Args)
1739   Вызывает va_end(Args)
```

<a id="sym-1196890"></a>

## UE::Logging::Private::GetDebugMessageLogTemplate

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1750 · function

```
FLogTemplate * UE::Logging::Private::GetDebugMessageLogTemplate()
```

AST · строки 1750–1754

```
1752 Объявляет — static FInlineLogTemplate Template(GDebugMessageLogFormat);
1753 Возвращает Template.Get()
```

<a id="sym-1196891"></a>

## UE::Logging::Private::SerializeDebugLogMessage

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1758 · function

```
FORCENOINLINE FCbObject UE::Logging::Private::SerializeDebugLogMessage(const TCHAR * Prefix,const TCHAR * Message)
```

AST · строки 1758–1772

```
1760 Объявляет — TCbWriter<512> Writer;
1761 Вызывает Writer.BeginObject()
1763 Объявляет — const FAnsiStringView PrefixName = ANSITEXTVIEW("Prefix");
1764 Вызывает Writer.AddString(PrefixName, Prefix)
1765 Объявляет — const FAnsiStringView MessageName = ANSITEXTVIEW("Message");
1766 Вызывает Writer.AddString(MessageName, Message)
1768 Вызывает AddContextsToBasicLog(Writer, MessageName, PrefixName)
1770 Вызывает Writer.EndObject()
1771 Возвращает Writer.Save().AsObject()
```

<a id="sym-1196892"></a>

## UE::Logging::Private::LogDebugMessageLine

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1776 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UE::Logging::Private::LogDebugMessageLine(const ANSICHAR * File,int32 Line,const FName & InLogName,ELogVerbosity::Type Verbosity,const TCHAR * Message,const TCHAR * Prefix)
```

AST · строки 1776–1793

```
1778 Ветка препроцессора — #if !NO_LOGGING
1779   Объявляет — FCbObject Fields = SerializeDebugLogMessage(Prefix, Message);
1781   Объявляет — FLogRecord Record;
1782   Вызывает Record.SetUtf8Format(GDebugMessageLogFormat)
1783   Вызывает Record.SetTemplate(GetDebugMessageLogTemplate())
1784   Вызывает Record.SetFields(MoveTemp(Fields))
1785   Вызывает Record.SetFile(File)
1786   Вызывает Record.SetLine(Line)
1787   Вызывает Record.SetCategory(InLogName)
1788   Вызывает Record.SetVerbosity(Verbosity)
1789   Вызывает Record.SetTime(FLogTime::Now())
1791   Вызывает DispatchLogRecord(Record)
```

<a id="sym-1196893"></a>

## UE::DispatchDynamicLogRecord

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1801 · function

```
void UE::DispatchDynamicLogRecord(const FLogRecord & Record)
```

Передаёт управление Logging::Private::DispatchLogRecord с аргументами Record. Сам вызов записан как отдельная инструкция.

AST · строки 1801–1804

```
1803 Вызывает Logging::Private::DispatchLogRecord(Record)
```

<a id="sym-1196894"></a>

## UE::VisitLogContext

Source/Runtime/Core/Private/Logging/StructuredLog.cpp, строка 1806 · function

```
void UE::VisitLogContext(TFunctionRef<void (const FCbField &)> Visitor)
```

AST · строки 1806–1818

```
1808 Объявляет — using namespace UE::Logging::Private;
1809 Цикл — for (const FLogContext* Node = LogContextHead; Node; Node = Node->Next)
1811   Если (!Node->bDisabledByNewerContext)
1813     Объявляет — TCbWriter<256> Writer;
1814     Вызывает Writer.AddField(Node->Name, FCbFieldView(Node->Value.GetData()))
1815     Вызывает Visitor(Writer.Save())
```

<a id="sym-1196895"></a>

## FTokenizedMessage::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 13 · function

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::Create(EMessageSeverity::Type InSeverity,const FText & InMessageText)
```

AST · строки 13–23

```
15 Объявляет — TSharedRef<FTokenizedMessage> Message = MakeShared<FTokenizedMessage>(FPrivateToken());
16 Вызывает Message->SetSeverity( InSeverity )
17 Вызывает Message->AddToken( FSeverityToken::Create(InSeverity) )
18 Если (!InMessageText.IsEmpty())
20   Вызывает Message->AddToken( FTextToken::Create(InMessageText) )
22 Возвращает Message
```

<a id="sym-1196896"></a>

## FTokenizedMessage::Clone

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 25 · function

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::Clone() const
```

AST · строки 25–30

```
27 Объявляет — TSharedRef<FTokenizedMessage> Message = MakeShared<FTokenizedMessage>(FPrivateToken());
28 Записывает в *Message значение *this
29 Возвращает Message
```

<a id="sym-1196897"></a>

## FTokenizedMessage::ToText

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 32 · function

```
FText FTokenizedMessage::ToText() const
```

AST · строки 32–68

```
34 Объявляет — FText OutMessage;
35 Объявляет — int32 TokenIndex = 0;
38 Если (MessageTokens.Num() > 0 && MessageTokens[0]->GetType() == EMessageToken::Severity)
40   Объявляет — TSharedRef<FSeverityToken> SeverityToken = StaticCastSharedRef<FSeverityToken>(MessageTokens[0]);
41   Если (SeverityToken->GetSeverity() != Severity)
43     Записывает в OutMessage значение FText::Format(LOCTEXT("SeverityMessageTokenFormatter", "{0}:"), FTokenizedMessage::GetSeverityText(Severity))
47   Записывает в TokenIndex значение 1
49 Иначе
51   Записывает в OutMessage значение FTokenizedMessage::GetSeverityText( Severity )
55 Цикл — for(; TokenIndex < MessageTokens.Num(); TokenIndex++)
57   Если ( !OutMessage.IsEmpty() )
59     Записывает в OutMessage значение FText::Format( LOCTEXT("AggregateMessageTokenFormatter", "{0} {1}"), OutMessage, MessageTokens[TokenIndex]->ToText() )
61   Иначе
63     Записывает в OutMessage значение MessageTokens[TokenIndex]->ToText()
67 Возвращает OutMessage
```

<a id="sym-1196898"></a>

## FTokenizedMessage::GetSeverityText

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 70 · function

```
FText FTokenizedMessage::GetSeverityText(EMessageSeverity::Type InSeverity)
```

AST · строки 70–85

```
72 Выбор ветви — switch (InSeverity)
74   Ветка EMessageSeverity::Error
75     Возвращает LOCTEXT("Error", "Error")
76   Ветка EMessageSeverity::PerformanceWarning
77     Возвращает LOCTEXT("PerfWarning", "Performance Warning")
78   Ветка EMessageSeverity::Warning
79     Возвращает LOCTEXT("Warning", "Warning")
80   Ветка EMessageSeverity::Info
81     Возвращает LOCTEXT("Info", "Info")
82   Ветка default
83     Возвращает FText::GetEmpty()
```

<a id="sym-1196899"></a>

## FTokenizedMessage::GetSeverityIconName

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 87 · function

```
FName FTokenizedMessage::GetSeverityIconName(EMessageSeverity::Type InSeverity)
```

AST · строки 87–109

```
89 Объявляет — FName SeverityIconName;
90 Выбор ветви — switch (InSeverity)
92   Ветка EMessageSeverity::Error
93     Записывает в SeverityIconName значение "Icons.ErrorWithColor"
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EMessageSeverity::PerformanceWarning
96     Записывает в SeverityIconName значение "Icons.WarningWithColor"
97     Выходит из ближайшего цикла или switch — break;
98   Ветка EMessageSeverity::Warning
99     Записывает в SeverityIconName значение "Icons.WarningWithColor"
100     Выходит из ближайшего цикла или switch — break;
101   Ветка EMessageSeverity::Info
102     Записывает в SeverityIconName значение "Icons.BulletPoint"
103     Выходит из ближайшего цикла или switch — break;
104   Ветка default
106     Выходит из ближайшего цикла или switch — break;
108 Возвращает SeverityIconName
```

<a id="sym-1196900"></a>

## FTokenizedMessage::GetIdentifier

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 111 · function

```
FName FTokenizedMessage::GetIdentifier() const
```

AST · строки 111–114

```
113 Возвращает Identifier
```

<a id="sym-1196901"></a>

## FTokenizedMessage::SetIdentifier

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 116 · function

```
void FTokenizedMessage::SetIdentifier(FName InIdentifier)
```

Выполняет присваивание Identifier из InIdentifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в Identifier значение InIdentifier
```

<a id="sym-1196902"></a>

## FTokenizedMessage::GetIndentationLevel

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 121 · function

```
int32 FTokenizedMessage::GetIndentationLevel() const
```

AST · строки 121–124

```
123 Возвращает IndentationLevel
```

<a id="sym-1196903"></a>

## FTokenizedMessage::SetIndentationLevel

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 126 · function

```
void FTokenizedMessage::SetIndentationLevel(int32 Level)
```

AST · строки 126–129

```
128 Записывает в IndentationLevel значение FMath::Max(Level, 0)
```

<a id="sym-1196904"></a>

## FTokenizedMessage::AddToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 131 · function

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::AddToken(const TSharedRef<IMessageToken> & InToken)
```

AST · строки 131–135

```
133 Вызывает MessageTokens.Add( InToken )
134 Возвращает AsShared()
```

<a id="sym-1196905"></a>

## FTokenizedMessage::AddText

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 137 · function

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::AddText(const FText & InText)
```

AST · строки 137–141

```
139 Вызывает MessageTokens.Add(FTextToken::Create(InText))
140 Возвращает AsShared()
```

<a id="sym-1196906"></a>

## FTokenizedMessage::SetMessageLink

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 144 · function

```
void FTokenizedMessage::SetMessageLink(const TSharedRef<IMessageToken> & InToken)
```

Выполняет присваивание MessageLink из InToken. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в MessageLink значение InToken
```

<a id="sym-1196907"></a>

## FTokenizedMessage::SetSeverity

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 149 · function

```
void FTokenizedMessage::SetSeverity(const EMessageSeverity::Type InSeverity)
```

AST · строки 149–163

```
151 Если (Severity != InSeverity)
153   Если (MessageTokens.Num() > 0 && MessageTokens[0]->GetType() == EMessageToken::Severity)
155     Если (TSharedRef<FSeverityToken> SeverityToken = StaticCastSharedRef<FSeverityToken>(MessageTokens[0]); SeverityToken->GetSeverity() == Severity)
158       Записывает в MessageTokens[0] значение FSeverityToken::Create(InSeverity)
161   Записывает в Severity значение InSeverity
```

<a id="sym-1196908"></a>

## FTokenizedMessage::GetSeverity

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 165 · function

```
EMessageSeverity::Type FTokenizedMessage::GetSeverity() const
```

AST · строки 165–168

```
167 Возвращает Severity
```

<a id="sym-1196909"></a>

## FTokenizedMessage::GetMessageTokens

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 170 · function

```
const TArray<TSharedRef<IMessageToken>> & FTokenizedMessage::GetMessageTokens() const
```

Границы Ctags · строки 170–173

```
172 Возвращает MessageTokens
```

<a id="sym-1196910"></a>

## FTokenizedMessage::GetMessageLink

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 175 · function

```
TSharedPtr<IMessageToken> FTokenizedMessage::GetMessageLink() const
```

AST · строки 175–178

```
177 Возвращает MessageLink
```

<a id="sym-1196911"></a>

## FTextToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 180 · function

```
TSharedRef<FTextToken> FTextToken::Create(const FText & InMessage,bool InIsSourceLinkOnLeft)
```

AST · строки 180–183

```
182 Возвращает MakeShared<FTextToken>(FPrivateToken(), InMessage, InIsSourceLinkOnLeft)
```

<a id="sym-1196912"></a>

## FDynamicTextToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 185 · function

```
TSharedRef<FDynamicTextToken> FDynamicTextToken::Create(const TAttribute<FText> & InMessage)
```

AST · строки 185–188

```
187 Возвращает MakeShared<FDynamicTextToken>(FPrivateToken(), InMessage)
```

<a id="sym-1196913"></a>

## FImageToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 190 · function

```
TSharedRef<FImageToken> FImageToken::Create(const FName & InImageName)
```

AST · строки 190–193

```
192 Возвращает MakeShared<FImageToken>(FPrivateToken(), InImageName)
```

<a id="sym-1196914"></a>

## FSeverityToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 195 · function

```
TSharedRef<FSeverityToken> FSeverityToken::Create(EMessageSeverity::Type InSeverity)
```

AST · строки 195–198

```
197 Возвращает MakeShared<FSeverityToken>(FPrivateToken(), InSeverity)
```

<a id="sym-1196915"></a>

## FURLToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 200 · function

```
TSharedRef<FURLToken> FURLToken::Create(const FString & InURL,const FText & InMessage)
```

AST · строки 200–203

```
202 Возвращает MakeShared<FURLToken>(FPrivateToken(), InURL, InMessage)
```

<a id="sym-1196916"></a>

## FURLToken::VisitURL

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 205 · function

```
void FURLToken::VisitURL(const TSharedRef<IMessageToken> & Token,FString InURL)
```

Передаёт управление FPlatformProcess::LaunchURL с аргументами *InURL, NULL, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает FPlatformProcess::LaunchURL(*InURL, NULL, NULL)
```

<a id="sym-1196917"></a>

## FURLToken::FURLToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 210 · function

```
FURLToken::FURLToken(const FString & InURL,const FText & InMessage)
```

AST · строки 210–224

```
212 Записывает в URL значение InURL
214 Если ( !InMessage.IsEmpty() )
216   Записывает в CachedText значение InMessage
218 Иначе
220   Записывает в CachedText значение NSLOCTEXT("Core.MessageLog", "DefaultHelpURLLabel", "Help")
223 Записывает в MessageTokenActivated значение FOnMessageTokenActivated::CreateStatic(&FURLToken::VisitURL, URL)
```

<a id="sym-1196918"></a>

## FAssetNameToken::FindAsset

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 228 · function

```
void FAssetNameToken::FindAsset(const TSharedRef<IMessageToken> & Token,FString InAssetName)
```

AST · строки 228–234

```
230 Если (GotoAsset.IsBound())
232   Вызывает GotoAsset.Execute(InAssetName)
```

<a id="sym-1196919"></a>

## FAssetNameToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 236 · function

```
TSharedRef<FAssetNameToken> FAssetNameToken::Create(const FString & InAssetName,const FText & InMessage)
```

AST · строки 236–239

```
238 Возвращает MakeShared<FAssetNameToken>(FPrivateToken(), InAssetName, InMessage)
```

<a id="sym-1196920"></a>

## FAssetNameToken::FAssetNameToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 241 · function

```
FAssetNameToken::FAssetNameToken(const FString & InAssetName,const FText & InMessage)
```

AST · строки 241–254

```
242 Инициализирует — : AssetName(InAssetName)
244 Если ( !InMessage.IsEmpty() )
246   Записывает в CachedText значение InMessage
248 Иначе
250   Записывает в CachedText значение FText::FromString( AssetName )
253 Записывает в MessageTokenActivated значение FOnMessageTokenActivated::CreateStatic(&FAssetNameToken::FindAsset, AssetName)
```

<a id="sym-1196921"></a>

## FDocumentationToken::FDocumentationToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 256 · function

```
FDocumentationToken::FDocumentationToken(const FString & InDocumentationLink,const FString & InPreviewExcerptLink,const FString & InPreviewExcerptName)
```

AST · строки 256–265

```
257 Инициализирует — : DocumentationLink(InDocumentationLink) , PreviewExcerptLink(InPreviewExcerptLink) , PreviewExcerptName(InPreviewExcerptName)
261 Если (!PreviewExcerptName.IsEmpty())
263   Записывает в DocumentationLink значение DocumentationLink + "#" + PreviewExcerptName.ToLower()
```

<a id="sym-1196922"></a>

## FActionToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 267 · function

```
TSharedRef<FActionToken> FActionToken::Create(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,bool bInSingleUse)
```

AST · строки 267–270

```
269 Возвращает MakeShared<FActionToken>(FPrivateToken(), InActionName, InActionDescription, InAction, bInSingleUse)
```

<a id="sym-1196923"></a>

## FActionToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 272 · function

```
TSharedRef<FActionToken> FActionToken::Create(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,const FCanExecuteActionToken & InCanExecuteAction,bool bInSingleUse)
```

AST · строки 272–275

```
274 Возвращает MakeShared<FActionToken>(FPrivateToken(), InActionName, InActionDescription, InAction, InCanExecuteAction, bInSingleUse)
```

<a id="sym-1196924"></a>

## FTutorialToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 277 · function

```
TSharedRef<FTutorialToken> FTutorialToken::Create(const FString & TutorialAssetName)
```

AST · строки 277–280

```
279 Возвращает MakeShared<FTutorialToken>(FPrivateToken(), TutorialAssetName)
```

<a id="sym-1196925"></a>

## FDocumentationToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 282 · function

```
TSharedRef<FDocumentationToken> FDocumentationToken::Create(const FString & InDocumentationLink,const FString & InPreviewExcerptLink,const FString & InPreviewExcerptName)
```

AST · строки 282–285

```
284 Возвращает MakeShared<FDocumentationToken>(FPrivateToken(), InDocumentationLink, InPreviewExcerptLink, InPreviewExcerptName)
```

<a id="sym-1196926"></a>

## FActorToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 289 · function

```
TSharedRef<FActorToken> FActorToken::Create(const FString & InActorPath,const FGuid & InActorGuid,const FText & InMessage)
```

AST · строки 289–292

```
291 Возвращает MakeShared<FActorToken>(FPrivateToken(), InActorPath, InActorGuid, InMessage)
```

<a id="sym-1196927"></a>

## FActorToken::FActorToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 294 · function

```
FActorToken::FActorToken(const FString & InActorPath,const FGuid & InActorGuid,const FText & InMessage)
```

AST · строки 294–305

```
295 Инициализирует — : ActorPath(InActorPath), ActorGuid(InActorGuid)
297 Если (!InMessage.IsEmpty())
299   Записывает в CachedText значение InMessage
301 Иначе
303   Записывает в CachedText значение FText::FromString(ActorPath)
```

<a id="sym-1196928"></a>

## FActorToken::GetOnMessageTokenActivated

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 307 · function

```
const FOnMessageTokenActivated & FActorToken::GetOnMessageTokenActivated() const
```

Границы Ctags · строки 307–317

```
309 Если (MessageTokenActivated.IsBound())
311   Возвращает MessageTokenActivated
313 Иначе
315   Возвращает DefaultMessageTokenActivated
```

<a id="sym-1196929"></a>

## FFixToken::Create

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 319 · function

```
TSharedRef<FFixToken> FFixToken::Create(const FText & InName,TSharedRef<UE::DataValidation::IFixer> InFixer,int32 InFixIndex)
```

AST · строки 319–322

```
321 Возвращает MakeShared<FFixToken>(FPrivateToken(), InName, MoveTemp(InFixer), InFixIndex)
```

<a id="sym-1196930"></a>

## FFixToken::FFixToken

Source/Runtime/Core/Private/Logging/TokenizedMessage.cpp, строка 324 · function

```
FFixToken::FFixToken(const FText & InName,TSharedPtr<UE::DataValidation::IFixer> InFixer,int32 InFixIndex)
```

AST · строки 324–329

```
325 Инициализирует — : Fixer(MoveTemp(InFixer)) , FixIndex(InFixIndex)
328 Записывает в CachedText значение InName.IsEmpty() ? LOCTEXT("FixLabelEmpty", "Fix Issue") : InName
```

<a id="sym-1196931"></a>

## FCocoaRunLoopTask::FCocoaRunLoopTask

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 55 · function

```
FCocoaRunLoopTask::FCocoaRunLoopTask(dispatch_block_t InBlock,NSArray * InModes)
```

AST · строки 55–60

```
56 Инициализирует — : Block(Block_copy(InBlock)) , Modes([InModes retain])
58 Пустое тело функции.
```

<a id="sym-1196932"></a>

## FCocoaRunLoopTask::~FCocoaRunLoopTask

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 62 · function

```
FCocoaRunLoopTask::~FCocoaRunLoopTask()
```

AST с фрагментами · строки 62–66

```
64 Фрагмент с неоднозначным синтаксисом — [Modes release]
64 Операция — ;
65 Вызывает Block_release(Block)
```

<a id="sym-1196933"></a>

## FCocoaRunLoopSource::RegisterMainRunLoop

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 75 · function

```
void FCocoaRunLoopSource::RegisterMainRunLoop(CFRunLoopRef RunLoop)
```

AST · строки 75–79

```
77 Вызывает check(!MainRunLoopSource)
78 Записывает в MainRunLoopSource значение new FCocoaRunLoopSource(RunLoop)
```

<a id="sym-1196934"></a>

## FCocoaRunLoopSource::RegisterGameRunLoop

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 81 · function

```
void FCocoaRunLoopSource::RegisterGameRunLoop(CFRunLoopRef RunLoop)
```

AST · строки 81–85

```
83 Вызывает check(!GameRunLoopSource)
84 Записывает в GameRunLoopSource значение new FCocoaRunLoopSource(RunLoop)
```

<a id="sym-1196935"></a>

## FCocoaRunLoopSource::GetMainRunLoopSource

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 87 · function

```
FCocoaRunLoopSource & FCocoaRunLoopSource::GetMainRunLoopSource(void)
```

Границы Ctags · строки 87–91

```
89 Вызывает check(MainRunLoopSource)
90 Возвращает *MainRunLoopSource
```

<a id="sym-1196936"></a>

## FCocoaRunLoopSource::GetGameRunLoopSource

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 93 · function

```
FCocoaRunLoopSource & FCocoaRunLoopSource::GetGameRunLoopSource(void)
```

Границы Ctags · строки 93–97

```
95 Вызывает check(GameRunLoopSource)
96 Возвращает *GameRunLoopSource
```

<a id="sym-1196937"></a>

## FCocoaRunLoopSource::Schedule

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 99 · function

```
void FCocoaRunLoopSource::Schedule(dispatch_block_t InBlock,NSArray * InModes)
```

AST с фрагментами · строки 99–109

```
101 Фрагмент с неоднозначным синтаксисом — for (NSString* Mode in InModes) { Register((CFStringRef)Mode); } Tasks.Push(new FCocoaRunLoopTask(InBlock, InModes)); CFDictionaryApplyFunction(SourceDictionary, &FCocoaRunLoopSource::SignalFunction, nullptr);
```

<a id="sym-1196938"></a>

## FCocoaRunLoopSource::Wake

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 111 · function

```
void FCocoaRunLoopSource::Wake(void)
```

Передаёт управление CFRunLoopWakeUp с аргументами TargetRunLoop. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает CFRunLoopWakeUp(TargetRunLoop)
```

<a id="sym-1196939"></a>

## FCocoaRunLoopSource::Process

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 116 · function

```
void FCocoaRunLoopSource::Process(CFStringRef Mode)
```

AST с фрагментами · строки 116–137

```
118 Вызывает Tasks.PopAll(OutstandingTasks)
120 Объявляет — bool bDone = false;
121 Цикл с условием — while (!bDone)
123   Записывает в bDone значение true
124   Цикл — for (uint32 i = 0; i < OutstandingTasks.Num(); i++)
126     Объявляет — FCocoaRunLoopTask* Task = OutstandingTasks[i];
127     Фрагмент с неоднозначным синтаксисом — if (Task && [Task->Modes containsObject:(NSString*)Mode]) { OutstandingTasks.RemoveAt(i); Task->Block(); delete Task; bDone = false; break; }
```

<a id="sym-1196940"></a>

## FCocoaRunLoopSource::FCocoaRunLoopSource

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 140 · function

```
FCocoaRunLoopSource::FCocoaRunLoopSource(CFRunLoopRef RunLoop)
```

AST · строки 140–155

```
141 Инициализирует — : TargetRunLoop(RunLoop) , SourceDictionary(CFDictionaryCreateMutable(nullptr, 0, &kCFTypeDictionaryKeyCallBacks, &kCFTypeDictionaryValueCallBacks))
144 Вызывает check(TargetRunLoop)
147 Вызывает Register(kCFRunLoopDefaultMode)
148 Вызывает Register((CFStringRef)NSModalPanelRunLoopMode)
149 Вызывает Register((CFStringRef)UnrealNilEventMode)
150 Вызывает Register((CFStringRef)UnrealShowEventMode)
151 Вызывает Register((CFStringRef)UnrealResizeEventMode)
152 Вызывает Register((CFStringRef)UnrealFullscreenEventMode)
153 Вызывает Register((CFStringRef)UnrealCloseEventMode)
154 Вызывает Register((CFStringRef)UnrealIMEEventMode)
```

<a id="sym-1196941"></a>

## FCocoaRunLoopSource::~FCocoaRunLoopSource

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 157 · function

```
FCocoaRunLoopSource::~FCocoaRunLoopSource()
```

AST · строки 157–170

```
159 Если ( MainRunLoopSource == this )
161   Записывает в MainRunLoopSource значение nullptr
163 Иначе
163   Если ( GameRunLoopSource == this )
165     Записывает в GameRunLoopSource значение nullptr
168 Вызывает CFDictionaryApplyFunction(SourceDictionary, &FCocoaRunLoopSource::ShutdownFunction, TargetRunLoop)
169 Вызывает CFRelease(SourceDictionary)
```

<a id="sym-1196942"></a>

## FCocoaRunLoopSource::Register

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 172 · function

```
void FCocoaRunLoopSource::Register(CFStringRef Mode)
```

AST с фрагментами · строки 172–195

```
174 Если (CFDictionaryContainsKey(SourceDictionary, Mode) == false)
176   Объявляет — CFRunLoopSourceContext Context;
177   Объявляет — FCocoaRunLoopSourceInfo* Info = [[FCocoaRunLoopSourceInfo alloc] initWithSource:this]; FMemory::Memzero(Context);
179   Записывает в Context.version значение 0
180   Записывает в Context.info значение Info
181   Записывает в Context.retain значение CFRetain
182   Записывает в Context.release значение CFRelease
183   Записывает в Context.copyDescription значение CFCopyDescription
184   Записывает в Context.equal значение CFEqual
185   Записывает в Context.hash значение CFHash
186   Записывает в Context.schedule значение &FCocoaRunLoopSource::Schedule
187   Записывает в Context.cancel значение &FCocoaRunLoopSource::Cancel
188   Записывает в Context.perform значение &FCocoaRunLoopSource::Perform
190   Объявляет — CFRunLoopSourceRef Source = CFRunLoopSourceCreate(nullptr, 0, &Context);
191   Вызывает CFDictionaryAddValue(SourceDictionary, Mode, Source)
192   Вызывает CFRunLoopAddSource(TargetRunLoop, Source, Mode)
193   Вызывает CFRelease(Source)
```

<a id="sym-1196943"></a>

## FCocoaRunLoopSource::SignalFunction

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 197 · function

```
void FCocoaRunLoopSource::SignalFunction(const void * Key,const void * Value,void * Context)
```

AST · строки 197–204

```
199 Объявляет — CFRunLoopSourceRef RunLoopSource = (CFRunLoopSourceRef)Value;
200 Если (RunLoopSource)
202   Вызывает CFRunLoopSourceSignal(RunLoopSource)
```

<a id="sym-1196944"></a>

## FCocoaRunLoopSource::ShutdownFunction

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 205 · function

```
void FCocoaRunLoopSource::ShutdownFunction(const void * Key,const void * Value,void * Context)
```

AST · строки 205–212

```
207 Объявляет — CFRunLoopRef RunLoop = static_cast<CFRunLoopRef>(Context);
208 Если (RunLoop)
210   Вызывает CFRunLoopRemoveSource(RunLoop, (CFRunLoopSourceRef)Value, (CFStringRef)Key)
```

<a id="sym-1196945"></a>

## FCocoaRunLoopSource::Schedule

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 213 · function

```
void FCocoaRunLoopSource::Schedule(void * Info,CFRunLoopRef RunLoop,CFStringRef Mode)
```

AST с фрагментами · строки 213–220

```
215 Объявляет — FCocoaRunLoopSourceInfo* Source = static_cast<FCocoaRunLoopSourceInfo*>(Info);
216 Если (Source)
218   Фрагмент с неоднозначным синтаксисом — [Source scheduleOn:RunLoop inMode:Mode]
218   Операция — ;
```

<a id="sym-1196946"></a>

## FCocoaRunLoopSource::Cancel

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 221 · function

```
void FCocoaRunLoopSource::Cancel(void * Info,CFRunLoopRef RunLoop,CFStringRef Mode)
```

AST с фрагментами · строки 221–228

```
223 Объявляет — FCocoaRunLoopSourceInfo* Source = static_cast<FCocoaRunLoopSourceInfo*>(Info);
224 Если (Source)
226   Фрагмент с неоднозначным синтаксисом — [Source cancelFrom:RunLoop inMode:Mode]
226   Операция — ;
```

<a id="sym-1196947"></a>

## FCocoaRunLoopSource::Perform

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 229 · function

```
void FCocoaRunLoopSource::Perform(void * Info)
```

AST с фрагментами · строки 229–236

```
231 Объявляет — FCocoaRunLoopSourceInfo* Source = static_cast<FCocoaRunLoopSourceInfo*>(Info);
232 Если (Source)
234   Фрагмент с неоднозначным синтаксисом — [Source perform]
234   Операция — ;
```

<a id="sym-1196948"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 259 · prototype

```
check(InSource)
```

Вхождение вызова · строки 259–259

```
259 В теле другой функции вызывается check(InSource). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1196949"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 268 · prototype

```
check(Source)
```

Вхождение вызова · строки 268–268

```
268 В теле другой функции вызывается check(Source). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1196950"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 293 · prototype

```
check(Source)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1188.md#sym-1187995) · [строка 1007](symbols-1190.md#sym-1189233) · [строка 1102](symbols-1190.md#sym-1189234) · [строка 1992](symbols-1190.md#sym-1189451)

<a id="sym-1196951"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 294 · prototype

```
check(RunLoop)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1188.md#sym-1187995) · [строка 1007](symbols-1190.md#sym-1189233) · [строка 1102](symbols-1190.md#sym-1189234) · [строка 1992](symbols-1190.md#sym-1189451)

<a id="sym-1196952"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 295 · prototype

```
check(Mode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1188.md#sym-1187995) · [строка 1007](symbols-1190.md#sym-1189233) · [строка 1102](symbols-1190.md#sym-1189234) · [строка 1992](symbols-1190.md#sym-1189451)

<a id="sym-1196953"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 296 · prototype

```
check(CFEqual (RunLoop,CFRunLoopGetCurrent ()))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1188.md#sym-1187995) · [строка 1007](symbols-1190.md#sym-1189233) · [строка 1102](symbols-1190.md#sym-1189234) · [строка 1992](symbols-1190.md#sym-1189451)

<a id="sym-1196954"></a>

## check

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 298 · prototype

```
check(CFEqual (CurrentMode,Mode))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 84](symbols-1188.md#sym-1187995) · [строка 1007](symbols-1190.md#sym-1189233) · [строка 1102](symbols-1190.md#sym-1189234) · [строка 1992](symbols-1190.md#sym-1189451)

<a id="sym-1196955"></a>

## CFRelease

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 300 · prototype

```
CFRelease(CurrentMode)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 244](symbols-1189.md#sym-1188230)

<a id="sym-1196956"></a>

## pthread_self

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 365 · prototype

```
pthread_getschedparam (,& Policy,& Sched) pthread_self()
```

[Одноимённые определения макроса](macros.md#macro-2335)

Комментарий исходника

```
Read the current policy
```

<a id="sym-1196957"></a>

## pthread_self

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 369 · prototype

```
pthread_setschedparam (,Policy,& Sched) pthread_self()
```

[Одноимённые определения макроса](macros.md#macro-2335)

<a id="sym-1196958"></a>

## PerformBlockOnThread

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 412 · function

```
void PerformBlockOnThread(FCocoaRunLoopSource & ThreadSource,dispatch_block_t Block,NSArray * SendModes,NSString * WaitMode,bool const bWait)
```

AST с фрагментами · строки 412–457

```
415 Если ( bWait )
418   Объявляет — dispatch_block_t CopiedBlock = Block_copy(Block);
419   Объявляет — dispatch_semaphore_t Semaphore = dispatch_semaphore_create(0);
420   Объявляет — NSString* ThreadInstigatorWaitMode = [WaitMode retain];
421   Объявляет — dispatch_block_t ExecuteBlock = ^{ NSString* SavedInstigatorWaitMode = GThreadInstigatorWaitMode;
423   Записывает в GThreadInstigatorWaitMode значение ThreadInstigatorWaitMode
424   Вызывает CopiedBlock()
425   Если (GThreadInstigatorWaitMode)
427     Фрагмент с неоднозначным синтаксисом — [GThreadInstigatorWaitMode release]
427     Операция — ;
429   Записывает в GThreadInstigatorWaitMode значение SavedInstigatorWaitMode
430   Вызывает dispatch_semaphore_signal(Semaphore)
431 Операция — ;
435 Если (GThreadInstigatorWaitMode && ![SendModes containsObject:GThreadInstigatorWaitMode]) { ThreadSource.Schedule(ExecuteBlock, [SendModes arrayByAddingObject:GThreadInstigatorWaitMode]); }
439   Операция — else { ThreadSource.Schedule(ExecuteBlock, SendModes)
```

<a id="sym-1196959"></a>

## MainThreadCall

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 459 · function

```
void MainThreadCall(dispatch_block_t Block,bool const bWait,NSString * WaitMode)
```

AST с фрагментами · строки 459–474

```
461 Если ( [NSThread mainThread] != [NSThread currentThread] ) { if (bWait && CVarMacCocoaThreadIgnoreWaitMode.GetValueOnAnyThread()) { WaitMode = NSDefaultRunLoopMode; } FCocoaRunLoopSource& MainRunLoopSource = FCocoaRunLoopSource::GetMainRunLoopSource(); PerformBlockOnThread(MainRunLoopSource, Block, @[ NSDefaultRunLoopMode, NSModalPanelRunLoopMode, NSEventTrackingRunLoopMode ], WaitMode, bWait); }
470   Операция — else { Block(); }
```

<a id="sym-1196960"></a>

## GameThreadCall

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 476 · function

```
void GameThreadCall(dispatch_block_t Block,bool const bWait,NSArray * SendModes)
```

AST с фрагментами · строки 476–487

```
478 Если ( [NSThread gameThread] != [NSThread currentThread] ) { FCocoaRunLoopSource& GameRunLoopSource = FCocoaRunLoopSource::GetGameRunLoopSource(); PerformBlockOnThread(GameRunLoopSource, Block, SendModes, NSDefaultRunLoopMode, bWait); }
483   Операция — else { Block(); }
```

<a id="sym-1196961"></a>

## RegisterCurrentThreadAsMain

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 489 · function

```
void RegisterCurrentThreadAsMain()
```

AST · строки 489–495

```
491 Записывает в GMacMainThreadId значение FPlatformTLS::GetCurrentThreadId()
492 Ветка препроцессора — #if MAC_SEPARATE_GAME_THREAD
493   Вызывает FCocoaRunLoopSource::RegisterMainRunLoop(CFRunLoopGetCurrent())
```

<a id="sym-1196962"></a>

## RunGameThread

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 497 · function

```
void RunGameThread(id Target,SEL Selector)
```

AST с фрагментами · строки 497–520

```
499 Операция — SCOPED_AUTORELEASE_POOL
502 Операция — [[NSProcessInfo processInfo] disableSuddenTermination]; RegisterCurrentThreadAsMain();
506 Ветка препроцессора — #if MAC_SEPARATE_GAME_THREAD
508   Объявляет — FCocoaGameThread* GameThread = [[FCocoaGameThread alloc] initWithTarget:Target selector:Selector object:nil]; [GameThread setStackSize:GAME_THREAD_STACK_SIZE]; [GameThread start]; [GameThread setName:@"GameThread"]; #else [Target performSelector:Selector withObject:nil]; if (IsEngineExitRequested()) { [NSApp replyToApplicationShouldTerminate:YES]; }
```

<a id="sym-1196963"></a>

## ProcessGameThreadEvents

Source/Runtime/Core/Private/Mac/CocoaThread.cpp, строка 522 · function

```
void ProcessGameThreadEvents(void)
```

AST с фрагментами · строки 522–540

```
524 Операция — SCOPED_AUTORELEASE_POOL
525 Ветка препроцессора — #if MAC_SEPARATE_GAME_THREAD
527   Объявляет — CFRunLoopRef RunLoop = CFRunLoopGetCurrent();
528   Вызывает CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0, false)
529   Ветка препроцессора — #else
530   Фрагмент с неоднозначным синтаксисом — while( NSEvent *Event = [NSApp nextEventMatchingMask: NSAnyEventMask untilDate: nil inMode: NSDefaultRunLoopMode dequeue: true] ) { // Either the windowNumber is 0 or the window must be valid for the event to be processed. // Processing events with a windowNumber but no window will crash inside sendEvent as it will try to send to a destructed window. if ([Event windowNumber] == 0 || [Event window] != nil) { [NSApp sendEvent: Event]; } }
```

<a id="sym-1196964"></a>

## FMacErrorOutputDevice::FMacErrorOutputDevice

Source/Runtime/Core/Private/Mac/MacErrorOutputDevice.cpp, строка 14 · function

```
FMacErrorOutputDevice::FMacErrorOutputDevice()
```

AST · строки 14–16

```
15 Инициализирует — : ErrorPos(0)
16 Пустое тело функции.
```

<a id="sym-1196965"></a>

## FMacErrorOutputDevice::Serialize

Source/Runtime/Core/Private/Mac/MacErrorOutputDevice.cpp, строка 18 · function

```
void FMacErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 18–75

```
20 Вызывает UE_DEBUG_BREAK()
22 Если ( !GIsCriticalError )
25   Записывает в GIsCriticalError значение 1
26   Объявляет — TCHAR ErrorBuffer[1024];
27   Записывает в ErrorBuffer[0] значение 0
29   Если ( FApp::IsUnattended() == false )
31     Вызывает UE_LOGFMT(LogMac, Error, "appError called: {Msg}", Msg )
34   Иначе
36     Вызывает UE_LOGFMT(LogMac, Error, "appError called: {Msg}", Msg )
41   Если (FCString::Strncmp(GErrorHist, Msg, FMath::Min<int32>(UE_ARRAY_COUNT(GErrorHist), FCString::Strlen(Msg))))
43     Вызывает FCString::Strncpy(GErrorHist, Msg, UE_ARRAY_COUNT(GErrorHist) - 5)
44     Вызывает FCString::StrncatTruncateDest(GErrorHist, UE_ARRAY_COUNT(GErrorHist), TEXT("\r\n\r\n"))
46   Записывает в ErrorPos значение FCString::Strlen(GErrorHist)
48 Иначе
50   Вызывает UE_LOGF(LogMac, Error, "Error reentered: %ls", Msg )
53 Если ( GIsGuarded )
56   Ветка препроцессора — #if PLATFORM_EXCEPTIONS_DISABLED
57     Вызывает UE_DEBUG_BREAK()
59   Объявляет — void* ErrorProgramCounter = GetErrorProgramCounter();
60   Если (GIsGPUCrashed)
62     Вызывает ReportGPUCrash(Msg, ErrorProgramCounter)
64   Иначе
66     Вызывает ReportAssert(Msg, ErrorProgramCounter)
69 Иначе
72   Вызывает HandleError()
73   Вызывает FPlatformMisc::RequestExit( true, TEXT("FMacErrorOutputDevice::Serialize.!GIsGuarded"))
```

<a id="sym-1196966"></a>

## FMacErrorOutputDevice::HandleError

Source/Runtime/Core/Private/Mac/MacErrorOutputDevice.cpp, строка 77 · function

```
void FMacErrorOutputDevice::HandleError()
```

AST с фрагментами · строки 77–108

```
80 Объявляет — static int32 CallCount = 0;
81 Объявляет — int32 NewCallCount = FPlatformAtomics::InterlockedIncrement(&CallCount);
82 Если (NewCallCount != 1)
84   Вызывает UE_LOGF(LogMac, Error, "HandleError re-entered." )
85   Завершает вызов без значения
89 Вызывает FCoreDelegates::OnHandleSystemError.Broadcast()
91 Записывает в GIsGuarded значение 0
92 Записывает в GIsRunning значение 0
93 Записывает в GIsCriticalError значение 1
94 Записывает в GLogConsole значение NULL
95 Записывает в GErrorHist[UE_ARRAY_COUNT(GErrorHist)-1] значение 0
98 Вызывает UE_LOG(LogMac, Log, TEXT("=== Critical error: ===") LINE_TERMINATOR TEXT("%s") LINE_TERMINATOR, GErrorExceptionDescription)
99 Вызывает UE_LOGF(LogMac, Log, "%ls", GErrorHist)
101 Вызывает GLog->Panic()
103 Вызывает HandleErrorRestoreUI()
105 Вызывает FPlatformMisc::SubmitErrorReport( GErrorHist, EErrorReportMode::Interactive )
107 Вызывает FCoreDelegates::OnShutdownAfterError.Broadcast()
```

<a id="sym-1196967"></a>

## FMacErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Private/Mac/MacErrorOutputDevice.cpp, строка 110 · function

```
void FMacErrorOutputDevice::HandleErrorRestoreUI()
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1196968"></a>

## FMacMallocZone::FMacMallocZone

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 10 · function

```
FMacMallocZone::FMacMallocZone(uint64 const InitialSize)
```

AST · строки 10–13

```
11 Инициализирует — : MemoryZone( malloc_create_zone( InitialSize, 0 ) )
12 Пустое тело функции.
```

<a id="sym-1196969"></a>

## FMacMallocZone::~FMacMallocZone

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 15 · function

```
FMacMallocZone::~FMacMallocZone()
```

AST · строки 15–21

```
17 Если ( MemoryZone )
19   Вызывает malloc_destroy_zone( MemoryZone )
```

<a id="sym-1196970"></a>

## FMacMallocZone::Malloc

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 23 · function

```
void * FMacMallocZone::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 23–28

```
25 Вызывает check( MemoryZone )
26 Объявляет — void* Result = malloc_zone_malloc( MemoryZone, Size );
27 Возвращает Result
```

<a id="sym-1196971"></a>

## FMacMallocZone::Realloc

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 30 · function

```
void * FMacMallocZone::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 30–35

```
32 Вызывает check( MemoryZone )
33 Объявляет — void* Result = malloc_zone_realloc( MemoryZone, Ptr, NewSize );
34 Возвращает Result
```

<a id="sym-1196972"></a>

## FMacMallocZone::Free

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 37 · function

```
void FMacMallocZone::Free(void * Ptr)
```

AST · строки 37–41

```
39 Вызывает check( MemoryZone )
40 Вызывает malloc_zone_free( MemoryZone, Ptr )
```

<a id="sym-1196973"></a>

## FMacMallocZone::GetAllocationSize

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 43 · function

```
bool FMacMallocZone::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 43–47

```
45 Записывает в SizeOut значение malloc_size( Original )
46 Возвращает SizeOut > 0
```

<a id="sym-1196974"></a>

## FMacMallocZone::IsInternallyThreadSafe

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 49 · function

```
bool FMacMallocZone::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-1196975"></a>

## FMacMallocZone::ValidateHeap

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 54 · function

```
bool FMacMallocZone::ValidateHeap()
```

AST · строки 54–58

```
56 Вызывает check( MemoryZone )
57 Возвращает malloc_zone_check( MemoryZone )
```

<a id="sym-1196976"></a>

## FMacMallocZone::GetDescriptiveName

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 60 · function

```
const TCHAR * FMacMallocZone::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "MallocZone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("MallocZone")
```

<a id="sym-1196977"></a>

## FMacMallocCrashHandler::FMacMallocCrashHandler

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 65 · function

```
FMacMallocCrashHandler::FMacMallocCrashHandler(uint64 const InitialSize)
```

AST · строки 65–72

```
66 Инициализирует — : FMacMallocZone( InitialSize ) , OriginalHeap(UE::Private::GMalloc) , CrashContext( nullptr ) , ThreadId( -1 )
71 Вызывает check(UE::Private::GMalloc)
```

<a id="sym-1196978"></a>

## FMacMallocCrashHandler::~FMacMallocCrashHandler

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 74 · function

```
FMacMallocCrashHandler::~FMacMallocCrashHandler()
```

AST · строки 74–81

```
77 Если ( ThreadId != -1 )
79   Записывает в MemoryZone значение nullptr
```

<a id="sym-1196979"></a>

## FMacMallocCrashHandler::Enable

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 83 · function

```
void FMacMallocCrashHandler::Enable(FMacCrashContext * Context,uint32 CrashedThreadId)
```

AST · строки 83–94

```
85 Вызывает check(Context)
86 Записывает в CrashContext значение Context
87 Записывает в ThreadId значение CrashedThreadId
88 Записывает в OriginalHeap значение UE::Private::GMalloc
89 Если (PLATFORM_USES_FIXED_GMalloc_CLASS && GFixedMallocLocationPtr)
91   Записывает в *GFixedMallocLocationPtr значение this
93 Записывает в UE::Private::GMalloc значение this
```

<a id="sym-1196980"></a>

## FMacMallocCrashHandler::Malloc

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 96 · function

```
void * FMacMallocCrashHandler::Malloc(SIZE_T Size,uint32 Alignment)
```

AST · строки 96–109

```
98 Объявляет — void* Result = nullptr;
99 Если ( IsOnCrashedThread() )
101   Записывает в Result значение FMacMallocZone::Malloc( Size, Alignment )
102   Если ( !Result )
104     Вызывает check(CrashContext)
105     Вызывает CrashContext->GenerateCrashInfoAndLaunchReporter()
108 Возвращает Result
```

<a id="sym-1196981"></a>

## FMacMallocCrashHandler::Realloc

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 111 · function

```
void * FMacMallocCrashHandler::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

AST · строки 111–152

```
113 Объявляет — void* Result = nullptr;
114 Если ( IsOnCrashedThread() )
116   Если ( Ptr == nullptr || MemoryZone->size( MemoryZone, Ptr ) > 0 )
118     Записывает в Result значение FMacMallocZone::Realloc( Ptr, NewSize, Alignment )
119     Если ( NewSize && !Result )
121       Вызывает check(CrashContext)
122       Вызывает CrashContext->GenerateCrashInfoAndLaunchReporter()
125   Иначе
125     Если ( NewSize )
127       Если ( FCStringWide::Strcmp( OriginalHeap->GetDescriptiveName(), TEXT("ANSI") ) != 0 )
129         Объявляет — SIZE_T OldSize = 0;
130         Если ( OriginalHeap->GetAllocationSize( Ptr, OldSize ) )
132           Записывает в Result значение Malloc( NewSize, Alignment )
133           Если ( Result )
135             Вызывает FMemory::Memcpy( Result, Ptr, FMath::Min( NewSize, OldSize ) )
137           Иначе
139             Вызывает check(CrashContext)
140             Вызывает CrashContext->GenerateCrashInfoAndLaunchReporter()
144       Иначе
146         Вызывает check(CrashContext)
147         Вызывает CrashContext->GenerateCrashInfoAndLaunchReporter()
151 Возвращает Result
```

<a id="sym-1196982"></a>

## FMacMallocCrashHandler::Free

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 154 · function

```
void FMacMallocCrashHandler::Free(void * Ptr)
```

AST · строки 154–160

```
156 Если ( IsOnCrashedThread() && Ptr && MemoryZone->size( MemoryZone, Ptr ) > 0 )
158   Вызывает FMacMallocZone::Free( Ptr )
```

<a id="sym-1196983"></a>

## FMacMallocCrashHandler::GetAllocationSize

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 162 · function

```
bool FMacMallocCrashHandler::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

AST · строки 162–170

```
164 Записывает в SizeOut значение 0
165 Если ( IsOnCrashedThread() && Original )
167   Записывает в SizeOut значение MemoryZone->size( MemoryZone, Original )
169 Возвращает SizeOut > 0
```

<a id="sym-1196984"></a>

## FMacMallocCrashHandler::GetDescriptiveName

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 172 · function

```
const TCHAR * FMacMallocCrashHandler::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "MallocCrashHandler". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает TEXT("MallocCrashHandler")
```

<a id="sym-1196985"></a>

## FMacMallocCrashHandler::IsOnCrashedThread

Source/Runtime/Core/Private/Mac/MacMallocZone.cpp, строка 177 · function

```
bool FMacMallocCrashHandler::IsOnCrashedThread(void)
```

AST · строки 177–189

```
181 Если ( ThreadId == FPlatformTLS::GetCurrentThreadId() )
183   Возвращает true
185 Иначе
187   Вызывает FPlatformProcess::SleepInfinite()
```

<a id="sym-1196986"></a>

## IPlatformFile::GetPlatformPhysical

Source/Runtime/Core/Private/Mac/MacPlatformFile.cpp, строка 5 · function

```
IPlatformFile & IPlatformFile::GetPlatformPhysical()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FApplePlatformFile MacPlatformSingleton;
8 Возвращает MacPlatformSingleton
```

<a id="sym-1196987"></a>

## CFNetwork_CFAllocatorOperatorNew_Replacement

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 34 · function

```
void * CFNetwork_CFAllocatorOperatorNew_Replacement(unsigned long Size,CFAllocatorRef Alloc)
```

AST · строки 34–44

```
36 Если (Alloc)
38   Возвращает CFAllocatorAllocate(Alloc, Size, 0)
40 Иначе
42   Возвращает FMemory::Malloc(Size)
```

<a id="sym-1196988"></a>

## HasArg

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 49 · function

```
bool HasArg(const char * Arg)
```

AST · строки 49–66

```
51 Если (_NSGetArgc() && _NSGetArgv())
53   Объявляет — int Argc = *_NSGetArgc();
54   Объявляет — char** Argv = *_NSGetArgv();
56   Цикл — for (int i = 1; i < Argc; ++i)
58     Если (FCStringAnsi::Stricmp(Argv[i], Arg) == 0)
60       Возвращает true
65 Возвращает false
```

<a id="sym-1196989"></a>

## FMacPlatformMemory::BaseAllocator

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 68 · function

```
FMalloc * FMacPlatformMemory::BaseAllocator()
```

AST с фрагментами · строки 68–176

```
70 Объявляет — auto dispatch_source = dispatch_source_create(DISPATCH_SOURCE_TYPE_MEMORYPRESSURE, 0, DISPATCH_MEMORYPRESSURE_NORMAL, dispatch_get_main_queue());
71 Вызывает dispatch_source_set_event_handler(dispatch_source, ^{FMacPlatformMemory::MemoryPressureStatus = FGenericPlatformMemoryStats::EMemoryPressureStatus::Nominal;})
72 Вызывает dispatch_activate(dispatch_source)
73 Вызывает dispatch_retain(dispatch_source)
74 Записывает в dispatch_source значение dispatch_source_create(DISPATCH_SOURCE_TYPE_MEMORYPRESSURE, 0, DISPATCH_MEMORYPRESSURE_WARN, dispatch_get_main_queue())
75 Вызывает dispatch_source_set_event_handler(dispatch_source, ^{FMacPlatformMemory::MemoryPressureStatus = FGenericPlatformMemoryStats::EMemoryPressureStatus::Warning;})
76 Вызывает dispatch_activate(dispatch_source)
77 Вызывает dispatch_retain(dispatch_source)
78 Записывает в dispatch_source значение dispatch_source_create(DISPATCH_SOURCE_TYPE_MEMORYPRESSURE, 0, DISPATCH_MEMORYPRESSURE_CRITICAL, dispatch_get_main_queue())
79 Вызывает dispatch_source_set_event_handler(dispatch_source, ^{FMacPlatformMemory::MemoryPressureStatus = FGenericPlatformMemoryStats::EMemoryPressureStatus::Critical;})
80 Вызывает dispatch_activate(dispatch_source)
81 Вызывает dispatch_retain(dispatch_source)
83 Объявляет — static FMalloc* Instance = nullptr;
84 Если (Instance != nullptr)
86   Возвращает Instance
89 Если (FORCE_ANSI_ALLOCATOR)
91   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
93 Иначе
93   Если ((WITH_EDITORONLY_DATA || IS_PROGRAM || USING_INSTRUMENTATION) && MIMALLOC_ENABLED)
96     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
98   Иначе
98     Если ((WITH_EDITORONLY_DATA || IS_PROGRAM) && TBBMALLOC_ENABLED)
100       Записывает в AllocatorToUse значение EMemoryAllocatorToUse::TBB
102     Иначе
102       Если (USE_MALLOC_BINNED2)
104         Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned2
106       Иначе
106         Если (USE_MALLOC_BINNED3)
108           Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned3
110         Иначе
112           Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Binned
116 Если ((getenv("UE4_FORCE_MALLOC_ANSI") != nullptr) || HasArg("-ansimalloc"))
118   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
120 Ветка препроцессора — #if WITH_MALLOC_STOMP
121   Объявляет — else if (HasArg("-stompmalloc"))
123   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Stomp
126 Ветка препроцессора — #if MIMALLOC_ENABLED
127   Объявляет — else if (HasArg("-mimalloc"))
129   Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Mimalloc
134 Ветка препроцессора — #if defined(__has_feature)
135   Ветка препроцессора — #if __has_feature(thread_sanitizer)
136     Записывает в AllocatorToUse значение EMemoryAllocatorToUse::Ansi
140 Выбор ветви — switch (AllocatorToUse)
142   Ветка EMemoryAllocatorToUse::Ansi
143     Записывает в Instance значение new FMallocAnsi()
144     Выходит из ближайшего цикла или switch — break;
145   Ветка препроцессора — #if WITH_MALLOC_STOMP
146     Ветка EMemoryAllocatorToUse::Stomp
147       Записывает в Instance значение new FMallocStomp()
148       Выходит из ближайшего цикла или switch — break;
150   Ветка препроцессора — #if TBBMALLOC_ENABLED
151     Ветка EMemoryAllocatorToUse::TBB
152       Записывает в Instance значение new FMallocTBB()
153       Выходит из ближайшего цикла или switch — break;
155   Ветка препроцессора — #if MIMALLOC_ENABLED
156     Ветка EMemoryAllocatorToUse::Mimalloc
157       Записывает в Instance значение new FMallocMimalloc()
158       Выходит из ближайшего цикла или switch — break;
160   Ветка EMemoryAllocatorToUse::Binned2
161     Записывает в Instance значение new FMallocBinned2()
162     Выходит из ближайшего цикла или switch — break;
164   Ветка EMemoryAllocatorToUse::Binned3
165     Записывает в Instance значение new FMallocBinned3()
166     Выходит из ближайшего цикла или switch — break;
168   Ветка default
169   Ветка EMemoryAllocatorToUse::Binned
171     Записывает в Instance значение new FMallocBinned((uint32)(GetConstants().PageSize&MAX_uint32), 0x100000000)
172     Выходит из ближайшего цикла или switch — break;
175 Возвращает Instance
```

<a id="sym-1196990"></a>

## FMacPlatformMemory::GetStats

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 178 · function

```
FPlatformMemoryStats FMacPlatformMemory::GetStats()
```

AST · строки 178–226

```
180 Объявляет — const FPlatformMemoryConstants& MemoryConstants = FPlatformMemory::GetConstants();
182 Объявляет — static FPlatformMemoryStats MemoryStats{};
185 Объявляет — vm_statistics64 Stats;
186 Объявляет — mach_msg_type_number_t StatsSize = HOST_VM_INFO64_COUNT;
187 Если (host_statistics64(mach_host_self(), HOST_VM_INFO64, (host_info_t)&Stats, &StatsSize) != KERN_SUCCESS)
189   Вызывает UE_LOGF(LogTemp, Warning, "Failed to fetch vm statistics")
190   Возвращает MemoryStats
192 Объявляет — uint64_t FreeMem = (Stats.free_count + Stats.inactive_count) * MemoryConstants.PageSize;
193 Записывает в MemoryStats.AvailablePhysical значение FreeMem
196 Объявляет — xsw_usage SwapUsage;
197 Объявляет — SIZE_T Size = sizeof(SwapUsage);
198 Вызывает sysctlbyname("vm.swapusage", &SwapUsage, &Size, NULL, 0)
199 Записывает в MemoryStats.AvailableVirtual значение FreeMem + SwapUsage.xsu_avail
202 Объявляет — task_vm_info TaskInfo;
203 Объявляет — mach_msg_type_number_t TaskInfoCount = TASK_VM_INFO_COUNT;
204 Если (task_info( mach_task_self(), TASK_VM_INFO, (task_info_t)&TaskInfo, &TaskInfoCount ) != KERN_SUCCESS)
206   Вызывает UE_LOGF(LogTemp, Warning, "Failed to fetch vm statistics")
207   Возвращает MemoryStats
213 Записывает в MemoryStats.UsedPhysical значение TaskInfo.phys_footprint
214 Если (MemoryStats.UsedPhysical > MemoryStats.PeakUsedPhysical)
216   Записывает в MemoryStats.PeakUsedPhysical значение MemoryStats.UsedPhysical
218 Записывает в MemoryStats.UsedVirtual значение TaskInfo.virtual_size
219 Если (MemoryStats.UsedVirtual > MemoryStats.PeakUsedVirtual)
221   Записывает в MemoryStats.PeakUsedVirtual значение MemoryStats.UsedVirtual
223 Записывает в MemoryStats.MemoryPressureStatus значение MemoryPressureStatus
225 Возвращает MemoryStats
```

<a id="sym-1196991"></a>

## FMacPlatformMemory::GetConstants

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 228 · function

```
const FPlatformMemoryConstants & FMacPlatformMemory::GetConstants()
```

Границы Ctags · строки 228–258

```
230 Объявляет — static FPlatformMemoryConstants MemoryConstants;
232 Если ( MemoryConstants.TotalPhysical == 0 )
237   Объявляет — xsw_usage SwapUsage;
238   Объявляет — SIZE_T Size = sizeof(SwapUsage);
239   Вызывает sysctlbyname("vm.swapusage", &SwapUsage, &Size, NULL, 0)
242   Объявляет — int64 AvailablePhysical = 0;
243   Объявляет — int Mib[] = {CTL_HW, HW_MEMSIZE};
244   Объявляет — size_t Length = sizeof(int64);
245   Вызывает sysctl(Mib, 2, &AvailablePhysical, &Length, NULL, 0)
247   Записывает в MemoryConstants.TotalPhysical значение AvailablePhysical
248   Записывает в MemoryConstants.TotalVirtual значение AvailablePhysical + SwapUsage.xsu_total
249   Записывает в MemoryConstants.PageSize значение (uint32)vm_page_size
250   Записывает в MemoryConstants.OsAllocationGranularity значение (uint32)vm_page_size
251   Записывает в MemoryConstants.BinnedPageSize значение FMath::Max((SIZE_T)65536, (SIZE_T)vm_page_size)
253   Записывает в MemoryConstants.TotalPhysicalGB значение (MemoryConstants.TotalPhysical + 1024 * 1024 * 1024 - 1) / 1024 / 1024 / 1024
254   Записывает в MemoryConstants.AddressLimit значение FPlatformMath::RoundUpToPowerOfTwo64(MemoryConstants.TotalPhysical)
257 Возвращает MemoryConstants
```

<a id="sym-1196992"></a>

## FMacPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 260 · function

```
FPlatformMemory::FSharedMemoryRegion * FMacPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

AST · строки 260–349

```
263 Объявляет — constexpr uint32 SHM_MAX_FILENAME = PSHMNAMLEN - 1;
264 Вызывает ensureMsgf(InName.Len() <= SHM_MAX_FILENAME, TEXT("Trying to create a SharedMemoryRegion with a name size > %d will likely failed on Mac (Name=\"%s\", Size=%d)"), SHM_MAX_FILENAME, *InName, InName.Len())
267 Объявляет — FString Name("/");
268 Обновляет Name операцией += с InName
269 Объявляет — FTCHARToUTF8 NameUTF8(*Name);
272 Объявляет — FPlatformMemoryConstants MemConstants = FPlatformMemory::GetConstants();
273 Вызывает check(MemConstants.PageSize > 0)
274 Если (Size & (MemConstants.PageSize - 1))
276   Записывает в Size значение Size & ~(MemConstants.PageSize - 1)
277   Обновляет Size операцией += с MemConstants.PageSize
280 Объявляет — int ShmOpenFlags = bCreate ? O_CREAT : 0;
282 Вызывает check(AccessMode != 0)
283 Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Read)
285   Обновляет ShmOpenFlags операцией |= с O_RDONLY
287 Иначе
287   Если (AccessMode == FPlatformMemory::ESharedMemoryAccess::Write)
289     Обновляет ShmOpenFlags операцией |= с O_WRONLY
291   Иначе
291     Если (AccessMode == (FPlatformMemory::ESharedMemoryAccess::Write | FPlatformMemory::ESharedMemoryAccess::Read))
293       Обновляет ShmOpenFlags операцией |= с O_RDWR
296 Объявляет — int ShmOpenMode = (S_IRUSR | S_IWUSR) | (S_IRGRP | S_IWGRP) | (S_IROTH | S_IWOTH );
299 Объявляет — int SharedMemoryFd = shm_open(NameUTF8.Get(), ShmOpenFlags, ShmOpenMode);
300 Если (SharedMemoryFd == -1)
302   Объявляет — int ErrNo = errno;
303   Вызывает UE_LOGF(LogHAL, Warning, "shm_open(name='%ls', flags=0x%x, mode=0x%x) failed with errno = %d (%ls)", *Name, ShmOpenFlags, ShmOpenMode, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
305   Возвращает NULL
309 Если (bCreate)
311   Объявляет — int Res = ftruncate(SharedMemoryFd, Size);
312   Если (Res != 0)
314     Объявляет — int ErrNo = errno;
315     Вызывает UE_LOGF(LogHAL, Warning, "ftruncate(fd=%d, size=%zu) failed with errno = %d (%ls)", SharedMemoryFd, Size, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
317     Вызывает shm_unlink(NameUTF8.Get())
318     Возвращает NULL
323 Объявляет — int MmapProtFlags = 0;
324 Если (AccessMode & FPlatformMemory::ESharedMemoryAccess::Read)
326   Обновляет MmapProtFlags операцией |= с PROT_READ
329 Если (AccessMode & FPlatformMemory::ESharedMemoryAccess::Write)
331   Обновляет MmapProtFlags операцией |= с PROT_WRITE
334 Объявляет — void *Ptr = mmap(NULL, Size, MmapProtFlags, MAP_SHARED, SharedMemoryFd, 0);
335 Если (Ptr == MAP_FAILED)
337   Объявляет — int ErrNo = errno;
338   Вызывает UE_LOGF(LogHAL, Warning, "mmap(addr=NULL, length=%zu, prot=0x%x, flags=MAP_SHARED, fd=%d, 0) failed with errno = %d (%ls)", Size, MmapProtFlags, SharedMemoryFd, ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
341   Если (bCreate)
343     Вызывает shm_unlink(NameUTF8.Get())
345   Возвращает NULL
348 Возвращает new FMacSharedMemoryRegion(Name, AccessMode, Ptr, Size, SharedMemoryFd, bCreate)
```

<a id="sym-1196993"></a>

## FMacPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Private/Mac/MacPlatformMemory.cpp, строка 351 · function

```
bool FMacPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

AST · строки 351–395

```
353 Объявляет — bool bAllSucceeded = true;
355 Если (MemoryRegion)
357   Объявляет — FMacSharedMemoryRegion * MacRegion = static_cast< FMacSharedMemoryRegion* >( MemoryRegion );
359   Если (munmap(MacRegion->GetAddress(), MacRegion->GetSize()) == -1)
361     Записывает в bAllSucceeded значение false
363     Объявляет — int ErrNo = errno;
364     Вызывает UE_LOGF(LogHAL, Warning, "munmap(addr=%p, len=%zu) failed with errno = %d (%ls)", MacRegion->GetAddress(), MacRegion->GetSize(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
368   Если (close(MacRegion->GetFileDescriptor()) == -1)
370     Записывает в bAllSucceeded значение false
372     Объявляет — int ErrNo = errno;
373     Вызывает UE_LOGF(LogHAL, Warning, "close(fd=%d) failed with errno = %d (%ls)", MacRegion->GetFileDescriptor(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
377   Если (MacRegion->NeedsToUnlinkRegion())
379     Объявляет — FTCHARToUTF8 NameUTF8(MacRegion->GetName());
380     Если (shm_unlink(NameUTF8.Get()) == -1)
382       Записывает в bAllSucceeded значение false
384       Объявляет — int ErrNo = errno;
385       Вызывает UE_LOGF(LogHAL, Warning, "shm_unlink(name='%ls') failed with errno = %d (%ls)", MacRegion->GetName(), ErrNo, StringCast< TCHAR >(strerror(ErrNo)).Get())
391   Операция — delete MacRegion
394 Возвращает bAllSucceeded
```

<a id="sym-1196994"></a>

## IsRunningOnAppleSilicon

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 108 · function

```
bool IsRunningOnAppleSilicon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–111

```
110 Возвращает true
```

<a id="sym-1196995"></a>

## GetIOServiceMatchingName

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 113 · function

```
const char * GetIOServiceMatchingName()
```

AST · строки 113–116

```
115 Возвращает PLATFORM_MAC_IOSERVICE_MATCHING_NAME_ARM64
```

<a id="sym-1196996"></a>

## GetClassCode

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 118 · function

```
const char * GetClassCode()
```

AST · строки 118–121

```
120 Возвращает PLATFORM_MAC_CLASS_CODE_NAME_ARM64
```

<a id="sym-1196997"></a>

## GetProcessTranslationType

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 129 · function

```
int32 GetProcessTranslationType()
```

AST · строки 129–148

```
131 Объявляет — static int32 MacProcessType = MAC_PROCESS_TYPE_UNKNOWN;
133 Если (MacProcessType == MAC_PROCESS_TYPE_UNKNOWN)
135   Объявляет — int32 Value = 0;
136   Объявляет — size_t ValueSize = sizeof(Value);
137   Если (sysctlbyname("sysctl.proc_translated", &Value, &ValueSize, NULL, 0) == -1)
139     Если (errno == ENOENT)
141       Записывает в Value значение MAC_PROCESS_TYPE_NATIVE
144   Записывает в MacProcessType значение Value
147 Возвращает MacProcessType
```

<a id="sym-1196998"></a>

## IsRunningOnAppleSilicon

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 150 · function

```
bool IsRunningOnAppleSilicon()
```

AST · строки 150–153

```
152 Возвращает MAC_PROCESS_TYPE_TRANSLATED == GetProcessTranslationType()
```

<a id="sym-1196999"></a>

## GetIOServiceMatchingName

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 155 · function

```
const char * GetIOServiceMatchingName()
```

AST · строки 155–158

```
157 Возвращает IsRunningOnAppleSilicon() ? PLATFORM_MAC_IOSERVICE_MATCHING_NAME_ARM64 : PLATFORM_MAC_IOSERVICE_MATCHING_NAME_X86
```

<a id="sym-1197000"></a>

## GetClassCode

Source/Runtime/Core/Private/Mac/MacPlatformMisc.cpp, строка 160 · function

```
const char * GetClassCode()
```

AST · строки 160–163

```
162 Возвращает IsRunningOnAppleSilicon() ? PLATFORM_MAC_CLASS_CODE_NAME_ARM64 : PLATFORM_MAC_CLASS_CODE_NAME_X86
```

