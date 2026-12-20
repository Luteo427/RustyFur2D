# Записи 1218001–1219000

[По модулям](README.md) · [Предыдущий том](symbols-1218.md) · [Следующий том](symbols-1220.md)

<a id="sym-1218001"></a>

## UE::Logging::Private::FatalLogWithNoFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 432 · prototype

```
UE_API void UE::Logging::Private::FatalLogWithNoFields(const FLogCategoryBase & Category,const FStaticLogRecord & Log)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196857)

<a id="sym-1218002"></a>

## UE::Logging::Private::FatalLogWithFieldArray

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 433 · prototype

```
UE_API void UE::Logging::Private::FatalLogWithFieldArray(const FLogCategoryBase & Category,const FStaticLogRecord & Log,const FLogField * Fields,int32 FieldCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1512](symbols-1197.md#sym-1196857) · [строка 1534](symbols-1197.md#sym-1196859) · [строка 515](symbols-1219.md#sym-1218011)

<a id="sym-1218003"></a>

## UE::Logging::Private::FatalLogWithNoFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 434 · prototype

```
UE_API void UE::Logging::Private::FatalLogWithNoFields(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196859)

<a id="sym-1218004"></a>

## UE::Logging::Private::FatalLogWithFieldArray

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 435 · prototype

```
UE_API void UE::Logging::Private::FatalLogWithFieldArray(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log,const FLogField * Fields,int32 FieldCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1512](symbols-1197.md#sym-1196857) · [строка 1534](symbols-1197.md#sym-1196859) · [строка 515](symbols-1219.md#sym-1218011)

<a id="sym-1218005"></a>

## UE::Logging::Private::CheckFieldName

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 446 · function

```
TLogFieldName<NameType> UE::Logging::Private::CheckFieldName(NameType && Name)
```

AST · строки 446–450

```
448 Операция — static_assert(TIsArrayOrRefOfType<NameType, ANSICHAR>::Value, "Name must be an ANSICHAR string literal.");
449 Возвращает {(NameType&&)Name}
```

<a id="sym-1218006"></a>

## UE::Logging::Private::FLogFieldCreator::GetCount

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 459 · function

```
int32 UE::Logging::Private::FLogFieldCreator::GetCount()
```

AST · строки 459–462

```
461 Возвращает (ValueCount<FieldArgTypes> + ...)
```

<a id="sym-1218007"></a>

## UE::Logging::Private::FLogFieldCreator::Create

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 464 · function

```
void UE::Logging::Private::FLogFieldCreator::Create(FLogField * Fields)
```

AST · строки 464–466

```
465 Пустое тело функции.
```

<a id="sym-1218008"></a>

## UE::Logging::Private::FLogFieldCreator::Create

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 469 · function

```
void UE::Logging::Private::FLogFieldCreator::Create(FLogField * Fields,const ValueType & Value,FieldArgTypes &&...FieldArgs)
```

AST · строки 469–473

```
471 Операция — new(Fields) FLogField{nullptr, &Value, FLogField::Write<ValueType>}
472 Вызывает Create(Fields + 1, (FieldArgTypes&&)FieldArgs...)
```

<a id="sym-1218009"></a>

## UE::Logging::Private::FLogFieldCreator::Create

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 476 · function

```
void UE::Logging::Private::FLogFieldCreator::Create(FLogField * Fields,TLogFieldName<NameType> Name,const ValueType & Value,FieldArgTypes &&...FieldArgs)
```

AST · строки 476–480

```
478 Операция — new(Fields) FLogField{Name.Name, &Value, FLogField::Write<ValueType>}
479 Вызывает Create(Fields + 1, (FieldArgTypes&&)FieldArgs...)
```

<a id="sym-1218010"></a>

## UE::Logging::Private::LogWithFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 485 · function

```
UE_COLD UE_DEBUG_SECTION void UE::Logging::Private::LogWithFields(const FLogCategoryBase & Category,const LogType & Log,FieldArgTypes &&...FieldArgs)
```

AST · строки 485–499

```
487 Если (sizeof...(FieldArgTypes) == 0)
489   Вызывает LogWithNoFields(Category, Log)
491 Иначе
493   Объявляет — constexpr int32 FieldCount = FLogFieldCreator::template GetCount<FieldArgTypes...>();
494   Операция — static_assert(FieldCount > 0);
495   Объявляет — FLogField Fields[FieldCount];
496   Вызывает FLogFieldCreator::Create(Fields, (FieldArgTypes&&)FieldArgs...)
497   Вызывает LogWithFieldArray(Category, Log, Fields, FieldCount)
```

<a id="sym-1218011"></a>

## UE::Logging::Private::FatalLogWithFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 503 · function

```
UE_COLD UE_DEBUG_SECTION void UE::Logging::Private::FatalLogWithFields(const FLogCategoryBase & Category,const LogType & Log,FieldArgTypes &&...FieldArgs)
```

AST · строки 503–517

```
505 Если (sizeof...(FieldArgTypes) == 0)
507   Вызывает FatalLogWithNoFields(Category, Log)
509 Иначе
511   Объявляет — constexpr int32 FieldCount = FLogFieldCreator::template GetCount<FieldArgTypes...>();
512   Операция — static_assert(FieldCount > 0);
513   Объявляет — FLogField Fields[FieldCount];
514   Вызывает FLogFieldCreator::Create(Fields, (FieldArgTypes&&)FieldArgs...)
515   Вызывает FatalLogWithFieldArray(Category, Log, Fields, FieldCount)
```

<a id="sym-1218012"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 526 · function

```
UE::Logging::Private::FLogContext::FLogContext(const ANSICHAR * InName,const ValueType & InValue)
```

AST · строки 526–529

```
527 Инициализирует — : FLogContext(InName, &InValue, FLogField::Write<ValueType>)
528 Пустое тело функции.
```

<a id="sym-1218013"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 531 · prototype

```
UE_API UE::Logging::Private::FLogContext::FLogContext(const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196834)

<a id="sym-1218014"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 532 · prototype

```
UE_API UE::Logging::Private::FLogContext::FLogContext(const ANSICHAR * Name,const void * Value,FLogField::FWriteFn * WriteValue)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196835)

<a id="sym-1218015"></a>

## UE::Logging::Private::FLogContext::~FLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 533 · prototype

```
UE_API UE::Logging::Private::FLogContext::~FLogContext()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196836)

<a id="sym-1218016"></a>

## UE::Logging::Private::FLogContext::FLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 535 · prototype

```
UE::Logging::Private::FLogContext::FLogContext(const FLogContext &)
```

Явное объявление · строки 535–535

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1218017"></a>

## UE::Logging::Private::FLogContext::operator =

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 536 · prototype

```
FLogContext & UE::Logging::Private::FLogContext::operator =(const FLogContext &)
```

Явное объявление · строки 536–536

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1218018"></a>

## UE::Logging::Private::LogDebugMessageLine

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 548 · prototype

```
void UE::Logging::Private::LogDebugMessageLine(const ANSICHAR * File,int32 Line,const FName & InLogName,ELogVerbosity::Type Verbosity,const TCHAR * Message,const TCHAR * Prefix=TEXT (""))
```

Комментарий исходника

```
Compatibility function for FDebug::LogFormattedMessageWithCallstack to log a single line without checking log channel verbosity, accepting channel by name
This exists to be able to emit those lines as structured logs inheriting the log context fields
```

<a id="sym-1218019"></a>

## UE::Logging::Private::FInlineLogTemplateStorage::Allocate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 27 · function

```
void * UE::Logging::Private::FInlineLogTemplateStorage::Allocate(int32 Size)
```

AST · строки 27–31

```
29 Вызывает Data.SetNum(Size)
30 Возвращает Data.GetData()
```

<a id="sym-1218020"></a>

## UE::Logging::Private::FInlineLogTemplateStorage::Get

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 33 · function

```
const void * UE::Logging::Private::FInlineLogTemplateStorage::Get() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Data.GetData()
```

<a id="sym-1218021"></a>

## UE::Logging::Private::FUniqueLogTemplateStorage::Allocate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 51 · function

```
void * UE::Logging::Private::FUniqueLogTemplateStorage::Allocate(int32 Size)
```

AST · строки 51–55

```
53 Записывает в Data значение MakeUnique<uint8[]>(Size)
54 Возвращает Data.Get()
```

<a id="sym-1218022"></a>

## UE::Logging::Private::FUniqueLogTemplateStorage::Get

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 57 · function

```
const void * UE::Logging::Private::FUniqueLogTemplateStorage::Get() const
```

Возвращает результат Data.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Data.Get()
```

<a id="sym-1218023"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 66 · prototype

```
UE_API void UE::Logging::Private::CreateLogTemplate(const TCHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196816)

<a id="sym-1218024"></a>

## UE::Logging::Private::CreateLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 67 · prototype

```
UE_API void UE::Logging::Private::CreateLogTemplate(const UTF8CHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196817)

<a id="sym-1218025"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 68 · prototype

```
UE_API void UE::Logging::Private::CreateLocalizedLogTemplate(const FText & Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196818)

<a id="sym-1218026"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 69 · prototype

```
UE_API void UE::Logging::Private::CreateLocalizedLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const TCHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196819)

<a id="sym-1218027"></a>

## UE::Logging::Private::CreateLocalizedLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 70 · prototype

```
UE_API void UE::Logging::Private::CreateLocalizedLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const UTF8CHAR * Format,const FLogTemplateOptions & Options,const FLogField * Fields,int32 FieldCount,TFunctionWithContext<void * (int32)> Allocate)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196820)

<a id="sym-1218028"></a>

## UE::Logging::Private::DestroyLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 72 · prototype

```
UE_API void UE::Logging::Private::DestroyLogTemplate(FLogTemplate * Template)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196821)

<a id="sym-1218029"></a>

## UE::FormatLogTo

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 91 · prototype

```
UE_API void UE::FormatLogTo(FUtf8StringBuilderBase & Out,const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196822)

<a id="sym-1218030"></a>

## UE::FormatLogTo

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 92 · prototype

```
UE_API void UE::FormatLogTo(FWideStringBuilderBase & Out,const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196823)

<a id="sym-1218031"></a>

## UE::FormatLogToText

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 93 · prototype

```
UE_API FText UE::FormatLogToText(const FLogTemplate * Template,const FCbFieldViewIterator & Fields)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196824)

<a id="sym-1218032"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 100 · function

```
UE::TLogTemplate::TLogTemplate(const TCHAR * Format,const FLogTemplateOptions & Options={},const Logging::Private::FLogField * Fields=nullptr,int32 FieldCount=0)
```

AST · строки 100–103

```
102 Вызывает Logging::Private::CreateLogTemplate(Format, Options, Fields, FieldCount, [this](int32 Size) { return Storage.Allocate(Size); })
```

<a id="sym-1218033"></a>

## UE::TLogTemplate::TLogTemplate::__anon79ca84aa0102

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 102 · function

```
UE::TLogTemplate::TLogTemplate::__anon79ca84aa0102(int32 Size)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this]
102 Возвращает Storage.Allocate(Size)
```

<a id="sym-1218034"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 105 · function

```
UE::TLogTemplate::TLogTemplate(const UTF8CHAR * Format,const FLogTemplateOptions & Options={},const Logging::Private::FLogField * Fields=nullptr,int32 FieldCount=0)
```

AST · строки 105–108

```
107 Вызывает Logging::Private::CreateLogTemplate(Format, Options, Fields, FieldCount, [this](int32 Size) { return Storage.Allocate(Size); })
```

<a id="sym-1218035"></a>

## UE::TLogTemplate::TLogTemplate::__anon79ca84aa0202

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 107 · function

```
UE::TLogTemplate::TLogTemplate::__anon79ca84aa0202(int32 Size)
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [this]
107 Возвращает Storage.Allocate(Size)
```

<a id="sym-1218036"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 110 · function

```
UE::TLogTemplate::TLogTemplate(const FText & Format,const FLogTemplateOptions & Options={},const Logging::Private::FLogField * Fields=nullptr,int32 FieldCount=0)
```

AST · строки 110–113

```
112 Вызывает Logging::Private::CreateLocalizedLogTemplate(Format, Options, Fields, FieldCount, [this](int32 Size) { return Storage.Allocate(Size); })
```

<a id="sym-1218037"></a>

## UE::TLogTemplate::TLogTemplate::__anon79ca84aa0302

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 112 · function

```
UE::TLogTemplate::TLogTemplate::__anon79ca84aa0302(int32 Size)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Возвращает Storage.Allocate(Size)
```

<a id="sym-1218038"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 115 · function

```
UE::TLogTemplate::TLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const TCHAR * Format,const FLogTemplateOptions & Options={},const Logging::Private::FLogField * Fields=nullptr,int32 FieldCount=0)
```

AST · строки 115–118

```
117 Вызывает Logging::Private::CreateLocalizedLogTemplate(TextNamespace, TextKey, Format, Options, Fields, FieldCount, [this](int32 Size) { return Storage.Allocate(Size); })
```

<a id="sym-1218039"></a>

## UE::TLogTemplate::TLogTemplate::__anon79ca84aa0402

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 117 · function

```
UE::TLogTemplate::TLogTemplate::__anon79ca84aa0402(int32 Size)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает Storage.Allocate(Size)
```

<a id="sym-1218040"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 120 · function

```
UE::TLogTemplate::TLogTemplate(const TCHAR * TextNamespace,const TCHAR * TextKey,const UTF8CHAR * Format,const FLogTemplateOptions & Options={},const Logging::Private::FLogField * Fields=nullptr,int32 FieldCount=0)
```

AST · строки 120–123

```
122 Вызывает Logging::Private::CreateLocalizedLogTemplate(TextNamespace, TextKey, Format, Options, Fields, FieldCount, [this](int32 Size) { return Storage.Allocate(Size); })
```

<a id="sym-1218041"></a>

## UE::TLogTemplate::TLogTemplate::__anon79ca84aa0502

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 122 · function

```
UE::TLogTemplate::TLogTemplate::__anon79ca84aa0502(int32 Size)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Возвращает Storage.Allocate(Size)
```

<a id="sym-1218042"></a>

## UE::TLogTemplate::FormatTo

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 125 · function

```
void UE::TLogTemplate::FormatTo(FUtf8StringBuilderBase & Out,const FCbFieldViewIterator & Fields)
```

AST · строки 125–128

```
127 Вызывает FormatLogTo(Out, Get(), Fields)
```

<a id="sym-1218043"></a>

## UE::TLogTemplate::FormatTo

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 130 · function

```
void UE::TLogTemplate::FormatTo(FWideStringBuilderBase & Out,const FCbFieldViewIterator & Fields)
```

AST · строки 130–133

```
132 Вызывает FormatLogTo(Out, Get(), Fields)
```

<a id="sym-1218044"></a>

## UE::TLogTemplate::FormatToText

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 135 · function

```
FText UE::TLogTemplate::FormatToText(const FCbFieldViewIterator & Fields)
```

AST · строки 135–138

```
137 Возвращает FormatLogToText(Get(), Fields)
```

<a id="sym-1218045"></a>

## UE::TLogTemplate::~TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 140 · function

```
UE::TLogTemplate::~TLogTemplate()
```

AST · строки 140–143

```
142 Вызывает Logging::Private::DestroyLogTemplate(Get())
```

<a id="sym-1218046"></a>

## UE::TLogTemplate::Get

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 145 · function

```
FLogTemplate * UE::TLogTemplate::Get() const
```

AST · строки 145–148

```
147 Возвращает (FLogTemplate*)Storage.Get()
```

<a id="sym-1218047"></a>

## UE::TLogTemplate::Detach

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 150 · function

```
FLogTemplate * UE::TLogTemplate::Detach()
```

Передаёт управление S.Detach без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 150–151

```
151 Вызывает S.Detach()
```

<a id="sym-1218048"></a>

## UE::TLogTemplate::TLogTemplate

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 157 · prototype

```
UE::TLogTemplate::TLogTemplate()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218049"></a>

## UE::SerializeLogFormat

Source/Runtime/Core/Public/Logging/StructuredLogFormat.h, строка 174 · prototype

```
UE_API void UE::SerializeLogFormat(FCbWriter & Writer,const FText & Format)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196825)

Комментарий исходника

```
Serializes a localized log format template to compact binary. Call from SerializeForLog.

@param Writer   A writer to serialize $locformat, $locns, $lockey fields to.
@param Format   A localized format template to serialize into the writer. Must have a namespace and key!
```

<a id="sym-1218050"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnMessageTokenActivated,const TSharedRef<class IMessageToken> &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMessageTokenActivated,const TSharedRef<class IMessageToken> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1218051"></a>

## IMessageToken::~IMessageToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 62 · prototype

```
IMessageToken::~IMessageToken()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218052"></a>

## IMessageToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 69 · prototype

```
EMessageToken::Type IMessageToken::GetType() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1218053"></a>

## IMessageToken::ToText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 76 · function

```
const FText & IMessageToken::ToText() const
```

Границы Ctags · строки 76–79

```
78 Возвращает CachedText
```

<a id="sym-1218054"></a>

## IMessageToken::GetOnMessageTokenActivated

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 86 · function

```
const FOnMessageTokenActivated & IMessageToken::GetOnMessageTokenActivated() const
```

Границы Ctags · строки 86–89

```
88 Возвращает MessageTokenActivated
```

<a id="sym-1218055"></a>

## IMessageToken::OnMessageTokenActivated

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 96 · function

```
TSharedRef<IMessageToken> IMessageToken::OnMessageTokenActivated(FOnMessageTokenActivated InMessageTokenActivated)
```

AST · строки 96–100

```
98 Записывает в MessageTokenActivated значение InMessageTokenActivated
99 Возвращает AsShared()
```

<a id="sym-1218056"></a>

## FTokenizedMessage::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 114 · prototype

```
FTokenizedMessage::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218057"></a>

## FTokenizedMessage::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 125 · prototype

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::Create(EMessageSeverity::Type InSeverity,const FText & InMessageText=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196895)

Комментарий исходника

```
Creates a new FTokenizedMessage

@param	InSeverity			The severity of the message.
@param	InMessageString		The string to display for this message. If this is not empty, then a string token will be added to this message.
@returns	the generated message for temporary storage or so other tokens can be added to it if required.
```

<a id="sym-1218058"></a>

## FTokenizedMessage::Clone

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 131 · prototype

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::Clone() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196896)

Комментарий исходника

```
Clone this message.
@note The message tokens are shared between the original and the clone.
```

<a id="sym-1218059"></a>

## FTokenizedMessage::ToText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 138 · prototype

```
FText FTokenizedMessage::ToText() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196897)

Комментарий исходника

```
Get this tokenized message as a string

@returns a string representation of this message
```

<a id="sym-1218060"></a>

## FTokenizedMessage::AddToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 146 · prototype

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::AddToken(const TSharedRef<IMessageToken> & InToken)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196904)

Комментарий исходника

```
Adds a token to a message.
@param	InMessage	The message to insert a token into
@param	InToken		The token to insert
@returns this message, for chaining calls.
```

<a id="sym-1218061"></a>

## FTokenizedMessage::AddText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 154 · prototype

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::AddText(const FText & InText)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196905)

Комментарий исходника

```
Adds a text token to a message.
@param	InMessage	The message to insert a token into
@param	InText		The text to insert as a token
@returns this message, for chaining calls.
```

<a id="sym-1218062"></a>

## FTokenizedMessage::AddText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 163 · function

```
TSharedRef<FTokenizedMessage> FTokenizedMessage::AddText(FTextFormat InTextFormat,TArguments &&...InArgs)
```

AST · строки 163–166

```
165 Возвращает AddText(FText::FormatOrdered(InTextFormat, Forward<TArguments...>(InArgs...)))
```

<a id="sym-1218063"></a>

## FTokenizedMessage::SetSeverity

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 174 · prototype

```
void FTokenizedMessage::SetSeverity(const EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196907)

Комментарий исходника

```
Sets the severity of this message

@param	InSeverity	The severity to set this message to
```

<a id="sym-1218064"></a>

## FTokenizedMessage::GetSeverity

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 181 · prototype

```
EMessageSeverity::Type FTokenizedMessage::GetSeverity() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196908)

Комментарий исходника

```
Gets the severity of this message

@returns the severity of this message
```

<a id="sym-1218065"></a>

## FTokenizedMessage::GetMessageTokens

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 188 · prototype

```
const TArray<TSharedRef<IMessageToken>> & FTokenizedMessage::GetMessageTokens() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196909)

Комментарий исходника

```
Get the tokens in this message

@returns an array of tokens
```

<a id="sym-1218066"></a>

## FTokenizedMessage::SetMessageLink

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 196 · prototype

```
void FTokenizedMessage::SetMessageLink(const TSharedRef<IMessageToken> & InToken)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196906)

Комментарий исходника

```
Sets up a token action for the message as a whole (not to be displayed...
intended to be invoked from a double click).

@param  InToken	A token for the entire message to link to.
```

<a id="sym-1218067"></a>

## FTokenizedMessage::GetMessageLink

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 204 · prototype

```
TSharedPtr<IMessageToken> FTokenizedMessage::GetMessageLink() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196910)

Комментарий исходника

```
Gets the token action associated with this messages as a whole. Should
link to an associated element.

@return A token action that was set via SetMessageLink().
```

<a id="sym-1218068"></a>

## FTokenizedMessage::GetSeverityText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 212 · prototype

```
FText FTokenizedMessage::GetSeverityText(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196898)

Комментарий исходника

```
Helper function for getting a severity as text

@param	InSeverity	the severity to use
@returns a string representation of the severity
```

<a id="sym-1218069"></a>

## FTokenizedMessage::GetSeverityIconName

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 220 · prototype

```
FName FTokenizedMessage::GetSeverityIconName(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196899)

Комментарий исходника

```
Helper function for getting a severity as an icon name

@param	InSeverity	the severity to use
@returns the name of the icon for the severity
```

<a id="sym-1218070"></a>

## FTokenizedMessage::GetIdentifier

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 223 · prototype

```
FName FTokenizedMessage::GetIdentifier() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196900)

Комментарий исходника

```
@returns Identifier for the message, if set, else NAME_None
```

<a id="sym-1218071"></a>

## FTokenizedMessage::SetIdentifier

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 226 · prototype

```
void FTokenizedMessage::SetIdentifier(FName InIdentifier)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196901)

Комментарий исходника

```
Assigns Identifier for the message to the provided name
```

<a id="sym-1218072"></a>

## FTokenizedMessage::GetIndentationLevel

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 229 · prototype

```
int32 FTokenizedMessage::GetIndentationLevel() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196902)

Комментарий исходника

```
@returns Indentation level for the message, defaults to 0
```

<a id="sym-1218073"></a>

## FTokenizedMessage::SetIndentationLevel

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 232 · prototype

```
void FTokenizedMessage::SetIndentationLevel(int32 Level)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196903)

Комментарий исходника

```
Sets Indentation level for the message, used for padding message within MessageLog widget
```

<a id="sym-1218074"></a>

## FTokenizedMessage::FTokenizedMessage

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 235 · function

```
FTokenizedMessage::FTokenizedMessage(FPrivateToken)
```

AST · строки 235–239

```
236 Инициализирует — : Severity( EMessageSeverity::Info ) , Identifier(NAME_None)
238 Пустое тело функции.
```

<a id="sym-1218075"></a>

## FTextToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 265 · prototype

```
FTextToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218076"></a>

## FTextToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 269 · prototype

```
TSharedRef<FTextToken> FTextToken::Create(const FText & InMessage,bool InIsSourceLinkOnLeft=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196911)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218077"></a>

## FTextToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 272 · function

```
EMessageToken::Type FTextToken::GetType() const
```

AST · строки 272–275

```
274 Возвращает EMessageToken::Text
```

<a id="sym-1218078"></a>

## FTextToken::FTextToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 279 · function

```
FTextToken::FTextToken(FPrivateToken,const FText & InMessage,bool InIsSourceLinkOnLeft)
```

AST · строки 279–283

```
281 Записывает в CachedText значение InMessage
282 Записывает в bIsSourceLinkOnLeft значение InIsSourceLinkOnLeft
```

<a id="sym-1218079"></a>

## FTextToken::IsSourceLinkOnLeft

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 285 · function

```
bool FTextToken::IsSourceLinkOnLeft() const
```

AST · строки 285–288

```
287 Возвращает bIsSourceLinkOnLeft
```

<a id="sym-1218080"></a>

## FDynamicTextToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 299 · prototype

```
FDynamicTextToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 299–299

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218081"></a>

## FDynamicTextToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 303 · prototype

```
TSharedRef<FDynamicTextToken> FDynamicTextToken::Create(const TAttribute<FText> & InMessage)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196912)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218082"></a>

## FDynamicTextToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 306 · function

```
EMessageToken::Type FDynamicTextToken::GetType() const
```

AST · строки 306–309

```
308 Возвращает EMessageToken::DynamicText
```

<a id="sym-1218083"></a>

## FDynamicTextToken::ToText

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 311 · function

```
const FText & FDynamicTextToken::ToText() const
```

Возвращает результат Message.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 311–314

```
313 Возвращает Message.Get()
```

<a id="sym-1218084"></a>

## FDynamicTextToken::GetTextAttribute

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 317 · function

```
const TAttribute<FText> & FDynamicTextToken::GetTextAttribute() const
```

Границы Ctags · строки 317–320

```
319 Возвращает Message
```

<a id="sym-1218085"></a>

## FDynamicTextToken::FDynamicTextToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 323 · function

```
FDynamicTextToken::FDynamicTextToken(FPrivateToken,const TAttribute<FText> & InMessage)
```

AST · строки 323–327

```
324 Инициализирует — : Message(InMessage)
326 Записывает в CachedText значение InMessage.Get()
```

<a id="sym-1218086"></a>

## FImageToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 338 · prototype

```
FImageToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218087"></a>

## FImageToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 342 · prototype

```
TSharedRef<FImageToken> FImageToken::Create(const FName & InImageName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196913)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218088"></a>

## FImageToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 345 · function

```
EMessageToken::Type FImageToken::GetType() const
```

AST · строки 345–348

```
347 Возвращает EMessageToken::Image
```

<a id="sym-1218089"></a>

## FImageToken::GetImageName

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 352 · function

```
const FName & FImageToken::GetImageName() const
```

Границы Ctags · строки 352–355

```
354 Возвращает ImageName
```

<a id="sym-1218090"></a>

## FImageToken::FImageToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 358 · function

```
FImageToken::FImageToken(FPrivateToken,const FName & InImageName)
```

AST · строки 358–362

```
359 Инициализирует — : ImageName(InImageName)
361 Записывает в CachedText значение FText::FromName( InImageName )
```

<a id="sym-1218091"></a>

## FSeverityToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 373 · prototype

```
FSeverityToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218092"></a>

## FSeverityToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 377 · prototype

```
TSharedRef<FSeverityToken> FSeverityToken::Create(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196914)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218093"></a>

## FSeverityToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 380 · function

```
EMessageToken::Type FSeverityToken::GetType() const
```

AST · строки 380–383

```
382 Возвращает EMessageToken::Severity
```

<a id="sym-1218094"></a>

## FSeverityToken::GetSeverity

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 387 · function

```
EMessageSeverity::Type FSeverityToken::GetSeverity() const
```

AST · строки 387–390

```
389 Возвращает Severity
```

<a id="sym-1218095"></a>

## FSeverityToken::FSeverityToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 393 · function

```
FSeverityToken::FSeverityToken(FPrivateToken,EMessageSeverity::Type InSeverity)
```

AST · строки 393–397

```
394 Инициализирует — : Severity(InSeverity)
396 Записывает в CachedText значение FTokenizedMessage::GetSeverityText( InSeverity )
```

<a id="sym-1218096"></a>

## FURLToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 408 · prototype

```
FURLToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218097"></a>

## FURLToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 412 · prototype

```
TSharedRef<FURLToken> FURLToken::Create(const FString & InURL,const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196915)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218098"></a>

## FURLToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 415 · function

```
EMessageToken::Type FURLToken::GetType() const
```

AST · строки 415–418

```
417 Возвращает EMessageToken::URL
```

<a id="sym-1218099"></a>

## FURLToken::GetURL

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 422 · function

```
const FString & FURLToken::GetURL() const
```

Границы Ctags · строки 422–425

```
424 Возвращает URL
```

<a id="sym-1218100"></a>

## FURLToken::FURLToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 428 · function

```
FURLToken::FURLToken(FPrivateToken,const FString & InURL,const FText & InMessage)
```

AST · строки 428–431

```
429 Инициализирует — : FURLToken(InURL, InMessage)
430 Пустое тело функции.
```

<a id="sym-1218101"></a>

## FURLToken::FURLToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 435 · prototype

```
FURLToken::FURLToken(const FString & InURL,const FText & InMessage)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196917)

Комментарий исходника

```
Private constructor
```

<a id="sym-1218102"></a>

## FURLToken::VisitURL

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 442 · prototype

```
void FURLToken::VisitURL(const TSharedRef<IMessageToken> & Token,FString InURL)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196916)

Комментарий исходника

```
Delegate used to visit a URL
@param	Token		The token that was clicked
@param	InURL		The URL to visit
```

<a id="sym-1218103"></a>

## FAssetNameToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 455 · prototype

```
FAssetNameToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 455–455

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218104"></a>

## FAssetNameToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 459 · prototype

```
TSharedRef<FAssetNameToken> FAssetNameToken::Create(const FString & InAssetName,const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196919)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218105"></a>

## FAssetNameToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 462 · function

```
EMessageToken::Type FAssetNameToken::GetType() const
```

AST · строки 462–465

```
464 Возвращает EMessageToken::AssetName
```

<a id="sym-1218106"></a>

## FAssetNameToken::GetAssetName

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 469 · function

```
const FString & FAssetNameToken::GetAssetName() const
```

Границы Ctags · строки 469–472

```
471 Возвращает AssetName
```

<a id="sym-1218107"></a>

## FAssetNameToken::DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 474 · prototype

```
FAssetNameToken::DECLARE_DELEGATE_OneParam(FOnGotoAsset,const FString &)
```

Явное объявление · строки 474–474

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGotoAsset,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1218108"></a>

## FAssetNameToken::OnGotoAsset

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 475 · function

```
FOnGotoAsset & FAssetNameToken::OnGotoAsset()
```

Границы Ctags · строки 475–478

```
477 Возвращает GotoAsset
```

<a id="sym-1218109"></a>

## FAssetNameToken::FAssetNameToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 481 · function

```
FAssetNameToken::FAssetNameToken(FPrivateToken,const FString & InAssetName,const FText & InMessage)
```

AST · строки 481–484

```
482 Инициализирует — : FAssetNameToken(InAssetName, InMessage)
483 Пустое тело функции.
```

<a id="sym-1218110"></a>

## FAssetNameToken::FAssetNameToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 488 · prototype

```
FAssetNameToken::FAssetNameToken(const FString & InAssetName,const FText & InMessage)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196920)

Комментарий исходника

```
Private constructor
```

<a id="sym-1218111"></a>

## FAssetNameToken::FindAsset

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 495 · prototype

```
void FAssetNameToken::FindAsset(const TSharedRef<IMessageToken> & Token,FString InAssetName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196918)

Комментарий исходника

```
Delegate used to find a file
@param	Token		The token that was clicked
@param	InURL		The file to find
```

<a id="sym-1218112"></a>

## FDocumentationToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 510 · prototype

```
FDocumentationToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 510–510

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218113"></a>

## FDocumentationToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 514 · prototype

```
TSharedRef<FDocumentationToken> FDocumentationToken::Create(const FString & InDocumentationLink,const FString & InPreviewExcerptLink=FString (),const FString & InPreviewExcerptName=FString ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196925)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218114"></a>

## FDocumentationToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 517 · function

```
EMessageToken::Type FDocumentationToken::GetType() const
```

AST · строки 517–520

```
519 Возвращает EMessageToken::Documentation
```

<a id="sym-1218115"></a>

## FDocumentationToken::GetDocumentationLink

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 524 · function

```
const FString & FDocumentationToken::GetDocumentationLink() const
```

Границы Ctags · строки 524–527

```
526 Возвращает DocumentationLink
```

<a id="sym-1218116"></a>

## FDocumentationToken::GetPreviewExcerptLink

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 530 · function

```
const FString & FDocumentationToken::GetPreviewExcerptLink() const
```

Границы Ctags · строки 530–533

```
532 Возвращает PreviewExcerptLink
```

<a id="sym-1218117"></a>

## FDocumentationToken::GetPreviewExcerptName

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 536 · function

```
const FString & FDocumentationToken::GetPreviewExcerptName() const
```

Границы Ctags · строки 536–539

```
538 Возвращает PreviewExcerptName
```

<a id="sym-1218118"></a>

## FDocumentationToken::FDocumentationToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 541 · function

```
FDocumentationToken::FDocumentationToken(FPrivateToken,const FString & InDocumentationLink,const FString & InPreviewExcerptLink,const FString & InPreviewExcerptName)
```

AST · строки 541–544

```
542 Инициализирует — : FDocumentationToken(InDocumentationLink, InPreviewExcerptLink, InPreviewExcerptName)
543 Пустое тело функции.
```

<a id="sym-1218119"></a>

## FDocumentationToken::FDocumentationToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 548 · prototype

```
FDocumentationToken::FDocumentationToken(const FString & InDocumentationLink,const FString & InPreviewExcerptLink,const FString & InPreviewExcerptName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196921)

Комментарий исходника

```
Protected constructor
```

<a id="sym-1218120"></a>

## DECLARE_DELEGATE

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 562 · prototype

```
DECLARE_DELEGATE(FOnActionTokenExecuted)
```

Явное объявление · строки 562–562

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActionTokenExecuted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1218121"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 563 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FCanExecuteActionToken)
```

Явное объявление · строки 563–563

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanExecuteActionToken). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1218122"></a>

## FActionToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 572 · prototype

```
FActionToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 572–572

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218123"></a>

## FActionToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 577 · prototype

```
TSharedRef<FActionToken> FActionToken::Create(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,bool bInSingleUse=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196922)

Комментарий исходника

```
Factory methods, tokens can only be constructed as shared refs
```

<a id="sym-1218124"></a>

## FActionToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 578 · prototype

```
TSharedRef<FActionToken> FActionToken::Create(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,const FCanExecuteActionToken & InCanExecuteAction,bool bInSingleUse=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196923)

<a id="sym-1218125"></a>

## FActionToken::ExecuteAction

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 581 · function

```
void FActionToken::ExecuteAction()
```

AST · строки 581–585

```
583 Вызывает ActionDelegate.ExecuteIfBound()
584 Записывает в bActionExecuted значение true
```

<a id="sym-1218126"></a>

## FActionToken::GetActionDescription

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 588 · function

```
const FText & FActionToken::GetActionDescription()
```

Границы Ctags · строки 588–591

```
590 Возвращает ActionDescription
```

<a id="sym-1218127"></a>

## FActionToken::CanExecuteAction

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 594 · function

```
bool FActionToken::CanExecuteAction() const
```

AST · строки 594–597

```
596 Возвращает ActionDelegate.IsBound() && (!bSingleUse || !bActionExecuted) && (!CanExecuteActionDelegate.IsBound() || CanExecuteActionDelegate.Execute())
```

<a id="sym-1218128"></a>

## FActionToken::IsValidAction

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 600 · function

```
bool FActionToken::IsValidAction() const
```

Возвращает результат ActionDelegate.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает ActionDelegate.IsBound()
```

<a id="sym-1218129"></a>

## FActionToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 606 · function

```
EMessageToken::Type FActionToken::GetType() const
```

AST · строки 606–609

```
608 Возвращает EMessageToken::Action
```

<a id="sym-1218130"></a>

## FActionToken::FActionToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 611 · function

```
FActionToken::FActionToken(FPrivateToken,const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,bool bInSingleUse)
```

AST · строки 611–614

```
612 Инициализирует — : FActionToken(InActionName, InActionDescription, InAction, bInSingleUse)
613 Пустое тело функции.
```

<a id="sym-1218131"></a>

## FActionToken::FActionToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 616 · function

```
FActionToken::FActionToken(FPrivateToken,const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,const FCanExecuteActionToken & InCanExecuteAction,bool bInSingleUse)
```

AST · строки 616–619

```
617 Инициализирует — : FActionToken(InActionName, InActionDescription, InAction, InCanExecuteAction, bInSingleUse)
618 Пустое тело функции.
```

<a id="sym-1218132"></a>

## FActionToken::FActionToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 624 · function

```
FActionToken::FActionToken(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,bool bInSingleUse)
```

AST · строки 624–631

```
625 Инициализирует — : ActionDelegate(InAction) , ActionDescription(InActionDescription) , bSingleUse(bInSingleUse) , bActionExecuted(false)
630 Записывает в CachedText значение InActionName
```

<a id="sym-1218133"></a>

## FActionToken::FActionToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 633 · function

```
FActionToken::FActionToken(const FText & InActionName,const FText & InActionDescription,const FOnActionTokenExecuted & InAction,const FCanExecuteActionToken & InCanExecuteAction,bool bInSingleUse)
```

AST · строки 633–641

```
634 Инициализирует — : ActionDelegate(InAction) , CanExecuteActionDelegate(InCanExecuteAction) , ActionDescription(InActionDescription) , bSingleUse(bInSingleUse) , bActionExecuted(false)
640 Записывает в CachedText значение InActionName
```

<a id="sym-1218134"></a>

## FTutorialToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 666 · prototype

```
FTutorialToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 666–666

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218135"></a>

## FTutorialToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 671 · prototype

```
TSharedRef<FTutorialToken> FTutorialToken::Create(const FString & TutorialAssetName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196924)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218136"></a>

## FTutorialToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 677 · function

```
EMessageToken::Type FTutorialToken::GetType() const
```

AST · строки 677–680

```
679 Возвращает EMessageToken::Tutorial
```

<a id="sym-1218137"></a>

## FTutorialToken::GetTutorialAssetName

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 683 · function

```
const FString & FTutorialToken::GetTutorialAssetName() const
```

Границы Ctags · строки 683–686

```
685 Возвращает TutorialAssetName
```

<a id="sym-1218138"></a>

## FTutorialToken::FTutorialToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 688 · function

```
FTutorialToken::FTutorialToken(FPrivateToken,const FString & InTutorialAssetName)
```

AST · строки 688–691

```
689 Инициализирует — : FTutorialToken(InTutorialAssetName)
690 Пустое тело функции.
```

<a id="sym-1218139"></a>

## FTutorialToken::FTutorialToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 695 · function

```
FTutorialToken::FTutorialToken(const FString & InTutorialAssetName)
```

AST · строки 695–697

```
696 Инициализирует — : TutorialAssetName(InTutorialAssetName)
697 Пустое тело функции.
```

<a id="sym-1218140"></a>

## FActorToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 711 · prototype

```
FActorToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 711–711

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218141"></a>

## FActorToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 715 · prototype

```
TSharedRef<FActorToken> FActorToken::Create(const FString & InActorPath,const FGuid & InActorGuid,const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196926)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1218142"></a>

## FActorToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 718 · function

```
EMessageToken::Type FActorToken::GetType() const
```

AST · строки 718–721

```
720 Возвращает EMessageToken::Actor
```

<a id="sym-1218143"></a>

## FActorToken::GetOnMessageTokenActivated

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 723 · prototype

```
const FOnMessageTokenActivated & FActorToken::GetOnMessageTokenActivated() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196928)

<a id="sym-1218144"></a>

## FActorToken::GetActorPath

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 727 · function

```
const FString & FActorToken::GetActorPath() const
```

Границы Ctags · строки 727–730

```
729 Возвращает ActorPath
```

<a id="sym-1218145"></a>

## FActorToken::GetActorGuid

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 733 · function

```
const FGuid & FActorToken::GetActorGuid() const
```

Границы Ctags · строки 733–736

```
735 Возвращает ActorGuid
```

<a id="sym-1218146"></a>

## FActorToken::DefaultOnMessageTokenActivated

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 739 · function

```
FOnMessageTokenActivated & FActorToken::DefaultOnMessageTokenActivated()
```

Границы Ctags · строки 739–742

```
741 Возвращает DefaultMessageTokenActivated
```

<a id="sym-1218147"></a>

## FActorToken::FActorToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 745 · function

```
FActorToken::FActorToken(FPrivateToken,const FString & InActorPath,const FGuid & InActorGuid,const FText & InMessage)
```

AST · строки 745–748

```
746 Инициализирует — : FActorToken(InActorPath, InActorGuid, InMessage)
747 Пустое тело функции.
```

<a id="sym-1218148"></a>

## FActorToken::FActorToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 752 · prototype

```
FActorToken::FActorToken(const FString & InActorPath,const FGuid & InActorGuid,const FText & InMessage)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196927)

Комментарий исходника

```
Private constructor
```

<a id="sym-1218149"></a>

## FFixResult::Success

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 774 · function

```
FFixResult FFixResult::Success(const FText & Message)
```

AST · строки 774–777

```
776 Возвращает {true, Message}
```

<a id="sym-1218150"></a>

## FFixResult::Success

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 779 · function

```
FFixResult FFixResult::Success()
```

AST · строки 779–782

```
781 Возвращает {true, FText::GetEmpty()}
```

<a id="sym-1218151"></a>

## FFixResult::Failure

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 784 · function

```
FFixResult FFixResult::Failure(const FText & Message)
```

AST · строки 784–787

```
786 Возвращает {false, Message}
```

<a id="sym-1218152"></a>

## FFixToken::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 807 · prototype

```
FFixToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 807–807

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218153"></a>

## FFixToken::Create

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 811 · prototype

```
TSharedRef<FFixToken> FFixToken::Create(const FText & InName,TSharedRef<UE::DataValidation::IFixer> InFixer,int32 InFixIndex)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196929)

Комментарий исходника

```
Creates an FFixToken out of an IFixer and a fix index. Prefer IFixer::CreateToken over this.
```

<a id="sym-1218154"></a>

## FFixToken::GetType

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 813 · function

```
EMessageToken::Type FFixToken::GetType() const
```

AST · строки 813–816

```
815 Возвращает EMessageToken::Fix
```

<a id="sym-1218155"></a>

## FFixToken::GetFixer

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 818 · function

```
TSharedRef<UE::DataValidation::IFixer> FFixToken::GetFixer() const
```

Возвращает результат Fixer.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–818

```
818 Возвращает Fixer.ToSharedRef()
```

<a id="sym-1218156"></a>

## FFixToken::GetFixIndex

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 819 · function

```
int32 FFixToken::GetFixIndex() const
```

AST · строки 819–819

```
819 Возвращает FixIndex
```

<a id="sym-1218157"></a>

## FFixToken::SetFix

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 820 · function

```
void FFixToken::SetFix(TSharedRef<UE::DataValidation::IFixer> InFixer,int32 InFixIndex)
```

AST · строки 820–824

```
822 Записывает в Fixer значение InFixer
823 Записывает в FixIndex значение InFixIndex
```

<a id="sym-1218158"></a>

## FFixToken::FFixToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 826 · function

```
FFixToken::FFixToken(FPrivateToken,const FText & InName,TSharedPtr<UE::DataValidation::IFixer> Fixer,int32 FixIndex)
```

AST · строки 826–828

```
827 Инициализирует — : FFixToken(InName, MoveTemp(Fixer), FixIndex)
828 Пустое тело функции.
```

<a id="sym-1218159"></a>

## FFixToken::FFixToken

Source/Runtime/Core/Public/Logging/TokenizedMessage.h, строка 831 · prototype

```
FFixToken::FFixToken(const FText & InName,TSharedPtr<UE::DataValidation::IFixer> InFixer,int32 InFixIndex)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196930)

<a id="sym-1218160"></a>

## MainThreadCall

Source/Runtime/Core/Public/Mac/CocoaThread.h, строка 46 · function

```
void MainThreadCall(dispatch_block_t Block,NSString * WaitMode,bool const bWait=true)
```

Передаёт управление MainThreadCall с аргументами Block, bWait, WaitMode. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает MainThreadCall(Block, bWait, WaitMode)
```

<a id="sym-1218161"></a>

## GameThreadCall

Source/Runtime/Core/Public/Mac/CocoaThread.h, строка 74 · prototype

```
void GameThreadCall(dispatch_block_t Block,bool const bWait=true,NSArray * SendModes=@[NSDefaultRunLoopMode])
```

[Разбор связанной реализации](symbols-1197.md#sym-1196960)

Комментарий исходника

```
Schedule a block to be executed on GameThread
@param Block - The block to execute on GameThread, example: ^{ UE_LOG(LogMac, Log, TEXT("Hello GameThread"); }
@param bWait - Wether or not to wait until the block is executed.
@param SendModes - The modes for the block we are scheduling, this is use to specify who can execute the scheduled block.

Be careful to make sure that GameThread will be processing at least one of the modes or you could end up causing a deadlock by preventing further progress.
```

<a id="sym-1218162"></a>

## GameThreadCall

Source/Runtime/Core/Public/Mac/CocoaThread.h, строка 77 · function

```
void GameThreadCall(dispatch_block_t Block,NSArray * SendModes,bool const bWait=true)
```

Передаёт управление GameThreadCall с аргументами Block, bWait, SendModes. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает GameThreadCall(Block, bWait, SendModes)
```

<a id="sym-1218163"></a>

## RunGameThread

Source/Runtime/Core/Public/Mac/CocoaThread.h, строка 97 · prototype

```
void RunGameThread(id Target,SEL Selector)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196962)

<a id="sym-1218164"></a>

## ProcessGameThreadEvents

Source/Runtime/Core/Public/Mac/CocoaThread.h, строка 99 · prototype

```
void ProcessGameThreadEvents(void)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196963)

<a id="sym-1218165"></a>

## FMacErrorOutputDevice::FMacErrorOutputDevice

Source/Runtime/Core/Public/Mac/MacErrorOutputDevice.h, строка 12 · prototype

```
FMacErrorOutputDevice::FMacErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196964)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1218166"></a>

## FMacErrorOutputDevice::Serialize

Source/Runtime/Core/Public/Mac/MacErrorOutputDevice.h, строка 20 · prototype

```
void FMacErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196965)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1218167"></a>

## FMacErrorOutputDevice::HandleError

Source/Runtime/Core/Public/Mac/MacErrorOutputDevice.h, строка 26 · prototype

```
void FMacErrorOutputDevice::HandleError()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196966)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1218168"></a>

## FMacErrorOutputDevice::HandleErrorRestoreUI

Source/Runtime/Core/Public/Mac/MacErrorOutputDevice.h, строка 35 · prototype

```
void FMacErrorOutputDevice::HandleErrorRestoreUI()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196967)

Комментарий исходника

```
Callback to allow FMacApplicationErrorOutputDevice to restore the UI.
```

<a id="sym-1218169"></a>

## FMacGPUDescriptorCommon::~FMacGPUDescriptorCommon

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 17 · prototype

```
FMacGPUDescriptorCommon::~FMacGPUDescriptorCommon()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197022)

<a id="sym-1218170"></a>

## FMacGPUDescriptorCommon::operator =

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 19 · prototype

```
FMacGPUDescriptorCommon & FMacGPUDescriptorCommon::operator =(FMacGPUDescriptorCommon const & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1218171"></a>

## FMacGPUDescriptorCommon::GetPerformanceStatistics

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 21 · prototype

```
TMap<FString,float> FMacGPUDescriptorCommon::GetPerformanceStatistics() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197025)

<a id="sym-1218172"></a>

## FMacGPUDescriptorCommon::FMacGPUDescriptorCommon

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 24 · prototype

```
FMacGPUDescriptorCommon::FMacGPUDescriptorCommon()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218173"></a>

## FMacGPUDescriptorCommon::FMacGPUDescriptorCommon

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 25 · prototype

```
FMacGPUDescriptorCommon::FMacGPUDescriptorCommon(FMacGPUDescriptorCommon const & Other)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1218174"></a>

## FMacGPUDescriptorCommon::FMacGPUDescriptorCommon

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 26 · prototype

```
FMacGPUDescriptorCommon::FMacGPUDescriptorCommon(FMacGPUDescriptorCommon && Other)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1218175"></a>

## FMacGPUDescriptorCommon::CopyFrom

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 28 · prototype

```
void FMacGPUDescriptorCommon::CopyFrom(FMacGPUDescriptorCommon const & Other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 890](symbols-1198.md#sym-1197024)

<a id="sym-1218176"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 50 · prototype

```
FMacGPUDescriptor::FMacGPUDescriptor()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218177"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 51 · prototype

```
FMacGPUDescriptor::FMacGPUDescriptor(FMacGPUDescriptor const & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197026) · [вариант 2](symbols-1198.md#sym-1197030)

<a id="sym-1218178"></a>

## FMacGPUDescriptor::~FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 53 · prototype

```
FMacGPUDescriptor::~FMacGPUDescriptor()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197027) · [вариант 2](symbols-1198.md#sym-1197031)

<a id="sym-1218179"></a>

## FMacGPUDescriptor::CopyFromImpl

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 56 · prototype

```
void FMacGPUDescriptor::CopyFromImpl(FMacGPUDescriptorCommon const & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1218180"></a>

## FMacGPUDescriptor::GetPerformanceStatisticsImpl

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 57 · prototype

```
TMap<FString,float> FMacGPUDescriptor::GetPerformanceStatisticsImpl() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197033)

<a id="sym-1218181"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 71 · prototype

```
FMacGPUDescriptor::FMacGPUDescriptor()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218182"></a>

## FMacGPUDescriptor::FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 72 · prototype

```
FMacGPUDescriptor::FMacGPUDescriptor(FMacGPUDescriptor const & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197026) · [вариант 2](symbols-1198.md#sym-1197030)

<a id="sym-1218183"></a>

## FMacGPUDescriptor::~FMacGPUDescriptor

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 74 · prototype

```
FMacGPUDescriptor::~FMacGPUDescriptor()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197027) · [вариант 2](symbols-1198.md#sym-1197031)

<a id="sym-1218184"></a>

## FMacGPUDescriptor::CopyFromImpl

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 77 · prototype

```
void FMacGPUDescriptor::CopyFromImpl(FMacGPUDescriptorCommon const & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1218185"></a>

## FMacGPUDescriptor::GetPerformanceStatisticsImpl

Source/Runtime/Core/Public/Mac/MacGPUDescriptor.h, строка 78 · prototype

```
TMap<FString,float> FMacGPUDescriptor::GetPerformanceStatisticsImpl() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197033)

<a id="sym-1218186"></a>

## FMacMallocZone::FMacMallocZone

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 16 · prototype

```
FMacMallocZone::FMacMallocZone(uint64 const InitialSize)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196968)

<a id="sym-1218187"></a>

## FMacMallocZone::~FMacMallocZone

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 17 · prototype

```
FMacMallocZone::~FMacMallocZone()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196969)

<a id="sym-1218188"></a>

## FMacMallocZone::Malloc

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 20 · prototype

```
void * FMacMallocZone::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196970)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1218189"></a>

## FMacMallocZone::Realloc

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 22 · prototype

```
void * FMacMallocZone::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196971)

<a id="sym-1218190"></a>

## FMacMallocZone::Free

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 24 · prototype

```
void FMacMallocZone::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196972)

<a id="sym-1218191"></a>

## FMacMallocZone::GetAllocationSize

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 26 · prototype

```
bool FMacMallocZone::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196973)

<a id="sym-1218192"></a>

## FMacMallocZone::IsInternallyThreadSafe

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 28 · prototype

```
bool FMacMallocZone::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196974)

<a id="sym-1218193"></a>

## FMacMallocZone::ValidateHeap

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 30 · prototype

```
bool FMacMallocZone::ValidateHeap()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196975)

<a id="sym-1218194"></a>

## FMacMallocZone::GetDescriptiveName

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 32 · prototype

```
const TCHAR * FMacMallocZone::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196976)

<a id="sym-1218195"></a>

## FMacMallocCrashHandler::FMacMallocCrashHandler

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 44 · prototype

```
FMacMallocCrashHandler::FMacMallocCrashHandler(uint64 const InitialSize)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196977)

<a id="sym-1218196"></a>

## FMacMallocCrashHandler::~FMacMallocCrashHandler

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 46 · prototype

```
FMacMallocCrashHandler::~FMacMallocCrashHandler()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196978)

<a id="sym-1218197"></a>

## FMacMallocCrashHandler::Enable

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 48 · prototype

```
void FMacMallocCrashHandler::Enable(FMacCrashContext * Context,uint32 CrashedThreadId)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196979)

<a id="sym-1218198"></a>

## FMacMallocCrashHandler::Malloc

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 51 · prototype

```
void * FMacMallocCrashHandler::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196980)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1218199"></a>

## FMacMallocCrashHandler::Realloc

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 53 · prototype

```
void * FMacMallocCrashHandler::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196981)

<a id="sym-1218200"></a>

## FMacMallocCrashHandler::Free

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 55 · prototype

```
void FMacMallocCrashHandler::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196982)

<a id="sym-1218201"></a>

## FMacMallocCrashHandler::GetAllocationSize

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 57 · prototype

```
bool FMacMallocCrashHandler::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196983)

<a id="sym-1218202"></a>

## FMacMallocCrashHandler::GetDescriptiveName

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 59 · prototype

```
const TCHAR * FMacMallocCrashHandler::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196984)

<a id="sym-1218203"></a>

## FMacMallocCrashHandler::IsOnCrashedThread

Source/Runtime/Core/Public/Mac/MacMallocZone.h, строка 62 · prototype

```
bool FMacMallocCrashHandler::IsOnCrashedThread(void)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196985)

<a id="sym-1218204"></a>

## FMacCrashContext::FMacCrashContext

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 10 · prototype

```
FMacCrashContext::FMacCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197071)

Комментарий исходника

```
Constructor
```

<a id="sym-1218205"></a>

## FMacCrashContext::CopyMinidump

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 13 · prototype

```
void FMacCrashContext::CopyMinidump(char const * OutputPath,char const * InputPath) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197072)

Комментарий исходника

```
Copies the PLCrashReporter minidump
```

<a id="sym-1218206"></a>

## FMacCrashContext::GenerateInfoInFolder

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 16 · prototype

```
void FMacCrashContext::GenerateInfoInFolder(char const * const InfoFolder) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197073)

Комментарий исходника

```
Generates the ensure/crash info into the given folder
```

<a id="sym-1218207"></a>

## FMacCrashContext::GenerateInfoAndLaunchCrashReporter

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 19 · prototype

```
void FMacCrashContext::GenerateInfoAndLaunchCrashReporter(bool IsCrash) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197074)

Комментарий исходника

```
Generates crash or ensure information for reporter
```

<a id="sym-1218208"></a>

## FMacCrashContext::GenerateCrashInfoAndLaunchReporter

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 22 · prototype

```
void FMacCrashContext::GenerateCrashInfoAndLaunchReporter() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197075)

Комментарий исходника

```
Generates information for crash reporter
```

<a id="sym-1218209"></a>

## FMacCrashContext::GenerateEnsureInfoAndLaunchReporter

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 25 · prototype

```
void FMacCrashContext::GenerateEnsureInfoAndLaunchReporter() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197076)

Комментарий исходника

```
Generates information for ensures sent via the CrashReporter
```

<a id="sym-1218210"></a>

## FMacCrashContext::CaptureAllThreadContext

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 28 · prototype

```
void FMacCrashContext::CaptureAllThreadContext(uint32 ThreadIdEnteredOn) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197078)

Комментарий исходника

```
Captures all information about all threads
```

<a id="sym-1218211"></a>

## FMacCrashContext::GetPlatformAllThreadContextsString

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 31 · prototype

```
bool FMacCrashContext::GetPlatformAllThreadContextsString(FString & OutStr) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197079)

<a id="sym-1218212"></a>

## FMacCrashContext::AddThreadContext

Source/Runtime/Core/Public/Mac/MacPlatformCrashContext.h, строка 34 · prototype

```
void FMacCrashContext::AddThreadContext(uint32 ThreadIdEnteredOn,uint32 ThreadId,const FString & ThreadName,const TArray<FCrashStackFrame> & PortableCallStack) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197077)

<a id="sym-1218213"></a>

## FMacPlatformMath::IsNaN

Source/Runtime/Core/Public/Mac/MacPlatformMath.h, строка 20 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformMath::IsNaN(float A)
```

AST · строки 20–20

```
20 Возвращает isnan(A) != 0
```

<a id="sym-1218214"></a>

## FMacPlatformMath::IsNaN

Source/Runtime/Core/Public/Mac/MacPlatformMath.h, строка 21 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformMath::IsNaN(double A)
```

AST · строки 21–21

```
21 Возвращает isnan(A) != 0
```

<a id="sym-1218215"></a>

## FMacPlatformMath::IsFinite

Source/Runtime/Core/Public/Mac/MacPlatformMath.h, строка 22 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformMath::IsFinite(float A)
```

Возвращает результат isfinite с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает isfinite(A)
```

<a id="sym-1218216"></a>

## FMacPlatformMath::IsFinite

Source/Runtime/Core/Public/Mac/MacPlatformMath.h, строка 23 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformMath::IsFinite(double A)
```

Возвращает результат isfinite с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает isfinite(A)
```

<a id="sym-1218217"></a>

## FMacPlatformMemory::FMacSharedMemoryRegion::GetFileDescriptor

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 23 · function

```
int FMacPlatformMemory::FMacSharedMemoryRegion::GetFileDescriptor() const
```

AST · строки 23–23

```
23 Возвращает Fd
```

<a id="sym-1218218"></a>

## FMacPlatformMemory::FMacSharedMemoryRegion::NeedsToUnlinkRegion

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 26 · function

```
bool FMacPlatformMemory::FMacSharedMemoryRegion::NeedsToUnlinkRegion() const
```

AST · строки 26–26

```
26 Возвращает bCreatedThisRegion
```

<a id="sym-1218219"></a>

## FMacPlatformMemory::FMacSharedMemoryRegion::FMacSharedMemoryRegion

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 28 · function

```
FMacPlatformMemory::FMacSharedMemoryRegion::FMacSharedMemoryRegion(const FString & InName,uint32 InAccessMode,void * InAddress,SIZE_T InSize,int InFd,bool bInCreatedThisRegion)
```

AST · строки 28–32

```
29 Инициализирует — : FSharedMemoryRegion(InName, InAccessMode, InAddress, InSize) , Fd(InFd) , bCreatedThisRegion(bInCreatedThisRegion)
32 Пустое тело функции.
```

<a id="sym-1218220"></a>

## FMacPlatformMemory::GetStats

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 46 · prototype

```
FPlatformMemoryStats FMacPlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196990)

Комментарий исходника

```
~ Begin FGenericPlatformMemory Interface
```

<a id="sym-1218221"></a>

## FMacPlatformMemory::GetConstants

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 47 · prototype

```
const FPlatformMemoryConstants & FMacPlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196991)

<a id="sym-1218222"></a>

## FMacPlatformMemory::BaseAllocator

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 48 · prototype

```
FMalloc * FMacPlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196989)

<a id="sym-1218223"></a>

## FMacPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 52 · prototype

```
FSharedMemoryRegion * FMacPlatformMemory::MapNamedSharedMemoryRegion(const FString & InName,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196992)

<a id="sym-1218224"></a>

## FMacPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Public/Mac/MacPlatformMemory.h, строка 53 · prototype

```
bool FMacPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196993)

<a id="sym-1218225"></a>

## FMacPlatformMisc::PlatformPreInit

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 26 · prototype

```
void FMacPlatformMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197008)

<a id="sym-1218226"></a>

## FMacPlatformMisc::PlatformInit

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 27 · prototype

```
void FMacPlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197009)

<a id="sym-1218227"></a>

## FMacPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 28 · prototype

```
void FMacPlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197011)

<a id="sym-1218228"></a>

## FMacPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 30 · function

```
UE_FORCEINLINE_HINT int32 FMacPlatformMisc::GetMaxPathLength()
```

AST · строки 30–33

```
32 Возвращает MAC_MAX_PATH
```

<a id="sym-1218229"></a>

## FMacPlatformMisc::GetPathVarDelimiter

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 35 · function

```
const TCHAR * FMacPlatformMisc::GetPathVarDelimiter()
```

Возвращает результат TEXT с аргументами ":". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT(":")
```

<a id="sym-1218230"></a>

## FMacPlatformMisc::GetMacAddress

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 40 · prototype

```
TArray<uint8> FMacPlatformMisc::GetMacAddress()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197012)

<a id="sym-1218231"></a>

## FMacPlatformMisc::RequestExit

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 42 · prototype

```
void FMacPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197013)

<a id="sym-1218232"></a>

## FMacPlatformMisc::MessageBoxExt

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 43 · prototype

```
EAppReturnType::Type FMacPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197014)

<a id="sym-1218233"></a>

## FMacPlatformMisc::CommandLineCommands

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 44 · prototype

```
bool FMacPlatformMisc::CommandLineCommands()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197016)

<a id="sym-1218234"></a>

## FMacPlatformMisc::NumberOfCores

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 45 · prototype

```
int32 FMacPlatformMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197018)

<a id="sym-1218235"></a>

## FMacPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 46 · prototype

```
int32 FMacPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197019)

<a id="sym-1218236"></a>

## FMacPlatformMisc::NormalizePath

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 47 · prototype

```
void FMacPlatformMisc::NormalizePath(FString & InPath)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197020)

<a id="sym-1218237"></a>

## FMacPlatformMisc::NormalizePath

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 48 · prototype

```
void FMacPlatformMisc::NormalizePath(FStringBuilderBase & InPath)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197021)

<a id="sym-1218238"></a>

## FMacPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 49 · prototype

```
FString FMacPlatformMisc::GetPrimaryGPUBrand()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197043)

<a id="sym-1218239"></a>

## FMacPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 50 · prototype

```
struct:FGPUDriverInfo FMacPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription,bool bVerbose=true)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197044)

<a id="sym-1218240"></a>

## FMacPlatformMisc::GetOSVersions

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 51 · prototype

```
void FMacPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197045)

<a id="sym-1218241"></a>

## FMacPlatformMisc::GetOSVersion

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 52 · prototype

```
FString FMacPlatformMisc::GetOSVersion()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197046)

<a id="sym-1218242"></a>

## FMacPlatformMisc::HasPlatformFeature

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 53 · prototype

```
bool FMacPlatformMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197084)

<a id="sym-1218243"></a>

## FMacPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 54 · prototype

```
bool FMacPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197048)

<a id="sym-1218244"></a>

## FMacPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 55 · prototype

```
bool FMacPlatformMisc::HasSeparateChannelForDebugOutput()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197049)

<a id="sym-1218245"></a>

## FMacPlatformMisc::GetBonjourName

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 56 · prototype

```
FString FMacPlatformMisc::GetBonjourName()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197050)

<a id="sym-1218246"></a>

## FMacPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 63 · prototype

```
const TCHAR * FMacPlatformMisc::GetNullRHIShaderFormat()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197017)

Комментарий исходника

```
Determines the shader format for the plarform

@return	Returns the shader format to be used by that platform
```

<a id="sym-1218247"></a>

## FMacPlatformMisc::GetCPUVendor

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 70 · prototype

```
FString FMacPlatformMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197051)

Комментарий исходника

```
Uses cpuid instruction to get the vendor string

@return	CPU vendor name
```

<a id="sym-1218248"></a>

## FMacPlatformMisc::GetCPUBrand

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 77 · prototype

```
FString FMacPlatformMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197052)

Комментарий исходника

```
Uses cpuid instruction to get the CPU brand string

@return    CPU brand string
```

<a id="sym-1218249"></a>

## FMacPlatformMisc::GetCPUInfo

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 93 · prototype

```
uint32 FMacPlatformMisc::GetCPUInfo()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197053)

Комментарий исходника

```
Uses cpuid instruction to get the vendor string

@return	CPU info bitfield

		Bits 0-3	Stepping ID
		Bits 4-7	Model
		Bits 8-11	Family
		Bits 12-13	Processor type (Intel) / Reserved (AMD)
		Bits 14-15	Reserved
		Bits 16-19	Extended model
		Bits 20-27	Extended family
		Bits 28-31	Reserved
```

<a id="sym-1218250"></a>

## FMacPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 95 · prototype

```
void FMacPlatformMisc::SetGracefulTerminationHandler()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197069)

<a id="sym-1218251"></a>

## FMacPlatformMisc::SetCrashHandler

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 97 · prototype

```
void FMacPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

[Разбор связанной реализации](symbols-1198.md#sym-1197070)

<a id="sym-1218252"></a>

## FMacPlatformMisc::GetFileManagerName

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 100 · prototype

```
FText FMacPlatformMisc::GetFileManagerName()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197054)

Комментарий исходника

```
@return Get the name of the platform specific file manager (Finder)
```

<a id="sym-1218253"></a>

## FMacPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 105 · prototype

```
bool FMacPlatformMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197055)

Комментарий исходника

```
Returns whether the platform is running on battery power or not.
```

<a id="sym-1218254"></a>

## FMacPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 107 · prototype

```
IPlatformChunkInstall * FMacPlatformMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197088)

<a id="sym-1218255"></a>

## FMacPlatformMisc::MacOSXVersionCompare

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 112 · prototype

```
int32 FMacPlatformMisc::MacOSXVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197057)

Комментарий исходника

```
Returns if current < target returns 1, if current > target returns 1, else current == target and returns 0.
```

<a id="sym-1218256"></a>

## FMacPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 117 · prototype

```
FString FMacPlatformMisc::GetOperatingSystemId()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197058)

Комментарий исходника

```
Gets a globally unique ID the represents a particular operating system install.
```

<a id="sym-1218257"></a>

## FMacPlatformMisc::GetXcodePath

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 119 · prototype

```
FString FMacPlatformMisc::GetXcodePath()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197059)

<a id="sym-1218258"></a>

## FMacPlatformMisc::XCodeVersionCompare

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 124 · prototype

```
int32 FMacPlatformMisc::XCodeVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197060)

Комментарий исходника

```
Returns if current < target returns 1, if current > target returns 1, else current == target and returns 0.
```

<a id="sym-1218259"></a>

## FMacPlatformMisc::IsSupportedXcodeVersionInstalled

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 126 · prototype

```
bool FMacPlatformMisc::IsSupportedXcodeVersionInstalled()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197061)

<a id="sym-1218260"></a>

## FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 129 · prototype

```
bool FMacPlatformMisc::IsRunningOnRecommendedMinSpecHardware()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197062)

<a id="sym-1218261"></a>

## FMacPlatformMisc::MergeDefaultArgumentsIntoCommandLine

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 132 · prototype

```
void FMacPlatformMisc::MergeDefaultArgumentsIntoCommandLine(FString & CommandLine,FString DefaultArguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1218262"></a>

## FMacPlatformMisc::GPUChangeNotification

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 142 · prototype

```
void FMacPlatformMisc::GPUChangeNotification(uint64_t DeviceRegistryID,EMacGPUNotification Notification)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197040)

Комментарий исходника

```
Handle GPU change notifications.
```

<a id="sym-1218263"></a>

## FMacPlatformMisc::GetGPUDescriptors

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 147 · prototype

```
TArray<FGPUDescriptor> const & FMacPlatformMisc::GetGPUDescriptors()
```

Комментарий исходника

```
Returns the static list of GPUs in the current machine.
```

<a id="sym-1218264"></a>

## FMacPlatformMisc::GetExplicitRendererIndex

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 150 · prototype

```
int32 FMacPlatformMisc::GetExplicitRendererIndex()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197042)

Комментарий исходника

```
Returns the index of the GPU to use or -1 if we should just use the default.
```

<a id="sym-1218265"></a>

## FMacPlatformMisc::UpdateDriverMonitorStatistics

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 153 · prototype

```
void FMacPlatformMisc::UpdateDriverMonitorStatistics(int32 DeviceIndex)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197086)

Комментарий исходника

```
Update the driver monitor statistics for the given GPU - called once a frame by the Mac RHI's, no need to call otherwise - use GetPerformanceStatistics instead.
```

<a id="sym-1218266"></a>

## FMacPlatformMisc::GetDefaultStackSize

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 155 · prototype

```
int FMacPlatformMisc::GetDefaultStackSize()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197087)

<a id="sym-1218267"></a>

## FMacPlatformMisc::PostInitMacAppInfoUpdate

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 158 · prototype

```
void FMacPlatformMisc::PostInitMacAppInfoUpdate()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197010)

Комментарий исходника

```
Updates variables in GMacAppInfo that cannot be initialized before PlatformPostInit()
```

<a id="sym-1218268"></a>

## FMacPlatformMisc::ChooseHDRDeviceAndColorGamut

Source/Runtime/Core/Public/Mac/MacPlatformMisc.h, строка 160 · function

```
void FMacPlatformMisc::ChooseHDRDeviceAndColorGamut(uint32 DeviceId,uint32 DisplayNitLevel,EDisplayOutputFormat & OutputDevice,EDisplayColorGamut & ColorGamut)
```

AST · строки 160–165

```
163 Записывает в OutputDevice значение DisplayNitLevel == 1000 ? EDisplayOutputFormat::HDR_ACES_1000nit_ScRGB : EDisplayOutputFormat::HDR_ACES_2000nit_ScRGB
164 Записывает в ColorGamut значение EDisplayColorGamut::DCIP3_D65
```

<a id="sym-1218269"></a>

## FMacPlatformMiscEx::GetNSOperatingSystemVersion

Source/Runtime/Core/Public/Mac/MacPlatformMiscEx.h, строка 14 · prototype

```
NSOperatingSystemVersion FMacPlatformMiscEx::GetNSOperatingSystemVersion()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197047)

<a id="sym-1218270"></a>

## FMacPlatformMiscEx::GetSupportedDisplayMode

Source/Runtime/Core/Public/Mac/MacPlatformMiscEx.h, строка 15 · prototype

```
CGDisplayModeRef FMacPlatformMiscEx::GetSupportedDisplayMode(CGDirectDisplayID DisplayID,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197064)

<a id="sym-1218271"></a>

## FMacPlatformMiscEx::VersionCompare

Source/Runtime/Core/Public/Mac/MacPlatformMiscEx.h, строка 20 · prototype

```
int32 FMacPlatformMiscEx::VersionCompare(const NSOperatingSystemVersion & VersionA,const NSOperatingSystemVersion & VersionB)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197056)

Комментарий исходника

```
Returns if A < B returns -1, if A > B returns 1, else A == B and returns 0.
```

<a id="sym-1218272"></a>

## UE::FMacSystemWideMutex::FMacSystemWideMutex

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 17 · prototype

```
UE::FMacSystemWideMutex::FMacSystemWideMutex(const FMacSystemWideMutex &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1218273"></a>

## UE::FMacSystemWideMutex::operator =

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 18 · prototype

```
FMacSystemWideMutex & UE::FMacSystemWideMutex::operator =(const FMacSystemWideMutex &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1218274"></a>

## UE::FMacSystemWideMutex::FMacSystemWideMutex

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 21 · prototype

```
UE::FMacSystemWideMutex::FMacSystemWideMutex(const FString & InName,FTimespan InTimeout=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1198.md#sym-1197089)

Комментарий исходника

```
Construct a named, system-wide mutex and attempt to get access/ownership of it.
```

<a id="sym-1218275"></a>

## UE::FMacSystemWideMutex::~FMacSystemWideMutex

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 24 · prototype

```
UE::FMacSystemWideMutex::~FMacSystemWideMutex()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197090)

Комментарий исходника

```
Destructor releases system-wide mutex if it is currently owned.
```

<a id="sym-1218276"></a>

## UE::FMacSystemWideMutex::IsValid

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 31 · prototype

```
bool UE::FMacSystemWideMutex::IsValid() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197091)

Комментарий исходника

```
Does the calling thread have ownership of the system-wide mutex?

@return True if obtained. WARNING: Returns true for an owned but previously abandoned locks so shared resources can be in undetermined states. You must handle shared data robustly.
```

<a id="sym-1218277"></a>

## UE::FMacSystemWideMutex::Release

Source/Runtime/Core/Public/Mac/MacPlatformMutex.h, строка 34 · prototype

```
void UE::FMacSystemWideMutex::Release()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197092)

Комментарий исходника

```
Releases system-wide mutex if it is currently owned.
```

<a id="sym-1218278"></a>

## FMacPlatformOutputDevices::GetEventLog

Source/Runtime/Core/Public/Mac/MacPlatformOutputDevices.h, строка 12 · prototype

```
FOutputDevice * FMacPlatformOutputDevices::GetEventLog()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197093)

<a id="sym-1218279"></a>

## FMacPlatformOutputDevices::GetError

Source/Runtime/Core/Public/Mac/MacPlatformOutputDevices.h, строка 13 · prototype

```
FOutputDeviceError * FMacPlatformOutputDevices::GetError()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197094)

<a id="sym-1218280"></a>

## FProcState::FProcState

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 16 · prototype

```
FProcState::FProcState(const FProcState &)
```

[Разбор связанной реализации](symbols-1234.md#sym-1233278)

<a id="sym-1218281"></a>

## FProcState::operator =

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 17 · prototype

```
FProcState & FProcState::operator =(const FProcState &)
```

[Разбор связанной реализации](symbols-1234.md#sym-1233279)

<a id="sym-1218282"></a>

## FProcState::FProcState

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 20 · prototype

```
FProcState::FProcState(pid_t InProcessId)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197119)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1218283"></a>

## FProcState::~FProcState

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 23 · prototype

```
FProcState::~FProcState()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197120)

Комментарий исходника

```
Destructor.
```

<a id="sym-1218284"></a>

## FProcState::GetProcessId

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 26 · function

```
UE_FORCEINLINE_HINT pid_t FProcState::GetProcessId() const
```

AST · строки 26–29

```
28 Возвращает ProcessId
```

<a id="sym-1218285"></a>

## FProcState::IsRunning

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 36 · prototype

```
bool FProcState::IsRunning()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197121)

Комментарий исходника

```
Returns whether this process is running.

@return true if running
```

<a id="sym-1218286"></a>

## FProcState::GetReturnCode

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 45 · prototype

```
bool FProcState::GetReturnCode(int32 * ReturnCodePtr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197122)

Комментарий исходника

```
Returns child's return code (only valid to call if not running)

@param ReturnCode set to return code if not NULL (use the value only if method returned true)

@return return whether we have the return code (we don't if it crashed)
```

<a id="sym-1218287"></a>

## FProcState::Wait

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 51 · prototype

```
void FProcState::Wait()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197123)

Комментарий исходника

```
Waits for the process to end.
Has a side effect (stores child's return code).
```

<a id="sym-1218288"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 81 · function

```
FProcHandle::FProcHandle()
```

AST · строки 81–84

```
82 Инициализирует — : ProcInfo(nullptr), OpenedPid(-1)
83 Пустое тело функции.
```

<a id="sym-1218289"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 86 · function

```
FProcHandle::FProcHandle(FProcState * InHandle)
```

AST · строки 86–89

```
87 Инициализирует — : ProcInfo(InHandle), OpenedPid(-1)
88 Пустое тело функции.
```

<a id="sym-1218290"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 91 · function

```
FProcHandle::FProcHandle(pid_t InProcPid)
```

AST · строки 91–94

```
92 Инициализирует — : ProcInfo(nullptr), OpenedPid(InProcPid)
93 Пустое тело функции.
```

<a id="sym-1218291"></a>

## FProcHandle::Get

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 97 · function

```
UE_FORCEINLINE_HINT pid_t FProcHandle::Get() const
```

AST · строки 97–100

```
99 Возвращает ProcInfo ? ProcInfo->GetProcessId() : OpenedPid
```

<a id="sym-1218292"></a>

## FProcHandle::Reset

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 103 · function

```
void FProcHandle::Reset()
```

AST · строки 103–107

```
105 Записывает в ProcInfo значение nullptr
106 Записывает в OpenedPid значение -1
```

<a id="sym-1218293"></a>

## FProcHandle::IsValid

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 110 · function

```
UE_FORCEINLINE_HINT bool FProcHandle::IsValid() const
```

AST · строки 110–113

```
112 Возвращает ProcInfo != nullptr || OpenedPid != -1
```

<a id="sym-1218294"></a>

## FProcHandle::GetProcessInfo

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 116 · function

```
UE_FORCEINLINE_HINT FProcState * FProcHandle::GetProcessInfo() const
```

AST · строки 116–119

```
118 Возвращает ProcInfo
```

<a id="sym-1218295"></a>

## FMacPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 136 · prototype

```
FMacPlatformProcess::FProcEnumerator::FProcEnumerator()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197157)

Комментарий исходника

```
Constructor
```

<a id="sym-1218296"></a>

## FMacPlatformProcess::FProcEnumerator::FProcEnumerator

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 137 · prototype

```
FMacPlatformProcess::FProcEnumerator::FProcEnumerator(const FProcEnumerator &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1218297"></a>

## FMacPlatformProcess::FProcEnumerator::operator =

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 138 · prototype

```
FProcEnumerator & FMacPlatformProcess::FProcEnumerator::operator =(const FProcEnumerator &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1218298"></a>

## FMacPlatformProcess::FProcEnumerator::~FProcEnumerator

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 141 · prototype

```
FMacPlatformProcess::FProcEnumerator::~FProcEnumerator()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197158)

Комментарий исходника

```
Destructor
```

<a id="sym-1218299"></a>

## FMacPlatformProcess::FProcEnumerator::GetCurrent

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 144 · prototype

```
FProcEnumInfo FMacPlatformProcess::FProcEnumerator::GetCurrent() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197161)

Комментарий исходника

```
Gets current process enumerator info.
```

<a id="sym-1218300"></a>

## FMacPlatformProcess::FProcEnumerator::MoveNext

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 151 · prototype

```
bool FMacPlatformProcess::FProcEnumerator::MoveNext()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197160)

Комментарий исходника

```
Moves current to the next process.

@returns True if succeeded. False otherwise.
```

<a id="sym-1218301"></a>

## FMacPlatformProcess::FProcEnumInfo::GetPID

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 172 · prototype

```
uint32 FMacPlatformProcess::FProcEnumInfo::GetPID() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197162)

Комментарий исходника

```
Gets process PID.
```

<a id="sym-1218302"></a>

## FMacPlatformProcess::FProcEnumInfo::GetParentPID

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 175 · prototype

```
uint32 FMacPlatformProcess::FProcEnumInfo::GetParentPID() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197163)

Комментарий исходника

```
Gets parent process PID.
```

<a id="sym-1218303"></a>

## FMacPlatformProcess::FProcEnumInfo::GetName

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 178 · prototype

```
FString FMacPlatformProcess::FProcEnumInfo::GetName() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197165)

Комментарий исходника

```
Gets process name. I.e. exec name.
```

<a id="sym-1218304"></a>

## FMacPlatformProcess::FProcEnumInfo::GetFullPath

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 181 · prototype

```
FString FMacPlatformProcess::FProcEnumInfo::GetFullPath() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197164)

Комментарий исходника

```
Gets process full image path. I.e. full path of the exec file.
```

<a id="sym-1218305"></a>

## FMacPlatformProcess::FProcEnumInfo::FProcEnumInfo

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 185 · prototype

```
FMacPlatformProcess::FProcEnumInfo::FProcEnumInfo(struct kinfo_proc InProcInfo)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197159)

Комментарий исходника

```
Private constructor.
```

<a id="sym-1218306"></a>

## FMacPlatformProcess::GetDllHandle

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 191 · prototype

```
void * FMacPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197096)

<a id="sym-1218307"></a>

## FMacPlatformProcess::FreeDllHandle

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 192 · prototype

```
void FMacPlatformProcess::FreeDllHandle(void * DllHandle)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197097)

<a id="sym-1218308"></a>

## FMacPlatformProcess::GetDllExport

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 193 · prototype

```
void * FMacPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197099)

<a id="sym-1218309"></a>

## FMacPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 194 · prototype

```
uint32 FMacPlatformProcess::GetCurrentProcessId()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197128)

<a id="sym-1218310"></a>

## FMacPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 195 · prototype

```
uint32 FMacPlatformProcess::GetCurrentCoreNumber()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197129)

<a id="sym-1218311"></a>

## FMacPlatformProcess::BaseDir

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 196 · prototype

```
const TCHAR * FMacPlatformProcess::BaseDir()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197135)

<a id="sym-1218312"></a>

## FMacPlatformProcess::ComputerName

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 197 · prototype

```
const TCHAR * FMacPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197139)

<a id="sym-1218313"></a>

## FMacPlatformProcess::UserName

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 198 · prototype

```
const TCHAR * FMacPlatformProcess::UserName(bool bOnlyAlphaNumeric=true)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197140)

<a id="sym-1218314"></a>

## FMacPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 199 · prototype

```
void FMacPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197141)

<a id="sym-1218315"></a>

## FMacPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 200 · prototype

```
FString FMacPlatformProcess::GetCurrentWorkingDirectory()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197142)

<a id="sym-1218316"></a>

## FMacPlatformProcess::ExecutablePath

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 201 · prototype

```
const TCHAR * FMacPlatformProcess::ExecutablePath()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197143)

<a id="sym-1218317"></a>

## FMacPlatformProcess::ExecutableName

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 202 · prototype

```
const TCHAR * FMacPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197144)

<a id="sym-1218318"></a>

## FMacPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 203 · prototype

```
FString FMacPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197098)

<a id="sym-1218319"></a>

## FMacPlatformProcess::GetModuleExtension

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 204 · prototype

```
const TCHAR * FMacPlatformProcess::GetModuleExtension()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197145)

<a id="sym-1218320"></a>

## FMacPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 205 · prototype

```
const TCHAR * FMacPlatformProcess::GetBinariesSubdirectory()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197146)

<a id="sym-1218321"></a>

## FMacPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 206 · prototype

```
const FString FMacPlatformProcess::GetModulesDirectory()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197147)

<a id="sym-1218322"></a>

## FMacPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 207 · prototype

```
bool FMacPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197100)

<a id="sym-1218323"></a>

## FMacPlatformProcess::LaunchURL

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 208 · prototype

```
void FMacPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197101)

<a id="sym-1218324"></a>

## FMacPlatformProcess::GetGameBundleId

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 209 · prototype

```
FString FMacPlatformProcess::GetGameBundleId()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197102)

<a id="sym-1218325"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 210 · prototype

```
FProcHandle FMacPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197104)

<a id="sym-1218326"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 211 · prototype

```
FProcHandle FMacPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197105)

<a id="sym-1218327"></a>

## FMacPlatformProcess::CreateProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 212 · prototype

```
TTuple<FProcHandle,UE::HAL::EProcessId> FMacPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197106)

<a id="sym-1218328"></a>

## FMacPlatformProcess::OpenProcess

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 213 · prototype

```
FProcHandle FMacPlatformProcess::OpenProcess(uint32 ProcessID)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197110)

<a id="sym-1218329"></a>

## FMacPlatformProcess::IsProcRunning

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 214 · prototype

```
bool FMacPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197124)

<a id="sym-1218330"></a>

## FMacPlatformProcess::WaitForProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 215 · prototype

```
void FMacPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197125)

<a id="sym-1218331"></a>

## FMacPlatformProcess::CloseProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 216 · prototype

```
void FMacPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197126)

<a id="sym-1218332"></a>

## FMacPlatformProcess::TerminateProc

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 217 · prototype

```
void FMacPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197127)

<a id="sym-1218333"></a>

## FMacPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 218 · prototype

```
bool FMacPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197130)

<a id="sym-1218334"></a>

## FMacPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 219 · prototype

```
bool FMacPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197156)

<a id="sym-1218335"></a>

## FMacPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 220 · prototype

```
bool FMacPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197131)

<a id="sym-1218336"></a>

## FMacPlatformProcess::GetApplicationName

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 221 · prototype

```
FString FMacPlatformProcess::GetApplicationName(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197132)

<a id="sym-1218337"></a>

## FMacPlatformProcess::IsSandboxedApplication

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 222 · prototype

```
bool FMacPlatformProcess::IsSandboxedApplication()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197133)

<a id="sym-1218338"></a>

## FMacPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 223 · prototype

```
bool FMacPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms=NULL,ELaunchVerb::Type Verb=ELaunchVerb::Open,bool bPromptToOpenOnFailure=true)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197148)

<a id="sym-1218339"></a>

## FMacPlatformProcess::ExploreFolder

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 224 · prototype

```
void FMacPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197149)

<a id="sym-1218340"></a>

## FMacPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 225 · prototype

```
FRunnableThread * FMacPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197166)

<a id="sym-1218341"></a>

## FMacPlatformProcess::ClosePipe

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 226 · prototype

```
void FMacPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197150)

<a id="sym-1218342"></a>

## FMacPlatformProcess::CreatePipe

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 227 · prototype

```
bool FMacPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197151)

<a id="sym-1218343"></a>

## FMacPlatformProcess::ReadPipe

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 228 · prototype

```
FString FMacPlatformProcess::ReadPipe(void * ReadPipe)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197152)

<a id="sym-1218344"></a>

## FMacPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 229 · prototype

```
bool FMacPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197153)

<a id="sym-1218345"></a>

## FMacPlatformProcess::WritePipe

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 230 · prototype

```
bool FMacPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197154)

<a id="sym-1218346"></a>

## FMacPlatformProcess::WritePipe

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 231 · prototype

```
bool FMacPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197155)

<a id="sym-1218347"></a>

## FMacPlatformProcess::ExecProcess

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 232 · prototype

```
bool FMacPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory=NULL,bool bShouldEndWithParentProcess=false)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197103)

<a id="sym-1218348"></a>

## FMacPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 233 · prototype

```
void FMacPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197167)

<a id="sym-1218349"></a>

## FMacPlatformProcess::IsFirstInstance

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 236 · function

```
bool FMacPlatformProcess::IsFirstInstance()
```

Возвращает результат FPosixOSPlatformProcess::IsFirstInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FPosixOSPlatformProcess::IsFirstInstance()
```

<a id="sym-1218350"></a>

## FMacPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 240 · function

```
void FMacPlatformProcess::CeaseBeingFirstInstance()
```

Передаёт управление FPosixOSPlatformProcess::CeaseBeingFirstInstance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает FPosixOSPlatformProcess::CeaseBeingFirstInstance()
```

<a id="sym-1218351"></a>

## FMacPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 244 · function

```
TSharedPtr<IProcessSentinel> FMacPlatformProcess::CreateProcessSentinelObject()
```

Возвращает результат FPosixOSPlatformProcess::CreateProcessSentinelObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FPosixOSPlatformProcess::CreateProcessSentinelObject()
```

<a id="sym-1218352"></a>

## FMacPlatformProcess::UserPreferencesDir

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 251 · prototype

```
const TCHAR * FMacPlatformProcess::UserPreferencesDir()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197137)

Комментарий исходника

```
Mac specific
```

<a id="sym-1218353"></a>

## FMacPlatformProcess::UserLogsDir

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 252 · prototype

```
const TCHAR * FMacPlatformProcess::UserLogsDir()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197138)

<a id="sym-1218354"></a>

## FMacPlatformProcess::CreateProcInternal

Source/Runtime/Core/Public/Mac/MacPlatformProcess.h, строка 256 · prototype

```
FProcHandle FMacPlatformProcess::CreateProcInternal(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeStdOutChild,void * PipeStdInChild,void * PipeStdErrChild,bool bInheritHandles)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197107)

<a id="sym-1218355"></a>

## FMacPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 22 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::HasEditorOnlyData()
```

AST · строки 22–25

```
24 Возвращает HAS_EDITOR_DATA
```

<a id="sym-1218356"></a>

## FMacPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 27 · function

```
UE_FORCEINLINE_HINT const char * FMacPlatformProperties::IniPlatformName()
```

AST · строки 27–30

```
29 Возвращает "Mac"
```

<a id="sym-1218357"></a>

## FMacPlatformProperties::GetRuntimeSettingsClassName

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 32 · function

```
UE_FORCEINLINE_HINT const TCHAR * FMacPlatformProperties::GetRuntimeSettingsClassName()
```

Возвращает результат TEXT с аргументами "/Script/MacTargetPlatform.MacTargetSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает TEXT("/Script/MacTargetPlatform.MacTargetSettings")
```

<a id="sym-1218358"></a>

## FMacPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 37 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::IsGameOnly()
```

AST · строки 37–40

```
39 Возвращает UE_GAME
```

<a id="sym-1218359"></a>

## FMacPlatformProperties::IsServerOnly

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 42 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::IsServerOnly()
```

AST · строки 42–45

```
44 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1218360"></a>

## FMacPlatformProperties::IsClientOnly

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 47 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::IsClientOnly()
```

AST · строки 47–50

```
49 Возвращает IS_CLIENT_ONLY
```

<a id="sym-1218361"></a>

## FMacPlatformProperties::PlatformName

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 52 · function

```
const char * FMacPlatformProperties::PlatformName()
```

AST · строки 52–70

```
54 Если (IS_DEDICATED_SERVER)
56   Возвращает "MacServer"
59 Если (HAS_EDITOR_DATA)
61   Возвращает "MacEditor"
64 Если (IS_CLIENT_ONLY)
66   Возвращает "MacClient"
69 Возвращает "Mac"
```

<a id="sym-1218362"></a>

## FMacPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 72 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::RequiresCookedData()
```

Возвращает результат применения оператора ! к HAS_EDITOR_DATA.

AST · строки 72–75

```
74 Возвращает !HAS_EDITOR_DATA
```

<a id="sym-1218363"></a>

## FMacPlatformProperties::HasSecurePackageFormat

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 77 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::HasSecurePackageFormat()
```

AST · строки 77–80

```
79 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1218364"></a>

## FMacPlatformProperties::SupportsMultipleGameInstances

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 82 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsMultipleGameInstances()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-1218365"></a>

## FMacPlatformProperties::SupportsWindowedMode

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 87 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsWindowedMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-1218366"></a>

## FMacPlatformProperties::AllowsFramerateSmoothing

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 92 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::AllowsFramerateSmoothing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–95

```
94 Возвращает true
```

<a id="sym-1218367"></a>

## FMacPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 97 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–100

```
99 Возвращает false
```

<a id="sym-1218368"></a>

## FMacPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 102 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–105

```
104 Возвращает true
```

<a id="sym-1218369"></a>

## FMacPlatformProperties::GetVariantPriority

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 107 · function

```
float FMacPlatformProperties::GetVariantPriority()
```

AST · строки 107–125

```
109 Если (IS_DEDICATED_SERVER)
111   Возвращает 0.0f
114 Если (HAS_EDITOR_DATA)
116   Возвращает 0.0f
119 Если (IS_CLIENT_ONLY)
121   Возвращает 0.0f
124 Возвращает 1.0f
```

<a id="sym-1218370"></a>

## FMacPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 127 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsAudioStreaming()
```

AST · строки 127–130

```
129 Возвращает !IsServerOnly()
```

<a id="sym-1218371"></a>

## FMacPlatformProperties::SupportsMeshLODStreaming

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 132 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsMeshLODStreaming()
```

AST · строки 132–135

```
134 Возвращает !IsServerOnly() && !HasEditorOnlyData()
```

<a id="sym-1218372"></a>

## FMacPlatformProperties::SupportsRayTracing

Source/Runtime/Core/Public/Mac/MacPlatformProperties.h, строка 137 · function

```
UE_FORCEINLINE_HINT bool FMacPlatformProperties::SupportsRayTracing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–140

```
139 Возвращает true
```

<a id="sym-1218373"></a>

## FMacSemaphore::UE_NONCOPYABLE

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 11 · prototype

```
FMacSemaphore::UE_NONCOPYABLE(FMacSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1218374"></a>

## FMacSemaphore::FMacSemaphore

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 13 · prototype

```
FMacSemaphore::FMacSemaphore(int32 InitialCount,int32)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197168)

<a id="sym-1218375"></a>

## FMacSemaphore::~FMacSemaphore

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 14 · prototype

```
FMacSemaphore::~FMacSemaphore()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197169)

<a id="sym-1218376"></a>

## FMacSemaphore::Acquire

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 16 · prototype

```
void FMacSemaphore::Acquire()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197170)

<a id="sym-1218377"></a>

## FMacSemaphore::TryAcquire

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 17 · prototype

```
bool FMacSemaphore::TryAcquire(FTimespan Timeout=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1198.md#sym-1197171)

<a id="sym-1218378"></a>

## FMacSemaphore::Release

Source/Runtime/Core/Public/Mac/MacSemaphore.h, строка 18 · prototype

```
void FMacSemaphore::Release(int32 Count=1)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197172)

<a id="sym-1218379"></a>

## StaticEnum

Source/Runtime/Core/Public/Math/Axis.h, строка 21 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1218380"></a>

## StaticEnum

Source/Runtime/Core/Public/Math/Axis.h, строка 60 · prototype

```
COREUOBJECT_NON_ATTRIBUTED_API UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1218381"></a>

## EAxis::FromAxisList

Source/Runtime/Core/Public/Math/Axis.h, строка 66 · function

```
EAxis::Type EAxis::FromAxisList(const EAxisList::Type InAxisList)
```

AST · строки 66–88

```
68 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
69 Выбор ветви — switch (InAxisList)
71   Ветка EAxisList::X
72   Ветка EAxisList::Forward
73     Возвращает EAxis::X
75   Ветка EAxisList::Y
76   Ветка EAxisList::Left
77     Возвращает EAxis::Y
79   Ветка EAxisList::Z
80   Ветка EAxisList::Up
81     Возвращает EAxis::Z
83   Ветка EAxisList::None
84   Ветка default
85     Возвращает EAxis::None
87 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
```

<a id="sym-1218382"></a>

## EAxisList::FromAxis

Source/Runtime/Core/Public/Math/Axis.h, строка 94 · function

```
EAxisList::Type EAxisList::FromAxis(const EAxis::Type InAxis,const EAxisList::Type InAxisCoordinateSystem=EAxisList::XYZ)
```

AST · строки 94–129

```
96 Если (InAxisCoordinateSystem == EAxisList::XYZ)
98   Выбор ветви — switch (InAxis)
100     Ветка EAxis::X
101       Возвращает EAxisList::X
102     Ветка EAxis::Y
103       Возвращает EAxisList::Y
104     Ветка EAxis::Z
105       Возвращает EAxisList::Z
106     Ветка EAxis::None
107     Ветка default
108       Возвращает EAxisList::None
112 Если (InAxisCoordinateSystem == EAxisList::LeftUpForward)
114   Выбор ветви — switch (InAxis)
116     Ветка EAxis::X
117       Возвращает EAxisList::Forward
118     Ветка EAxis::Y
119       Возвращает EAxisList::Left
120     Ветка EAxis::Z
121       Возвращает EAxisList::Up
122     Ветка EAxis::None
123     Ветка default
124       Возвращает EAxisList::None
128 Возвращает EAxisList::None
```

<a id="sym-1218383"></a>

## ExpressionParser::GetLocalizedNumberFormattingRules

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 38 · prototype

```
const FDecimalNumberFormattingRules & ExpressionParser::GetLocalizedNumberFormattingRules()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197173)

Комментарий исходника

```
Get the default set number formatting rules based on the current locale and user settings
```

<a id="sym-1218384"></a>

## ExpressionParser::ParseNumberWithFallback

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 41 · prototype

```
TOptional<FStringToken> ExpressionParser::ParseNumberWithFallback(const FTokenStream & InStream,const FDecimalNumberFormattingRules & InPrimaryFormattingRules,const FDecimalNumberFormattingRules & InFallbackFormattingRules,FStringToken * Accumulate=nullptr,double * OutValue=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197174)

Комментарий исходника

```
Parse a number formatted using the given rules from the given stream, optionally from a specific read position
```

<a id="sym-1218385"></a>

## ExpressionParser::ParseNumberWithRules

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 44 · prototype

```
TOptional<FStringToken> ExpressionParser::ParseNumberWithRules(const FTokenStream & InStream,const FDecimalNumberFormattingRules & InFormattingRules,FStringToken * Accumulate=nullptr,double * OutValue=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197175)

Комментарий исходника

```
Parse a number formatted using the given rules from the given stream, optionally from a specific read position
```

<a id="sym-1218386"></a>

## ExpressionParser::ParseLocalizedNumberWithAgnosticFallback

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 47 · prototype

```
TOptional<FStringToken> ExpressionParser::ParseLocalizedNumberWithAgnosticFallback(const FTokenStream & InStream,FStringToken * Accumulate=nullptr,double * OutValue=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197176)

Комментарий исходника

```
Parse a localized number from the given stream, optionally from a specific read position
```

<a id="sym-1218387"></a>

## ExpressionParser::ParseLocalizedNumber

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 50 · prototype

```
TOptional<FStringToken> ExpressionParser::ParseLocalizedNumber(const FTokenStream & InStream,FStringToken * Accumulate=nullptr,double * OutValue=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197177)

Комментарий исходника

```
Parse a localized number from the given stream, optionally from a specific read position
```

<a id="sym-1218388"></a>

## ExpressionParser::ParseNumber

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 53 · prototype

```
TOptional<FStringToken> ExpressionParser::ParseNumber(const FTokenStream & InStream,FStringToken * Accumulate=nullptr,double * OutValue=nullptr)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197178)

Комментарий исходника

```
Parse a number from the given stream, optionally from a specific read position
```

<a id="sym-1218389"></a>

## ExpressionParser::ConsumeNumberWithRules

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 56 · prototype

```
TOptional<FExpressionError> ExpressionParser::ConsumeNumberWithRules(FExpressionTokenConsumer & Consumer,const FDecimalNumberFormattingRules & InFormattingRules)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197179)

Комментарий исходника

```
Consume a number formatted using the given rules from the specified consumer's stream, if one exists at the current read position
```

<a id="sym-1218390"></a>

## ExpressionParser::ConsumeLocalizedNumberWithAgnosticFallback

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 59 · prototype

```
TOptional<FExpressionError> ExpressionParser::ConsumeLocalizedNumberWithAgnosticFallback(FExpressionTokenConsumer & Consumer)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197180)

Комментарий исходника

```
Consume a localized number from the specified consumer's stream, if one exists at the current read position
```

<a id="sym-1218391"></a>

## ExpressionParser::ConsumeLocalizedNumber

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 62 · prototype

```
TOptional<FExpressionError> ExpressionParser::ConsumeLocalizedNumber(FExpressionTokenConsumer & Consumer)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197181)

Комментарий исходника

```
Consume a localized number from the specified consumer's stream, if one exists at the current read position
```

<a id="sym-1218392"></a>

## ExpressionParser::ConsumeNumber

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 65 · prototype

```
TOptional<FExpressionError> ExpressionParser::ConsumeNumber(FExpressionTokenConsumer & Consumer)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197182)

Комментарий исходника

```
Consume a number from the specified consumer's stream, if one exists at the current read position
```

<a id="sym-1218393"></a>

## ExpressionParser::ConsumeSymbol

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 69 · function

```
TOptional<FExpressionError> ExpressionParser::ConsumeSymbol(FExpressionTokenConsumer & Consumer)
```

AST · строки 69–78

```
71 Объявляет — TOptional<FStringToken> Token = Consumer.GetStream().ParseToken(TSymbol::Moniker);
72 Если (Token.IsSet())
74   Вызывает Consumer.Add(Token.GetValue(), TSymbol())
77 Возвращает TOptional<FExpressionError>()
```

<a id="sym-1218394"></a>

## FBasicMathExpressionEvaluator::FBasicMathExpressionEvaluator

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 86 · prototype

```
FBasicMathExpressionEvaluator::FBasicMathExpressionEvaluator()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197195)

Комментарий исходника

```
Constructor that sets up the parser's lexer and compiler
```

<a id="sym-1218395"></a>

## FBasicMathExpressionEvaluator::Evaluate

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 89 · prototype

```
TValueOrError<double,FExpressionError> FBasicMathExpressionEvaluator::Evaluate(const TCHAR * InExpression,double InExistingValue=0) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197196)

Комментарий исходника

```
Evaluate the given expression, resulting in either a double value, or an error
```

<a id="sym-1218396"></a>

## FBasicMathExpressionEvaluator::DefineArithmeticTokens

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 96 · prototype

```
void FBasicMathExpressionEvaluator::DefineArithmeticTokens(FTokenDefinitions & TokenDefinitions)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197183)

Комментарий исходника

```
Utils that can be re-used as part of more complex evaluators

Note precedences are 3-5 for power/multiplicative/additive
```

<a id="sym-1218397"></a>

## FBasicMathExpressionEvaluator::DefineArithmeticOperators

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 97 · prototype

```
void FBasicMathExpressionEvaluator::DefineArithmeticOperators(FExpressionGrammar & TokenDefinitions)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197184)

<a id="sym-1218398"></a>

## FBasicMathExpressionEvaluator::MapArithmeticOperators

Source/Runtime/Core/Public/Math/BasicMathExpressionEvaluator.h, строка 98 · prototype

```
void FBasicMathExpressionEvaluator::MapArithmeticOperators(FOperatorJumpTable & JumpTable)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197185)

<a id="sym-1218399"></a>

## TBigInt::MakePositiveFactors

Source/Runtime/Core/Public/Math/BigInt.h, строка 48 · function

```
void TBigInt::MakePositiveFactors(BigInt & FactorA,int32 & SignA,BigInt & FactorB,int32 & SignB)
```

AST · строки 48–63

```
50 Если (bSigned)
52   Записывает в SignA значение FactorA.Sign()
53   Записывает в SignB значение FactorB.Sign()
54   Если (SignA < 0)
56     Вызывает FactorA.Negate()
58   Если (SignB < 0)
60     Вызывает FactorB.Negate()
```

<a id="sym-1218400"></a>

## TBigInt::RestoreSign

Source/Runtime/Core/Public/Math/BigInt.h, строка 72 · function

```
void TBigInt::RestoreSign(BigInt & Result,int32 SignA,int32 SignB)
```

AST · строки 72–78

```
74 Если (bSigned && (SignA * SignB) < 0)
76   Вызывает Result.Negate()
```

<a id="sym-1218401"></a>

## TBigInt::GetBits

Source/Runtime/Core/Public/Math/BigInt.h, строка 82 · function

```
UE_FORCEINLINE_HINT uint32 * TBigInt::GetBits()
```

AST · строки 82–85

```
84 Возвращает Bits
```

<a id="sym-1218402"></a>

## TBigInt::GetBits

Source/Runtime/Core/Public/Math/BigInt.h, строка 87 · function

```
UE_FORCEINLINE_HINT const uint32 * TBigInt::GetBits() const
```

AST · строки 87–90

```
89 Возвращает Bits
```

<a id="sym-1218403"></a>

## TBigInt::Zero

Source/Runtime/Core/Public/Math/BigInt.h, строка 93 · function

```
UE_FORCEINLINE_HINT void TBigInt::Zero()
```

AST · строки 93–96

```
95 Вызывает FMemory::Memset(Bits, 0, sizeof(Bits))
```

<a id="sym-1218404"></a>

## TBigInt::Set

Source/Runtime/Core/Public/Math/BigInt.h, строка 103 · function

```
void TBigInt::Set(int64 Value)
```

AST · строки 103–108

```
105 Вызывает Zero()
106 Записывает в Bits[0] значение (Value & 0xffffffff)
107 Записывает в Bits[1] значение (Value >> BitsPerWord) & 0xffffffff
```

<a id="sym-1218405"></a>

## TBigInt::TBigInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 111 · function

```
TBigInt::TBigInt()
```

Передаёт управление Zero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает Zero()
```

<a id="sym-1218406"></a>

## TBigInt::TBigInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 121 · function

```
TBigInt::TBigInt(int64 Other)
```

Передаёт управление Set с аргументами Other. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Set(Other)
```

<a id="sym-1218407"></a>

## TBigInt::TBigInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 129 · function

```
TBigInt::TBigInt(const uint32 * InBits)
```

AST · строки 129–132

```
131 Вызывает FMemory::Memcpy(Bits, InBits, sizeof(Bits))
```

<a id="sym-1218408"></a>

## TBigInt::TBigInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 137 · function

```
TBigInt::TBigInt(const uint8 * InData,uint32 InNumBytes)
```

AST · строки 137–147

```
141 Если (InNumBytes < (UE_ARRAY_COUNT(Bits) * sizeof(uint32)))
143   Вызывает Zero()
146 Вызывает FMemory::Memcpy(Bits, InData, InNumBytes)
```

<a id="sym-1218409"></a>

## TBigInt::TBigInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 152 · function

```
TBigInt::TBigInt(const FString & Value)
```

Передаёт управление Parse с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Parse(Value)
```

<a id="sym-1218410"></a>

## TBigInt::ShiftLeftInternal

Source/Runtime/Core/Public/Math/BigInt.h, строка 162 · function

```
void TBigInt::ShiftLeftInternal(const int32 BitCount)
```

AST · строки 162–190

```
164 Вызывает checkSlow(BitCount > 0)
166 Объявляет — BigInt Result;
167 Если (BitCount & (BitsPerWord - 1))
169   Объявляет — const int32 LoWordOffset = (BitCount - 1) / BitsPerWord;
170   Объявляет — const int32 HiWordOffset = LoWordOffset + 1;
171   Объявляет — const int32 LoWordShift = BitCount - LoWordOffset * BitsPerWord;
172   Объявляет — const int32 HiWordShift = BitsPerWord - LoWordShift;
173   Обновляет Result.Bits[NumWords - 1] операцией |= с Bits[NumWords - HiWordOffset] << LoWordShift
174   Цикл — for (int32 WordIndex = (NumWords - 1) - HiWordOffset; WordIndex >= 0; --WordIndex)
176     Объявляет — uint32 Value = Bits[WordIndex];
177     Обновляет Result.Bits[WordIndex + LoWordOffset] операцией |= с Value << LoWordShift
178     Обновляет Result.Bits[WordIndex + HiWordOffset] операцией |= с Value >> HiWordShift
181 Иначе
183   Объявляет — const int32 ShiftWords = BitCount / BitsPerWord;
184   Цикл — for (int32 WordIndex = NumWords - 1; WordIndex >= ShiftWords; --WordIndex)
186     Записывает в Result.Bits[WordIndex] значение Bits[WordIndex - ShiftWords]
189 Записывает в *this значение Result
```

<a id="sym-1218411"></a>

## TBigInt::ShiftLeftByOneInternal

Source/Runtime/Core/Public/Math/BigInt.h, строка 195 · function

```
void TBigInt::ShiftLeftByOneInternal()
```

AST · строки 195–205

```
197 Объявляет — const int32 HiWordShift = BitsPerWord - 1;
198 Записывает в Bits[NumWords - 1] значение Bits[NumWords - 1] << 1
199 Цикл — for (int32 WordIndex = NumWords - 2; WordIndex >= 0; --WordIndex)
201   Объявляет — const uint32 Value = Bits[WordIndex];
202   Записывает в Bits[WordIndex + 0] значение Value << 1
203   Обновляет Bits[WordIndex + 1] операцией |= с Value >> HiWordShift
```

<a id="sym-1218412"></a>

## TBigInt::ShiftRightInternal

Source/Runtime/Core/Public/Math/BigInt.h, строка 212 · function

```
void TBigInt::ShiftRightInternal(const int32 BitCount)
```

AST · строки 212–240

```
214 Вызывает checkSlow(BitCount > 0)
216 Объявляет — BigInt Result;
217 Если (BitCount & (BitsPerWord - 1))
219   Объявляет — const int32 HiWordOffset = (BitCount - 1) / BitsPerWord;
220   Объявляет — const int32 LoWordOffset = HiWordOffset + 1;
221   Объявляет — const int32 HiWordShift = BitCount - HiWordOffset * BitsPerWord;
222   Объявляет — const int32 LoWordShift = BitsPerWord - HiWordShift;
223   Обновляет Result.Bits[0] операцией |= с Bits[HiWordOffset] >> HiWordShift
224   Цикл — for (int32 WordIndex = LoWordOffset; WordIndex < NumWords; ++WordIndex)
226     Объявляет — uint32 Value = Bits[WordIndex];
227     Обновляет Result.Bits[WordIndex - HiWordOffset] операцией |= с Value >> HiWordShift
228     Обновляет Result.Bits[WordIndex - LoWordOffset] операцией |= с Value << LoWordShift
231 Иначе
233   Объявляет — const int32 ShiftWords = BitCount / BitsPerWord;
234   Цикл — for (int32 WordIndex = NumWords - 1; WordIndex >= ShiftWords; --WordIndex)
236     Записывает в Result.Bits[WordIndex - ShiftWords] значение Bits[WordIndex]
239 Записывает в *this значение Result
```

<a id="sym-1218413"></a>

## TBigInt::ShiftRightByOneInternal

Source/Runtime/Core/Public/Math/BigInt.h, строка 245 · function

```
void TBigInt::ShiftRightByOneInternal()
```

AST · строки 245–255

```
247 Объявляет — const int32 LoWordShift = BitsPerWord - 1;
248 Записывает в Bits[0] значение Bits[0] >> 1
249 Цикл — for (int32 WordIndex = 1; WordIndex < NumWords; ++WordIndex)
251   Объявляет — const uint32 Value = Bits[WordIndex];
252   Записывает в Bits[WordIndex - 0] значение Value >> 1
253   Обновляет Bits[WordIndex - 1] операцией |= с Value << LoWordShift
```

<a id="sym-1218414"></a>

## TBigInt::Add

Source/Runtime/Core/Public/Math/BigInt.h, строка 260 · function

```
void TBigInt::Add(const BigInt & Other)
```

AST · строки 260–270

```
262 Объявляет — int64 CarryOver = 0;
263 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
265   Объявляет — int64 WordSum = (int64)Other.Bits[WordIndex] + (int64)Bits[WordIndex] + CarryOver;
266   Записывает в CarryOver значение WordSum >> BitsPerWord
267   Обновляет WordSum операцией &= с 0xffffffff
268   Записывает в Bits[WordIndex] значение (uint32)WordSum
```

<a id="sym-1218415"></a>

## TBigInt::Subtract

Source/Runtime/Core/Public/Math/BigInt.h, строка 275 · function

```
void TBigInt::Subtract(const BigInt & Other)
```

AST · строки 275–280

```
277 Объявляет — BigInt NegativeOther(Other);
278 Вызывает NegativeOther.Negate()
279 Вызывает Add(NegativeOther)
```

<a id="sym-1218416"></a>

## TBigInt::IsNegative

Source/Runtime/Core/Public/Math/BigInt.h, строка 285 · function

```
bool TBigInt::IsNegative() const
```

AST · строки 285–295

```
287 Если (bSigned)
289   Возвращает !!(Bits[NumWords - 1] & (1U << (BitsPerWord - 1)))
291 Иначе
293   Возвращает false
```

<a id="sym-1218417"></a>

## TBigInt::Sign

Source/Runtime/Core/Public/Math/BigInt.h, строка 300 · function

```
int32 TBigInt::Sign() const
```

AST · строки 300–303

```
302 Возвращает IsNegative() ? -1 : 1
```

<a id="sym-1218418"></a>

## TBigInt::Negate

Source/Runtime/Core/Public/Math/BigInt.h, строка 308 · function

```
void TBigInt::Negate()
```

AST · строки 308–315

```
310 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
312   Записывает в Bits[WordIndex] значение ~Bits[WordIndex]
314 Вызывает Add(One)
```

<a id="sym-1218419"></a>

## TBigInt::GetHighestNonZeroWord

Source/Runtime/Core/Public/Math/BigInt.h, строка 320 · function

```
int32 TBigInt::GetHighestNonZeroWord() const
```

AST · строки 320–325

```
322 Объявляет — int32 WordIndex;
323 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && Bits[WordIndex] == 0; --WordIndex)
323   Операция — ;
324 Возвращает WordIndex
```

<a id="sym-1218420"></a>

## TBigInt::MultiplyFast

Source/Runtime/Core/Public/Math/BigInt.h, строка 330 · function

```
void TBigInt::MultiplyFast(const BigInt & Factor)
```

AST · строки 330–358

```
332 Объявляет — const int64 Base = 2LL << BitsPerWord;
333 Объявляет — TBigInt<NumBits * 2, bSigned> Result;
334 Объявляет — uint32* ResultBits = Result.GetBits();
335 Объявляет — BigInt Temp = *this;
337 Объявляет — const int32 NumWordsA = Temp.GetHighestNonZeroWord() + 1;
338 Объявляет — const int32 NumWordsB = Factor.GetHighestNonZeroWord() + 1;
340 Цикл — for (int32 WordIndexA = 0; WordIndexA < NumWordsA; ++WordIndexA)
342   Объявляет — const uint64 A = Temp.Bits[WordIndexA];
343   Объявляет — uint64 Carry = 0;
344   Цикл — for (int32 WordIndexB = 0; WordIndexB < NumWordsB; ++WordIndexB)
346     Объявляет — const uint64 B = Factor.Bits[WordIndexB];
347     Объявляет — const uint64 Product = ResultBits[WordIndexA + WordIndexB] + Carry + A * B;
348     Записывает в Carry значение Product >> BitsPerWord
349     Записывает в ResultBits[WordIndexA + WordIndexB] значение (uint32)(Product & (Base - 1))
351   Обновляет ResultBits[WordIndexA + NumWordsB] операцией += с (uint32)Carry
354 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
356   Записывает в Bits[WordIndex] значение ResultBits[WordIndex]
```

<a id="sym-1218421"></a>

## TBigInt::Multiply

Source/Runtime/Core/Public/Math/BigInt.h, строка 363 · function

```
void TBigInt::Multiply(const BigInt & Factor)
```

AST · строки 363–377

```
365 Объявляет — BigInt Result = *this;
366 Объявляет — BigInt Other = Factor;
368 Объявляет — int32 ResultSign;
369 Объявляет — int32 OtherSign;
370 Вызывает MakePositiveFactors(Result, ResultSign, Other, OtherSign)
372 Вызывает Result.MultiplyFast(Other)
375 Вызывает RestoreSign(Result, OtherSign, ResultSign)
376 Записывает в *this значение Result
```

<a id="sym-1218422"></a>

## TBigInt::DivideWithRemainder

Source/Runtime/Core/Public/Math/BigInt.h, строка 382 · function

```
void TBigInt::DivideWithRemainder(const BigInt & Divisor,BigInt & Remainder)
```

AST · строки 382–452

```
384 Объявляет — BigInt Denominator(Divisor);
385 Объявляет — BigInt Dividend(*this);
387 Объявляет — int32 DenominatorSign;
388 Объявляет — int32 DividendSign;
389 Вызывает MakePositiveFactors(Denominator, DenominatorSign, Dividend, DividendSign)
391 Если (Denominator > Dividend)
393   Записывает в Remainder значение *this
394   Вызывает Zero()
395   Завершает вызов без значения
397 Если (Denominator == Dividend)
399   Вызывает Remainder.Zero()
400   Записывает в *this значение One
401   Вызывает RestoreSign(*this, DenominatorSign, DividendSign)
402   Завершает вызов без значения
405 Объявляет — BigInt Current(One);
406 Объявляет — BigInt Quotient;
408 Объявляет — int32 ShiftCount = Dividend.GetHighestNonZeroBit() - Denominator.GetHighestNonZeroBit();
410 Если (ShiftCount > 0)
412   Вызывает Denominator.ShiftLeftInternal(ShiftCount)
415 Цикл с условием — while (Denominator <= Dividend)
417   Вызывает Denominator.ShiftLeftByOneInternal()
418   Операция — ShiftCount++
421 Вызывает Denominator.ShiftRightByOneInternal()
423 Операция — ShiftCount--
424 Если (ShiftCount)
426   Вызывает Current.ShiftLeftInternal(ShiftCount)
430 Записывает в ShiftCount значение 0
431 Объявляет — const int32 NumLoops = Current.GetHighestNonZeroBit() + 1;
433 Цикл — for (int32 i = 0; i < NumLoops; ++i)
435   Если (Dividend >= Denominator)
437     Если (ShiftCount != 0)
439       Вызывает Current.ShiftRightInternal(ShiftCount)
440       Записывает в ShiftCount значение 0
443     Обновляет Dividend операцией -= с Denominator
444     Обновляет Quotient операцией |= с Current
446   Вызывает Denominator.ShiftRightByOneInternal()
447   Операция — ShiftCount++
449 Вызывает RestoreSign(Quotient, DenominatorSign, DividendSign)
450 Записывает в Remainder значение Dividend
451 Записывает в *this значение Quotient
```

<a id="sym-1218423"></a>

## TBigInt::Divide

Source/Runtime/Core/Public/Math/BigInt.h, строка 457 · function

```
void TBigInt::Divide(const BigInt & Divisor)
```

AST · строки 457–461

```
459 Объявляет — BigInt Remainder;
460 Вызывает DivideWithRemainder(Divisor, Remainder)
```

<a id="sym-1218424"></a>

## TBigInt::Modulo

Source/Runtime/Core/Public/Math/BigInt.h, строка 466 · function

```
void TBigInt::Modulo(const BigInt & Modulus)
```

AST · строки 466–480

```
469 Вызывает check(!IsNegative())
470 Объявляет — BigInt Dividend(*this);
473 Объявляет — BigInt Temp;
474 Вызывает Dividend.DivideWithRemainder(Modulus, Temp)
475 Вызывает Dividend.MultiplyFast(Modulus)
478 Вызывает Dividend.Negate()
479 Вызывает Add(Dividend)
```

<a id="sym-1218425"></a>

## TBigInt::Sqrt

Source/Runtime/Core/Public/Math/BigInt.h, строка 485 · function

```
void TBigInt::Sqrt()
```

AST · строки 485–515

```
487 Объявляет — BigInt Number(*this);
488 Объявляет — BigInt Result;
490 Объявляет — BigInt Bit(1);
491 Вызывает Bit.ShiftLeftInternal(NumBits - 2)
492 Цикл с условием — while (Bit > Number)
494   Вызывает Bit.ShiftRightInternal(2)
497 Объявляет — BigInt Temp;
498 Цикл с условием — while (!Bit.IsZero())
500   Записывает в Temp значение Result
501   Вызывает Temp.Add(Bit)
502   Если (Number >= Temp)
504     Обновляет Number операцией -= с Temp
505     Вызывает Result.ShiftRightInternal(1)
506     Обновляет Result операцией += с Bit
508   Иначе
510     Вызывает Result.ShiftRightInternal(1)
512   Вызывает Bit.ShiftRightInternal(2)
514 Записывает в *this значение Result
```

<a id="sym-1218426"></a>

## TBigInt::operator =

Source/Runtime/Core/Public/Math/BigInt.h, строка 520 · function

```
TBigInt & TBigInt::operator =(int64 Other)
```

Границы Ctags · строки 520–524

```
522 Вызывает Set(Other)
523 Возвращает *this
```

<a id="sym-1218427"></a>

## TBigInt::GetHighestNonZeroBit

Source/Runtime/Core/Public/Math/BigInt.h, строка 529 · function

```
int32 TBigInt::GetHighestNonZeroBit() const
```

AST · строки 529–541

```
531 Цикл — for (int32 WordIndex = NumWords - 1; WordIndex >= 0; --WordIndex)
533   Если (!!Bits[WordIndex])
535     Объявляет — int32 BitIndex;
536     Цикл — for (BitIndex = BitsPerWord - 1; BitIndex >= 0 && !(Bits[WordIndex] & (1 << BitIndex)); --BitIndex)
536       Операция — ;
537     Возвращает BitIndex + WordIndex * BitsPerWord
540 Возвращает -1
```

<a id="sym-1218428"></a>

## TBigInt::GetBit

Source/Runtime/Core/Public/Math/BigInt.h, строка 546 · function

```
int32 TBigInt::GetBit(int32 BitIndex) const
```

AST · строки 546–551

```
548 Объявляет — const int32 WordIndex = BitIndex / BitsPerWord;
549 Обновляет BitIndex операцией -= с WordIndex * BitsPerWord
550 Возвращает (Bits[WordIndex] & (1 << BitIndex)) ? 1 : 0
```

<a id="sym-1218429"></a>

## TBigInt::SetBit

Source/Runtime/Core/Public/Math/BigInt.h, строка 556 · function

```
void TBigInt::SetBit(int32 BitIndex,int32 Value)
```

AST · строки 556–568

```
558 Объявляет — const int32 WordIndex = BitIndex / BitsPerWord;
559 Обновляет BitIndex операцией -= с WordIndex * BitsPerWord
560 Если (!!Value)
562   Обновляет Bits[WordIndex] операцией |= с (1 << BitIndex)
564 Иначе
566   Обновляет Bits[WordIndex] операцией &= с ~(1 << BitIndex)
```

<a id="sym-1218430"></a>

## TBigInt::ShiftLeft

Source/Runtime/Core/Public/Math/BigInt.h, строка 575 · function

```
void TBigInt::ShiftLeft(const int32 BitCount)
```

AST · строки 575–593

```
578 Если (BitCount == 0)
580   Завершает вызов без значения
582 Иначе
582   Если (BitCount < 0)
584     Вызывает ShiftRight(-BitCount)
585     Завершает вызов без значения
587   Иначе
587     Если (BitCount >= NumBits)
589       Вызывает Zero()
590       Завершает вызов без значения
592 Вызывает ShiftLeftInternal(BitCount)
```

<a id="sym-1218431"></a>

## TBigInt::ShiftRight

Source/Runtime/Core/Public/Math/BigInt.h, строка 600 · function

```
void TBigInt::ShiftRight(const int32 BitCount)
```

AST · строки 600–618

```
603 Если (BitCount == 0)
605   Завершает вызов без значения
607 Иначе
607   Если (BitCount < 0)
609     Вызывает ShiftLeft(-BitCount)
610     Завершает вызов без значения
612   Иначе
612     Если (BitCount >= NumBits)
614       Вызывает Zero()
615       Завершает вызов без значения
617 Вызывает ShiftRightInternal(BitCount)
```

<a id="sym-1218432"></a>

## TBigInt::BitwiseOr

Source/Runtime/Core/Public/Math/BigInt.h, строка 623 · function

```
void TBigInt::BitwiseOr(const BigInt & Other)
```

AST · строки 623–629

```
625 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
627   Обновляет Bits[WordIndex] операцией |= с Other.Bits[WordIndex]
```

<a id="sym-1218433"></a>

## TBigInt::BitwiseAnd

Source/Runtime/Core/Public/Math/BigInt.h, строка 634 · function

```
void TBigInt::BitwiseAnd(const BigInt & Other)
```

AST · строки 634–640

```
636 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
638   Обновляет Bits[WordIndex] операцией &= с Other.Bits[WordIndex]
```

<a id="sym-1218434"></a>

## TBigInt::BitwiseNot

Source/Runtime/Core/Public/Math/BigInt.h, строка 645 · function

```
void TBigInt::BitwiseNot()
```

AST · строки 645–651

```
647 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
649   Записывает в Bits[WordIndex] значение ~Bits[WordIndex]
```

<a id="sym-1218435"></a>

## TBigInt::IsEqual

Source/Runtime/Core/Public/Math/BigInt.h, строка 656 · function

```
bool TBigInt::IsEqual(const BigInt & Other) const
```

AST · строки 656–667

```
658 Цикл — for (int32 WordIndex = 0; WordIndex < NumWords; ++WordIndex)
660   Если (Bits[WordIndex] != Other.Bits[WordIndex])
662     Возвращает false
666 Возвращает true
```

<a id="sym-1218436"></a>

## TBigInt::IsLess

Source/Runtime/Core/Public/Math/BigInt.h, строка 672 · function

```
bool TBigInt::IsLess(const BigInt & Other) const
```

AST · строки 672–688

```
674 Если (IsNegative())
676   Если (!Other.IsNegative())
678     Возвращает true
680   Иначе
682     Возвращает IsGreater(Other)
685 Объявляет — int32 WordIndex;
686 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && Other.Bits[WordIndex] == Bits[WordIndex]; --WordIndex)
686   Операция — ;
687 Возвращает WordIndex >= 0 && Bits[WordIndex] < Other.Bits[WordIndex]
```

<a id="sym-1218437"></a>

## TBigInt::IsLessOrEqual

Source/Runtime/Core/Public/Math/BigInt.h, строка 693 · function

```
bool TBigInt::IsLessOrEqual(const BigInt & Other) const
```

AST · строки 693–709

```
695 Если (IsNegative())
697   Если (!Other.IsNegative())
699     Возвращает true
701   Иначе
703     Возвращает IsGreaterOrEqual(Other)
706 Объявляет — int32 WordIndex;
707 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && Other.Bits[WordIndex] == Bits[WordIndex]; --WordIndex)
707   Операция — ;
708 Возвращает WordIndex < 0 || Bits[WordIndex] < Other.Bits[WordIndex]
```

<a id="sym-1218438"></a>

## TBigInt::IsGreater

Source/Runtime/Core/Public/Math/BigInt.h, строка 714 · function

```
bool TBigInt::IsGreater(const BigInt & Other) const
```

AST · строки 714–730

```
716 Если (IsNegative())
718   Если (!Other.IsNegative())
720     Возвращает false
722   Иначе
724     Возвращает IsLess(Other)
727 Объявляет — int32 WordIndex;
728 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && Other.Bits[WordIndex] == Bits[WordIndex]; --WordIndex)
728   Операция — ;
729 Возвращает WordIndex >= 0 && Bits[WordIndex] > Other.Bits[WordIndex]
```

<a id="sym-1218439"></a>

## TBigInt::IsGreaterOrEqual

Source/Runtime/Core/Public/Math/BigInt.h, строка 735 · function

```
bool TBigInt::IsGreaterOrEqual(const BigInt & Other) const
```

AST · строки 735–751

```
737 Если (IsNegative())
739   Если (Other.IsNegative())
741     Возвращает false
743   Иначе
745     Возвращает IsLessOrEqual(Other)
748 Объявляет — int32 WordIndex;
749 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && Other.Bits[WordIndex] == Bits[WordIndex]; --WordIndex)
749   Операция — ;
750 Возвращает WordIndex < 0 || Bits[WordIndex] > Other.Bits[WordIndex]
```

<a id="sym-1218440"></a>

## TBigInt::IsZero

Source/Runtime/Core/Public/Math/BigInt.h, строка 756 · function

```
bool TBigInt::IsZero() const
```

AST · строки 756–761

```
758 Объявляет — int32 WordIndex;
759 Цикл — for (WordIndex = NumWords - 1; WordIndex >= 0 && !Bits[WordIndex]; --WordIndex)
759   Операция — ;
760 Возвращает WordIndex < 0
```

<a id="sym-1218441"></a>

## TBigInt::IsGreaterThanZero

Source/Runtime/Core/Public/Math/BigInt.h, строка 766 · function

```
bool TBigInt::IsGreaterThanZero() const
```

AST · строки 766–769

```
768 Возвращает !IsNegative() && !IsZero()
```

<a id="sym-1218442"></a>

## TBigInt::IsLessThanZero

Source/Runtime/Core/Public/Math/BigInt.h, строка 774 · function

```
bool TBigInt::IsLessThanZero() const
```

AST · строки 774–777

```
776 Возвращает IsNegative() && !IsZero()
```

<a id="sym-1218443"></a>

## TBigInt::IsFirstBitSet

Source/Runtime/Core/Public/Math/BigInt.h, строка 779 · function

```
bool TBigInt::IsFirstBitSet() const
```

AST · строки 779–782

```
781 Возвращает !!(Bits[0] & 1)
```

<a id="sym-1218444"></a>

## TBigInt::operator []

Source/Runtime/Core/Public/Math/BigInt.h, строка 786 · function

```
bool TBigInt::operator [](int32 BitIndex) const
```

Возвращает результат GetBit с аргументами BitIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–789

```
788 Возвращает GetBit(BitIndex)
```

<a id="sym-1218445"></a>

## TBigInt::operator >>

Source/Runtime/Core/Public/Math/BigInt.h, строка 792 · function

```
BigInt TBigInt::operator >>(int32 Count) const
```

AST · строки 792–797

```
794 Объявляет — BigInt Result = *this;
795 Вызывает Result.ShiftRight(Count)
796 Возвращает Result
```

<a id="sym-1218446"></a>

## TBigInt::operator >>=

Source/Runtime/Core/Public/Math/BigInt.h, строка 799 · function

```
BigInt & TBigInt::operator >>=(int32 Count)
```

Границы Ctags · строки 799–803

```
801 Вызывает ShiftRight(Count)
802 Возвращает *this
```

<a id="sym-1218447"></a>

## TBigInt::operator <<

Source/Runtime/Core/Public/Math/BigInt.h, строка 805 · function

```
BigInt TBigInt::operator <<(int32 Count) const
```

AST · строки 805–810

```
807 Объявляет — BigInt Result = *this;
808 Вызывает Result.ShiftLeft(Count)
809 Возвращает Result
```

<a id="sym-1218448"></a>

## TBigInt::operator <<=

Source/Runtime/Core/Public/Math/BigInt.h, строка 812 · function

```
BigInt & TBigInt::operator <<=(int32 Count)
```

Границы Ctags · строки 812–816

```
814 Вызывает ShiftLeft(Count)
815 Возвращает *this
```

<a id="sym-1218449"></a>

## TBigInt::operator +

Source/Runtime/Core/Public/Math/BigInt.h, строка 818 · function

```
BigInt TBigInt::operator +(const BigInt & Other) const
```

AST · строки 818–823

```
820 Объявляет — BigInt Result(*this);
821 Вызывает Result.Add(Other)
822 Возвращает Result
```

<a id="sym-1218450"></a>

## TBigInt::operator ++

Source/Runtime/Core/Public/Math/BigInt.h, строка 825 · function

```
BigInt & TBigInt::operator ++()
```

Границы Ctags · строки 825–829

```
827 Вызывает Add(One)
828 Возвращает *this
```

<a id="sym-1218451"></a>

## TBigInt::operator +=

Source/Runtime/Core/Public/Math/BigInt.h, строка 831 · function

```
BigInt & TBigInt::operator +=(const BigInt & Other)
```

Границы Ctags · строки 831–835

```
833 Вызывает Add(Other)
834 Возвращает *this
```

<a id="sym-1218452"></a>

## TBigInt::operator -

Source/Runtime/Core/Public/Math/BigInt.h, строка 837 · function

```
BigInt TBigInt::operator -(const BigInt & Other) const
```

AST · строки 837–842

```
839 Объявляет — BigInt Result(*this);
840 Вызывает Result.Subtract(Other)
841 Возвращает Result
```

<a id="sym-1218453"></a>

## TBigInt::operator --

Source/Runtime/Core/Public/Math/BigInt.h, строка 844 · function

```
BigInt & TBigInt::operator --()
```

Границы Ctags · строки 844–848

```
846 Вызывает Subtract(One)
847 Возвращает *this
```

<a id="sym-1218454"></a>

## TBigInt::operator -=

Source/Runtime/Core/Public/Math/BigInt.h, строка 850 · function

```
BigInt & TBigInt::operator -=(const BigInt & Other)
```

Границы Ctags · строки 850–854

```
852 Вызывает Subtract(Other)
853 Возвращает *this
```

<a id="sym-1218455"></a>

## TBigInt::operator *

Source/Runtime/Core/Public/Math/BigInt.h, строка 856 · function

```
BigInt TBigInt::operator *(const BigInt & Other) const
```

AST · строки 856–861

```
858 Объявляет — BigInt Result(*this);
859 Вызывает Result.Multiply(Other)
860 Возвращает Result
```

<a id="sym-1218456"></a>

## TBigInt::operator *=

Source/Runtime/Core/Public/Math/BigInt.h, строка 863 · function

```
BigInt & TBigInt::operator *=(const BigInt & Other)
```

Границы Ctags · строки 863–867

```
865 Вызывает Multiply(Other)
866 Возвращает *this
```

<a id="sym-1218457"></a>

## TBigInt::operator /

Source/Runtime/Core/Public/Math/BigInt.h, строка 869 · function

```
BigInt TBigInt::operator /(const BigInt & Divider) const
```

AST · строки 869–874

```
871 Объявляет — BigInt Result(*this);
872 Вызывает Result.Divide(Divider)
873 Возвращает Result
```

<a id="sym-1218458"></a>

## TBigInt::operator /=

Source/Runtime/Core/Public/Math/BigInt.h, строка 876 · function

```
BigInt & TBigInt::operator /=(const BigInt & Divider)
```

Границы Ctags · строки 876–880

```
878 Вызывает Divide(Divider)
879 Возвращает *this
```

<a id="sym-1218459"></a>

## TBigInt::operator %

Source/Runtime/Core/Public/Math/BigInt.h, строка 882 · function

```
BigInt TBigInt::operator %(const BigInt & Modulus) const
```

AST · строки 882–887

```
884 Объявляет — BigInt Result(*this);
885 Вызывает Result.Modulo(Modulus)
886 Возвращает Result
```

<a id="sym-1218460"></a>

## TBigInt::operator %=

Source/Runtime/Core/Public/Math/BigInt.h, строка 889 · function

```
BigInt & TBigInt::operator %=(const BigInt & Modulus)
```

Границы Ctags · строки 889–893

```
891 Вызывает Modulo(Modulus)
892 Возвращает *this
```

<a id="sym-1218461"></a>

## TBigInt::operator <

Source/Runtime/Core/Public/Math/BigInt.h, строка 895 · function

```
bool TBigInt::operator <(const BigInt & Other) const
```

Возвращает результат IsLess с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 895–898

```
897 Возвращает IsLess(Other)
```

<a id="sym-1218462"></a>

## TBigInt::operator <=

Source/Runtime/Core/Public/Math/BigInt.h, строка 900 · function

```
bool TBigInt::operator <=(const BigInt & Other) const
```

Возвращает результат IsLessOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–903

```
902 Возвращает IsLessOrEqual(Other)
```

<a id="sym-1218463"></a>

## TBigInt::operator >

Source/Runtime/Core/Public/Math/BigInt.h, строка 905 · function

```
bool TBigInt::operator >(const BigInt & Other) const
```

Возвращает результат IsGreater с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 905–908

```
907 Возвращает IsGreater(Other)
```

<a id="sym-1218464"></a>

## TBigInt::operator >=

Source/Runtime/Core/Public/Math/BigInt.h, строка 910 · function

```
bool TBigInt::operator >=(const BigInt & Other) const
```

Возвращает результат IsGreaterOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает IsGreaterOrEqual(Other)
```

<a id="sym-1218465"></a>

## TBigInt::operator ==

Source/Runtime/Core/Public/Math/BigInt.h, строка 915 · function

```
bool TBigInt::operator ==(const BigInt & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 915–918

```
917 Возвращает IsEqual(Other)
```

<a id="sym-1218466"></a>

## TBigInt::operator !=

Source/Runtime/Core/Public/Math/BigInt.h, строка 920 · function

```
bool TBigInt::operator !=(const BigInt & Other) const
```

AST · строки 920–923

```
922 Возвращает !IsEqual(Other)
```

<a id="sym-1218467"></a>

## TBigInt::operator &

Source/Runtime/Core/Public/Math/BigInt.h, строка 925 · function

```
BigInt TBigInt::operator &(const BigInt & Other) const
```

AST · строки 925–930

```
927 Объявляет — BigInt Result(*this);
928 Вызывает Result.BitwiseAnd(Other)
929 Возвращает Result
```

<a id="sym-1218468"></a>

## TBigInt::operator &=

Source/Runtime/Core/Public/Math/BigInt.h, строка 932 · function

```
BigInt & TBigInt::operator &=(const BigInt & Other)
```

Границы Ctags · строки 932–936

```
934 Вызывает BitwiseAnd(Other)
935 Возвращает *this
```

<a id="sym-1218469"></a>

## TBigInt::operator |

Source/Runtime/Core/Public/Math/BigInt.h, строка 938 · function

```
BigInt TBigInt::operator |(const BigInt & Other) const
```

AST · строки 938–943

```
940 Объявляет — BigInt Result(*this);
941 Вызывает Result.BitwiseOr(Other)
942 Возвращает Result
```

<a id="sym-1218470"></a>

## TBigInt::operator |=

Source/Runtime/Core/Public/Math/BigInt.h, строка 945 · function

```
BigInt & TBigInt::operator |=(const BigInt & Other)
```

Границы Ctags · строки 945–949

```
947 Вызывает BitwiseOr(Other)
948 Возвращает *this
```

<a id="sym-1218471"></a>

## TBigInt::operator ~

Source/Runtime/Core/Public/Math/BigInt.h, строка 951 · function

```
BigInt TBigInt::operator ~() const
```

AST · строки 951–956

```
953 Объявляет — BigInt Result(*this);
954 Вызывает Result.BitwiseNot()
955 Возвращает Result
```

<a id="sym-1218472"></a>

## TBigInt::ToInt

Source/Runtime/Core/Public/Math/BigInt.h, строка 962 · function

```
int64 TBigInt::ToInt() const
```

AST · строки 962–965

```
964 Возвращает (int64)Bits[0] + ((int64)Bits[1] << BitsPerWord)
```

<a id="sym-1218473"></a>

## TBigInt::ToString

Source/Runtime/Core/Public/Math/BigInt.h, строка 970 · function

```
FString TBigInt::ToString() const
```

AST · строки 970–986

```
972 Объявляет — FString Text("0x");
973 Объявляет — int32 WordIndex;
974 Цикл — for (WordIndex = NumWords - 1; WordIndex > 0; --WordIndex)
976   Если (Bits[WordIndex])
978     Выходит из ближайшего цикла или switch — break;
981 Цикл — for (; WordIndex >= 0; --WordIndex)
983   Обновляет Text операцией += с FString::Printf(TEXT("%08x"), Bits[WordIndex])
985 Возвращает Text
```

<a id="sym-1218474"></a>

## TBigInt::Parse

Source/Runtime/Core/Public/Math/BigInt.h, строка 991 · function

```
void TBigInt::Parse(const FString & Value)
```

AST · строки 991–1010

```
993 Вызывает Zero()
994 Объявляет — int32 ValueStartIndex = 0;
995 Если (Value.Len() >= 2 && Value[0] == '0' && FChar::ToUpper(Value[1]) == 'X')
997   Записывает в ValueStartIndex значение 2
999 Вызывает check((Value.Len() - ValueStartIndex) <= (NumBits / 4))
1000 Объявляет — const int32 NybblesPerWord = BitsPerWord / 4;
1001 Цикл — for (int32 CharIndex = Value.Len() - 1; CharIndex >= ValueStartIndex; --CharIndex)
1003   Объявляет — const TCHAR ByteChar = Value[CharIndex];
1004   Объявляет — const int32 ByteIndex = (Value.Len() - CharIndex - 1);
1005   Объявляет — const int32 WordIndex = ByteIndex / NybblesPerWord;
1006   Объявляет — const int32 ByteValue = ByteChar > '9' ? (FChar::ToUpper(ByteChar) - 'A' + 10) : (ByteChar - '0');
1007   Вызывает check(ByteValue >= 0 && ByteValue <= 15)
1008   Обновляет Bits[WordIndex] операцией |= с (ByteValue << (ByteIndex % NybblesPerWord) * 4)
```

<a id="sym-1218475"></a>

## operator <<

Source/Runtime/Core/Public/Math/BigInt.h, строка 1015 · function

```
FArchive & operator <<(FArchive & Ar,BigInt & Value)
```

Границы Ctags · строки 1015–1022

```
1017 Цикл — for (int32 Index = 0; Index < NumWords; ++Index)
1019   Операция — Ar << Value.Bits[Index]
1021 Возвращает Ar
```

<a id="sym-1218476"></a>

## FEncryption::CalculateGCD

Source/Runtime/Core/Public/Math/BigInt.h, строка 1053 · function

```
IntType FEncryption::CalculateGCD(IntType ValueA,IntType ValueB)
```

AST · строки 1053–1097

```
1056 Если (ValueA == 0)
1058   Возвращает ValueA
1060 Если (ValueB == 0)
1062   Возвращает ValueB
1066 Объявляет — int32 Shift;
1067 Цикл — for (Shift = 0; ((ValueA | ValueB) & 1) == 0; ++Shift)
1069   Обновляет ValueA операцией >>= с 1
1070   Обновляет ValueB операцией >>= с 1
1073 Цикл с условием — while ((ValueA & 1) == 0)
1075   Обновляет ValueA операцией >>= с 1
1078 Тело цикла — do
1081   Цикл с условием — while ((ValueB & 1) == 0)
1083     Обновляет ValueB операцией >>= с 1
1087   Если (ValueA > ValueB)
1089     Вызывает Swap(ValueA, ValueB)
1091   Записывает в ValueB значение ValueB - ValueA
1078 Условие продолжения — (ValueB != 0)
1096 Возвращает ValueA << Shift
```

<a id="sym-1218477"></a>

## FEncryption::CalculateMultiplicativeInverseOfExponent

Source/Runtime/Core/Public/Math/BigInt.h, строка 1106 · function

```
IntType FEncryption::CalculateMultiplicativeInverseOfExponent(IntType Exponent,IntType Totient)
```

AST · строки 1106–1140

```
1108 Объявляет — IntType x0 = 1;
1109 Объявляет — IntType y0 = 0;
1110 Объявляет — IntType x1 = 0;
1111 Объявляет — IntType y1 = 1;
1112 Объявляет — IntType a0 = Exponent;
1113 Объявляет — IntType b0 = Totient;
1114 Цикл с условием — while (b0 != 0)
1117   Объявляет — IntType Quotient = a0 / b0;
1120   Объявляет — IntType b1 = a0 % b0;
1121   Записывает в a0 значение b0
1122   Записывает в b0 значение b1
1125   Объявляет — IntType x2 = x0 - Quotient * x1;
1126   Записывает в x0 значение x1
1127   Записывает в x1 значение x2
1130   Объявляет — IntType y2 = y0 - Quotient * y1;
1131   Записывает в y0 значение y1
1132   Записывает в y1 значение y2
1135 Цикл с условием — while (x0 < 0)
1137   Обновляет x0 операцией += с Totient
1139 Возвращает x0
```

<a id="sym-1218478"></a>

## FEncryption::GenerateKeyPair

Source/Runtime/Core/Public/Math/BigInt.h, строка 1146 · function

```
void FEncryption::GenerateKeyPair(const IntType & P,const IntType & Q,FEncryptionKey & PublicKey,FEncryptionKey & PrivateKey)
```

AST · строки 1146–1165

```
1148 Объявляет — const IntType Modulus = P * Q;
1149 Объявляет — const IntType Fi = (P - 1) * (Q - 1);
1151 Объявляет — IntType EncodeExponent = Fi;
1152 Объявляет — IntType DecodeExponent = 0;
1153 Тело цикла — do
1155   Цикл — for ( --EncodeExponent; EncodeExponent > 1 && CalculateGCD(EncodeExponent, Fi) > 1; --EncodeExponent)
1155     Операция — ;
1156   Записывает в DecodeExponent значение CalculateMultiplicativeInverseOfExponent(EncodeExponent, Fi)
1153 Условие продолжения — (DecodeExponent == EncodeExponent)
1160 Записывает в PublicKey.Exponent значение DecodeExponent
1161 Записывает в PublicKey.Modulus значение Modulus
1163 Записывает в PrivateKey.Exponent значение EncodeExponent
1164 Записывает в PrivateKey.Modulus значение Modulus
```

<a id="sym-1218479"></a>

## FEncryption::ModularPow

Source/Runtime/Core/Public/Math/BigInt.h, строка 1171 · function

```
IntType FEncryption::ModularPow(IntType Base,IntType Exponent,IntType Modulus)
```

AST · строки 1171–1185

```
1173 Объявляет — const IntType One(1);
1174 Объявляет — IntType Result(1);
1175 Цикл с условием — while (Exponent > 0)
1177   Если (Exponent.IsFirstBitSet())
1179     Записывает в Result значение (Result * Base) % Modulus
1181   Обновляет Exponent операцией >>= с 1
1182   Записывает в Base значение (Base * Base) % Modulus
1184 Возвращает Result
```

<a id="sym-1218480"></a>

## FEncryption::EncryptBytes

Source/Runtime/Core/Public/Math/BigInt.h, строка 1191 · function

```
void FEncryption::EncryptBytes(IntType * EncryptedData,const uint8 * Data,const int64 DataLength,const FEncryptionKey & EncryptionKey)
```

AST · строки 1191–1197

```
1193 Цикл — for (int Index = 0; Index < DataLength; ++Index)
1195   Записывает в EncryptedData[Index] значение FEncryption::ModularPow(IntType(Data[Index]), EncryptionKey.Exponent, EncryptionKey.Modulus)
```

<a id="sym-1218481"></a>

## FEncryption::DecryptBytes

Source/Runtime/Core/Public/Math/BigInt.h, строка 1203 · function

```
void FEncryption::DecryptBytes(uint8 * DecryptedData,const IntType * Data,const int64 DataLength,const FEncryptionKey & DecryptionKey)
```

AST · строки 1203–1210

```
1205 Цикл — for (int64 Index = 0; Index < DataLength; ++Index)
1207   Объявляет — IntType DecryptedByte = FEncryption::ModularPow(Data[Index], DecryptionKey.Exponent, DecryptionKey.Modulus);
1208   Записывает в DecryptedData[Index] значение (uint8)DecryptedByte.ToInt()
```

<a id="sym-1218482"></a>

## FEncryption::ModularPow

Source/Runtime/Core/Public/Math/BigInt.h, строка 1219 · function

```
TEncryptionInt FEncryption::ModularPow(TEncryptionInt Base,TEncryptionInt Exponent,TEncryptionInt Modulus)
```

AST · строки 1219–1234

```
1221 Объявляет — TEncryptionInt Result(1LL);
1222 Цикл с условием — while (Exponent.IsGreaterThanZero())
1224   Если (Exponent.IsFirstBitSet())
1226     Вызывает Result.MultiplyFast(Base)
1227     Вызывает Result.Modulo(Modulus)
1229   Вызывает Exponent.ShiftRightByOneInternal()
1230   Вызывает Base.MultiplyFast(Base)
1231   Вызывает Base.Modulo(Modulus)
1233 Возвращает Result
```

<a id="sym-1218483"></a>

## FSignatureBase::FSignatureBase

Source/Runtime/Core/Public/Math/BigInt.h, строка 1245 · function

```
FSignatureBase::FSignatureBase()
```

Выполняет присваивание Data из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1245–1248

```
1247 Записывает в Data значение 0
```

<a id="sym-1218484"></a>

## FSignatureBase::Serialize

Source/Runtime/Core/Public/Math/BigInt.h, строка 1250 · function

```
void FSignatureBase::Serialize(FArchive & Ar)
```

AST · строки 1250–1253

```
1252 Операция — Ar << Data
```

<a id="sym-1218485"></a>

## FSignatureBase::Size

Source/Runtime/Core/Public/Math/BigInt.h, строка 1255 · function

```
int64 FSignatureBase::Size()
```

Возвращает результат sizeof с аргументами InDataType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает sizeof(InDataType)
```

<a id="sym-1218486"></a>

## FSignatureBase::IsValid

Source/Runtime/Core/Public/Math/BigInt.h, строка 1260 · function

```
bool FSignatureBase::IsValid() const
```

Результат определяет оператор != для левого операнда Data и правого операнда 0.

AST · строки 1260–1263

```
1262 Возвращает Data != 0
```

<a id="sym-1218487"></a>

## FSignatureBase::operator !=

Source/Runtime/Core/Public/Math/BigInt.h, строка 1265 · function

```
bool FSignatureBase::operator !=(const FSignatureBase & InOther)
```

Результат определяет оператор != для левого операнда Data и правого операнда InOther.Data.

AST · строки 1265–1268

```
1267 Возвращает Data != InOther.Data
```

<a id="sym-1218488"></a>

## FSignatureBase::operator ==

Source/Runtime/Core/Public/Math/BigInt.h, строка 1270 · function

```
bool FSignatureBase::operator ==(const FSignatureBase & InOther)
```

Результат определяет оператор == для левого операнда Data и правого операнда InOther.Data.

AST · строки 1270–1273

```
1272 Возвращает Data == InOther.Data
```

<a id="sym-1218489"></a>

## operator <<

Source/Runtime/Core/Public/Math/BigInt.h, строка 1278 · function

```
FArchive & operator <<(FArchive & Ar,FSignatureBase & Value)
```

Границы Ctags · строки 1278–1282

```
1280 Вызывает Value.Serialize(Ar)
1281 Возвращает Ar
```

<a id="sym-1218490"></a>

## FEncryption::EncryptSignature

Source/Runtime/Core/Public/Math/BigInt.h, строка 1297 · function

```
void FEncryption::EncryptSignature(const FDecryptedSignature & InUnencryptedSignature,FEncryptedSignature & OutEncryptedSignature,const FEncryptionKey & EncryptionKey)
```

AST · строки 1297–1300

```
1299 Записывает в OutEncryptedSignature.Data значение FEncryption::ModularPow(TEncryptionInt(InUnencryptedSignature.Data), EncryptionKey.Exponent, EncryptionKey.Modulus)
```

<a id="sym-1218491"></a>

## FEncryption::DecryptSignature

Source/Runtime/Core/Public/Math/BigInt.h, строка 1302 · function

```
void FEncryption::DecryptSignature(const FEncryptedSignature & InEncryptedSignature,FDecryptedSignature & OutUnencryptedSignature,const FEncryptionKey & EncryptionKey)
```

AST · строки 1302–1305

```
1304 Записывает в OutUnencryptedSignature.Data значение (FDecryptedSignature::DataType)FEncryption::ModularPow(TEncryptionInt(InEncryptedSignature.Data), EncryptionKey.Exponent, EncryptionKey.Modulus).ToInt()
```

<a id="sym-1218492"></a>

## TBounds::operator =

Source/Runtime/Core/Public/Math/Bounds.h, строка 21 · function

```
TBounds<T> & TBounds::operator =(const TVector<T> & Other)
```

Границы Ctags · строки 21–26

```
23 Записывает в Min значение Other
24 Записывает в Max значение Other
25 Возвращает *this
```

<a id="sym-1218493"></a>

## TBounds::operator +=

Source/Runtime/Core/Public/Math/Bounds.h, строка 28 · function

```
TBounds<T> & TBounds::operator +=(const TVector<T> & Other)
```

Границы Ctags · строки 28–33

```
30 Вызывает VectorStoreAligned( VectorMin( VectorLoadAligned( &Min ), VectorLoadFloat3( &Other ) ), &Min )
31 Вызывает VectorStoreAligned( VectorMax( VectorLoadAligned( &Max ), VectorLoadFloat3( &Other ) ), &Max )
32 Возвращает *this
```

<a id="sym-1218494"></a>

## TBounds::operator +=

Source/Runtime/Core/Public/Math/Bounds.h, строка 35 · function

```
TBounds<T> & TBounds::operator +=(const TBounds<T> & Other)
```

Границы Ctags · строки 35–40

```
37 Вызывает VectorStoreAligned( VectorMin( VectorLoadAligned( &Min ), VectorLoadAligned( &Other.Min ) ), &Min )
38 Вызывает VectorStoreAligned( VectorMax( VectorLoadAligned( &Max ), VectorLoadAligned( &Other.Max ) ), &Max )
39 Возвращает *this
```

<a id="sym-1218495"></a>

## TBounds::operator +

Source/Runtime/Core/Public/Math/Bounds.h, строка 42 · function

```
UE_FORCEINLINE_HINT TBounds<T> TBounds::operator +(const TBounds<T> & Other) const
```

AST · строки 42–45

```
44 Возвращает TBounds<T>(*this) += Other
```

<a id="sym-1218496"></a>

## TBounds::Intersect

Source/Runtime/Core/Public/Math/Bounds.h, строка 47 · function

```
bool TBounds::Intersect(const TBounds<T> & Other) const
```

AST · строки 47–53

```
49 Объявляет — auto MinVsOtherMax = VectorCompareGT(VectorLoadAligned(&Min), VectorLoadAligned(&Other.Max));
50 Объявляет — auto OtherMinVsMax = VectorCompareGT(VectorLoadAligned(&Other.Min), VectorLoadAligned(&Max));
51 Объявляет — int SeparatedMask = VectorMaskBits(VectorBitwiseOr(MinVsOtherMax, OtherMinVsMax));
52 Возвращает (SeparatedMask & 7) == 0
```

<a id="sym-1218497"></a>

## TBounds::Contains

Source/Runtime/Core/Public/Math/Bounds.h, строка 55 · function

```
bool TBounds::Contains(const TBounds<T> & Other) const
```

AST · строки 55–61

```
57 Объявляет — auto MinVsOtherMin = VectorCompareLE(VectorLoadAligned(&Min), VectorLoadAligned(&Other.Min));
58 Объявляет — auto MaxVsOtherMax = VectorCompareGE(VectorLoadAligned(&Max), VectorLoadAligned(&Other.Max));
59 Объявляет — int ContainedMask = VectorMaskBits(VectorBitwiseAnd(MinVsOtherMin, MaxVsOtherMax));
60 Возвращает (ContainedMask & 7) == 7
```

<a id="sym-1218498"></a>

## TBounds::DistSqr

Source/Runtime/Core/Public/Math/Bounds.h, строка 63 · function

```
T TBounds::DistSqr(const TVector<T> & Point) const
```

AST · строки 63–70

```
65 Объявляет — auto rMin = VectorLoadAligned( &Min );
66 Объявляет — auto rMax = VectorLoadAligned( &Max );
67 Объявляет — auto rPoint = VectorLoadFloat3( &Point );
68 Объявляет — auto rClosest = VectorSubtract( VectorMin( VectorMax( rPoint, rMin ), rMax ), rPoint );
69 Возвращает VectorDot3Scalar( rClosest, rClosest )
```

<a id="sym-1218499"></a>

## TBounds::GetCenter

Source/Runtime/Core/Public/Math/Bounds.h, строка 72 · function

```
UE_FORCEINLINE_HINT TVector<T> TBounds::GetCenter() const
```

AST · строки 72–75

```
74 Возвращает (Max + Min) * 0.5f
```

<a id="sym-1218500"></a>

## TBounds::GetExtent

Source/Runtime/Core/Public/Math/Bounds.h, строка 77 · function

```
UE_FORCEINLINE_HINT TVector<T> TBounds::GetExtent() const
```

AST · строки 77–80

```
79 Возвращает (Max - Min) * 0.5f
```

<a id="sym-1218501"></a>

## TBounds::GetSize

Source/Runtime/Core/Public/Math/Bounds.h, строка 82 · function

```
UE_FORCEINLINE_HINT TVector<T> TBounds::GetSize() const
```

AST · строки 82–85

```
84 Возвращает (Max - Min)
```

<a id="sym-1218502"></a>

## TBounds::GetSurfaceArea

Source/Runtime/Core/Public/Math/Bounds.h, строка 87 · function

```
T TBounds::GetSurfaceArea() const
```

AST · строки 87–91

```
89 Объявляет — TVector<T> Size = Max - Min;
90 Возвращает 0.5f * (Size.X * Size.Y + Size.X * Size.Z + Size.Y * Size.Z)
```

<a id="sym-1218503"></a>

## TBounds::ToAbsolute

Source/Runtime/Core/Public/Math/Bounds.h, строка 94 · function

```
auto TBounds::ToAbsolute(const TVector<U> & Offset) const
```

AST · строки 94–102

```
96 Операция — using CommonType = typename std::common_type<T, U>::type;
98 Объявляет — TBounds< CommonType > Bounds;
99 Записывает в Bounds.Min значение TVector4< CommonType >( Min ) + TVector4< CommonType >( Offset, 0.0 )
100 Записывает в Bounds.Max значение TVector4< CommonType >( Max ) + TVector4< CommonType >( Offset, 0.0 )
101 Возвращает Bounds
```

<a id="sym-1218504"></a>

## TBounds::ToRelative

Source/Runtime/Core/Public/Math/Bounds.h, строка 105 · function

```
TBounds<float> TBounds::ToRelative(const TVector<U> & Offset) const
```

AST · строки 105–113

```
107 Операция — using CommonType = typename std::common_type<T, U>::type;
109 Объявляет — TBounds< float > Bounds;
110 Записывает в Bounds.Min значение TVector4< float >( TVector4< CommonType >( Min ) - TVector4< CommonType >( Offset, 0.0 ) )
111 Записывает в Bounds.Max значение TVector4< float >( TVector4< CommonType >( Max ) - TVector4< CommonType >( Offset, 0.0 ) )
112 Возвращает Bounds
```

<a id="sym-1218505"></a>

## TBounds::TransformBy

Source/Runtime/Core/Public/Math/Bounds.h, строка 115 · function

```
TBounds<T> TBounds::TransformBy(const TMatrix<T> & M) const
```

AST · строки 115–144

```
117 Объявляет — auto rMin = VectorLoadAligned( &Min );
118 Объявляет — auto rMax = VectorLoadAligned( &Max );
120 Объявляет — auto m0 = VectorLoadAligned( M.M[0] );
121 Объявляет — auto m1 = VectorLoadAligned( M.M[1] );
122 Объявляет — auto m2 = VectorLoadAligned( M.M[2] );
123 Объявляет — auto m3 = VectorLoadAligned( M.M[3] );
125 Объявляет — auto Half = VectorSetFloat1( (T)0.5f );
126 Объявляет — auto Origin = VectorMultiply( VectorAdd( rMax, rMin ), Half );
127 Объявляет — auto Extent = VectorMultiply( VectorSubtract( rMax, rMin ), Half );
129 Объявляет — auto NewOrigin = VectorMultiplyAdd( VectorReplicate( Origin, 0 ), m0, m3 );
130 Записывает в NewOrigin значение VectorMultiplyAdd( VectorReplicate( Origin, 1 ), m1, NewOrigin )
131 Записывает в NewOrigin значение VectorMultiplyAdd( VectorReplicate( Origin, 2 ), m2, NewOrigin )
133 Объявляет — auto NewExtent = VectorAbs( VectorMultiply( VectorReplicate( Extent, 0 ), m0 ) );
134 Записывает в NewExtent значение VectorAdd( NewExtent, VectorAbs( VectorMultiply( VectorReplicate( Extent, 1 ), m1 ) ) )
135 Записывает в NewExtent значение VectorAdd( NewExtent, VectorAbs( VectorMultiply( VectorReplicate( Extent, 2 ), m2 ) ) )
137 Объявляет — auto NewMin = VectorSubtract( NewOrigin, NewExtent );
138 Объявляет — auto NewMax = VectorAdd( NewOrigin, NewExtent );
140 Объявляет — TBounds<T> Bounds;
141 Вызывает VectorStoreAligned( NewMin, &Bounds.Min )
142 Вызывает VectorStoreAligned( NewMax, &Bounds.Max )
143 Возвращает Bounds
```

<a id="sym-1218506"></a>

## operator <<

Source/Runtime/Core/Public/Math/Bounds.h, строка 146 · function

```
FArchive & operator <<(FArchive & Ar,TBounds<T> & Bounds)
```

Границы Ctags · строки 146–151

```
148 Операция — Ar << Bounds.Min
149 Операция — Ar << Bounds.Max
150 Возвращает Ar
```

<a id="sym-1218507"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 61 · function

```
UE::Math::TBox::TBox()
```

AST · строки 61–72

```
69 Инициализирует — : IsValid(0)
71 Пустое тело функции.
```

<a id="sym-1218508"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 75 · function

```
UE::Math::TBox::TBox(ENoInit)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1218509"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 80 · function

```
UE::Math::TBox::TBox(EForceInit)
```

AST · строки 80–86

```
81 Инициализирует — : Min(0, TVectorConstInit{}) , Max(0, TVectorConstInit{}) , IsValid(0) , Pad()
85 Пустое тело функции.
```

<a id="sym-1218510"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 88 · function

```
UE::Math::TBox::TBox(EForceInit,TBoxConstInit)
```

AST · строки 88–91

```
89 Инициализирует — : TBox(ForceInit)
90 Пустое тело функции.
```

<a id="sym-1218511"></a>

## UE::Math::TBox::DiagnosticCheck

Source/Runtime/Core/Public/Math/Box.h, строка 94 · function

```
void UE::Math::TBox::DiagnosticCheck() const
```

AST · строки 94–106

```
96 Если (ContainsNaN())
98   Ветка препроцессора — #if ENABLE_UNINITIALIZED_BOX_DIAGNOSTIC
100     Вызывает ensureAlwaysMsgf(false, TEXT("FBox contains NaN: %s."), *ToString())
101     Ветка препроцессора — #else
103       Вызывает logOrEnsureNanError(TEXT("FBox contains NaN: %s."), *ToString())
```

<a id="sym-1218512"></a>

## UE::Math::TBox::DiagnosticCheck

Source/Runtime/Core/Public/Math/Box.h, строка 108 · function

```
UE_FORCEINLINE_HINT void UE::Math::TBox::DiagnosticCheck() const
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1218513"></a>

## UE::Math::TBox::ContainsNaN

Source/Runtime/Core/Public/Math/Box.h, строка 111 · function

```
bool UE::Math::TBox::ContainsNaN() const
```

AST · строки 111–114

```
113 Возвращает Min.ContainsNaN() || Max.ContainsNaN()
```

<a id="sym-1218514"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 123 · function

```
UE::Math::TBox::TBox(const TVector<FArg> & InMin,const TVector<FArg> & InMax)
```

AST · строки 123–132

```
124 Инициализирует — : Min(InMin) , Max(InMax) , IsValid(1)
129 Операция — static_assert(sizeof(FArg) <= sizeof(T), "Losing precision when constructing a box of floats from vectors of doubles");
131 Вызывает DiagnosticCheck()
```

<a id="sym-1218515"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 134 · function

```
UE::Math::TBox::TBox(const TVector4<T> & InMin,const TVector4<T> & InMax)
```

AST · строки 134–140

```
135 Инициализирует — : Min(InMin) , Max(InMax) , IsValid(1)
139 Вызывает DiagnosticCheck()
```

<a id="sym-1218516"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 148 · function

```
UE::Math::TBox::TBox(const TVector<T> * Points,const int32 Count)
```

AST · строки 148–154

```
148 Инициализирует — : TBox(ForceInit)
150 Цикл — for (int32 i = 0; i < Count; i++)
152   Обновляет *this операцией += с Points[i]
```

<a id="sym-1218517"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 161 · function

```
UE::Math::TBox::TBox(const TArray<TVector<T>> & Points)
```

AST · строки 161–161

```
161 Инициализирует — : TBox<T>(&Points[0], Points.Num())
161 Пустое тело функции.
```

<a id="sym-1218518"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 165 · function

```
UE::Math::TBox::TBox(const TBox<FArg> & From)
```

AST · строки 165–168

```
166 Инициализирует — : TBox<T>(TVector<T>(From.Min), TVector<T>(From.Max))
167 Пустое тело функции.
```

<a id="sym-1218519"></a>

## UE::Math::TBox::TBox

Source/Runtime/Core/Public/Math/Box.h, строка 175 · function

```
UE::Math::TBox::TBox(const TSphere<T> & Sphere)
```

AST · строки 175–175

```
175 Инициализирует — : TBox<T>(Sphere.Center - TVector<T>(Sphere.W), Sphere.Center + TVector<T>(Sphere.W))
175 Пустое тело функции.
```

<a id="sym-1218520"></a>

## UE::Math::TBox::operator ==

Source/Runtime/Core/Public/Math/Box.h, строка 186 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBox::operator ==(const TBox<T> & Other) const
```

AST · строки 186–189

```
188 Возвращает (!IsValid && !Other.IsValid) || ((IsValid && Other.IsValid) && (Min == Other.Min) && (Max == Other.Max))
```

<a id="sym-1218521"></a>

## UE::Math::TBox::operator !=

Source/Runtime/Core/Public/Math/Box.h, строка 196 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBox::operator !=(const TBox<T> & Other) const
```

AST · строки 196–199

```
198 Возвращает !(*this == Other)
```

<a id="sym-1218522"></a>

## UE::Math::TBox::Equals

Source/Runtime/Core/Public/Math/Box.h, строка 210 · function

```
bool UE::Math::TBox::Equals(const TBox<T> & Other,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 210–213

```
212 Возвращает (!IsValid && !Other.IsValid) || ((IsValid && Other.IsValid) && Min.Equals(Other.Min, Tolerance) && Max.Equals(Other.Max, Tolerance))
```

<a id="sym-1218523"></a>

## UE::Math::TBox::operator +=

Source/Runtime/Core/Public/Math/Box.h, строка 221 · prototype

```
TBox<T> & UE::Math::TBox::operator +=(const TVector<T> & Other)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218566)

Комментарий исходника

```
Adds to this bounding box to include a given point.

@param Other the point to increase the bounding volume to.
@return Reference to this bounding box after resizing to include the other point.
```

<a id="sym-1218524"></a>

## UE::Math::TBox::operator +

Source/Runtime/Core/Public/Math/Box.h, строка 229 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBox::operator +(const TVector<T> & Other) const
```

AST · строки 229–232

```
231 Возвращает TBox<T>(*this) += Other
```

<a id="sym-1218525"></a>

## UE::Math::TBox::operator +=

Source/Runtime/Core/Public/Math/Box.h, строка 240 · prototype

```
TBox<T> & UE::Math::TBox::operator +=(const TBox<T> & Other)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218567)

Комментарий исходника

```
Adds to this bounding box to include a new bounding volume.

@param Other the bounding volume to increase the bounding volume to.
@return Reference to this bounding volume after resizing to include the other bounding volume.
```

<a id="sym-1218526"></a>

## UE::Math::TBox::operator +

Source/Runtime/Core/Public/Math/Box.h, строка 248 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBox::operator +(const TBox<T> & Other) const
```

AST · строки 248–251

```
250 Возвращает TBox<T>(*this) += Other
```

<a id="sym-1218527"></a>

## UE::Math::TBox::operator []

Source/Runtime/Core/Public/Math/Box.h, строка 259 · function

```
TVector<T> & UE::Math::TBox::operator [](int32 Index)
```

Границы Ctags · строки 259–269

```
261 Вызывает check((Index >= 0) && (Index < 2))
263 Если (Index == 0)
265   Возвращает Min
268 Возвращает Max
```

<a id="sym-1218528"></a>

## UE::Math::TBox::operator []

Source/Runtime/Core/Public/Math/Box.h, строка 276 · function

```
const TVector<T> & UE::Math::TBox::operator [](int32 Index) const
```

Границы Ctags · строки 276–286

```
278 Вызывает check((Index >= 0) && (Index < 2))
280 Если (Index == 0)
282   Возвращает Min
285 Возвращает Max
```

<a id="sym-1218529"></a>

## UE::Math::TBox::ComputeSquaredDistanceToPoint

Source/Runtime/Core/Public/Math/Box.h, строка 296 · function

```
UE_FORCEINLINE_HINT T UE::Math::TBox::ComputeSquaredDistanceToPoint(const TVector<T> & Point) const
```

Возвращает результат ComputeSquaredDistanceFromBoxToPoint с аргументами Min, Max, Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает ComputeSquaredDistanceFromBoxToPoint(Min, Max, Point)
```

<a id="sym-1218530"></a>

## UE::Math::TBox::ComputeSquaredDistanceToBox

Source/Runtime/Core/Public/Math/Box.h, строка 304 · function

```
T UE::Math::TBox::ComputeSquaredDistanceToBox(const TBox<T> & Box) const
```

AST · строки 304–309

```
306 Объявляет — TVector<T> AxisDistances = (GetCenter() - Box.GetCenter()).GetAbs() - (GetExtent() + Box.GetExtent());
307 Записывает в AxisDistances значение TVector<T>::Max(AxisDistances, TVector<T>(0.0f, 0.0f, 0.0f))
308 Возвращает TVector<T>::DotProduct(AxisDistances, AxisDistances)
```

<a id="sym-1218531"></a>

## UE::Math::TBox::ExpandBy

Source/Runtime/Core/Public/Math/Box.h, строка 317 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBox::ExpandBy(T W) const
```

AST · строки 317–320

```
319 Возвращает TBox<T>(Min - TVector<T>(W, W, W), Max + TVector<T>(W, W, W))
```

<a id="sym-1218532"></a>

## UE::Math::TBox::ExpandBy

Source/Runtime/Core/Public/Math/Box.h, строка 328 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBox::ExpandBy(const TVector<T> & V) const
```

AST · строки 328–331

```
330 Возвращает TBox<T>(Min - V, Max + V)
```

<a id="sym-1218533"></a>

## UE::Math::TBox::ExpandBy

Source/Runtime/Core/Public/Math/Box.h, строка 340 · function

```
TBox<T> UE::Math::TBox::ExpandBy(const TVector<T> & Neg,const TVector<T> & Pos) const
```

AST · строки 340–343

```
342 Возвращает TBox<T>(Min - Neg, Max + Pos)
```

<a id="sym-1218534"></a>

## UE::Math::TBox::ShiftBy

Source/Runtime/Core/Public/Math/Box.h, строка 351 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBox::ShiftBy(const TVector<T> & Offset) const
```

AST · строки 351–354

```
353 Возвращает TBox<T>(Min + Offset, Max + Offset)
```

<a id="sym-1218535"></a>

## UE::Math::TBox::MoveTo

Source/Runtime/Core/Public/Math/Box.h, строка 362 · function

```
TBox<T> UE::Math::TBox::MoveTo(const TVector<T> & Destination) const
```

AST · строки 362–366

```
364 Объявляет — const TVector<T> Offset = Destination - GetCenter();
365 Возвращает TBox<T>(Min + Offset, Max + Offset)
```

<a id="sym-1218536"></a>

## UE::Math::TBox::GetCenter

Source/Runtime/Core/Public/Math/Box.h, строка 374 · function

```
TVector<T> UE::Math::TBox::GetCenter() const
```

AST · строки 374–378

```
376 Вызывает DiagnosticCheck()
377 Возвращает TVector<T>((Min + Max) * 0.5f)
```

<a id="sym-1218537"></a>

## UE::Math::TBox::GetCenterAndExtents

Source/Runtime/Core/Public/Math/Box.h, строка 387 · function

```
void UE::Math::TBox::GetCenterAndExtents(TVector<T> & Center,TVector<T> & Extents) const
```

AST · строки 387–391

```
389 Записывает в Extents значение GetExtent()
390 Записывает в Center значение Min + Extents
```

<a id="sym-1218538"></a>

## UE::Math::TBox::GetClosestPointTo

Source/Runtime/Core/Public/Math/Box.h, строка 399 · prototype

```
TVector<T> UE::Math::TBox::GetClosestPointTo(const TVector<T> & Point) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218568)

Комментарий исходника

```
Calculates the closest point on or inside the box to a given point in space.

@param Point The point in space.
@return The closest point on or inside the box.
```

<a id="sym-1218539"></a>

## UE::Math::TBox::GetExtent

Source/Runtime/Core/Public/Math/Box.h, строка 407 · function

```
TVector<T> UE::Math::TBox::GetExtent() const
```

AST · строки 407–411

```
409 Вызывает DiagnosticCheck()
410 Возвращает 0.5f * (Max - Min)
```

<a id="sym-1218540"></a>

## UE::Math::TBox::GetSize

Source/Runtime/Core/Public/Math/Box.h, строка 419 · function

```
TVector<T> UE::Math::TBox::GetSize() const
```

AST · строки 419–423

```
421 Вызывает DiagnosticCheck()
422 Возвращает (Max - Min)
```

<a id="sym-1218541"></a>

## UE::Math::TBox::GetVolume

Source/Runtime/Core/Public/Math/Box.h, строка 431 · function

```
T UE::Math::TBox::GetVolume() const
```

AST · строки 431–435

```
433 Вызывает DiagnosticCheck()
434 Возвращает (Max.X - Min.X) * (Max.Y - Min.Y) * (Max.Z - Min.Z)
```

<a id="sym-1218542"></a>

## UE::Math::TBox::Init

Source/Runtime/Core/Public/Math/Box.h, строка 440 · function

```
void UE::Math::TBox::Init()
```

AST · строки 440–444

```
442 Записывает в Min значение Max = TVector<T>::ZeroVector
443 Записывает в IsValid значение 0
```

<a id="sym-1218543"></a>

## UE::Math::TBox::Intersect

Source/Runtime/Core/Public/Math/Box.h, строка 455 · prototype

```
bool UE::Math::TBox::Intersect(const TBox<T> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218569)

Комментарий исходника

```
Checks whether the given bounding box intersects this bounding box.

@param Other The bounding box to intersect with.
@return true if the boxes intersect, false otherwise.

@note  This function assumes boxes have closed bounds, i.e. boxes with
       coincident borders on any edge will overlap.
```

<a id="sym-1218544"></a>

## UE::Math::TBox::IntersectXY

Source/Runtime/Core/Public/Math/Box.h, строка 466 · prototype

```
bool UE::Math::TBox::IntersectXY(const TBox<T> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218570)

Комментарий исходника

```
Checks whether the given bounding box intersects this bounding box in the XY plane.

@param Other The bounding box to test intersection.
@return true if the boxes intersect in the XY Plane, false otherwise.

@note  This function assumes boxes have closed bounds, i.e. boxes with
       coincident borders on any edge will overlap.
```

<a id="sym-1218545"></a>

## UE::Math::TBox::Overlap

Source/Runtime/Core/Public/Math/Box.h, строка 474 · prototype

```
TBox<T> UE::Math::TBox::Overlap(const TBox<T> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218578)

Комментарий исходника

```
Returns the overlap TBox<T> of two box

@param Other The bounding box to test overlap
@return the overlap box. It can be 0 if they don't overlap
```

<a id="sym-1218546"></a>

## UE::Math::TBox::InverseTransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 482 · prototype

```
TBox<T> UE::Math::TBox::InverseTransformBy(const TTransform<T> & M) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218576)

Комментарий исходника

```
Gets a bounding volume transformed by an inverted TTransform<T> object.

@param M The transformation object to perform the inversely transform this box with.
@return	The transformed box.
```

<a id="sym-1218547"></a>

## UE::Math::TBox::IsInside

Source/Runtime/Core/Public/Math/Box.h, строка 494 · function

```
bool UE::Math::TBox::IsInside(const TVector<T> & In) const
```

AST · строки 494–498

```
496 Вызывает DiagnosticCheck()
497 Возвращает ((In.X > Min.X) && (In.X < Max.X) && (In.Y > Min.Y) && (In.Y < Max.Y) && (In.Z > Min.Z) && (In.Z < Max.Z))
```

<a id="sym-1218548"></a>

## UE::Math::TBox::IsInsideOrOn

Source/Runtime/Core/Public/Math/Box.h, строка 510 · function

```
bool UE::Math::TBox::IsInsideOrOn(const TVector<T> & In) const
```

AST · строки 510–514

```
512 Вызывает DiagnosticCheck()
513 Возвращает ((In.X >= Min.X) && (In.X <= Max.X) && (In.Y >= Min.Y) && (In.Y <= Max.Y) && (In.Z >= Min.Z) && (In.Z <= Max.Z))
```

<a id="sym-1218549"></a>

## UE::Math::TBox::IsInside

Source/Runtime/Core/Public/Math/Box.h, строка 526 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBox::IsInside(const TBox<T> & Other) const
```

AST · строки 526–529

```
528 Возвращает (IsInside(Other.Min) && IsInside(Other.Max))
```

<a id="sym-1218550"></a>

## UE::Math::TBox::IsInsideOrOn

Source/Runtime/Core/Public/Math/Box.h, строка 541 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBox::IsInsideOrOn(const TBox<T> & Other) const
```

AST · строки 541–544

```
543 Возвращает (IsInsideOrOn(Other.Min) && IsInsideOrOn(Other.Max))
```

<a id="sym-1218551"></a>

## UE::Math::TBox::IsInsideXY

Source/Runtime/Core/Public/Math/Box.h, строка 556 · function

```
bool UE::Math::TBox::IsInsideXY(const TVector<T> & In) const
```

AST · строки 556–560

```
558 Вызывает DiagnosticCheck()
559 Возвращает ((In.X > Min.X) && (In.X < Max.X) && (In.Y > Min.Y) && (In.Y < Max.Y))
```

<a id="sym-1218552"></a>

## UE::Math::TBox::IsInsideOrOnXY

Source/Runtime/Core/Public/Math/Box.h, строка 572 · function

```
bool UE::Math::TBox::IsInsideOrOnXY(const TVector<T> & In) const
```

AST · строки 572–576

```
574 Вызывает DiagnosticCheck()
575 Возвращает ((In.X >= Min.X) && (In.X <= Max.X) && (In.Y >= Min.Y) && (In.Y <= Max.Y))
```

<a id="sym-1218553"></a>

## UE::Math::TBox::IsInsideXY

Source/Runtime/Core/Public/Math/Box.h, строка 588 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBox::IsInsideXY(const TBox<T> & Other) const
```

AST · строки 588–591

```
590 Возвращает (IsInsideXY(Other.Min) && IsInsideXY(Other.Max))
```

<a id="sym-1218554"></a>

## UE::Math::TBox::TransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 600 · prototype

```
TBox<T> UE::Math::TBox::TransformBy(const TMatrix<T> & M) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218573)

Комментарий исходника

```
Gets a bounding volume transformed by a matrix.

@param M The matrix to transform by.
@return The transformed box.
@see TransformProjectBy
```

<a id="sym-1218555"></a>

## UE::Math::TBox::TransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 609 · prototype

```
TBox<T> UE::Math::TBox::TransformBy(const TTransform<T> & M) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218574)

Комментарий исходника

```
Gets a bounding volume transformed by a TTransform<T> object.

@param M The transformation object.
@return The transformed box.
@see TransformProjectBy
```

<a id="sym-1218556"></a>

## UE::Math::TBox::TransformProjectBy

Source/Runtime/Core/Public/Math/Box.h, строка 618 · prototype

```
TBox<T> UE::Math::TBox::TransformProjectBy(const TMatrix<T> & ProjM) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218577)

Комментарий исходника

```
Returns the current world bounding box transformed and projected to screen space

@param ProjM The projection matrix.
@return The transformed box.
@see TransformBy
```

<a id="sym-1218557"></a>

## UE::Math::TBox::ToString

Source/Runtime/Core/Public/Math/Box.h, строка 625 · prototype

```
FString UE::Math::TBox::ToString() const
```

Комментарий исходника

```
Get a textual representation of this box.

@return A string describing the box.
```

<a id="sym-1218558"></a>

## UE::Math::TBox::ToCompactString

Source/Runtime/Core/Public/Math/Box.h, строка 632 · prototype

```
FString UE::Math::TBox::ToCompactString() const
```

Комментарий исходника

```
Get a textual representation of this box, without min/max values if invalid.

@return A string describing the box.
```

<a id="sym-1218559"></a>

## UE::Math::TBox::GetVertices

Source/Runtime/Core/Public/Math/Box.h, строка 639 · prototype

```
void UE::Math::TBox::GetVertices(TVector<T> (& Vertices)[8]) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218575)

Комментарий исходника

```
Get the vertices that make up this box.
```

<a id="sym-1218560"></a>

## UE::Math::TBox::BuildAABB

Source/Runtime/Core/Public/Math/Box.h, строка 650 · function

```
TBox<T> UE::Math::TBox::BuildAABB(const TVector<T> & Origin,const TVector<T> & Extent)
```

AST · строки 650–655

```
652 Объявляет — TBox<T> NewBox(Origin - Extent, Origin + Extent);
654 Возвращает NewBox
```

<a id="sym-1218561"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Box.h, строка 666 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TBox<T> & Box)
```

Границы Ctags · строки 666–669

```
668 Возвращает Ar << Box.Min << Box.Max << Box.IsValid
```

<a id="sym-1218562"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Box.h, строка 677 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TBox<T> & Box)
```

AST · строки 677–681

```
679 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
680 Операция — Record << SA_VALUE(TEXT("Min"), Box.Min) << SA_VALUE(TEXT("Max"), Box.Max) << SA_VALUE(TEXT("IsValid"), Box.IsValid)
```

<a id="sym-1218563"></a>

## UE::Math::TBox::Serialize

Source/Runtime/Core/Public/Math/Box.h, строка 683 · function

```
bool UE::Math::TBox::Serialize(FArchive & Ar)
```

AST · строки 683–687

```
685 Операция — Ar << *this
686 Возвращает true
```

<a id="sym-1218564"></a>

## UE::Math::TBox::Serialize

Source/Runtime/Core/Public/Math/Box.h, строка 689 · function

```
bool UE::Math::TBox::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 689–693

```
691 Операция — Slot << *this
692 Возвращает true
```

<a id="sym-1218565"></a>

## UE::Math::TBox::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Box.h, строка 695 · function

```
bool UE::Math::TBox::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 695–710

```
697 Если (std::is_same_v<T, float>)
699   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Box, Box3f, Box3d)
701 Иначе
701   Если (std::is_same_v<T, double>)
703     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Box, Box3d, Box3f)
705   Иначе
707     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
708     Возвращает false
```

<a id="sym-1218566"></a>

## UE::Math::TBox::operator +=

Source/Runtime/Core/Public/Math/Box.h, строка 717 · function

```
TBox<T> & UE::Math::TBox::operator +=(const TVector<T> & Other)
```

Границы Ctags · строки 717–739

```
719 Если (IsValid)
721   Вызывает DiagnosticCheck()
724   Записывает в Min.X значение FMath::Min(Min.X, Other.X)
725   Записывает в Min.Y значение FMath::Min(Min.Y, Other.Y)
726   Записывает в Min.Z значение FMath::Min(Min.Z, Other.Z)
728   Записывает в Max.X значение FMath::Max(Max.X, Other.X)
729   Записывает в Max.Y значение FMath::Max(Max.Y, Other.Y)
730   Записывает в Max.Z значение FMath::Max(Max.Z, Other.Z)
732 Иначе
734   Записывает в Min значение Max = Other
735   Записывает в IsValid значение 1
738 Возвращает *this
```

<a id="sym-1218567"></a>

## UE::Math::TBox::operator +=

Source/Runtime/Core/Public/Math/Box.h, строка 743 · function

```
TBox<T> & UE::Math::TBox::operator +=(const TBox<T> & Other)
```

Границы Ctags · строки 743–765

```
745 Если (IsValid && Other.IsValid)
747   Вызывает DiagnosticCheck()
749   Вызывает Other.DiagnosticCheck()
751   Записывает в Min.X значение FMath::Min(Min.X, Other.Min.X)
752   Записывает в Min.Y значение FMath::Min(Min.Y, Other.Min.Y)
753   Записывает в Min.Z значение FMath::Min(Min.Z, Other.Min.Z)
755   Записывает в Max.X значение FMath::Max(Max.X, Other.Max.X)
756   Записывает в Max.Y значение FMath::Max(Max.Y, Other.Max.Y)
757   Записывает в Max.Z значение FMath::Max(Max.Z, Other.Max.Z)
759 Иначе
759   Если (Other.IsValid)
761     Записывает в *this значение Other
764 Возвращает *this
```

<a id="sym-1218568"></a>

## UE::Math::TBox::GetClosestPointTo

Source/Runtime/Core/Public/Math/Box.h, строка 768 · function

```
TVector<T> UE::Math::TBox::GetClosestPointTo(const TVector<T> & Point) const
```

AST · строки 768–806

```
770 Вызывает DiagnosticCheck()
773 Объявляет — TVector<T> ClosestPoint = Point;
776 Если (Point.X < Min.X)
778   Записывает в ClosestPoint.X значение Min.X
780 Иначе
780   Если (Point.X > Max.X)
782     Записывает в ClosestPoint.X значение Max.X
786 Если (Point.Y < Min.Y)
788   Записывает в ClosestPoint.Y значение Min.Y
790 Иначе
790   Если (Point.Y > Max.Y)
792     Записывает в ClosestPoint.Y значение Max.Y
796 Если (Point.Z < Min.Z)
798   Записывает в ClosestPoint.Z значение Min.Z
800 Иначе
800   Если (Point.Z > Max.Z)
802     Записывает в ClosestPoint.Z значение Max.Z
805 Возвращает ClosestPoint
```

<a id="sym-1218569"></a>

## UE::Math::TBox::Intersect

Source/Runtime/Core/Public/Math/Box.h, строка 810 · function

```
bool UE::Math::TBox::Intersect(const TBox<T> & Other) const
```

AST · строки 810–832

```
812 Вызывает DiagnosticCheck()
814 Вызывает Other.DiagnosticCheck()
816 Если ((Min.X > Other.Max.X) || (Other.Min.X > Max.X))
818   Возвращает false
821 Если ((Min.Y > Other.Max.Y) || (Other.Min.Y > Max.Y))
823   Возвращает false
826 Если ((Min.Z > Other.Max.Z) || (Other.Min.Z > Max.Z))
828   Возвращает false
831 Возвращает true
```

<a id="sym-1218570"></a>

## UE::Math::TBox::IntersectXY

Source/Runtime/Core/Public/Math/Box.h, строка 836 · function

```
bool UE::Math::TBox::IntersectXY(const TBox<T> & Other) const
```

AST · строки 836–853

```
838 Вызывает DiagnosticCheck()
840 Вызывает Other.DiagnosticCheck()
842 Если ((Min.X > Other.Max.X) || (Other.Min.X > Max.X))
844   Возвращает false
847 Если ((Min.Y > Other.Max.Y) || (Other.Min.Y > Max.Y))
849   Возвращает false
852 Возвращает true
```

<a id="sym-1218571"></a>

## UE::Math::TBox::ToString

Source/Runtime/Core/Public/Math/Box.h, строка 857 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TBox::ToString() const
```

AST · строки 857–860

```
859 Возвращает FString::Printf(TEXT("IsValid=%s, Min=(%s), Max=(%s)"), IsValid ? TEXT("true") : TEXT("false"), *Min.ToString(), *Max.ToString())
```

<a id="sym-1218572"></a>

## UE::Math::TBox::ToCompactString

Source/Runtime/Core/Public/Math/Box.h, строка 863 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TBox::ToCompactString() const
```

AST · строки 863–866

```
865 Возвращает IsValid ? FString::Printf(TEXT("Min=(%s), Max=(%s)"), *Min.ToString(), *Max.ToString()) : TEXT("IsValid=false")
```

<a id="sym-1218573"></a>

## UE::Math::TBox::TransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 870 · function

```
TBox<T> UE::Math::TBox::TransformBy(const TMatrix<T> & M) const
```

AST · строки 870–912

```
873 Если (!IsValid)
875   Возвращает TBox<T>(ForceInit)
878 Вызывает DiagnosticCheck()
880 Объявляет — TBox<T> NewBox;
882 Объявляет — const TVectorRegisterType<T> VecMin = VectorLoadFloat3_W0(&Min);
883 Объявляет — const TVectorRegisterType<T> VecMax = VectorLoadFloat3_W0(&Max);
885 Объявляет — const TVectorRegisterType<T> m0 = VectorLoadAligned(M.M[0]);
886 Объявляет — const TVectorRegisterType<T> m1 = VectorLoadAligned(M.M[1]);
887 Объявляет — const TVectorRegisterType<T> m2 = VectorLoadAligned(M.M[2]);
888 Объявляет — const TVectorRegisterType<T> m3 = VectorLoadAligned(M.M[3]);
890 Объявляет — const TVectorRegisterType<T> Half = VectorSetFloat1((T)0.5f);
891 Объявляет — const TVectorRegisterType<T> Origin = VectorMultiply(VectorAdd(VecMax, VecMin), Half);
892 Объявляет — const TVectorRegisterType<T> Extent = VectorMultiply(VectorSubtract(VecMax, VecMin), Half);
894 Объявляет — TVectorRegisterType<T> NewOrigin = VectorMultiply(VectorReplicate(Origin, 0), m0);
895 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(Origin, 1), m1, NewOrigin)
896 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(Origin, 2), m2, NewOrigin)
897 Записывает в NewOrigin значение VectorAdd(NewOrigin, m3)
899 Объявляет — TVectorRegisterType<T> NewExtent = VectorAbs(VectorMultiply(VectorReplicate(Extent, 0), m0));
900 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(Extent, 1), m1)))
901 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(Extent, 2), m2)))
903 Объявляет — const TVectorRegisterType<T> NewVecMin = VectorSubtract(NewOrigin, NewExtent);
904 Объявляет — const TVectorRegisterType<T> NewVecMax = VectorAdd(NewOrigin, NewExtent);
906 Вызывает VectorStoreFloat3(NewVecMin, &(NewBox.Min.X))
907 Вызывает VectorStoreFloat3(NewVecMax, &(NewBox.Max.X))
909 Записывает в NewBox.IsValid значение 1
911 Возвращает NewBox
```

<a id="sym-1218574"></a>

## UE::Math::TBox::TransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 915 · function

```
TBox<T> UE::Math::TBox::TransformBy(const TTransform<T> & M) const
```

AST · строки 915–918

```
917 Возвращает TransformBy(M.ToMatrixWithScale())
```

<a id="sym-1218575"></a>

## UE::Math::TBox::GetVertices

Source/Runtime/Core/Public/Math/Box.h, строка 921 · function

```
void UE::Math::TBox::GetVertices(TVector<T> (& Vertices)[8]) const
```

AST · строки 921–933

```
923 Вызывает DiagnosticCheck()
925 Записывает в Vertices[0] значение TVector<T>(Min)
926 Записывает в Vertices[1] значение TVector<T>(Min.X, Min.Y, Max.Z)
927 Записывает в Vertices[2] значение TVector<T>(Min.X, Max.Y, Min.Z)
928 Записывает в Vertices[3] значение TVector<T>(Max.X, Min.Y, Min.Z)
929 Записывает в Vertices[4] значение TVector<T>(Max.X, Max.Y, Min.Z)
930 Записывает в Vertices[5] значение TVector<T>(Max.X, Min.Y, Max.Z)
931 Записывает в Vertices[6] значение TVector<T>(Min.X, Max.Y, Max.Z)
932 Записывает в Vertices[7] значение TVector<T>(Max)
```

<a id="sym-1218576"></a>

## UE::Math::TBox::InverseTransformBy

Source/Runtime/Core/Public/Math/Box.h, строка 936 · function

```
TBox<T> UE::Math::TBox::InverseTransformBy(const TTransform<T> & M) const
```

AST · строки 936–956

```
939 Если (!IsValid)
941   Возвращает TBox<T>(ForceInit)
944 Объявляет — TVector<T> Vertices[8];
945 Вызывает GetVertices(Vertices)
947 Объявляет — TBox<T> NewBox(ForceInit);
949 Цикл — for (int32 VertexIndex = 0; VertexIndex < UE_ARRAY_COUNT(Vertices); VertexIndex++)
951   Объявляет — TVector<T> ProjectedVertex = M.InverseTransformPosition(Vertices[VertexIndex]);
952   Обновляет NewBox операцией += с ProjectedVertex
955 Возвращает NewBox
```

<a id="sym-1218577"></a>

## UE::Math::TBox::TransformProjectBy

Source/Runtime/Core/Public/Math/Box.h, строка 959 · function

```
TBox<T> UE::Math::TBox::TransformProjectBy(const TMatrix<T> & ProjM) const
```

AST · строки 959–979

```
962 Если (!IsValid)
964   Возвращает TBox<T>(ForceInit)
967 Объявляет — TVector<T> Vertices[8];
968 Вызывает GetVertices(Vertices)
970 Объявляет — TBox<T> NewBox(ForceInit);
972 Цикл — for (int32 VertexIndex = 0; VertexIndex < UE_ARRAY_COUNT(Vertices); VertexIndex++)
974   Объявляет — TVector4<T> ProjectedVertex = ProjM.TransformPosition(Vertices[VertexIndex]);
975   Обновляет NewBox операцией += с ((TVector<T>)ProjectedVertex) / ProjectedVertex.W
978 Возвращает NewBox
```

<a id="sym-1218578"></a>

## UE::Math::TBox::Overlap

Source/Runtime/Core/Public/Math/Box.h, строка 982 · function

```
TBox<T> UE::Math::TBox::Overlap(const TBox<T> & Other) const
```

AST · строки 982–1004

```
984 Если (Intersect(Other) == false)
986   Объявляет — static TBox<T> EmptyBox(ForceInit);
987   Возвращает EmptyBox
992 Объявляет — TVector<T> MinVector, MaxVector;
994 Записывает в MinVector.X значение FMath::Max(Min.X, Other.Min.X)
995 Записывает в MaxVector.X значение FMath::Min(Max.X, Other.Max.X)
997 Записывает в MinVector.Y значение FMath::Max(Min.Y, Other.Min.Y)
998 Записывает в MaxVector.Y значение FMath::Min(Max.Y, Other.Max.Y)
1000 Записывает в MinVector.Z значение FMath::Max(Min.Z, Other.Min.Z)
1001 Записывает в MaxVector.Z значение FMath::Min(Max.Z, Other.Max.Z)
1003 Возвращает TBox<T>(MinVector, MaxVector)
```

<a id="sym-1218579"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Box.h, строка 1007 · function

```
uint32 UE::Math::GetTypeHash(const TBox<T> & Box)
```

AST · строки 1007–1011

```
1009 Возвращает !Box.IsValid ? 0 // All invalid boxes are the same : HashCombineFast(GetTypeHash(Box.Min), GetTypeHash(Box.Max))
```

<a id="sym-1218580"></a>

## FMath::PointBoxIntersection

Source/Runtime/Core/Public/Math/Box.h, строка 1028 · function

```
bool FMath::PointBoxIntersection(const UE::Math::TVector<FReal> & Point,const UE::Math::TBox<FReal> & Box)
```

AST · строки 1028–1037

```
1034 Возвращает (Point.X >= Box.Min.X && Point.X <= Box.Max.X && Point.Y >= Box.Min.Y && Point.Y <= Box.Max.Y && Point.Z >= Box.Min.Z && Point.Z <= Box.Max.Z)
```

<a id="sym-1218581"></a>

## FMath::LineBoxIntersection

Source/Runtime/Core/Public/Math/Box.h, строка 1040 · function

```
bool FMath::LineBoxIntersection(const UE::Math::TBox<FReal> & Box,const UE::Math::TVector<FReal> & Start,const UE::Math::TVector<FReal> & End,const UE::Math::TVector<FReal> & StartToEnd)
```

AST · строки 1040–1049

```
1048 Возвращает LineBoxIntersection(Box, Start, End, StartToEnd, StartToEnd.Reciprocal())
```

<a id="sym-1218582"></a>

## FMath::LineBoxIntersection

Source/Runtime/Core/Public/Math/Box.h, строка 1052 · function

```
bool FMath::LineBoxIntersection(const UE::Math::TBox<FReal> & Box,const UE::Math::TVector<FReal> & Start,const UE::Math::TVector<FReal> & End,const UE::Math::TVector<FReal> & StartToEnd,const UE::Math::TVector<FReal> & OneOverStartToEnd)
```

AST · строки 1052–1173

```
1061 Объявляет — UE::Math::TVector<FReal> Time;
1062 Объявляет — bool bStartIsOutside = false;
1064 Если (Start.X < Box.Min.X)
1066   Записывает в bStartIsOutside значение true
1067   Если (End.X >= Box.Min.X)
1069     Записывает в Time.X значение (Box.Min.X - Start.X) * OneOverStartToEnd.X
1071   Иначе
1073     Возвращает false
1076 Иначе
1076   Если (Start.X > Box.Max.X)
1078     Записывает в bStartIsOutside значение true
1079     Если (End.X <= Box.Max.X)
1081       Записывает в Time.X значение (Box.Max.X - Start.X) * OneOverStartToEnd.X
1083     Иначе
1085       Возвращает false
1088   Иначе
1090     Записывает в Time.X значение 0.0f
1093 Если (Start.Y < Box.Min.Y)
1095   Записывает в bStartIsOutside значение true
1096   Если (End.Y >= Box.Min.Y)
1098     Записывает в Time.Y значение (Box.Min.Y - Start.Y) * OneOverStartToEnd.Y
1100   Иначе
1102     Возвращает false
1105 Иначе
1105   Если (Start.Y > Box.Max.Y)
1107     Записывает в bStartIsOutside значение true
1108     Если (End.Y <= Box.Max.Y)
1110       Записывает в Time.Y значение (Box.Max.Y - Start.Y) * OneOverStartToEnd.Y
1112     Иначе
1114       Возвращает false
1117   Иначе
1119     Записывает в Time.Y значение 0.0f
1122 Если (Start.Z < Box.Min.Z)
1124   Записывает в bStartIsOutside значение true
1125   Если (End.Z >= Box.Min.Z)
1127     Записывает в Time.Z значение (Box.Min.Z - Start.Z) * OneOverStartToEnd.Z
1129   Иначе
1131     Возвращает false
1134 Иначе
1134   Если (Start.Z > Box.Max.Z)
1136     Записывает в bStartIsOutside значение true
1137     Если (End.Z <= Box.Max.Z)
1139       Записывает в Time.Z значение (Box.Max.Z - Start.Z) * OneOverStartToEnd.Z
1141     Иначе
1143       Возвращает false
1146   Иначе
1148     Записывает в Time.Z значение 0.0f
1151 Если (bStartIsOutside)
1153   Объявляет — const FReal MaxTime = Max3(Time.X,Time.Y,Time.Z);
1155   Если (MaxTime >= 0.0f && MaxTime <= 1.0f)
1157     Объявляет — const UE::Math::TVector<FReal> Hit = Start + StartToEnd * MaxTime;
1158     Объявляет — const FReal BOX_SIDE_THRESHOLD = 0.1f;
1159     Если ( Hit.X > Box.Min.X - BOX_SIDE_THRESHOLD && Hit.X < Box.Max.X + BOX_SIDE_THRESHOLD && Hit.Y > Box.Min.Y - BOX_SIDE_THRESHOLD && Hit.Y < Box.Max.Y + BOX_SIDE_THRESHOLD && Hit.Z > Box.Min.Z - BOX_SIDE_THRESHOLD && Hit.Z < Box.Max.Z + BOX_SIDE_THRESHOLD)
1163       Возвращает true
1167   Возвращает false
1169 Иначе
1171   Возвращает true
```

<a id="sym-1218583"></a>

## FMath::SphereAABBIntersection

Source/Runtime/Core/Public/Math/Box.h, строка 1189 · function

```
bool FMath::SphereAABBIntersection(const UE::Math::TVector<FReal> & SphereCenter,const FReal RadiusSquared,const UE::Math::TBox<FReal> & AABB)
```

AST · строки 1189–1221

```
1192 Объявляет — FReal DistSquared = 0.f;
1195 Если (SphereCenter.X < AABB.Min.X)
1197   Обновляет DistSquared операцией += с FMath::Square(SphereCenter.X - AABB.Min.X)
1199 Иначе
1199   Если (SphereCenter.X > AABB.Max.X)
1201     Обновляет DistSquared операцией += с FMath::Square(SphereCenter.X - AABB.Max.X)
1203 Если (SphereCenter.Y < AABB.Min.Y)
1205   Обновляет DistSquared операцией += с FMath::Square(SphereCenter.Y - AABB.Min.Y)
1207 Иначе
1207   Если (SphereCenter.Y > AABB.Max.Y)
1209     Обновляет DistSquared операцией += с FMath::Square(SphereCenter.Y - AABB.Max.Y)
1211 Если (SphereCenter.Z < AABB.Min.Z)
1213   Обновляет DistSquared операцией += с FMath::Square(SphereCenter.Z - AABB.Min.Z)
1215 Иначе
1215   Если (SphereCenter.Z > AABB.Max.Z)
1217     Обновляет DistSquared операцией += с FMath::Square(SphereCenter.Z - AABB.Max.Z)
1220 Возвращает DistSquared <= RadiusSquared
```

<a id="sym-1218584"></a>

## FMath::SphereAABBIntersection

Source/Runtime/Core/Public/Math/Box.h, строка 1227 · function

```
bool FMath::SphereAABBIntersection(const UE::Math::TSphere<FReal> & Sphere,const UE::Math::TBox<FReal> & AABB)
```

AST · строки 1227–1232

```
1229 Объявляет — FReal RadiusSquared = FMath::Square(Sphere.W);
1231 Возвращает SphereAABBIntersection(Sphere.Center, RadiusSquared, AABB)
```

<a id="sym-1218585"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 47 · prototype

```
UE::Math::TBox2::TBox2()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218586"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 56 · function

```
UE::Math::TBox2::TBox2(EForceInit)
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Init()
```

<a id="sym-1218587"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 67 · function

```
UE::Math::TBox2::TBox2(const TVector2<T> & InMin,const TVector2<T> & InMax)
```

AST · строки 67–71

```
68 Инициализирует — : Min(InMin) , Max(InMax) , bIsValid(true)
71 Пустое тело функции.
```

<a id="sym-1218588"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 79 · prototype

```
UE::Math::TBox2::TBox2(const TVector2<T> * Points,const int32 Count)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218622)

Комментарий исходника

```
Creates and initializes a new box from the given set of points.

@param Points Array of Points to create for the bounding volume.
@param Count The number of points.
```

<a id="sym-1218589"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 86 · prototype

```
UE::Math::TBox2::TBox2(const TArray<TVector2<T>> & Points)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218623)

Комментарий исходника

```
Creates and initializes a new box from an array of points.

@param Points Array of Points to create for the bounding volume.
```

<a id="sym-1218590"></a>

## UE::Math::TBox2::operator ==

Source/Runtime/Core/Public/Math/Box2D.h, строка 96 · function

```
bool UE::Math::TBox2::operator ==(const TBox2<T> & Other) const
```

AST · строки 96–99

```
98 Возвращает (Min == Other.Min) && (Max == Other.Max)
```

<a id="sym-1218591"></a>

## UE::Math::TBox2::operator !=

Source/Runtime/Core/Public/Math/Box2D.h, строка 107 · function

```
bool UE::Math::TBox2::operator !=(const TBox2<T> & Other) const
```

AST · строки 107–110

```
109 Возвращает !(*this == Other)
```

<a id="sym-1218592"></a>

## UE::Math::TBox2::Equals

Source/Runtime/Core/Public/Math/Box2D.h, строка 119 · function

```
bool UE::Math::TBox2::Equals(const TBox2<T> & Other,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 119–122

```
121 Возвращает Min.Equals(Other.Min, Tolerance) && Max.Equals(Other.Max, Tolerance)
```

<a id="sym-1218593"></a>

## UE::Math::TBox2::operator +=

Source/Runtime/Core/Public/Math/Box2D.h, строка 130 · prototype

```
TBox2<T> & UE::Math::TBox2::operator +=(const TVector2<T> & Other)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218624)

Комментарий исходника

```
Adds to this bounding box to include a given point.

@param Other The point to increase the bounding volume to.
@return Reference to this bounding box after resizing to include the other point.
```

<a id="sym-1218594"></a>

## UE::Math::TBox2::operator +

Source/Runtime/Core/Public/Math/Box2D.h, строка 138 · function

```
TBox2<T> UE::Math::TBox2::operator +(const TVector2<T> & Other) const
```

AST · строки 138–141

```
140 Возвращает TBox2<T>(*this) += Other
```

<a id="sym-1218595"></a>

## UE::Math::TBox2::operator +=

Source/Runtime/Core/Public/Math/Box2D.h, строка 149 · prototype

```
TBox2<T> & UE::Math::TBox2::operator +=(const TBox2<T> & Other)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218625)

Комментарий исходника

```
Adds to this bounding box to include a new bounding volume.

@param Other The bounding volume to increase the bounding volume to.
@return Reference to this bounding volume after resizing to include the other bounding volume.
```

<a id="sym-1218596"></a>

## UE::Math::TBox2::operator +

Source/Runtime/Core/Public/Math/Box2D.h, строка 157 · function

```
TBox2<T> UE::Math::TBox2::operator +(const TBox2<T> & Other) const
```

AST · строки 157–160

```
159 Возвращает TBox2<T>(*this) += Other
```

<a id="sym-1218597"></a>

## UE::Math::TBox2::operator []

Source/Runtime/Core/Public/Math/Box2D.h, строка 168 · function

```
TVector2<T> & UE::Math::TBox2::operator [](int32 Index)
```

Границы Ctags · строки 168–178

```
170 Вызывает check((Index >= 0) && (Index < 2))
172 Если (Index == 0)
174   Возвращает Min
177 Возвращает Max
```

<a id="sym-1218598"></a>

## UE::Math::TBox2::operator []

Source/Runtime/Core/Public/Math/Box2D.h, строка 186 · function

```
const TVector2<T> & UE::Math::TBox2::operator [](int32 Index) const
```

Границы Ctags · строки 186–196

```
188 Вызывает check((Index >= 0) && (Index < 2))
190 Если (Index == 0)
192   Возвращает Min
195 Возвращает Max
```

<a id="sym-1218599"></a>

## UE::Math::TBox2::ComputeSquaredDistanceToPoint

Source/Runtime/Core/Public/Math/Box2D.h, строка 207 · function

```
T UE::Math::TBox2::ComputeSquaredDistanceToPoint(const TVector2<T> & Point) const
```

AST · строки 207–231

```
210 Объявляет — T DistSquared = 0.f;
212 Если (Point.X < Min.X)
214   Обновляет DistSquared операцией += с FMath::Square(Point.X - Min.X)
216 Иначе
216   Если (Point.X > Max.X)
218     Обновляет DistSquared операцией += с FMath::Square(Point.X - Max.X)
221 Если (Point.Y < Min.Y)
223   Обновляет DistSquared операцией += с FMath::Square(Point.Y - Min.Y)
225 Иначе
225   Если (Point.Y > Max.Y)
227     Обновляет DistSquared операцией += с FMath::Square(Point.Y - Max.Y)
230 Возвращает (T)DistSquared
```

<a id="sym-1218600"></a>

## UE::Math::TBox2::ExpandBy

Source/Runtime/Core/Public/Math/Box2D.h, строка 239 · function

```
TBox2<T> UE::Math::TBox2::ExpandBy(const T W) const
```

AST · строки 239–242

```
241 Возвращает TBox2<T>(Min - TVector2<T>(W, W), Max + TVector2<T>(W, W))
```

<a id="sym-1218601"></a>

## UE::Math::TBox2::ExpandBy

Source/Runtime/Core/Public/Math/Box2D.h, строка 250 · function

```
TBox2<T> UE::Math::TBox2::ExpandBy(const TVector2<T> & V) const
```

AST · строки 250–253

```
252 Возвращает TBox2<T>(Min - V, Max + V)
```

<a id="sym-1218602"></a>

## UE::Math::TBox2::GetArea

Source/Runtime/Core/Public/Math/Box2D.h, строка 261 · function

```
T UE::Math::TBox2::GetArea() const
```

AST · строки 261–264

```
263 Возвращает (Max.X - Min.X) * (Max.Y - Min.Y)
```

<a id="sym-1218603"></a>

## UE::Math::TBox2::GetCenter

Source/Runtime/Core/Public/Math/Box2D.h, строка 272 · function

```
TVector2<T> UE::Math::TBox2::GetCenter() const
```

AST · строки 272–275

```
274 Возвращает TVector2<T>((Min + Max) * 0.5f)
```

<a id="sym-1218604"></a>

## UE::Math::TBox2::GetCenterAndExtents

Source/Runtime/Core/Public/Math/Box2D.h, строка 284 · function

```
void UE::Math::TBox2::GetCenterAndExtents(TVector2<T> & center,TVector2<T> & Extents) const
```

AST · строки 284–288

```
286 Записывает в Extents значение GetExtent()
287 Записывает в center значение Min + Extents
```

<a id="sym-1218605"></a>

## UE::Math::TBox2::GetClosestPointTo

Source/Runtime/Core/Public/Math/Box2D.h, строка 297 · prototype

```
TVector2<T> UE::Math::TBox2::GetClosestPointTo(const TVector2<T> & Point) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218626)

Комментарий исходника

```
Calculates the closest point on or inside the box to a given point in space.

@param Point The point in space.

@return The closest point on or inside the box.
```

<a id="sym-1218606"></a>

## UE::Math::TBox2::GetExtent

Source/Runtime/Core/Public/Math/Box2D.h, строка 305 · function

```
TVector2<T> UE::Math::TBox2::GetExtent() const
```

AST · строки 305–308

```
307 Возвращает 0.5f * TVector2<T>(Max - Min)
```

<a id="sym-1218607"></a>

## UE::Math::TBox2::GetSize

Source/Runtime/Core/Public/Math/Box2D.h, строка 317 · function

```
TVector2<T> UE::Math::TBox2::GetSize() const
```

AST · строки 317–320

```
319 Возвращает TVector2<T>(Max - Min)
```

<a id="sym-1218608"></a>

## UE::Math::TBox2::Init

Source/Runtime/Core/Public/Math/Box2D.h, строка 325 · function

```
void UE::Math::TBox2::Init()
```

AST · строки 325–329

```
328 Вызывает FMemory::Memset(this, 0, sizeof(TBox2))
```

<a id="sym-1218609"></a>

## UE::Math::TBox2::Overlap

Source/Runtime/Core/Public/Math/Box2D.h, строка 337 · prototype

```
TBox2<T> UE::Math::TBox2::Overlap(const TBox2<T> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218627)

Комментарий исходника

```
Returns the overlap box of two boxes

@param Other The bounding box to test overlap
@return the overlap box. Result will be invalid if they don't overlap
```

<a id="sym-1218610"></a>

## UE::Math::TBox2::Intersect

Source/Runtime/Core/Public/Math/Box2D.h, строка 345 · prototype

```
bool UE::Math::TBox2::Intersect(const TBox2<T> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218628)

Комментарий исходника

```
Checks whether the given box intersects this box.

@param Other bounding box to test intersection
@return true if boxes intersect, false otherwise.
```

<a id="sym-1218611"></a>

## UE::Math::TBox2::IsInside

Source/Runtime/Core/Public/Math/Box2D.h, строка 353 · function

```
bool UE::Math::TBox2::IsInside(const TVector2<T> & TestPoint) const
```

AST · строки 353–356

```
355 Возвращает ((TestPoint.X > Min.X) && (TestPoint.X < Max.X) && (TestPoint.Y > Min.Y) && (TestPoint.Y < Max.Y))
```

<a id="sym-1218612"></a>

## UE::Math::TBox2::IsInsideOrOn

Source/Runtime/Core/Public/Math/Box2D.h, строка 365 · function

```
bool UE::Math::TBox2::IsInsideOrOn(const TVector2<T> & TestPoint) const
```

AST · строки 365–368

```
367 Возвращает ((TestPoint.X >= Min.X) && (TestPoint.X <= Max.X) && (TestPoint.Y >= Min.Y) && (TestPoint.Y <= Max.Y))
```

<a id="sym-1218613"></a>

## UE::Math::TBox2::IsInside

Source/Runtime/Core/Public/Math/Box2D.h, строка 376 · function

```
bool UE::Math::TBox2::IsInside(const TBox2<T> & Other) const
```

AST · строки 376–379

```
378 Возвращает (IsInside(Other.Min) && IsInside(Other.Max))
```

<a id="sym-1218614"></a>

## UE::Math::TBox2::ShiftBy

Source/Runtime/Core/Public/Math/Box2D.h, строка 387 · function

```
TBox2<T> UE::Math::TBox2::ShiftBy(const TVector2<T> & Offset) const
```

AST · строки 387–390

```
389 Возвращает TBox2<T>(Min + Offset, Max + Offset)
```

<a id="sym-1218615"></a>

## UE::Math::TBox2::MoveTo

Source/Runtime/Core/Public/Math/Box2D.h, строка 398 · function

```
TBox2<T> UE::Math::TBox2::MoveTo(const TVector2<T> & Destination) const
```

AST · строки 398–402

```
400 Объявляет — const TVector2<T> Offset = Destination - GetCenter();
401 Возвращает TBox2<T>(Min + Offset, Max + Offset)
```

<a id="sym-1218616"></a>

## UE::Math::TBox2::ToString

Source/Runtime/Core/Public/Math/Box2D.h, строка 409 · prototype

```
FString UE::Math::TBox2::ToString() const
```

Комментарий исходника

```
Get a textual representation of this box.

@return A string describing the box.
```

<a id="sym-1218617"></a>

## UE::Math::TBox2::BuildAABB

Source/Runtime/Core/Public/Math/Box2D.h, строка 418 · function

```
TBox2<T> UE::Math::TBox2::BuildAABB(const TVector2<T> & Origin,const TVector2<T> & Extent)
```

AST · строки 418–423

```
420 Объявляет — TBox2<T> NewBox(Origin - Extent, Origin + Extent);
422 Возвращает NewBox
```

<a id="sym-1218618"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Box2D.h, строка 435 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TBox2<T> & Box)
```

Границы Ctags · строки 435–438

```
437 Возвращает Ar << Box.Min << Box.Max << Box.bIsValid
```

<a id="sym-1218619"></a>

## UE::Math::TBox2::Serialize

Source/Runtime/Core/Public/Math/Box2D.h, строка 441 · function

```
bool UE::Math::TBox2::Serialize(FArchive & Ar)
```

AST · строки 441–449

```
443 Операция — Ar << Min << Max
445 Объявляет — uint8 bValid = bIsValid;
446 Вызывает Ar.Serialize(&bValid, sizeof(uint8))
447 Записывает в bIsValid значение !!bValid
448 Возвращает true
```

<a id="sym-1218620"></a>

## UE::Math::TBox2::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Box2D.h, строка 451 · function

```
bool UE::Math::TBox2::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 451–466

```
453 Если (std::is_same_v<T, float>)
455   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Box2D, Box2f, Box2d)
457 Иначе
457   Если (std::is_same_v<T, double>)
459     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Box2D, Box2d, Box2f)
461   Иначе
463     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
464     Возвращает false
```

<a id="sym-1218621"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 470 · function

```
UE::Math::TBox2::TBox2(const TBox2<FArg> & From)
```

AST · строки 470–475

```
471 Инициализирует — : Min((TVector2<T>)From.Min) , Max((TVector2<T>)From.Max) , bIsValid(From.bIsValid)
474 Пустое тело функции.
```

<a id="sym-1218622"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 483 · function

```
UE::Math::TBox2::TBox2(const TVector2<T> * Points,const int32 Count)
```

AST · строки 483–492

```
484 Инициализирует — : Min(0.f, 0.f) , Max(0.f, 0.f) , bIsValid(false)
488 Цикл — for (int32 PointItr = 0; PointItr < Count; PointItr++)
490   Обновляет *this операцией += с Points[PointItr]
```

<a id="sym-1218623"></a>

## UE::Math::TBox2::TBox2

Source/Runtime/Core/Public/Math/Box2D.h, строка 495 · function

```
UE::Math::TBox2::TBox2(const TArray<TVector2<T>> & Points)
```

AST · строки 495–504

```
496 Инициализирует — : Min(0.f, 0.f) , Max(0.f, 0.f) , bIsValid(false)
500 Перебор — for(const TVector2<T>& EachPoint : Points)
502   Обновляет *this операцией += с EachPoint
```

<a id="sym-1218624"></a>

## UE::Math::TBox2::operator +=

Source/Runtime/Core/Public/Math/Box2D.h, строка 508 · function

```
TBox2<T> & UE::Math::TBox2::operator +=(const TVector2<T> & Other)
```

Границы Ctags · строки 508–526

```
510 Если (bIsValid)
512   Записывает в Min.X значение FMath::Min(Min.X, Other.X)
513   Записывает в Min.Y значение FMath::Min(Min.Y, Other.Y)
515   Записывает в Max.X значение FMath::Max(Max.X, Other.X)
516   Записывает в Max.Y значение FMath::Max(Max.Y, Other.Y)
519 Иначе
521   Записывает в Min значение Max = Other
522   Записывает в bIsValid значение true
525 Возвращает *this
```

<a id="sym-1218625"></a>

## UE::Math::TBox2::operator +=

Source/Runtime/Core/Public/Math/Box2D.h, строка 529 · function

```
TBox2<T> & UE::Math::TBox2::operator +=(const TBox2<T> & Other)
```

Границы Ctags · строки 529–545

```
531 Если (bIsValid && Other.bIsValid)
533   Записывает в Min.X значение FMath::Min(Min.X, Other.Min.X)
534   Записывает в Min.Y значение FMath::Min(Min.Y, Other.Min.Y)
536   Записывает в Max.X значение FMath::Max(Max.X, Other.Max.X)
537   Записывает в Max.Y значение FMath::Max(Max.Y, Other.Max.Y)
539 Иначе
539   Если (Other.bIsValid)
541     Записывает в *this значение Other
544 Возвращает *this
```

<a id="sym-1218626"></a>

## UE::Math::TBox2::GetClosestPointTo

Source/Runtime/Core/Public/Math/Box2D.h, строка 548 · function

```
TVector2<T> UE::Math::TBox2::GetClosestPointTo(const TVector2<T> & Point) const
```

AST · строки 548–574

```
551 Объявляет — TVector2<T> ClosestPoint = Point;
554 Если (Point.X < Min.X)
556   Записывает в ClosestPoint.X значение Min.X
558 Иначе
558   Если (Point.X > Max.X)
560     Записывает в ClosestPoint.X значение Max.X
564 Если (Point.Y < Min.Y)
566   Записывает в ClosestPoint.Y значение Min.Y
568 Иначе
568   Если (Point.Y > Max.Y)
570     Записывает в ClosestPoint.Y значение Max.Y
573 Возвращает ClosestPoint
```

<a id="sym-1218627"></a>

## UE::Math::TBox2::Overlap

Source/Runtime/Core/Public/Math/Box2D.h, строка 577 · function

```
TBox2<T> UE::Math::TBox2::Overlap(const TBox2<T> & Other) const
```

AST · строки 577–596

```
579 Если (Intersect(Other) == false)
581   Объявляет — static TBox2<T> EmptyBox(ForceInit);
582   Возвращает EmptyBox
587 Объявляет — TVector2<T> MinVector, MaxVector;
589 Записывает в MinVector.X значение FMath::Max(Min.X, Other.Min.X)
590 Записывает в MaxVector.X значение FMath::Min(Max.X, Other.Max.X)
592 Записывает в MinVector.Y значение FMath::Max(Min.Y, Other.Min.Y)
593 Записывает в MaxVector.Y значение FMath::Min(Max.Y, Other.Max.Y)
595 Возвращает TBox2<T>(MinVector, MaxVector)
```

<a id="sym-1218628"></a>

## UE::Math::TBox2::Intersect

Source/Runtime/Core/Public/Math/Box2D.h, строка 599 · function

```
bool UE::Math::TBox2::Intersect(const TBox2<T> & Other) const
```

AST · строки 599–612

```
601 Если ((Min.X > Other.Max.X) || (Other.Min.X > Max.X))
603   Возвращает false
606 Если ((Min.Y > Other.Max.Y) || (Other.Min.Y > Max.Y))
608   Возвращает false
611 Возвращает true
```

<a id="sym-1218629"></a>

## UE::Math::TBox2::ToString

Source/Runtime/Core/Public/Math/Box2D.h, строка 615 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TBox2::ToString() const
```

AST · строки 615–618

```
617 Возвращает FString::Printf(TEXT("bIsValid=%s, Min=(%s), Max=(%s)"), bIsValid ? TEXT("true") : TEXT("false"), *Min.ToString(), *Max.ToString())
```

<a id="sym-1218630"></a>

## FMath::LineBoxIntersection2D

Source/Runtime/Core/Public/Math/Box2D.h, строка 637 · function

```
bool FMath::LineBoxIntersection2D(const UE::Math::TBox2<FReal> & Box,const UE::Math::TVector2<FReal> & Start,const UE::Math::TVector2<FReal> & End)
```

AST · строки 637–687

```
644 Операция — using VectorType = UE::Math::TVector2<FReal>;
647 Если (Box.IsInsideOrOn(Start) || Box.IsInsideOrOn(End))
649   Возвращает true
652 Объявляет — const VectorType BoxSize = Box.GetSize();
653 Объявляет — const FVector SegmentStart(Start.X, Start.Y, 0);
654 Объявляет — const FVector SegmentEnd(End.X, End.Y, 0);
655 Объявляет — FVector OutIntersectionPoint;
661 Объявляет — const FVector PointA = FVector(Box.Min.X, Box.Min.Y, 0);
662 Объявляет — const FVector PointB = PointA + FVector(BoxSize.X, 0, 0);
664 Если (SegmentIntersection2D(SegmentStart, SegmentEnd, PointA, PointB, OutIntersectionPoint))
666   Возвращает true
669 Объявляет — const FVector PointC = PointA + FVector(0, BoxSize.Y, 0);
670 Если (SegmentIntersection2D(SegmentStart, SegmentEnd, PointA, PointC, OutIntersectionPoint))
672   Возвращает true
675 Объявляет — const FVector PointD = PointA + FVector(BoxSize.X, BoxSize.Y, 0);
675 Операция — ;
676 Если (SegmentIntersection2D(SegmentStart, SegmentEnd, PointB, PointD, OutIntersectionPoint))
678   Возвращает true
681 Если (SegmentIntersection2D(SegmentStart, SegmentEnd, PointC, PointD, OutIntersectionPoint))
683   Возвращает true
686 Возвращает false
```

<a id="sym-1218631"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 40 · prototype

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218632"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 47 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(EForceInit)
```

AST · строки 47–53

```
48 Инициализирует — : Origin(ForceInit) , BoxExtent(ForceInit) , SphereRadius(0)
52 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218633"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 62 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TVector<T> & InOrigin,const TVector<TExtent> & InBoxExtent,TExtent InSphereRadius)
```

AST · строки 62–68

```
63 Инициализирует — : Origin(InOrigin) , BoxExtent(InBoxExtent) , SphereRadius(InSphereRadius)
67 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218634"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 76 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TBox<T> & Box,const TSphere<T> & Sphere)
```

AST · строки 76–85

```
78 Объявляет — TVector<T> LocalExtent;
79 Вызывает Box.GetCenterAndExtents(Origin, LocalExtent)
80 Записывает в BoxExtent значение TVector<TExtent>(LocalExtent)
82 Записывает в SphereRadius значение (TExtent)FMath::Min(LocalExtent.Size(), (Sphere.Center - Origin).Size() + Sphere.W)
84 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218635"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 94 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TBox<T> & Box)
```

AST · строки 94–103

```
96 Объявляет — TVector<T> LocalExtent;
97 Вызывает Box.GetCenterAndExtents(Origin, LocalExtent)
98 Записывает в BoxExtent значение TVector<TExtent>(LocalExtent)
100 Записывает в SphereRadius значение BoxExtent.Size()
102 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218636"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 108 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TSphere<T> & Sphere)
```

AST · строки 108–115

```
110 Записывает в Origin значение Sphere.Center
111 Записывает в SphereRadius значение Sphere.W
112 Записывает в BoxExtent значение TVector<TExtent>(SphereRadius)
114 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218637"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 125 · prototype

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TVector<T> * Points,uint32 NumPoints)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218667)

Комментарий исходника

```
Creates and initializes a new instance from the given set of points.

The sphere radius is taken from the extent of the box.

@param Points The points to be considered for the bounding box.
@param NumPoints Number of points in the Points array.
```

<a id="sym-1218638"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 129 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TBoxSphereBounds<TFrom,TExtentFrom> & From)
```

AST · строки 129–132

```
130 Инициализирует — : TBoxSphereBounds<T, TExtent>(TVector<T>(From.Origin), TVector<TExtent>(From.BoxExtent), (TExtent)From.SphereRadius)
131 Пустое тело функции.
```

<a id="sym-1218639"></a>

## UE::Math::TBoxSphereBounds::Serialize

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 136 · prototype

```
bool UE::Math::TBoxSphereBounds::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218671)

<a id="sym-1218640"></a>

## UE::Math::TBoxSphereBounds::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 137 · function

```
bool UE::Math::TBoxSphereBounds::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 137–154

```
139 Если (std::is_same_v<T, float>)
142   Возвращает false
144 Иначе
144   Если (std::is_same_v<T, double>)
147     Возвращает false
149   Иначе
151     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
152     Возвращает false
```

<a id="sym-1218641"></a>

## UE::Math::TBoxSphereBounds::operator +

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 162 · prototype

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::operator +(const TBoxSphereBounds<T,TExtent> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218668)

Комментарий исходника

```
Constructs a bounding volume containing both this and B.

@param Other The other bounding volume.
@return The combined bounding volume.
```

<a id="sym-1218642"></a>

## UE::Math::TBoxSphereBounds::operator ==

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 170 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::operator ==(const TBoxSphereBounds<T,TExtent> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218669)

Комментарий исходника

```
Compare bounding volume this and Other.

@param Other The other bounding volume.
@return true of they match.
```

<a id="sym-1218643"></a>

## UE::Math::TBoxSphereBounds::operator !=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 178 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::operator !=(const TBoxSphereBounds<T,TExtent> & Other) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218670)

Комментарий исходника

```
Compare bounding volume this and Other.

@param Other The other bounding volume.
@return true of they do not match.
```

<a id="sym-1218644"></a>

## UE::Math::TBoxSphereBounds::ComputeSquaredDistanceFromBoxToPoint

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 188 · function

```
T UE::Math::TBoxSphereBounds::ComputeSquaredDistanceFromBoxToPoint(const TVector<T> & Point) const
```

AST · строки 188–194

```
190 Объявляет — TVector<T> Mins = Origin - BoxExtent;
191 Объявляет — TVector<T> Maxs = Origin + BoxExtent;
193 Возвращает ::ComputeSquaredDistanceFromBoxToPoint(Mins, Maxs, Point)
```

<a id="sym-1218645"></a>

## UE::Math::TBoxSphereBounds::SpheresIntersect

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 204 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::SpheresIntersect(const TBoxSphereBounds<T,TExtent> & A,const TBoxSphereBounds<T,TExtent> & B,TExtent Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 204–207

```
206 Возвращает (A.Origin - B.Origin).SizeSquared() <= FMath::Square(FMath::Max<TExtent>(0, A.SphereRadius + B.SphereRadius + Tolerance))
```

<a id="sym-1218646"></a>

## UE::Math::TBoxSphereBounds::BoxesIntersect

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 216 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::BoxesIntersect(const TBoxSphereBounds<T,TExtent> & A,const TBoxSphereBounds<T,TExtent> & B)
```

AST · строки 216–219

```
218 Возвращает A.GetBox().Intersect(B.GetBox())
```

<a id="sym-1218647"></a>

## UE::Math::TBoxSphereBounds::GetBox

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 226 · function

```
UE_FORCEINLINE_HINT TBox<T> UE::Math::TBoxSphereBounds::GetBox() const
```

AST · строки 226–229

```
228 Возвращает TBox<T>(Origin - BoxExtent,Origin + BoxExtent)
```

<a id="sym-1218648"></a>

## UE::Math::TBoxSphereBounds::GetBoxExtrema

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 237 · function

```
TVector<T> UE::Math::TBoxSphereBounds::GetBoxExtrema(uint32 Extrema) const
```

AST · строки 237–245

```
239 Если (Extrema)
241   Возвращает Origin + BoxExtent
244 Возвращает Origin - BoxExtent
```

<a id="sym-1218649"></a>

## UE::Math::TBoxSphereBounds::GetSphere

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 252 · function

```
UE_FORCEINLINE_HINT TSphere<T> UE::Math::TBoxSphereBounds::GetSphere() const
```

AST · строки 252–255

```
254 Возвращает TSphere<T>(Origin,SphereRadius)
```

<a id="sym-1218650"></a>

## UE::Math::TBoxSphereBounds::ExpandBy

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 263 · function

```
UE_FORCEINLINE_HINT TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::ExpandBy(TExtent ExpandAmount) const
```

Возвращает результат TBoxSphereBounds с аргументами Origin, BoxExtent + ExpandAmount, SphereRadius + ExpandAmount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает TBoxSphereBounds(Origin, BoxExtent + ExpandAmount, SphereRadius + ExpandAmount)
```

<a id="sym-1218651"></a>

## UE::Math::TBoxSphereBounds::TransformBy

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 274 · prototype

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::TransformBy(const TMatrix<T> & M) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218673)

Комментарий исходника

```
Gets a bounding volume transformed by a matrix.

@param M The matrix.
@return The transformed volume.
```

<a id="sym-1218652"></a>

## UE::Math::TBoxSphereBounds::TransformBy

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 282 · prototype

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::TransformBy(const TTransform<T> & M) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218674)

Комментарий исходника

```
Gets a bounding volume transformed by a FTransform object.

@param M The FTransform object.
@return The transformed volume.
```

<a id="sym-1218653"></a>

## UE::Math::TBoxSphereBounds::ToString

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 289 · prototype

```
FString UE::Math::TBoxSphereBounds::ToString() const
```

Комментарий исходника

```
Get a textual representation of this bounding box.

@return Text describing the bounding box.
```

<a id="sym-1218654"></a>

## UE::Math::Union

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 296 · function

```
TBoxSphereBounds<T,TExtent> UE::Math::Union(const TBoxSphereBounds<T,TExtent> & A,const TBoxSphereBounds<T,TExtent> & B)
```

AST · строки 296–299

```
298 Возвращает A + B
```

<a id="sym-1218655"></a>

## UE::Math::TBoxSphereBounds::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 302 · function

```
void UE::Math::TBoxSphereBounds::DiagnosticCheckNaN() const
```

AST · строки 302–316

```
304 Если (Origin.ContainsNaN())
306   Вызывает logOrEnsureNanError(TEXT("Origin contains NaN: %s"), *Origin.ToString())
308 Если (BoxExtent.ContainsNaN())
310   Вызывает logOrEnsureNanError(TEXT("BoxExtent contains NaN: %s"), *BoxExtent.ToString())
312 Если (FMath::IsNaN(SphereRadius) || !FMath::IsFinite(SphereRadius))
314   Вызывает logOrEnsureNanError(TEXT("SphereRadius contains NaN: %f"), SphereRadius)
```

<a id="sym-1218656"></a>

## UE::Math::TBoxSphereBounds::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 318 · function

```
UE_FORCEINLINE_HINT void UE::Math::TBoxSphereBounds::DiagnosticCheckNaN() const
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1218657"></a>

## UE::Math::TBoxSphereBounds::ContainsNaN

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 321 · function

```
bool UE::Math::TBoxSphereBounds::ContainsNaN() const
```

AST · строки 321–324

```
323 Возвращает Origin.ContainsNaN() || BoxExtent.ContainsNaN() || !FMath::IsFinite(SphereRadius)
```

<a id="sym-1218658"></a>

## UE::Math::TBoxSphereBounds::Builder::operator +=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 334 · function

```
UE_FORCEINLINE_HINT Builder & UE::Math::TBoxSphereBounds::Builder::operator +=(const TBoxSphereBounds<T,TExtent> & Other)
```

Возвращает результат Append с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 334–337

```
336 Возвращает Append(Other)
```

<a id="sym-1218659"></a>

## UE::Math::TBoxSphereBounds::Builder::operator +=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 339 · function

```
UE_FORCEINLINE_HINT Builder & UE::Math::TBoxSphereBounds::Builder::operator +=(const TBox<T> & Box)
```

Возвращает результат Append с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 339–342

```
341 Возвращает Append(Box)
```

<a id="sym-1218660"></a>

## UE::Math::TBoxSphereBounds::Builder::operator +=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 344 · function

```
UE_FORCEINLINE_HINT Builder & UE::Math::TBoxSphereBounds::Builder::operator +=(const TSphere<T> & Sphere)
```

Возвращает результат Append с аргументами Sphere. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 344–347

```
346 Возвращает Append(Sphere)
```

<a id="sym-1218661"></a>

## UE::Math::TBoxSphereBounds::Builder::operator +=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 349 · function

```
UE_FORCEINLINE_HINT Builder & UE::Math::TBoxSphereBounds::Builder::operator +=(const TVector<T> & Point)
```

Границы Ctags · строки 349–352

```
351 Возвращает Append(TBoxSphereBounds<T, TExtent>(Point, TVector<T>::ZeroVector, T(0)))
```

<a id="sym-1218662"></a>

## UE::Math::TBoxSphereBounds::Builder::IsValid

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 354 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::Builder::IsValid() const
```

Возвращает результат BoxSphereBounds.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает BoxSphereBounds.IsSet()
```

<a id="sym-1218663"></a>

## UE::Math::TBoxSphereBounds::Builder::operator TBoxSphereBounds<T,TExtent>

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 359 · function

```
UE_FORCEINLINE_HINT UE::Math::TBoxSphereBounds::Builder::operator TBoxSphereBounds<T,TExtent>() const
```

Границы Ctags · строки 359–362

```
361 Возвращает BoxSphereBounds.Get(TBoxSphereBounds<T, TExtent>(ForceInitToZero))
```

<a id="sym-1218664"></a>

## UE::Math::TBoxSphereBounds::Builder::Append

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 365 · function

```
Builder & UE::Math::TBoxSphereBounds::Builder::Append(const TBoxSphereBounds<T,TExtent> & Other)
```

Границы Ctags · строки 365–376

```
367 Если (IsValid())
369   Записывает в *BoxSphereBounds значение *BoxSphereBounds + Other
371 Иначе
373   Вызывает BoxSphereBounds.Emplace(Other)
375 Возвращает *this
```

<a id="sym-1218665"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 393 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TBoxSphereBounds<float,float> & Bounds)
```

Границы Ctags · строки 393–397

```
395 Операция — Ar << Bounds.Origin << Bounds.BoxExtent << Bounds.SphereRadius
396 Возвращает Ar
```

<a id="sym-1218666"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 406 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TBoxSphereBounds<double,double> & Bounds)
```

Границы Ctags · строки 406–423

```
408 Операция — Ar << Bounds.Origin << Bounds.BoxExtent
409 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
411   Операция — Ar << Bounds.SphereRadius
413 Иначе
415   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
417   Объявляет — float Radius;
418   Операция — Ar << Radius
419   Записывает в Bounds.SphereRadius значение Radius
422 Возвращает Ar
```

<a id="sym-1218667"></a>

## UE::Math::TBoxSphereBounds::TBoxSphereBounds

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 426 · function

```
UE::Math::TBoxSphereBounds::TBoxSphereBounds(const TVector<T> * Points,uint32 NumPoints)
```

AST · строки 426–451

```
428 Объявляет — TBox<T> BoundingBox(ForceInit);
431 Цикл — for (uint32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
433   Обновляет BoundingBox операцией += с Points[PointIndex]
436 Объявляет — TVector<T> LocalExtent;
437 Вызывает BoundingBox.GetCenterAndExtents(Origin, LocalExtent)
438 Записывает в BoxExtent значение TVector<TExtent>(LocalExtent)
441 Объявляет — TExtent SquaredSphereRadius = 0;
443 Цикл — for (uint32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
445   Записывает в SquaredSphereRadius значение FMath::Max<TExtent>(SquaredSphereRadius, (Points[PointIndex] - Origin).SizeSquared())
448 Записывает в SphereRadius значение FMath::Sqrt(SquaredSphereRadius)
450 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1218668"></a>

## UE::Math::TBoxSphereBounds::operator +

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 454 · function

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::operator +(const TBoxSphereBounds<T,TExtent> & Other) const
```

AST · строки 454–470

```
456 Объявляет — TBox<T> BoundingBox(ForceInit);
458 Обновляет BoundingBox операцией += с (this->Origin - this->BoxExtent)
459 Обновляет BoundingBox операцией += с (this->Origin + this->BoxExtent)
460 Обновляет BoundingBox операцией += с (Other.Origin - Other.BoxExtent)
461 Обновляет BoundingBox операцией += с (Other.Origin + Other.BoxExtent)
464 Объявляет — TBoxSphereBounds<T, TExtent> Result(BoundingBox);
466 Записывает в Result.SphereRadius значение FMath::Min<TExtent>(Result.SphereRadius, FMath::Max<TExtent>((Origin - Result.Origin).Size() + SphereRadius, (Other.Origin - Result.Origin).Size() + Other.SphereRadius))
467 Вызывает Result.DiagnosticCheckNaN()
469 Возвращает Result
```

<a id="sym-1218669"></a>

## UE::Math::TBoxSphereBounds::operator ==

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 473 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::operator ==(const TBoxSphereBounds<T,TExtent> & Other) const
```

AST · строки 473–476

```
475 Возвращает Origin == Other.Origin && BoxExtent == Other.BoxExtent && SphereRadius == Other.SphereRadius
```

<a id="sym-1218670"></a>

## UE::Math::TBoxSphereBounds::operator !=

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 479 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TBoxSphereBounds::operator !=(const TBoxSphereBounds<T,TExtent> & Other) const
```

AST · строки 479–482

```
481 Возвращает !(*this == Other)
```

<a id="sym-1218671"></a>

## UE::Math::TBoxSphereBounds::Serialize

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 485 · function

```
bool UE::Math::TBoxSphereBounds::Serialize(FArchive & Ar)
```

AST · строки 485–489

```
487 Операция — Ar << *this
488 Возвращает true
```

<a id="sym-1218672"></a>

## UE::Math::TBoxSphereBounds::ToString

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 492 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TBoxSphereBounds::ToString() const
```

AST · строки 492–495

```
494 Возвращает FString::Printf(TEXT("Origin=%s, BoxExtent=(%s), SphereRadius=(%f)"), *Origin.ToString(), *BoxExtent.ToString(), SphereRadius)
```

<a id="sym-1218673"></a>

## UE::Math::TBoxSphereBounds::TransformBy

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 498 · function

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::TransformBy(const TMatrix<T> & M) const
```

AST · строки 498–541

```
500 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
501   Если (M.ContainsNaN())
503     Вызывает logOrEnsureNanError(TEXT("Input Matrix contains NaN/Inf! %s"), *M.ToString())
507 Объявляет — TBoxSphereBounds<T> Result;
509 Объявляет — const TVectorRegisterType<T> VecOrigin = VectorLoadFloat3(&Origin);
510 Объявляет — const TVectorRegisterType<T> VecExtent = VectorLoadFloat3(&BoxExtent);
512 Объявляет — const TVectorRegisterType<T> m0 = VectorLoadAligned(M.M[0]);
513 Объявляет — const TVectorRegisterType<T> m1 = VectorLoadAligned(M.M[1]);
514 Объявляет — const TVectorRegisterType<T> m2 = VectorLoadAligned(M.M[2]);
515 Объявляет — const TVectorRegisterType<T> m3 = VectorLoadAligned(M.M[3]);
517 Объявляет — TVectorRegisterType<T> NewOrigin = VectorMultiply(VectorReplicate(VecOrigin, 0), m0);
518 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 1), m1, NewOrigin)
519 Записывает в NewOrigin значение VectorMultiplyAdd(VectorReplicate(VecOrigin, 2), m2, NewOrigin)
520 Записывает в NewOrigin значение VectorAdd(NewOrigin, m3)
522 Объявляет — TVectorRegisterType<T> NewExtent = VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 0), m0));
523 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 1), m1)))
524 Записывает в NewExtent значение VectorAdd(NewExtent, VectorAbs(VectorMultiply(VectorReplicate(VecExtent, 2), m2)))
526 Вызывает VectorStoreFloat3(NewExtent, &(Result.BoxExtent.X))
527 Вызывает VectorStoreFloat3(NewOrigin, &(Result.Origin.X))
529 Объявляет — TVectorRegisterType<T> MaxRadius = VectorMultiply(m0, m0);
530 Записывает в MaxRadius значение VectorMultiplyAdd(m1, m1, MaxRadius)
531 Записывает в MaxRadius значение VectorMultiplyAdd(m2, m2, MaxRadius)
532 Записывает в MaxRadius значение VectorMax(VectorMax(MaxRadius, VectorReplicate(MaxRadius, 1)), VectorReplicate(MaxRadius, 2))
533 Записывает в Result.SphereRadius значение FMath::Sqrt(VectorGetComponent(MaxRadius, 0)) * SphereRadius
536 Объявляет — T const BoxExtentMagnitude = FMath::Sqrt(VectorDot3Scalar(NewExtent, NewExtent));
537 Записывает в Result.SphereRadius значение FMath::Min(Result.SphereRadius, BoxExtentMagnitude)
539 Вызывает Result.DiagnosticCheckNaN()
540 Возвращает TBoxSphereBounds<T, TExtent>(Result)
```

<a id="sym-1218674"></a>

## UE::Math::TBoxSphereBounds::TransformBy

Source/Runtime/Core/Public/Math/BoxSphereBounds.h, строка 550 · function

```
TBoxSphereBounds<T,TExtent> UE::Math::TBoxSphereBounds::TransformBy(const TTransform<T> & M) const
```

AST · строки 550–559

```
552 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
553   Вызывает M.DiagnosticCheckNaN_All()
556 Объявляет — const TMatrix<T> Mat = M.ToMatrixWithScale();
557 Объявляет — TBoxSphereBounds<T, TExtent> Result = TransformBy(Mat);
558 Возвращает Result
```

<a id="sym-1218675"></a>

## UE::Math::TCapsuleShape::TCapsuleShape

Source/Runtime/Core/Public/Math/CapsuleShape.h, строка 38 · function

```
UE::Math::TCapsuleShape::TCapsuleShape()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1218676"></a>

## UE::Math::TCapsuleShape::TCapsuleShape

Source/Runtime/Core/Public/Math/CapsuleShape.h, строка 48 · function

```
UE::Math::TCapsuleShape::TCapsuleShape(TVector<T> InCenter,T InRadius,TVector<T> InOrientation,T InLength)
```

AST · строки 48–53

```
49 Инициализирует — : Center(InCenter) , Radius(InRadius) , Orientation(InOrientation) , Length(InLength)
53 Пустое тело функции.
```

<a id="sym-1218677"></a>

## UE::Math::TCapsuleShape::TCapsuleShape

Source/Runtime/Core/Public/Math/CapsuleShape.h, строка 57 · function

```
UE::Math::TCapsuleShape::TCapsuleShape(const TCapsuleShape<FArg> & From)
```

AST · строки 57–60

```
58 Инициализирует — : TCapsuleShape<T>(TVector<T>(From.Center), (T)From.Radius, TVector<T>(From.Orientation), (T)From.Length)
59 Пустое тело функции.
```

<a id="sym-1218678"></a>

## UE::Math::TCapsuleShape::IsInside

Source/Runtime/Core/Public/Math/CapsuleShape.h, строка 62 · function

```
bool UE::Math::TCapsuleShape::IsInside(const TVector<T> & In,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 62–69

```
64 Объявляет — const TVector<T> HalfLengthAxis = 0.5 * Length * Orientation;
65 Объявляет — const TVector<T> SegmentStart = Center - HalfLengthAxis;
66 Объявляет — const TVector<T> SegmentEnd = Center + HalfLengthAxis;
67 Объявляет — const TVector<T> Projection = FMath::ClosestPointOnSegment(In, SegmentStart, SegmentEnd);
68 Возвращает (Projection - In).SizeSquared() <= FMath::Square(Radius + Tolerance)
```

<a id="sym-1218679"></a>

## UE::Math::TClipProjectionMatrix::TClipProjectionMatrix

Source/Runtime/Core/Public/Math/ClipProjectionMatrix.h, строка 29 · prototype

```
UE::Math::TClipProjectionMatrix::TClipProjectionMatrix(const TMatrix<T> & SrcProjMat,const TPlane<T> & Plane)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218682)

Комментарий исходника

```
Constructor

@param	SrcProjMat - source projection matrix to premultiply with the clip matrix
@param	Plane - clipping plane used to build the clip matrix (assumed to be in camera space)
```

<a id="sym-1218680"></a>

## UE::Math::TClipProjectionMatrix::TClipProjectionMatrix

Source/Runtime/Core/Public/Math/ClipProjectionMatrix.h, строка 33 · function

```
UE::Math::TClipProjectionMatrix::TClipProjectionMatrix(const TClipProjectionMatrix<FArg> & From)
```

AST · строки 33–36

```
34 Инициализирует — : TMatrix<T>(From)
35 Пустое тело функции.
```

<a id="sym-1218681"></a>

## UE::Math::TClipProjectionMatrix::sgn

Source/Runtime/Core/Public/Math/ClipProjectionMatrix.h, строка 40 · prototype

```
T UE::Math::TClipProjectionMatrix::sgn(T a)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218683)

Комментарий исходника

```
return sign of a number
```

<a id="sym-1218682"></a>

## UE::Math::TClipProjectionMatrix::TClipProjectionMatrix

Source/Runtime/Core/Public/Math/ClipProjectionMatrix.h, строка 45 · function

```
UE::Math::TClipProjectionMatrix::TClipProjectionMatrix(const TMatrix<T> & SrcProjMat,const TPlane<T> & Plane)
```

AST · строки 45–68

```
45 Инициализирует — : TMatrix<T>(SrcProjMat)
52 Объявляет — TPlane<T> CornerPlane( sgn(Plane.X) / SrcProjMat.M[0][0], sgn(Plane.Y) / SrcProjMat.M[1][1], 1.0f, -(1.0f - SrcProjMat.M[2][2]) / SrcProjMat.M[3][2] );
60 Объявляет — TPlane<T> ProjPlane( Plane * (1.0f / (Plane | CornerPlane)) );
64 Записывает в M[0][2] значение ProjPlane.X
65 Записывает в M[1][2] значение ProjPlane.Y
66 Записывает в M[2][2] значение ProjPlane.Z
67 Записывает в M[3][2] значение -ProjPlane.W
```

<a id="sym-1218683"></a>

## UE::Math::TClipProjectionMatrix::sgn

Source/Runtime/Core/Public/Math/ClipProjectionMatrix.h, строка 71 · function

```
T UE::Math::TClipProjectionMatrix::sgn(T a)
```

AST · строки 71–76

```
73 Если (a > 0.0f)
73   Возвращает (1.0f)
74 Если (a < 0.0f)
74   Возвращает (-1.0f)
75 Возвращает (0.0f)
```

<a id="sym-1218684"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 126 · prototype

```
FLinearColor::FLinearColor()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218685"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 127 · function

```
UE_FORCEINLINE_HINT FLinearColor::FLinearColor(EForceInit)
```

Границы Ctags · строки 127–129

```
129 Пустое тело функции.
```

<a id="sym-1218686"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 130 · function

```
UE_FORCEINLINE_HINT FLinearColor::FLinearColor(float InR,float InG,float InB,float InA=1.0f)
```

Границы Ctags · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1218687"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 137 · prototype

```
UE_FORCEINLINE_HINT FLinearColor::FLinearColor(const FColor & Color)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218782)

Комментарий исходника

```
Converts an FColor which is assumed to be in sRGB space, into linear color space.
@param Color The sRGB color that needs to be converted into linear space.
to get direct conversion use ReinterpretAsLinear
```

<a id="sym-1218688"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 139 · prototype

```
FLinearColor::FLinearColor(const FVector3f & Vector)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197203)

<a id="sym-1218689"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 140 · prototype

```
FLinearColor::FLinearColor(const FVector3d & Vector)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197204)

<a id="sym-1218690"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 142 · prototype

```
FLinearColor::FLinearColor(const FVector4f & Vector)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197205)

<a id="sym-1218691"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 143 · prototype

```
FLinearColor::FLinearColor(const FVector4d & Vector)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197206)

<a id="sym-1218692"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 146 · prototype

```
FLinearColor::FLinearColor(const FFloat16Color & C)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197207)

Комментарий исходника

```
use Float16Color::GetFloats() directly
```

<a id="sym-1218693"></a>

## operator <<

Source/Runtime/Core/Public/Math/Color.h, строка 150 · function

```
FArchive & operator <<(FArchive & Ar,FLinearColor & Color)
```

Границы Ctags · строки 150–153

```
152 Возвращает Ar << Color.R << Color.G << Color.B << Color.A
```

<a id="sym-1218694"></a>

## FLinearColor::Serialize

Source/Runtime/Core/Public/Math/Color.h, строка 155 · function

```
bool FLinearColor::Serialize(FArchive & Ar)
```

AST · строки 155–159

```
157 Операция — Ar << *this
158 Возвращает true
```

<a id="sym-1218695"></a>

## operator <<

Source/Runtime/Core/Public/Math/Color.h, строка 161 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FLinearColor & Color)
```

AST · строки 161–165

```
163 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
164 Операция — Record << SA_VALUE(TEXT("R"), Color.R) << SA_VALUE(TEXT("G"), Color.G) << SA_VALUE(TEXT("B"), Color.B) << SA_VALUE(TEXT("A"), Color.A)
```

<a id="sym-1218696"></a>

## FLinearColor::Serialize

Source/Runtime/Core/Public/Math/Color.h, строка 167 · function

```
bool FLinearColor::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 167–171

```
169 Операция — Slot << *this
170 Возвращает true
```

<a id="sym-1218697"></a>

## FLinearColor::ToRGBE

Source/Runtime/Core/Public/Math/Color.h, строка 174 · prototype

```
FColor FLinearColor::ToRGBE() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197209)

Комментарий исходника

```
Conversions.
```

<a id="sym-1218698"></a>

## FLinearColor::FromSRGBColor

Source/Runtime/Core/Public/Math/Color.h, строка 180 · function

```
UE_FORCEINLINE_HINT FLinearColor FLinearColor::FromSRGBColor(const FColor & Color)
```

Возвращает результат FLinearColor с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает FLinearColor(Color)
```

<a id="sym-1218699"></a>

## FLinearColor::FromPow22Color

Source/Runtime/Core/Public/Math/Color.h, строка 189 · prototype

```
FLinearColor FLinearColor::FromPow22Color(const FColor & Color)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197208)

Комментарий исходника

```
Converts an FColor coming from an observed Pow(1/2.2) output, into a linear color.
@param Color The Pow(1/2.2) color that needs to be converted into linear space.
```

<a id="sym-1218700"></a>

## FLinearColor::Component

Source/Runtime/Core/Public/Math/Color.h, строка 193 · function

```
float & FLinearColor::Component(int32 Index)
```

Границы Ctags с фрагментами · строки 193–198

```
195 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RGBA[Index];
197 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1218701"></a>

## FLinearColor::Component

Source/Runtime/Core/Public/Math/Color.h, строка 200 · function

```
const float & FLinearColor::Component(int32 Index) const
```

Границы Ctags с фрагментами · строки 200–205

```
202 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return RGBA[Index];
204 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1218702"></a>

## FLinearColor::operator +

Source/Runtime/Core/Public/Math/Color.h, строка 207 · function

```
FLinearColor FLinearColor::operator +(const FLinearColor & ColorB) const
```

Возвращает результат FLinearColor с аргументами  this->R + ColorB.R, this->G + ColorB.G, this->B + ColorB.B, this->A + ColorB.A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–215

```
209 Возвращает FLinearColor( this->R + ColorB.R, this->G + ColorB.G, this->B + ColorB.B, this->A + ColorB.A )
```

<a id="sym-1218703"></a>

## FLinearColor::operator +=

Source/Runtime/Core/Public/Math/Color.h, строка 216 · function

```
FLinearColor & FLinearColor::operator +=(const FLinearColor & ColorB)
```

Границы Ctags · строки 216–223

```
218 Обновляет R операцией += с ColorB.R
219 Обновляет G операцией += с ColorB.G
220 Обновляет B операцией += с ColorB.B
221 Обновляет A операцией += с ColorB.A
222 Возвращает *this
```

<a id="sym-1218704"></a>

## FLinearColor::operator -

Source/Runtime/Core/Public/Math/Color.h, строка 225 · function

```
FLinearColor FLinearColor::operator -(const FLinearColor & ColorB) const
```

Возвращает результат FLinearColor с аргументами  this->R - ColorB.R, this->G - ColorB.G, this->B - ColorB.B, this->A - ColorB.A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–233

```
227 Возвращает FLinearColor( this->R - ColorB.R, this->G - ColorB.G, this->B - ColorB.B, this->A - ColorB.A )
```

<a id="sym-1218705"></a>

## FLinearColor::operator -=

Source/Runtime/Core/Public/Math/Color.h, строка 234 · function

```
FLinearColor & FLinearColor::operator -=(const FLinearColor & ColorB)
```

Границы Ctags · строки 234–241

```
236 Обновляет R операцией -= с ColorB.R
237 Обновляет G операцией -= с ColorB.G
238 Обновляет B операцией -= с ColorB.B
239 Обновляет A операцией -= с ColorB.A
240 Возвращает *this
```

<a id="sym-1218706"></a>

## FLinearColor::operator *

Source/Runtime/Core/Public/Math/Color.h, строка 243 · function

```
FLinearColor FLinearColor::operator *(const FLinearColor & ColorB) const
```

Возвращает результат FLinearColor с аргументами  this->R * ColorB.R, this->G * ColorB.G, this->B * ColorB.B, this->A * ColorB.A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–251

```
245 Возвращает FLinearColor( this->R * ColorB.R, this->G * ColorB.G, this->B * ColorB.B, this->A * ColorB.A )
```

<a id="sym-1218707"></a>

## FLinearColor::operator *=

Source/Runtime/Core/Public/Math/Color.h, строка 252 · function

```
FLinearColor & FLinearColor::operator *=(const FLinearColor & ColorB)
```

Границы Ctags · строки 252–259

```
254 Обновляет R операцией *= с ColorB.R
255 Обновляет G операцией *= с ColorB.G
256 Обновляет B операцией *= с ColorB.B
257 Обновляет A операцией *= с ColorB.A
258 Возвращает *this
```

<a id="sym-1218708"></a>

## FLinearColor::operator *

Source/Runtime/Core/Public/Math/Color.h, строка 261 · function

```
FLinearColor FLinearColor::operator *(float Scalar) const
```

Возвращает результат FLinearColor с аргументами  this->R * Scalar, this->G * Scalar, this->B * Scalar, this->A * Scalar . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–269

```
263 Возвращает FLinearColor( this->R * Scalar, this->G * Scalar, this->B * Scalar, this->A * Scalar )
```

<a id="sym-1218709"></a>

## FLinearColor::operator *=

Source/Runtime/Core/Public/Math/Color.h, строка 271 · function

```
FLinearColor & FLinearColor::operator *=(float Scalar)
```

Границы Ctags · строки 271–278

```
273 Обновляет R операцией *= с Scalar
274 Обновляет G операцией *= с Scalar
275 Обновляет B операцией *= с Scalar
276 Обновляет A операцией *= с Scalar
277 Возвращает *this
```

<a id="sym-1218710"></a>

## FLinearColor::operator /

Source/Runtime/Core/Public/Math/Color.h, строка 280 · function

```
FLinearColor FLinearColor::operator /(const FLinearColor & ColorB) const
```

Возвращает результат FLinearColor с аргументами  this->R / ColorB.R, this->G / ColorB.G, this->B / ColorB.B, this->A / ColorB.A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–288

```
282 Возвращает FLinearColor( this->R / ColorB.R, this->G / ColorB.G, this->B / ColorB.B, this->A / ColorB.A )
```

<a id="sym-1218711"></a>

## FLinearColor::operator /=

Source/Runtime/Core/Public/Math/Color.h, строка 289 · function

```
FLinearColor & FLinearColor::operator /=(const FLinearColor & ColorB)
```

Границы Ctags · строки 289–296

```
291 Обновляет R операцией /= с ColorB.R
292 Обновляет G операцией /= с ColorB.G
293 Обновляет B операцией /= с ColorB.B
294 Обновляет A операцией /= с ColorB.A
295 Возвращает *this
```

<a id="sym-1218712"></a>

## FLinearColor::operator /

Source/Runtime/Core/Public/Math/Color.h, строка 298 · function

```
FLinearColor FLinearColor::operator /(float Scalar) const
```

AST · строки 298–307

```
300 Объявляет — const float InvScalar = 1.0f / Scalar;
301 Возвращает FLinearColor( this->R * InvScalar, this->G * InvScalar, this->B * InvScalar, this->A * InvScalar )
```

<a id="sym-1218713"></a>

## FLinearColor::operator /=

Source/Runtime/Core/Public/Math/Color.h, строка 308 · function

```
FLinearColor & FLinearColor::operator /=(float Scalar)
```

Границы Ctags · строки 308–316

```
310 Объявляет — const float InvScalar = 1.0f / Scalar;
311 Обновляет R операцией *= с InvScalar
312 Обновляет G операцией *= с InvScalar
313 Обновляет B операцией *= с InvScalar
314 Обновляет A операцией *= с InvScalar
315 Возвращает *this
```

<a id="sym-1218714"></a>

## FLinearColor::GetClamped

Source/Runtime/Core/Public/Math/Color.h, строка 319 · function

```
FLinearColor FLinearColor::GetClamped(float InMin=0.0f,float InMax=1.0f) const
```

AST · строки 319–329

```
321 Объявляет — FLinearColor Ret;
323 Записывает в Ret.R значение FMath::Clamp(R, InMin, InMax)
324 Записывает в Ret.G значение FMath::Clamp(G, InMin, InMax)
325 Записывает в Ret.B значение FMath::Clamp(B, InMin, InMax)
326 Записывает в Ret.A значение FMath::Clamp(A, InMin, InMax)
328 Возвращает Ret
```

<a id="sym-1218715"></a>

## FLinearColor::operator ==

Source/Runtime/Core/Public/Math/Color.h, строка 332 · function

```
UE_FORCEINLINE_HINT bool FLinearColor::operator ==(const FLinearColor & ColorB) const
```

AST · строки 332–335

```
334 Возвращает this->R == ColorB.R && this->G == ColorB.G && this->B == ColorB.B && this->A == ColorB.A
```

<a id="sym-1218716"></a>

## FLinearColor::operator !=

Source/Runtime/Core/Public/Math/Color.h, строка 336 · function

```
UE_FORCEINLINE_HINT bool FLinearColor::operator !=(const FLinearColor & Other) const
```

AST · строки 336–339

```
338 Возвращает this->R != Other.R || this->G != Other.G || this->B != Other.B || this->A != Other.A
```

<a id="sym-1218717"></a>

## FLinearColor::Equals

Source/Runtime/Core/Public/Math/Color.h, строка 342 · function

```
UE_FORCEINLINE_HINT bool FLinearColor::Equals(const FLinearColor & ColorB,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 342–345

```
344 Возвращает FMath::Abs(this->R - ColorB.R) < Tolerance && FMath::Abs(this->G - ColorB.G) < Tolerance && FMath::Abs(this->B - ColorB.B) < Tolerance && FMath::Abs(this->A - ColorB.A) < Tolerance
```

<a id="sym-1218718"></a>

## FLinearColor::CopyWithNewOpacity

Source/Runtime/Core/Public/Math/Color.h, строка 347 · function

```
FLinearColor FLinearColor::CopyWithNewOpacity(float NewOpacity) const
```

AST · строки 347–352

```
349 Объявляет — FLinearColor NewCopy = *this;
350 Записывает в NewCopy.A значение NewOpacity
351 Возвращает NewCopy
```

<a id="sym-1218719"></a>

## FLinearColor::MakeFromHSV8

Source/Runtime/Core/Public/Math/Color.h, строка 357 · prototype

```
FLinearColor FLinearColor::MakeFromHSV8(uint8 H,uint8 S,uint8 V)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197218)

Комментарий исходника

```
Converts byte hue-saturation-brightness to floating point red-green-blue.
```

<a id="sym-1218720"></a>

## FLinearColor::MakeRandomColor

Source/Runtime/Core/Public/Math/Color.h, строка 362 · prototype

```
FLinearColor FLinearColor::MakeRandomColor()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197222)

Комментарий исходника

```
Makes a random but quite nice color.
```

<a id="sym-1218721"></a>

## FLinearColor::MakeFromColorTemperature

Source/Runtime/Core/Public/Math/Color.h, строка 367 · prototype

```
FLinearColor FLinearColor::MakeFromColorTemperature(float Temp)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197224)

Комментарий исходника

```
Converts temperature in Kelvins of a black body radiator to RGB chromaticity.
```

<a id="sym-1218722"></a>

## FLinearColor::MakeRandomSeededColor

Source/Runtime/Core/Public/Math/Color.h, строка 372 · prototype

```
FLinearColor FLinearColor::MakeRandomSeededColor(int32 Seed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197225)

Комментарий исходника

```
Makes a random color based on a seed.
```

<a id="sym-1218723"></a>

## FLinearColor::Dist

Source/Runtime/Core/Public/Math/Color.h, строка 377 · function

```
float FLinearColor::Dist(const FLinearColor & V1,const FLinearColor & V2)
```

AST · строки 377–380

```
379 Возвращает FMath::Sqrt( FMath::Square(V2.R-V1.R) + FMath::Square(V2.G-V1.G) + FMath::Square(V2.B-V1.B) + FMath::Square(V2.A-V1.A) )
```

<a id="sym-1218724"></a>

## FLinearColor::EvaluateBezier

Source/Runtime/Core/Public/Math/Color.h, строка 390 · prototype

```
float FLinearColor::EvaluateBezier(const FLinearColor * ControlPoints,int32 NumPoints,TArray<FLinearColor> & OutPoints)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197386)

Комментарий исходника

```
Generates a list of sample points on a Bezier curve defined by 2 points.

@param	ControlPoints	Array of 4 Linear Colors (vert1, controlpoint1, controlpoint2, vert2).
@param	NumPoints		Number of samples.
@param	OutPoints		Receives the output samples.
@return					Path length.
```

<a id="sym-1218725"></a>

## FLinearColor::LinearRGBToHSV

Source/Runtime/Core/Public/Math/Color.h, строка 393 · prototype

```
FLinearColor FLinearColor::LinearRGBToHSV() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197219)

Комментарий исходника

```
Converts a linear space RGB color to an HSV color
```

<a id="sym-1218726"></a>

## FLinearColor::HSVToLinearRGB

Source/Runtime/Core/Public/Math/Color.h, строка 396 · prototype

```
FLinearColor FLinearColor::HSVToLinearRGB() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197220)

Комментарий исходника

```
Converts an HSV color to a linear space RGB color
```

<a id="sym-1218727"></a>

## FLinearColor::LerpUsingHSV

Source/Runtime/Core/Public/Math/Color.h, строка 408 · prototype

```
FLinearColor FLinearColor::LerpUsingHSV(const FLinearColor & From,const FLinearColor & To,const float Progress)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197221)

Комментарий исходника

```
Linearly interpolates between two colors by the specified progress amount.  The interpolation is performed in HSV color space
taking the shortest path to the new color's hue.  This can give better results than FMath::Lerp(), but is much more expensive.
The incoming colors are in RGB space, and the output color will be RGB.  The alpha value will also be interpolated.

@param	From		The color and alpha to interpolate from as linear RGBA
@param	To			The color and alpha to interpolate to as linear RGBA
@param	Progress	Scalar interpolation amount (usually between 0.0 and 1.0 inclusive)
@return	The interpolated color in linear RGB space along with the interpolated alpha value
```

<a id="sym-1218728"></a>

## FLinearColor::QuantizeRound

Source/Runtime/Core/Public/Math/Color.h, строка 414 · prototype

```
FColor FLinearColor::QuantizeRound() const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218783)

Комментарий исходника

```
Quantizes the linear color with rounding and returns the result as a FColor.  This bypasses the SRGB conversion. 
QuantizeRound can be dequantized back to linear with FColor::ReinterpretAsLinear (just /255.f)
this matches the GPU UNORM<->float conversion spec and should be preferred
```

<a id="sym-1218729"></a>

## FLinearColor::QuantizeFloor

Source/Runtime/Core/Public/Math/Color.h, строка 421 · prototype

```
FColor FLinearColor::QuantizeFloor() const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218784)

Комментарий исходника

```
Quantizes the linear color and returns the result as a FColor.  This bypasses the SRGB conversion.
Uses floor quantization, which does not match the GPU standard conversion.
Restoration to float should be done with a +0.5 bias to restore to centered buckets.
Do NOT use this for graphics or textures or images, use QuantizeRound instead.
```

<a id="sym-1218730"></a>

## FLinearColor::ToFColorSRGB

Source/Runtime/Core/Public/Math/Color.h, строка 427 · prototype

```
FColor FLinearColor::ToFColorSRGB() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197212)

Комментарий исходника

```
Quantizes the linear color and returns the result as a FColor with optional sRGB conversion. 
Clamps in [0,1] range before conversion.
ToFColor(false) is QuantizeRound
```

<a id="sym-1218731"></a>

## FLinearColor::ToFColor

Source/Runtime/Core/Public/Math/Color.h, строка 429 · prototype

```
FColor FLinearColor::ToFColor(const bool bSRGB) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218785)

<a id="sym-1218732"></a>

## FLinearColor::Desaturate

Source/Runtime/Core/Public/Math/Color.h, строка 437 · prototype

```
FLinearColor FLinearColor::Desaturate(float Desaturation) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197214)

Комментарий исходника

```
Returns a desaturated color, with 0 meaning no desaturation and 1 == full desaturation

@param	Desaturation	Desaturation factor in range [0..1]
@return	Desaturated color
```

<a id="sym-1218733"></a>

## FLinearColor::GetLuminance

Source/Runtime/Core/Public/Math/Color.h, строка 440 · prototype

```
float FLinearColor::GetLuminance() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197215)

Комментарий исходника

```
Computes the perceptually weighted luminance value of a color.
```

<a id="sym-1218734"></a>

## FLinearColor::GetMax

Source/Runtime/Core/Public/Math/Color.h, строка 447 · function

```
UE_FORCEINLINE_HINT float FLinearColor::GetMax() const
```

AST · строки 447–450

```
449 Возвращает FMath::Max( FMath::Max( FMath::Max( R, G ), B ), A )
```

<a id="sym-1218735"></a>

## FLinearColor::IsAlmostBlack

Source/Runtime/Core/Public/Math/Color.h, строка 453 · function

```
bool FLinearColor::IsAlmostBlack() const
```

AST · строки 453–456

```
455 Возвращает FMath::Square(R) < UE_DELTA && FMath::Square(G) < UE_DELTA && FMath::Square(B) < UE_DELTA
```

<a id="sym-1218736"></a>

## FLinearColor::GetMin

Source/Runtime/Core/Public/Math/Color.h, строка 463 · function

```
UE_FORCEINLINE_HINT float FLinearColor::GetMin() const
```

AST · строки 463–466

```
465 Возвращает FMath::Min( FMath::Min( FMath::Min( R, G ), B ), A )
```

<a id="sym-1218737"></a>

## FLinearColor::ToString

Source/Runtime/Core/Public/Math/Color.h, строка 468 · prototype

```
FString FLinearColor::ToString() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197226)

<a id="sym-1218738"></a>

## FLinearColor::InitFromString

Source/Runtime/Core/Public/Math/Color.h, строка 477 · prototype

```
bool FLinearColor::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197227)

Комментарий исходника

```
Initialize this Color based on an FString. The String is expected to contain R=, G=, B=, A=.
The FLinearColor will be bogus when InitFromString returns false.

@param InSourceString FString containing the color values.
@return true if the R,G,B values were read successfully; false otherwise.
```

<a id="sym-1218739"></a>

## FLinearColor::Clamp01NansTo0

Source/Runtime/Core/Public/Math/Color.h, строка 486 · function

```
float FLinearColor::Clamp01NansTo0(float InValue)
```

AST · строки 486–492

```
490 Объявляет — const float ClampedLo = (InValue > 0.0f) ? InValue : 0.0f;
491 Возвращает (ClampedLo < 1.0f) ? ClampedLo : 1.0f
```

<a id="sym-1218740"></a>

## FLinearColor::IntToDistinctColor

Source/Runtime/Core/Public/Math/Color.h, строка 502 · function

```
FLinearColor FLinearColor::IntToDistinctColor(const int32 Seed,const float Saturation=1.f,const float Value=1.f,const float HueRotation=180.f)
```

AST · строки 502–510

```
508 Объявляет — constexpr float GoldenRatio = 1.618033988749895f;
509 Возвращает FLinearColor(static_cast<float>(Seed) * GoldenRatio * HueRotation, Saturation, Value).HSVToLinearRGB()
```

<a id="sym-1218741"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/Color.h, строка 522 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FLinearColor & LinearColor)
```

AST · строки 522–526

```
525 Возвращает FCrc::MemCrc_DEPRECATED(&LinearColor, sizeof(FLinearColor))
```

<a id="sym-1218742"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Color.h, строка 528 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FLinearColor)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1218743"></a>

## operator *

Source/Runtime/Core/Public/Math/Color.h, строка 530 · function

```
UE_FORCEINLINE_HINT FLinearColor operator *(float Scalar,const FLinearColor & Color)
```

AST с фрагментами · строки 530–533

```
532 Возвращает Color.operator*( Scalar )
```

<a id="sym-1218744"></a>

## FColor::DWColor

Source/Runtime/Core/Public/Math/Color.h, строка 552 · function

```
uint32 & FColor::DWColor(void)
```

Границы Ctags · строки 552–552

```
552 Возвращает Bits
```

<a id="sym-1218745"></a>

## FColor::DWColor

Source/Runtime/Core/Public/Math/Color.h, строка 553 · function

```
const uint32 & FColor::DWColor(void) const
```

Границы Ctags · строки 553–553

```
553 Возвращает Bits
```

<a id="sym-1218746"></a>

## FColor::FColor

Source/Runtime/Core/Public/Math/Color.h, строка 556 · prototype

```
FColor::FColor()
```

Явное объявление · строки 556–556

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218747"></a>

## FColor::FColor

Source/Runtime/Core/Public/Math/Color.h, строка 557 · function

```
UE_FORCEINLINE_HINT FColor::FColor(EForceInit)
```

AST · строки 557–561

```
560 Записывает в R значение G = B = A = 0
```

<a id="sym-1218748"></a>

## FColor::FColor

Source/Runtime/Core/Public/Math/Color.h, строка 562 · function

```
FColor::FColor(uint8 InR,uint8 InG,uint8 InB,uint8 InA=255)
```

AST · строки 562–569

```
567 Инициализирует — : A(InA), R(InR), G(InG), B(InB)
569 Пустое тело функции.
```

<a id="sym-1218749"></a>

## FColor::FColor

Source/Runtime/Core/Public/Math/Color.h, строка 571 · function

```
UE_FORCEINLINE_HINT FColor::FColor(uint32 InColor)
```

AST · строки 571–574

```
573 Записывает в DWColor() значение InColor
```

<a id="sym-1218750"></a>

## operator <<

Source/Runtime/Core/Public/Math/Color.h, строка 577 · function

```
FArchive & operator <<(FArchive & Ar,FColor & Color)
```

Границы Ctags · строки 577–580

```
579 Возвращает Ar << Color.DWColor()
```

<a id="sym-1218751"></a>

## FColor::Serialize

Source/Runtime/Core/Public/Math/Color.h, строка 582 · function

```
bool FColor::Serialize(FArchive & Ar)
```

AST · строки 582–586

```
584 Операция — Ar << *this
585 Возвращает true
```

<a id="sym-1218752"></a>

## operator <<

Source/Runtime/Core/Public/Math/Color.h, строка 589 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FColor & Color)
```

AST · строки 589–592

```
591 Возвращает Slot << Color.DWColor()
```

<a id="sym-1218753"></a>

## FColor::Serialize

Source/Runtime/Core/Public/Math/Color.h, строка 594 · function

```
bool FColor::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 594–598

```
596 Операция — Slot << *this
597 Возвращает true
```

<a id="sym-1218754"></a>

## FColor::operator ==

Source/Runtime/Core/Public/Math/Color.h, строка 601 · function

```
UE_FORCEINLINE_HINT bool FColor::operator ==(const FColor & C) const
```

AST · строки 601–604

```
603 Возвращает DWColor() == C.DWColor()
```

<a id="sym-1218755"></a>

## FColor::operator !=

Source/Runtime/Core/Public/Math/Color.h, строка 606 · function

```
UE_FORCEINLINE_HINT bool FColor::operator !=(const FColor & C) const
```

AST · строки 606–609

```
608 Возвращает DWColor() != C.DWColor()
```

<a id="sym-1218756"></a>

## FColor::operator +=

Source/Runtime/Core/Public/Math/Color.h, строка 611 · function

```
void FColor::operator +=(const FColor & C)
```

AST · строки 611–617

```
613 Записывает в R значение (uint8) FMath::Min((int32) R + (int32) C.R,255)
614 Записывает в G значение (uint8) FMath::Min((int32) G + (int32) C.G,255)
615 Записывает в B значение (uint8) FMath::Min((int32) B + (int32) C.B,255)
616 Записывает в A значение (uint8) FMath::Min((int32) A + (int32) C.A,255)
```

<a id="sym-1218757"></a>

## FColor::FromRGBE

Source/Runtime/Core/Public/Math/Color.h, строка 619 · prototype

```
FLinearColor FColor::FromRGBE() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197217)

<a id="sym-1218758"></a>

## FColor::FromHex

Source/Runtime/Core/Public/Math/Color.h, строка 630 · prototype

```
FColor FColor::FromHex(const FString & HexString)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197216)

Комментарий исходника

```
Creates a color value from the given hexadecimal string.

Supported formats are: RGB, RRGGBB, RRGGBBAA, #RGB, #RRGGBB, #RRGGBBAA

@param HexString - The hexadecimal string.
@return The corresponding color value.
@see ToHex
```

<a id="sym-1218759"></a>

## FColor::MakeRandomColor

Source/Runtime/Core/Public/Math/Color.h, строка 635 · prototype

```
FColor FColor::MakeRandomColor()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197223)

Комментарий исходника

```
Makes a random but quite nice color.
```

<a id="sym-1218760"></a>

## FColor::MakeRedToGreenColorFromScalar

Source/Runtime/Core/Public/Math/Color.h, строка 640 · prototype

```
FColor FColor::MakeRedToGreenColorFromScalar(float Scalar)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197230)

Комментарий исходника

```
Makes a color red->green with the passed in scalar (e.g. 0 is red, 1 is green)
```

<a id="sym-1218761"></a>

## FColor::MakeFromColorTemperature

Source/Runtime/Core/Public/Math/Color.h, строка 645 · prototype

```
FColor FColor::MakeFromColorTemperature(float Temp)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197229)

Комментарий исходника

```
Converts temperature in Kelvins of a black body radiator to RGB chromaticity.
```

<a id="sym-1218762"></a>

## FColor::MakeRandomSeededColor

Source/Runtime/Core/Public/Math/Color.h, строка 650 · prototype

```
FColor FColor::MakeRandomSeededColor(int32 Seed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197228)

Комментарий исходника

```
Makes a random color based on a seed.
```

<a id="sym-1218763"></a>

## FColor::QuantizeUNormFloatTo8

Source/Runtime/Core/Public/Math/Color.h, строка 657 · function

```
uint8 FColor::QuantizeUNormFloatTo8(float UnitFloat)
```

AST · строки 657–660

```
659 Возвращает (uint8)( 0.5f + FLinearColor::Clamp01NansTo0(UnitFloat) * 255.f )
```

<a id="sym-1218764"></a>

## FColor::QuantizeUNormFloatTo16

Source/Runtime/Core/Public/Math/Color.h, строка 662 · function

```
uint16 FColor::QuantizeUNormFloatTo16(float UnitFloat)
```

AST · строки 662–665

```
664 Возвращает (uint16)( 0.5f + FLinearColor::Clamp01NansTo0(UnitFloat) * 65535.f )
```

<a id="sym-1218765"></a>

## FColor::DequantizeUNorm8ToFloat

Source/Runtime/Core/Public/Math/Color.h, строка 667 · function

```
float FColor::DequantizeUNorm8ToFloat(int Value8)
```

AST · строки 667–672

```
669 Вызывает check( Value8 >= 0 && Value8 <= 255 )
671 Возвращает (float)Value8 * (1.f/255.f)
```

<a id="sym-1218766"></a>

## FColor::DequantizeUNorm16ToFloat

Source/Runtime/Core/Public/Math/Color.h, строка 674 · function

```
float FColor::DequantizeUNorm16ToFloat(int Value16)
```

AST · строки 674–679

```
676 Вызывает check( Value16 >= 0 && Value16 <= 65535 )
678 Возвращает (float)Value16 * (1.f/65535.f)
```

<a id="sym-1218767"></a>

## FColor::Requantize10to8

Source/Runtime/Core/Public/Math/Color.h, строка 681 · function

```
uint8 FColor::Requantize10to8(int Value10)
```

AST · строки 681–693

```
683 Вызывает check( Value10 >= 0 && Value10 <= 1023 )
690 Объявляет — int Temp = Value10*255 + (1<<9);
691 Объявляет — int Value8 = (Temp + (Temp >> 10)) >> 10;
692 Возвращает (uint8)Value8
```

<a id="sym-1218768"></a>

## FColor::Requantize16to8

Source/Runtime/Core/Public/Math/Color.h, строка 695 · function

```
uint8 FColor::Requantize16to8(int Value16)
```

AST · строки 695–706

```
697 Вызывает check( Value16 >= 0 && Value16 <= 65535 )
704 Объявляет — int Value8 = (Value16*255 + 32895)>>16;
705 Возвращает (uint8)Value8
```

<a id="sym-1218769"></a>

## FColor::MakeRequantizeFrom1010102

Source/Runtime/Core/Public/Math/Color.h, строка 711 · function

```
FColor FColor::MakeRequantizeFrom1010102(int R,int G,int B,int A)
```

AST · строки 711–723

```
713 Вызывает check( A >= 0 && A <= 3 )
716 Объявляет — const uint8 Requantize2to8[4] = { 0, 0x55, 0xAA, 0xFF };
717 Возвращает FColor( Requantize10to8(R), Requantize10to8(G), Requantize10to8(B), Requantize2to8[A] )
```

<a id="sym-1218770"></a>

## FColor::WithAlpha

Source/Runtime/Core/Public/Math/Color.h, строка 729 · function

```
FColor FColor::WithAlpha(uint8 Alpha) const
```

Возвращает результат FColor с аргументами  R, G, B, Alpha . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает FColor( R, G, B, Alpha )
```

<a id="sym-1218771"></a>

## FColor::ReinterpretAsLinear

Source/Runtime/Core/Public/Math/Color.h, строка 740 · function

```
FLinearColor FColor::ReinterpretAsLinear() const
```

AST · строки 740–744

```
742 Объявляет — constexpr float inv255 = 1.f / 255.f;
743 Возвращает FLinearColor(R * inv255, G * inv255, B * inv255, A * inv255)
```

<a id="sym-1218772"></a>

## FColor::ToHex

Source/Runtime/Core/Public/Math/Color.h, строка 754 · prototype

```
FString FColor::ToHex() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197231)

Комментарий исходника

```
Converts this color value to a hexadecimal string.

The format of the string is RRGGBBAA.

@return Hexadecimal string.
@see FromHex, ToString
```

<a id="sym-1218773"></a>

## FColor::ToString

Source/Runtime/Core/Public/Math/Color.h, строка 762 · prototype

```
FString FColor::ToString() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197232)

Комментарий исходника

```
Converts this color value to a string.

@return The string representation.
@see ToHex
```

<a id="sym-1218774"></a>

## FColor::InitFromString

Source/Runtime/Core/Public/Math/Color.h, строка 771 · prototype

```
bool FColor::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197233)

Комментарий исходника

```
Initialize this Color based on an FString. The String is expected to contain R=, G=, B=, A=.
The FColor will be bogus when InitFromString returns false.

@param	InSourceString	FString containing the color values.
@return true if the R,G,B values were read successfully; false otherwise.
```

<a id="sym-1218775"></a>

## FColor::ToPackedARGB

Source/Runtime/Core/Public/Math/Color.h, строка 776 · function

```
UE_FORCEINLINE_HINT uint32 FColor::ToPackedARGB() const
```

AST · строки 776–779

```
778 Возвращает ( A << 24 ) | ( R << 16 ) | ( G << 8 ) | ( B << 0 )
```

<a id="sym-1218776"></a>

## FColor::ToPackedABGR

Source/Runtime/Core/Public/Math/Color.h, строка 784 · function

```
UE_FORCEINLINE_HINT uint32 FColor::ToPackedABGR() const
```

AST · строки 784–787

```
786 Возвращает ( A << 24 ) | ( B << 16 ) | ( G << 8 ) | ( R << 0 )
```

<a id="sym-1218777"></a>

## FColor::ToPackedRGBA

Source/Runtime/Core/Public/Math/Color.h, строка 792 · function

```
UE_FORCEINLINE_HINT uint32 FColor::ToPackedRGBA() const
```

AST · строки 792–795

```
794 Возвращает ( R << 24 ) | ( G << 16 ) | ( B << 8 ) | ( A << 0 )
```

<a id="sym-1218778"></a>

## FColor::ToPackedBGRA

Source/Runtime/Core/Public/Math/Color.h, строка 800 · function

```
UE_FORCEINLINE_HINT uint32 FColor::ToPackedBGRA() const
```

AST · строки 800–803

```
802 Возвращает ( B << 24 ) | ( G << 16 ) | ( R << 8 ) | ( A << 0 )
```

<a id="sym-1218779"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/Color.h, строка 821 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FColor & Color)
```

Возвращает результат Color.DWColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 821–824

```
823 Возвращает Color.DWColor()
```

<a id="sym-1218780"></a>

## FColor::FColor

Source/Runtime/Core/Public/Math/Color.h, строка 834 · prototype

```
FColor::FColor(const FLinearColor & LinearColor)
```

Комментарий исходника

```
Please use .ToFColor(true) on FLinearColor if you wish to convert from FLinearColor to FColor,
with proper sRGB conversion applied.

Note: Do not implement or make public.  We don't want people needlessly and implicitly converting between
FLinearColor and FColor.  It's not a free conversion.
```

<a id="sym-1218781"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Color.h, строка 836 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FColor)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1218782"></a>

## FLinearColor::FLinearColor

Source/Runtime/Core/Public/Math/Color.h, строка 838 · function

```
UE_FORCEINLINE_HINT FLinearColor::FLinearColor(const FColor & Color)
```

Границы Ctags · строки 838–844

```
843 Пустое тело функции.
```

<a id="sym-1218783"></a>

## FLinearColor::QuantizeRound

Source/Runtime/Core/Public/Math/Color.h, строка 846 · function

```
FColor FLinearColor::QuantizeRound() const
```

AST · строки 846–855

```
849 Возвращает FColor( (uint8)(0.5f + Clamp01NansTo0(R) * 255.f), (uint8)(0.5f + Clamp01NansTo0(G) * 255.f), (uint8)(0.5f + Clamp01NansTo0(B) * 255.f), (uint8)(0.5f + Clamp01NansTo0(A) * 255.f) )
```

<a id="sym-1218784"></a>

## FLinearColor::QuantizeFloor

Source/Runtime/Core/Public/Math/Color.h, строка 857 · function

```
FColor FLinearColor::QuantizeFloor() const
```

AST · строки 857–865

```
859 Возвращает FColor( (uint8)(Clamp01NansTo0(R) * 255.f), (uint8)(Clamp01NansTo0(G) * 255.f), (uint8)(Clamp01NansTo0(B) * 255.f), (uint8)(Clamp01NansTo0(A) * 255.f) )
```

<a id="sym-1218785"></a>

## FLinearColor::ToFColor

Source/Runtime/Core/Public/Math/Color.h, строка 867 · function

```
FColor FLinearColor::ToFColor(const bool bSRGB) const
```

AST · строки 867–877

```
869 Если ( bSRGB )
871   Возвращает ToFColorSRGB()
873 Иначе
875   Возвращает QuantizeRound()
```

<a id="sym-1218786"></a>

## ComputeAndFixedColorAndIntensity

Source/Runtime/Core/Public/Math/Color.h, строка 881 · prototype

```
void ComputeAndFixedColorAndIntensity(const FLinearColor & InLinearColor,FColor & OutColor,float & OutIntensity)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197234)

Комментарий исходника

```
Computes a brightness and a fixed point color from a floating point color.
```

<a id="sym-1218787"></a>

## ConvertFLinearColorsToFColorSRGB

Source/Runtime/Core/Public/Math/Color.h, строка 884 · prototype

```
void ConvertFLinearColorsToFColorSRGB(const FLinearColor * InLinearColors,FColor * OutColorsSRGB,int64 InCount)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197213)

Комментарий исходника

```
Convert multiple FLinearColors to sRGB FColor; array version of FLinearColor::ToFColorSRGB.
```

<a id="sym-1218788"></a>

## FColorList::CreateColorMap

Source/Runtime/Core/Public/Math/ColorList.h, строка 123 · prototype

```
void FColorList::CreateColorMap()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197242)

Комментарий исходника

```
Initializes list of common colors.
```

<a id="sym-1218789"></a>

## FColorList::GetFColorByName

Source/Runtime/Core/Public/Math/ColorList.h, строка 126 · prototype

```
const FColor & FColorList::GetFColorByName(const TCHAR * ColorName) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197236)

Комментарий исходника

```
Returns a color based on ColorName. If not found, returns White.
```

<a id="sym-1218790"></a>

## FColorList::GetFLinearColorByName

Source/Runtime/Core/Public/Math/ColorList.h, строка 129 · prototype

```
const FLinearColor FColorList::GetFLinearColorByName(const TCHAR * ColorName) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197238)

Комментарий исходника

```
Returns a linear color based on ColorName. If not found, returns White.
```

<a id="sym-1218791"></a>

## FColorList::IsValidColorName

Source/Runtime/Core/Public/Math/ColorList.h, строка 132 · prototype

```
bool FColorList::IsValidColorName(const TCHAR * ColorName) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197239)

Комментарий исходника

```
Returns true if color is valid common colors. If not found returns false.
```

<a id="sym-1218792"></a>

## FColorList::GetColorIndex

Source/Runtime/Core/Public/Math/ColorList.h, строка 135 · prototype

```
int32 FColorList::GetColorIndex(const TCHAR * ColorName) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197240)

Комментарий исходника

```
Returns index of color based on ColorName. If not found returns 0.
```

<a id="sym-1218793"></a>

## FColorList::GetFColorByIndex

Source/Runtime/Core/Public/Math/ColorList.h, строка 138 · prototype

```
const FColor & FColorList::GetFColorByIndex(int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197237)

Комментарий исходника

```
Returns a color based on index. If index is invalid, returns White.
```

<a id="sym-1218794"></a>

## FColorList::GetColorNameByIndex

Source/Runtime/Core/Public/Math/ColorList.h, строка 141 · prototype

```
const FString & FColorList::GetColorNameByIndex(int32 ColorIndex) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197241)

Комментарий исходника

```
Returns color's name based on index. If index is invalid, returns BadIndex.
```

<a id="sym-1218795"></a>

## FColorList::GetColorsNum

Source/Runtime/Core/Public/Math/ColorList.h, строка 144 · function

```
int32 FColorList::GetColorsNum() const
```

Возвращает результат ColorsMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает ColorsMap.Num()
```

<a id="sym-1218796"></a>

## FColorList::LogColors

Source/Runtime/Core/Public/Math/ColorList.h, строка 150 · prototype

```
void FColorList::LogColors()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197244)

Комментарий исходника

```
Prints to log all colors information.
```

<a id="sym-1218797"></a>

## FColorList::InitializeColor

Source/Runtime/Core/Public/Math/ColorList.h, строка 153 · prototype

```
void FColorList::InitializeColor(const TCHAR * ColorName,const FColor * ColorPtr,int32 & CurrentIndex)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197243)

<a id="sym-1218798"></a>

## ConvexHull2D::ComputeConvexHull

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 24 · function

```
void ConvexHull2D::ComputeConvexHull(const TArray<VectorType,Allocator> & Points,TArray<int32,Allocator> & OutIndices)
```

AST · строки 24–90

```
27 Объявляет — int32 PointsNum = Points.Num();
28 Если (PointsNum <= 3)
30   Цикл — for (int32 Index = 0; Index < PointsNum; ++Index)
32     Вызывает OutIndices.Add(Index)
35   Завершает вызов без значения
39 Объявляет — TArray<uint32, Allocator> SortedIndices;
40 Вызывает SortedIndices.SetNumUninitialized(PointsNum)
41 Цикл — for (int32 Index = 0; Index < PointsNum; ++Index)
43   Записывает в SortedIndices[Index] значение Index
47 Вызывает Algo::Sort( SortedIndices, [P = Points.GetData()](uint32 a, uint32 b) { // Sort in Y if X are equal return P[a].X == P[b].X ? P[a].Y < P[b].Y : P[a].X < P[b].X; } )
56 Объявляет — auto IsClockwise = [](const VectorType& O, const VectorType& A, const VectorType& B) { return ((A.X - O.X) * (B.Y - O.Y) - (A.Y - O.Y) * (B.X - O.X)) <= 0; };
62 Объявляет — int32 HullIndex = 0;
63 Вызывает OutIndices.SetNum(PointsNum*2)
66 Цикл — for (int32 Index = 0; Index < PointsNum; ++Index)
68   Объявляет — const VectorType& B = Points[SortedIndices[Index]];
69   Цикл с условием — while (HullIndex >= 2 && IsClockwise(Points[OutIndices[HullIndex - 2]], Points[OutIndices[HullIndex - 1]], B))
71     Операция — --HullIndex
74   Записывает в OutIndices[HullIndex++] значение SortedIndices[Index]
78 Цикл — for (int32 Index = PointsNum - 1, StartIndex = HullIndex + 1; Index > 0; --Index)
80   Объявляет — const VectorType& B = Points[SortedIndices[Index - 1]];
81   Цикл с условием — while (HullIndex >= StartIndex && IsClockwise(Points[OutIndices[HullIndex - 2]], Points[OutIndices[HullIndex - 1]], B))
83     Операция — --HullIndex
86   Записывает в OutIndices[HullIndex++] значение SortedIndices[Index - 1]
89 Вызывает OutIndices.SetNum(HullIndex - 1, EAllowShrinking::No)
```

<a id="sym-1218799"></a>

## ConvexHull2D::ComputeConvexHull::__anonf1b5deeb0102

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 50 · function

```
ConvexHull2D::ComputeConvexHull::__anonf1b5deeb0102(uint32 a, uint32 b)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [P = Points.GetData()]
52 Возвращает P[a].X == P[b].X ? P[a].Y < P[b].Y : P[a].X < P[b].X
```

<a id="sym-1218800"></a>

## ConvexHull2D::ComputeConvexHull::__anonf1b5deeb0202

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 58 · function

```
ConvexHull2D::ComputeConvexHull::__anonf1b5deeb0202(const VectorType& O, const VectorType& A, const VectorType& B)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает ((A.X - O.X) * (B.Y - O.Y) - (A.Y - O.Y) * (B.X - O.X)) <= 0
```

<a id="sym-1218801"></a>

## ConvexHull2D::ComputeDeterminant

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 93 · function

```
FVector::FReal ConvexHull2D::ComputeDeterminant(const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 93–101

```
95 Объявляет — const FVector::FReal u1 = B.X - A.X;
96 Объявляет — const FVector::FReal v1 = B.Y - A.Y;
97 Объявляет — const FVector::FReal u2 = C.X - A.X;
98 Объявляет — const FVector::FReal v2 = C.Y - A.Y;
100 Возвращает u1 * v2 - v1 * u2
```

<a id="sym-1218802"></a>

## ConvexHull2D::ComparePoints

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 104 · function

```
bool ConvexHull2D::ComparePoints(const FVector & A,const FVector & B)
```

AST · строки 104–127

```
106 Если (A.X < B.X)
108   Возвращает true
111 Если (A.X > B.X)
113   Возвращает false
116 Если (A.Y < B.Y)
118   Возвращает true
121 Если (A.Y > B.Y)
123   Возвращает false
126 Возвращает false
```

<a id="sym-1218803"></a>

## ConvexHull2D::ComputeConvexHullLegacy

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 136 · function

```
void ConvexHull2D::ComputeConvexHullLegacy(const TArray<FVector,Allocator> & Points,TArray<int32,Allocator> & OutIndices)
```

AST · строки 136–246

```
138 Если (Points.Num() == 0)
141   Завершает вызов без значения
145 Объявляет — int32 HullStart = 0;
146 Объявляет — int32 HullEnd = 0;
148 Цикл — for (int32 i = 1; i < Points.Num(); ++i)
150   Если (ComparePoints(Points[i], Points[HullStart]))
152     Записывает в HullStart значение i
154   Если (ComparePoints(Points[HullEnd], Points[i]))
156     Записывает в HullEnd значение i
160 Вызывает OutIndices.Add(HullStart)
162 Если (HullStart == HullEnd)
165   Завершает вызов без значения
169 Объявляет — int32 Hull = HullStart;
170 Объявляет — int LocalEnd = HullEnd;
171 Объявляет — bool bGoRight = true;
172 Объявляет — bool bFinished = false;
175 Цикл с условием — while (OutIndices.Num() <= Points.Num())
177   Объявляет — int32 NextPoint = LocalEnd;
179   Цикл — for (int j = 0; j < Points.Num(); ++j)
181     Если (j == NextPoint || j == Hull)
183       Переходит к следующей итерации — continue;
186     Объявляет — const FVector & A = Points.GetData()[Hull];
187     Объявляет — const FVector & B = Points.GetData()[NextPoint];
188     Объявляет — const FVector & C = Points.GetData()[j];
189     Объявляет — FVector::FReal Deter = ComputeDeterminant(A, B, C);
192     Если (Deter < -0.001)
195       Записывает в NextPoint значение j
197     Иначе
197       Если (Deter < 0.001)
199         Если (bGoRight)
201           Если (ComparePoints(B, C))
204             Записывает в NextPoint значение j
207         Иначе
209           Если (ComparePoints(C, B))
212             Записывает в NextPoint значение j
216       Иначе
222   Если (NextPoint == HullEnd)
225     Записывает в bGoRight значение false
226     Записывает в LocalEnd значение HullStart
229   Если (NextPoint == HullStart)
232     Записывает в bFinished значение true
233     Выходит из ближайшего цикла или switch — break;
236   Вызывает OutIndices.Add(NextPoint)
238   Записывает в Hull значение NextPoint
242 Если (!bFinished)
244   Вызывает OutIndices.Reset()
```

<a id="sym-1218804"></a>

## ConvexHull2D::ComputeDeterminant2D

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 249 · function

```
FVector2D::FReal ConvexHull2D::ComputeDeterminant2D(const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 249–257

```
251 Объявляет — const FVector2D::FReal u1 = B.X - A.X;
252 Объявляет — const FVector2D::FReal v1 = B.Y - A.Y;
253 Объявляет — const FVector2D::FReal u2 = C.X - A.X;
254 Объявляет — const FVector2D::FReal v2 = C.Y - A.Y;
256 Возвращает u1 * v2 - v1 * u2
```

<a id="sym-1218805"></a>

## ConvexHull2D::ComputeConvexHullLegacy2

Source/Runtime/Core/Public/Math/ConvexHull2d.h, строка 265 · function

```
void ConvexHull2D::ComputeConvexHullLegacy2(const TArray<FVector2D,Allocator> & Points,TArray<int32,Allocator> & OutIndices)
```

AST · строки 265–307

```
267 Если (Points.Num() == 0)
269   Завершает вызов без значения
273 Объявляет — int32 LeftmostIndex = -1;
274 Объявляет — FVector2D Leftmost(FLT_MAX, FLT_MAX);
276 Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num(); PointIndex++)
278   Если (Points[PointIndex].X < Leftmost.X || (Points[PointIndex].X == Leftmost.X && Points[PointIndex].Y < Leftmost.Y))
281     Записывает в LeftmostIndex значение PointIndex
282     Записывает в Leftmost значение Points[PointIndex]
286 Объявляет — int32 PointOnHullIndex = LeftmostIndex;
287 Объявляет — int32 EndPointIndex;
289 Тело цикла — do
291   Вызывает OutIndices.Add(PointOnHullIndex)
292   Записывает в EndPointIndex значение 0
295   Цикл — for (int32 j = 1; j < Points.Num(); j++)
297     Если (EndPointIndex == PointOnHullIndex || ComputeDeterminant2D(Points[EndPointIndex], Points[OutIndices.Last()], Points[j]) < 0)
300       Записывает в EndPointIndex значение j
304   Записывает в PointOnHullIndex значение EndPointIndex
289 Условие продолжения — (EndPointIndex != LeftmostIndex)
```

<a id="sym-1218806"></a>

## FCurveEdInterface::GetNumKeys

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 14 · function

```
int32 FCurveEdInterface::GetNumKeys() const
```

AST · строки 14–14

```
14 Возвращает 0
```

<a id="sym-1218807"></a>

## FCurveEdInterface::GetNumSubCurves

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 17 · function

```
int32 FCurveEdInterface::GetNumSubCurves() const
```

AST · строки 17–17

```
17 Возвращает 0
```

<a id="sym-1218808"></a>

## FCurveEdInterface::GetSubCurveButtonColor

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 26 · function

```
FColor FCurveEdInterface::GetSubCurveButtonColor(int32 SubCurveIndex,bool bIsSubCurveHidden) const
```

AST · строки 26–26

```
26 Возвращает bIsSubCurveHidden ? FColor( 32, 0, 0) : FColor(255, 0, 0)
```

<a id="sym-1218809"></a>

## FCurveEdInterface::GetKeyIn

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 29 · function

```
float FCurveEdInterface::GetKeyIn(int32 KeyIndex)
```

AST · строки 29–29

```
29 Возвращает 0.f
```

<a id="sym-1218810"></a>

## FCurveEdInterface::GetKeyOut

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 36 · function

```
float FCurveEdInterface::GetKeyOut(int32 SubIndex,int32 KeyIndex)
```

AST · строки 36–36

```
36 Возвращает 0.f
```

<a id="sym-1218811"></a>

## FCurveEdInterface::GetKeyColor

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 46 · function

```
FColor FCurveEdInterface::GetKeyColor(int32 SubIndex,int32 KeyIndex,const FColor & CurveColor)
```

AST · строки 46–46

```
46 Возвращает CurveColor
```

<a id="sym-1218812"></a>

## FCurveEdInterface::EvalSub

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 49 · function

```
float FCurveEdInterface::EvalSub(int32 SubIndex,float InVal)
```

AST · строки 49–49

```
49 Возвращает 0.f
```

<a id="sym-1218813"></a>

## FCurveEdInterface::GetKeyInterpMode

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 55 · function

```
EInterpCurveMode FCurveEdInterface::GetKeyInterpMode(int32 KeyIndex) const
```

AST · строки 55–55

```
55 Возвращает CIM_Linear
```

<a id="sym-1218814"></a>

## FCurveEdInterface::GetTangents

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 62 · function

```
void FCurveEdInterface::GetTangents(int32 SubIndex,int32 KeyIndex,float & ArriveTangent,float & LeaveTangent) const
```

AST · строки 62–62

```
62 Записывает в ArriveTangent значение 0.f
62 Записывает в LeaveTangent значение 0.f
```

<a id="sym-1218815"></a>

## FCurveEdInterface::GetInRange

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 65 · function

```
void FCurveEdInterface::GetInRange(float & MinIn,float & MaxIn) const
```

AST · строки 65–65

```
65 Записывает в MinIn значение 0.f
65 Записывает в MaxIn значение 0.f
```

<a id="sym-1218816"></a>

## FCurveEdInterface::GetOutRange

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 68 · function

```
void FCurveEdInterface::GetOutRange(float & MinOut,float & MaxOut) const
```

AST · строки 68–68

```
68 Записывает в MinOut значение 0.f
68 Записывает в MaxOut значение 0.f
```

<a id="sym-1218817"></a>

## FCurveEdInterface::CreateNewKey

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 74 · function

```
int32 FCurveEdInterface::CreateNewKey(float KeyIn)
```

AST · строки 74–74

```
74 Возвращает INDEX_NONE
```

<a id="sym-1218818"></a>

## FCurveEdInterface::DeleteKey

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 80 · function

```
void FCurveEdInterface::DeleteKey(int32 KeyIndex)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1218819"></a>

## FCurveEdInterface::SetKeyIn

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 86 · function

```
int32 FCurveEdInterface::SetKeyIn(int32 KeyIndex,float NewInVal)
```

AST · строки 86–86

```
86 Возвращает KeyIndex
```

<a id="sym-1218820"></a>

## FCurveEdInterface::SetKeyOut

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 93 · function

```
void FCurveEdInterface::SetKeyOut(int32 SubIndex,int32 KeyIndex,float NewOutVal)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1218821"></a>

## FCurveEdInterface::SetKeyInterpMode

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 99 · function

```
void FCurveEdInterface::SetKeyInterpMode(int32 KeyIndex,EInterpCurveMode NewMode)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1218822"></a>

## FCurveEdInterface::SetTangents

Source/Runtime/Core/Public/Math/CurveEdInterface.h, строка 107 · function

```
void FCurveEdInterface::SetTangents(int32 SubIndex,int32 KeyIndex,float ArriveTangent,float LeaveTangent)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1218823"></a>

## FDFScalar::GetDouble

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 17 · function

```
double FDFScalar::GetDouble() const
```

AST · строки 17–20

```
19 Возвращает static_cast<double>(High) + static_cast<double>(Low)
```

<a id="sym-1218824"></a>

## FDFScalar::FDFScalar

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 22 · function

```
FDFScalar::FDFScalar(double In)
```

AST · строки 22–26

```
24 Записывает в High значение static_cast<float>(In)
25 Записывает в Low значение static_cast<float>(In - High)
```

<a id="sym-1218825"></a>

## FDFScalar::FDFScalar

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 28 · function

```
FDFScalar::FDFScalar(float High,float Low)
```

AST · строки 28–30

```
29 Инициализирует — : High(High), Low(Low)
30 Пустое тело функции.
```

<a id="sym-1218826"></a>

## FDFScalar::FDFScalar

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 32 · prototype

```
FDFScalar::FDFScalar()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218827"></a>

## FDFVector2::GetVector2d

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 40 · function

```
FVector2d FDFVector2::GetVector2d() const
```

AST · строки 40–43

```
42 Возвращает FVector2d{ X().GetDouble(), Y().GetDouble() }
```

<a id="sym-1218828"></a>

## FDFVector2::FDFVector2

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 46 · function

```
FDFVector2::FDFVector2(const UE::Math::TVector2<TInputScalar> & In)
```

AST · строки 46–52

```
48 Объявляет — FDFScalar X(In.X);
49 Объявляет — FDFScalar Y(In.Y);
50 Записывает в High значение { X.High, Y.High }
51 Записывает в Low значение { X.Low, Y.Low }
```

<a id="sym-1218829"></a>

## FDFVector2::FDFVector2

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 54 · function

```
FDFVector2::FDFVector2(FVector2f High,FVector2f Low)
```

AST · строки 54–56

```
55 Инициализирует — : High(High), Low(Low)
56 Пустое тело функции.
```

<a id="sym-1218830"></a>

## FDFVector2::FDFVector2

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 58 · prototype

```
FDFVector2::FDFVector2()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218831"></a>

## FDFVector2::X

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 60 · function

```
FDFScalar FDFVector2::X() const
```

AST · строки 60–63

```
62 Возвращает { High.X, Low.X }
```

<a id="sym-1218832"></a>

## FDFVector2::Y

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 65 · function

```
FDFScalar FDFVector2::Y() const
```

AST · строки 65–68

```
67 Возвращает { High.Y, Low.Y }
```

<a id="sym-1218833"></a>

## FDFVector3::GetVector3d

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 76 · function

```
FVector3d FDFVector3::GetVector3d() const
```

AST · строки 76–79

```
78 Возвращает FVector3d{ X().GetDouble(), Y().GetDouble(), Z().GetDouble() }
```

<a id="sym-1218834"></a>

## FDFVector3::FDFVector3

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 82 · function

```
FDFVector3::FDFVector3(const UE::Math::TVector<TInputScalar> & In)
```

AST · строки 82–89

```
84 Объявляет — FDFScalar X(In.X);
85 Объявляет — FDFScalar Y(In.Y);
86 Объявляет — FDFScalar Z(In.Z);
87 Записывает в High значение { X.High, Y.High, Z.High }
88 Записывает в Low значение { X.Low, Y.Low, Z.Low }
```

<a id="sym-1218835"></a>

## FDFVector3::FDFVector3

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 91 · function

```
FDFVector3::FDFVector3(FVector3f High,FVector3f Low)
```

AST · строки 91–93

```
92 Инициализирует — : High(High), Low(Low)
93 Пустое тело функции.
```

<a id="sym-1218836"></a>

## FDFVector3::FDFVector3

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 95 · prototype

```
FDFVector3::FDFVector3()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218837"></a>

## FDFVector3::X

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 97 · function

```
FDFScalar FDFVector3::X() const
```

AST · строки 97–100

```
99 Возвращает { High.X, Low.X }
```

<a id="sym-1218838"></a>

## FDFVector3::Y

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 102 · function

```
FDFScalar FDFVector3::Y() const
```

AST · строки 102–105

```
104 Возвращает { High.Y, Low.Y }
```

<a id="sym-1218839"></a>

## FDFVector3::Z

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 107 · function

```
FDFScalar FDFVector3::Z() const
```

AST · строки 107–110

```
109 Возвращает { High.Z, Low.Z }
```

<a id="sym-1218840"></a>

## FDFVector4::GetVector4d

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 118 · function

```
FVector4d FDFVector4::GetVector4d() const
```

AST · строки 118–121

```
120 Возвращает FVector4d{ X().GetDouble(), Y().GetDouble(), Z().GetDouble(), W().GetDouble() }
```

<a id="sym-1218841"></a>

## FDFVector4::FDFVector4

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 124 · function

```
FDFVector4::FDFVector4(const UE::Math::TVector4<TInputScalar> & In)
```

AST · строки 124–132

```
126 Объявляет — FDFScalar X(In.X);
127 Объявляет — FDFScalar Y(In.Y);
128 Объявляет — FDFScalar Z(In.Z);
129 Объявляет — FDFScalar W(In.W);
130 Записывает в High значение FVector4f{ X.High, Y.High, Z.High, W.High }
131 Записывает в Low значение FVector4f{ X.Low, Y.Low, Z.Low, W.Low }
```

<a id="sym-1218842"></a>

## FDFVector4::FDFVector4

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 135 · function

```
FDFVector4::FDFVector4(const UE::Math::TVector<TInputScalar> & In,TInputScalar InW)
```

AST · строки 135–143

```
137 Объявляет — FDFScalar X(In.X);
138 Объявляет — FDFScalar Y(In.Y);
139 Объявляет — FDFScalar Z(In.Z);
140 Объявляет — FDFScalar W(InW);
141 Записывает в High значение FVector4f{ X.High, Y.High, Z.High, W.High }
142 Записывает в Low значение FVector4f{ X.Low, Y.Low, Z.Low, W.Low }
```

<a id="sym-1218843"></a>

## FDFVector4::FDFVector4

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 145 · function

```
FDFVector4::FDFVector4(FVector4f High,FVector4f Low)
```

AST · строки 145–147

```
146 Инициализирует — : High(High), Low(Low)
147 Пустое тело функции.
```

<a id="sym-1218844"></a>

## FDFVector4::FDFVector4

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 149 · prototype

```
FDFVector4::FDFVector4()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218845"></a>

## FDFVector4::X

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 151 · function

```
FDFScalar FDFVector4::X() const
```

AST · строки 151–154

```
153 Возвращает { High.X, Low.X }
```

<a id="sym-1218846"></a>

## FDFVector4::Y

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 156 · function

```
FDFScalar FDFVector4::Y() const
```

AST · строки 156–159

```
158 Возвращает { High.Y, Low.Y }
```

<a id="sym-1218847"></a>

## FDFVector4::Z

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 161 · function

```
FDFScalar FDFVector4::Z() const
```

AST · строки 161–164

```
163 Возвращает { High.Z, Low.Z }
```

<a id="sym-1218848"></a>

## FDFVector4::W

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 166 · function

```
FDFScalar FDFVector4::W() const
```

AST · строки 166–169

```
168 Возвращает { High.W, Low.W }
```

<a id="sym-1218849"></a>

## FDFMatrix::FDFMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 178 · function

```
FDFMatrix::FDFMatrix(FMatrix44f M,FVector3f PostTranslation)
```

AST · строки 178–180

```
179 Инициализирует — : M(M), PostTranslation(PostTranslation)
180 Пустое тело функции.
```

<a id="sym-1218850"></a>

## FDFMatrix::FDFMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 182 · prototype

```
FDFMatrix::FDFMatrix()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218851"></a>

## FDFMatrix::SafeCastMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 188 · prototype

```
FMatrix44f FDFMatrix::SafeCastMatrix(const FMatrix & Matrix)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197246)

Комментарий исходника

```
Check if the origin of the matrix is small enough to ensure the precision >= UE_DF_MIN_PRECISION
```

<a id="sym-1218852"></a>

## FDFMatrix::MakeToRelativeWorldMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 191 · prototype

```
FDFMatrix FDFMatrix::MakeToRelativeWorldMatrix(const FVector3f Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197248)

Комментарий исходника

```
Apply post-translation to matrix
```

<a id="sym-1218853"></a>

## FDFMatrix::MakeToRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 192 · prototype

```
FMatrix FDFMatrix::MakeToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197247)

Комментарий исходника

```
Apply post-translation to matrix
```

<a id="sym-1218854"></a>

## FDFMatrix::MakeClampedToRelativeWorldMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 194 · prototype

```
FDFMatrix FDFMatrix::MakeClampedToRelativeWorldMatrix(const FVector3f Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197250)

<a id="sym-1218855"></a>

## FDFMatrix::MakeClampedToRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 195 · prototype

```
FMatrix FDFMatrix::MakeClampedToRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & ToWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197249)

<a id="sym-1218856"></a>

## FDFInverseMatrix::FDFInverseMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 201 · function

```
FDFInverseMatrix::FDFInverseMatrix(FMatrix44f M,FVector3f PreTranslation)
```

AST · строки 201–203

```
202 Инициализирует — : M(M), PreTranslation(PreTranslation)
203 Пустое тело функции.
```

<a id="sym-1218857"></a>

## FDFInverseMatrix::FDFInverseMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 205 · prototype

```
FDFInverseMatrix::FDFInverseMatrix()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218858"></a>

## FDFInverseMatrix::MakeFromRelativeWorldMatrix

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 211 · prototype

```
FDFInverseMatrix FDFInverseMatrix::MakeFromRelativeWorldMatrix(const FVector3f Origin,const FMatrix & FromWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197251)

Комментарий исходника

```
Apply pre-translation to matrix
```

<a id="sym-1218859"></a>

## FDFInverseMatrix::MakeFromRelativeWorldMatrixDouble

Source/Runtime/Core/Public/Math/DoubleFloat.h, строка 212 · prototype

```
FMatrix FDFInverseMatrix::MakeFromRelativeWorldMatrixDouble(const FVector Origin,const FMatrix & FromWorld)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197252)

Комментарий исходника

```
Apply pre-translation to matrix
```

<a id="sym-1218860"></a>

## UE::Math::TDualQuat::TDualQuat

Source/Runtime/Core/Public/Math/DualQuat.h, строка 29 · function

```
UE::Math::TDualQuat::TDualQuat(const TQuat<T> & InR,const TQuat<T> & InD)
```

AST · строки 29–32

```
30 Инициализирует — : R(InR) , D(InD)
32 Пустое тело функции.
```

<a id="sym-1218861"></a>

## UE::Math::TDualQuat::TDualQuat

Source/Runtime/Core/Public/Math/DualQuat.h, строка 34 · function

```
UE::Math::TDualQuat::TDualQuat(const TTransform<T> & Transform)
```

AST · строки 34–38

```
36 Объявляет — TVector<T> V = Transform.GetTranslation()*0.5f;
37 Записывает в *this значение TDualQuat<T>(TQuat<T>(0, 0, 0, 1), TQuat<T>(V.X, V.Y, V.Z, 0.f)) * TDualQuat<T>(Transform.GetRotation(), TQuat<T>(0, 0, 0, 0))
```

<a id="sym-1218862"></a>

## UE::Math::TDualQuat::TDualQuat

Source/Runtime/Core/Public/Math/DualQuat.h, строка 42 · function

```
UE::Math::TDualQuat::TDualQuat(const TDualQuat<FArg> & From)
```

AST · строки 42–45

```
43 Инициализирует — : TDualQuat<T>(TQuat<T>(From.R), TQuat<T>(From.D))
44 Пустое тело функции.
```

<a id="sym-1218863"></a>

## UE::Math::TDualQuat::operator +

Source/Runtime/Core/Public/Math/DualQuat.h, строка 48 · function

```
TDualQuat<T> UE::Math::TDualQuat::operator +(const TDualQuat<T> & B) const
```

AST · строки 48–51

```
50 Возвращает { R + B.R, D + B.D }
```

<a id="sym-1218864"></a>

## UE::Math::TDualQuat::operator *

Source/Runtime/Core/Public/Math/DualQuat.h, строка 54 · function

```
TDualQuat<T> UE::Math::TDualQuat::operator *(const TDualQuat<T> & B) const
```

AST · строки 54–57

```
56 Возвращает { R*B.R, D*B.R + B.D*R }
```

<a id="sym-1218865"></a>

## UE::Math::TDualQuat::operator *

Source/Runtime/Core/Public/Math/DualQuat.h, строка 60 · function

```
TDualQuat<T> UE::Math::TDualQuat::operator *(const T S) const
```

AST · строки 60–63

```
62 Возвращает { R*S, D*S }
```

<a id="sym-1218866"></a>

## UE::Math::TDualQuat::Normalized

Source/Runtime/Core/Public/Math/DualQuat.h, строка 66 · function

```
TDualQuat<T> UE::Math::TDualQuat::Normalized() const
```

AST · строки 66–70

```
68 Объявляет — T MinV = 1.0f / FMath::Sqrt(R | R);
69 Возвращает { R*MinV, D*MinV }
```

<a id="sym-1218867"></a>

## UE::Math::TDualQuat::AsFTransform

Source/Runtime/Core/Public/Math/DualQuat.h, строка 73 · function

```
TTransform<T> UE::Math::TDualQuat::AsFTransform(TVector<T> Scale=TVector<T> (1.0f,1.0f,1.0f)) const
```

AST · строки 73–77

```
75 Объявляет — TQuat<T> TQ = D*TQuat<T>(-R.X, -R.Y, -R.Z, R.W);
76 Возвращает TTransform<T>(R, TVector<T>(TQ.X, TQ.Y, TQ.Z)*2.0f, Scale)
```

<a id="sym-1218868"></a>

## FEdge::FEdge

Source/Runtime/Core/Public/Math/Edge.h, строка 22 · prototype

```
FEdge::FEdge()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218869"></a>

## FEdge::FEdge

Source/Runtime/Core/Public/Math/Edge.h, строка 30 · function

```
FEdge::FEdge(FVector V1,FVector V2)
```

AST · строки 30–35

```
32 Записывает в Vertex[0] значение V1
33 Записывает в Vertex[1] значение V2
34 Записывает в Count значение 0
```

<a id="sym-1218870"></a>

## FEdge::operator ==

Source/Runtime/Core/Public/Math/Edge.h, строка 45 · function

```
bool FEdge::operator ==(const FEdge & E) const
```

AST · строки 45–48

```
47 Возвращает (((E.Vertex[0] == Vertex[0]) && (E.Vertex[1] == Vertex[1])) || ((E.Vertex[0] == Vertex[1]) && (E.Vertex[1] == Vertex[0])))
```

<a id="sym-1218871"></a>

## FFloat16::FFloat16

Source/Runtime/Core/Public/Math/Float16.h, строка 43 · prototype

```
FFloat16::FFloat16()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218872"></a>

## FFloat16::FFloat16

Source/Runtime/Core/Public/Math/Float16.h, строка 46 · prototype

```
FFloat16::FFloat16(const FFloat16 & FP16Value)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1218873"></a>

## FFloat16::FFloat16

Source/Runtime/Core/Public/Math/Float16.h, строка 49 · prototype

```
FFloat16::FFloat16(float FP32Value)
```

Комментарий исходника

```
Conversion constructor. Convert from Fp32 to Fp16.
```

<a id="sym-1218874"></a>

## FFloat16::operator =

Source/Runtime/Core/Public/Math/Float16.h, строка 52 · prototype

```
FFloat16 & FFloat16::operator =(float FP32Value)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218889)

Комментарий исходника

```
Assignment operator. Convert from Fp32 to Fp16.
```

<a id="sym-1218875"></a>

## FFloat16::operator =

Source/Runtime/Core/Public/Math/Float16.h, строка 55 · prototype

```
FFloat16 & FFloat16::operator =(const FFloat16 & FP16Value)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1218876"></a>

## FFloat16::operator float

Source/Runtime/Core/Public/Math/Float16.h, строка 58 · prototype

```
FFloat16::operator float() const
```

Комментарий исходника

```
Convert from Fp16 to Fp32.
```

<a id="sym-1218877"></a>

## FFloat16::Set

Source/Runtime/Core/Public/Math/Float16.h, строка 62 · prototype

```
void FFloat16::Set(float FP32Value)
```

Комментарий исходника

```
Convert from Fp32 to Fp16, round-to-nearest-even. (RTNE)
Stores values out of range as +-Inf
```

<a id="sym-1218878"></a>

## FFloat16::SetClamped

Source/Runtime/Core/Public/Math/Float16.h, строка 66 · function

```
void FFloat16::SetClamped(float FP32Value)
```

AST · строки 66–69

```
68 Вызывает Set( FMath::Clamp(FP32Value,-MaxF16Float,MaxF16Float) )
```

<a id="sym-1218879"></a>

## FFloat16::SetTruncate

Source/Runtime/Core/Public/Math/Float16.h, строка 74 · prototype

```
void FFloat16::SetTruncate(float FP32Value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197253)

Комментарий исходника

```
Convert from Fp32 to Fp16, truncating low bits. 
(backward-compatible conversion; was used by Set() previously)
Clamps values out of range to [-MaxF16Float,MaxF16Float]
```

<a id="sym-1218880"></a>

## FFloat16::SetZero

Source/Runtime/Core/Public/Math/Float16.h, строка 77 · function

```
void FFloat16::SetZero()
```

Выполняет присваивание Encoded из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в Encoded значение 0
```

<a id="sym-1218881"></a>

## FFloat16::SetOne

Source/Runtime/Core/Public/Math/Float16.h, строка 83 · function

```
void FFloat16::SetOne()
```

AST · строки 83–86

```
85 Записывает в Encoded значение 0x3c00
```

<a id="sym-1218882"></a>

## FFloat16::GetClampedNonNegativeAndFinite

Source/Runtime/Core/Public/Math/Float16.h, строка 89 · prototype

```
FFloat16 FFloat16::GetClampedNonNegativeAndFinite() const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218893)

Комментарий исходника

```
Return float clamp in [0,MaxF16Float] , no negatives or infinites or nans returned *
```

<a id="sym-1218883"></a>

## FFloat16::GetClampedFinite

Source/Runtime/Core/Public/Math/Float16.h, строка 92 · prototype

```
FFloat16 FFloat16::GetClampedFinite() const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218894)

Комментарий исходника

```
Return float clamp in [-MaxF16Float,MaxF16Float] , no infinites or nans returned *
```

<a id="sym-1218884"></a>

## FFloat16::GetFloat

Source/Runtime/Core/Public/Math/Float16.h, строка 95 · prototype

```
float FFloat16::GetFloat() const
```

Комментарий исходника

```
Convert from Fp16 to Fp32.
```

<a id="sym-1218885"></a>

## FFloat16::IsNegative

Source/Runtime/Core/Public/Math/Float16.h, строка 99 · function

```
bool FFloat16::IsNegative() const
```

AST · строки 99–104

```
103 Возвращает (int16)Encoded < 0
```

<a id="sym-1218886"></a>

## operator <<

Source/Runtime/Core/Public/Math/Float16.h, строка 114 · function

```
FArchive & operator <<(FArchive & Ar,FFloat16 & V)
```

Границы Ctags · строки 114–117

```
116 Возвращает Ar << V.Encoded
```

<a id="sym-1218887"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Float16.h, строка 121 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FFloat16)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1218888"></a>

## FFloat16::FFloat16

Source/Runtime/Core/Public/Math/Float16.h, строка 123 · function

```
UE_FORCEINLINE_HINT FFloat16::FFloat16(float FP32Value)
```

Передаёт управление Set с аргументами FP32Value. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Set(FP32Value)
```

<a id="sym-1218889"></a>

## FFloat16::operator =

Source/Runtime/Core/Public/Math/Float16.h, строка 129 · function

```
FFloat16 & FFloat16::operator =(float FP32Value)
```

Границы Ctags · строки 129–133

```
131 Вызывает Set(FP32Value)
132 Возвращает *this
```

<a id="sym-1218890"></a>

## FFloat16::operator float

Source/Runtime/Core/Public/Math/Float16.h, строка 136 · function

```
UE_FORCEINLINE_HINT FFloat16::operator float() const
```

Возвращает результат GetFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–139

```
138 Возвращает GetFloat()
```

<a id="sym-1218891"></a>

## FFloat16::Set

Source/Runtime/Core/Public/Math/Float16.h, строка 143 · function

```
UE_FORCEINLINE_HINT void FFloat16::Set(float FP32Value)
```

Передаёт управление FPlatformMath::StoreHalf с аргументами &Encoded, FP32Value. Сам вызов записан как отдельная инструкция.

AST · строки 143–147

```
146 Вызывает FPlatformMath::StoreHalf(&Encoded, FP32Value)
```

<a id="sym-1218892"></a>

## FFloat16::GetFloat

Source/Runtime/Core/Public/Math/Float16.h, строка 151 · function

```
UE_FORCEINLINE_HINT float FFloat16::GetFloat() const
```

Возвращает результат FPlatformMath::LoadHalf с аргументами &Encoded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает FPlatformMath::LoadHalf(&Encoded)
```

<a id="sym-1218893"></a>

## FFloat16::GetClampedNonNegativeAndFinite

Source/Runtime/Core/Public/Math/Float16.h, строка 158 · function

```
FFloat16 FFloat16::GetClampedNonNegativeAndFinite() const
```

AST · строки 158–170

```
160 Объявляет — FFloat16 ReturnValue;
162 Если ( Encoded < 0x7c00 )
163   Записывает в ReturnValue.Encoded значение Encoded
164 Иначе
164   Если ( Encoded == 0x7c00 )
165     Записывает в ReturnValue.Encoded значение 0x7bff
166   Иначе
167     Записывает в ReturnValue.Encoded значение 0
169 Возвращает ReturnValue
```

<a id="sym-1218894"></a>

## FFloat16::GetClampedFinite

Source/Runtime/Core/Public/Math/Float16.h, строка 174 · function

```
FFloat16 FFloat16::GetClampedFinite() const
```

AST · строки 174–201

```
176 Объявляет — FFloat16 ReturnValue;
178 Если ( (Encoded&0x7c00) == 0x7c00 )
181   Если ( Encoded == 0x7C00 )
183     Записывает в ReturnValue.Encoded значение 0x7bff
185   Иначе
185     Если ( Encoded == 0xFC00 )
187       Записывает в ReturnValue.Encoded значение 0xfbff
189     Иначе
192       Записывает в ReturnValue.Encoded значение 0
195 Иначе
197   Записывает в ReturnValue.Encoded значение Encoded
200 Возвращает ReturnValue
```

<a id="sym-1218895"></a>

## FFloat16Color::GetFourHalves

Source/Runtime/Core/Public/Math/Float16Color.h, строка 22 · function

```
uint16 * FFloat16Color::GetFourHalves()
```

AST · строки 22–25

```
24 Возвращает (uint16 *)this
```

<a id="sym-1218896"></a>

## FFloat16Color::GetFourHalves

Source/Runtime/Core/Public/Math/Float16Color.h, строка 26 · function

```
const uint16 * FFloat16Color::GetFourHalves() const
```

AST · строки 26–29

```
28 Возвращает (const uint16 *)this
```

<a id="sym-1218897"></a>

## FFloat16Color::GetFloats

Source/Runtime/Core/Public/Math/Float16Color.h, строка 31 · prototype

```
const FLinearColor FFloat16Color::GetFloats() const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218906)

<a id="sym-1218898"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 34 · prototype

```
FFloat16Color::FFloat16Color()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1218899"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 37 · prototype

```
FFloat16Color::FFloat16Color(const FFloat16Color & Src)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218904)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1218900"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 40 · prototype

```
FFloat16Color::FFloat16Color(const FLinearColor & Src)
```

Комментарий исходника

```
Constructor from a linear color.
```

<a id="sym-1218901"></a>

## FFloat16Color::operator =

Source/Runtime/Core/Public/Math/Float16Color.h, строка 43 · prototype

```
FFloat16Color & FFloat16Color::operator =(const FFloat16Color & Src)
```

[Разбор связанной реализации](symbols-1219.md#sym-1218907)

Комментарий исходника

```
assignment operator
```

<a id="sym-1218902"></a>

## FFloat16Color::operator ==

Source/Runtime/Core/Public/Math/Float16Color.h, строка 51 · prototype

```
bool FFloat16Color::operator ==(const FFloat16Color & Src) const
```

[Разбор связанной реализации](symbols-1219.md#sym-1218908)

Комментарий исходника

```
Checks whether two colors are identical.

@param Src The other color.
@return true if the two colors are identical, otherwise false.
```

<a id="sym-1218903"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 55 · function

```
UE_FORCEINLINE_HINT FFloat16Color::FFloat16Color()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1218904"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 58 · function

```
FFloat16Color::FFloat16Color(const FFloat16Color & Src)
```

AST · строки 58–64

```
60 Записывает в R значение Src.R
61 Записывает в G значение Src.G
62 Записывает в B значение Src.B
63 Записывает в A значение Src.A
```

<a id="sym-1218905"></a>

## FFloat16Color::FFloat16Color

Source/Runtime/Core/Public/Math/Float16Color.h, строка 67 · function

```
UE_FORCEINLINE_HINT FFloat16Color::FFloat16Color(const FLinearColor & Src)
```

AST · строки 67–70

```
69 Вызывает FPlatformMath::VectorStoreHalf( GetFourHalves(), (const float *)&Src )
```

<a id="sym-1218906"></a>

## FFloat16Color::GetFloats

Source/Runtime/Core/Public/Math/Float16Color.h, строка 73 · function

```
const FLinearColor FFloat16Color::GetFloats() const
```

AST · строки 73–78

```
75 Объявляет — FLinearColor Ret;
76 Вызывает FPlatformMath::VectorLoadHalf( (float *)&Ret, GetFourHalves() )
77 Возвращает Ret
```

<a id="sym-1218907"></a>

## FFloat16Color::operator =

Source/Runtime/Core/Public/Math/Float16Color.h, строка 81 · function

```
FFloat16Color & FFloat16Color::operator =(const FFloat16Color & Src)
```

Границы Ctags · строки 81–88

```
83 Записывает в R значение Src.R
84 Записывает в G значение Src.G
85 Записывает в B значение Src.B
86 Записывает в A значение Src.A
87 Возвращает *this
```

<a id="sym-1218908"></a>

## FFloat16Color::operator ==

Source/Runtime/Core/Public/Math/Float16Color.h, строка 90 · function

```
bool FFloat16Color::operator ==(const FFloat16Color & Src) const
```

AST · строки 90–98

```
92 Возвращает ( (R == Src.R) && (G == Src.G) && (B == Src.B) && (A == Src.A) )
```

<a id="sym-1218909"></a>

## FFloat32::FFloat32

Source/Runtime/Core/Public/Math/Float32.h, строка 37 · prototype

```
FFloat32::FFloat32(float InValue=0.0f)
```

Комментарий исходника

```
Constructor

@param InValue value of the float.
```

<a id="sym-1218910"></a>

## FFloat32::FFloat32

Source/Runtime/Core/Public/Math/Float32.h, строка 41 · function

```
UE_FORCEINLINE_HINT FFloat32::FFloat32(float InValue)
```

Границы Ctags · строки 41–43

```
43 Пустое тело функции.
```

<a id="sym-1218911"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Math/FloatPacker.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFloatPacker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1218912"></a>

## FFloatInfo_IEEE32::ToPackedType

Source/Runtime/Core/Public/Math/FloatPacker.h, строка 29 · function

```
PackedType FFloatInfo_IEEE32::ToPackedType(FloatType Value)
```

AST · строки 29–32

```
31 Возвращает *(PackedType*)&Value
```

<a id="sym-1218913"></a>

## FFloatInfo_IEEE32::ToFloatType

Source/Runtime/Core/Public/Math/FloatPacker.h, строка 34 · function

```
FloatType FFloatInfo_IEEE32::ToFloatType(PackedType Value)
```

AST · строки 34–37

```
36 Возвращает *(FloatType*)&Value
```

<a id="sym-1218914"></a>

## TFloatPacker::Encode

Source/Runtime/Core/Public/Math/FloatPacker.h, строка 64 · function

```
PackedType TFloatPacker::Encode(FloatType Value) const
```

AST · строки 64–108

```
66 Если ( Value == (FloatType) 0.0 )
68   Возвращает (PackedType) 0
71 Объявляет — const PackedType ValuePacked = FloatInfo::ToPackedType( Value );
74 Объявляет — PackedType Mantissa = ValuePacked & FloatInfo::MantissaMask;
75 Объявляет — int32 Exponent = (ValuePacked & FloatInfo::ExponentMask) >> FloatInfo::MantissaBits;
76 Объявляет — const PackedType Sign = ValuePacked >> FloatInfo::SignShift;
79 Обновляет Exponent операцией -= с FloatInfo::ExponentBias
81 Если ( bRound )
83   Обновляет Mantissa операцией += с (1 << (MantissaShift-1))
84   Если ( Mantissa & (1 << FloatInfo::MantissaBits) )
86     Записывает в Mantissa значение 0
87     Операция — ++Exponent
92 Обновляет Mantissa операцией >>= с MantissaShift
95 Если ( Exponent < MinExponent )
97   Возвращает (PackedType) 0
99 Если ( Exponent > MaxExponent )
101   Записывает в Exponent значение MaxExponent
105 Обновляет Exponent операцией -= с MinExponent
107 Возвращает (Sign << SignShift) | (Exponent << NumMantissaBits) | (Mantissa)
```

<a id="sym-1218915"></a>

## TFloatPacker::Decode

Source/Runtime/Core/Public/Math/FloatPacker.h, строка 110 · function

```
FloatType TFloatPacker::Decode(PackedType Value) const
```

AST · строки 110–130

```
112 Если ( Value == (PackedType) 0 )
114   Возвращает (FloatType) 0.0
118 Объявляет — PackedType Mantissa = Value & MantissaMask;
119 Объявляет — int32 Exponent = (Value & ExponentMask) >> NumMantissaBits;
120 Объявляет — const PackedType Sign = Value >> SignShift;
123 Обновляет Exponent операцией += с MinExponent
125 Обновляет Exponent операцией += с FloatInfo::ExponentBias
127 Обновляет Mantissa операцией <<= с MantissaShift
129 Возвращает FloatInfo::ToFloatType( (Sign << FloatInfo::SignShift) | (Exponent << FloatInfo::MantissaBits) | (Mantissa) )
```

<a id="sym-1218916"></a>

## FBoxCenterAndExtent::FBoxCenterAndExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 50 · function

```
FBoxCenterAndExtent::FBoxCenterAndExtent()
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1218917"></a>

## FBoxCenterAndExtent::FBoxCenterAndExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 53 · function

```
FBoxCenterAndExtent::FBoxCenterAndExtent(const FVector & InCenter,const FVector & InExtent)
```

AST · строки 53–56

```
54 Инициализирует — : Center(InCenter,0) , Extent(InExtent,0)
56 Пустое тело функции.
```

<a id="sym-1218918"></a>

## FBoxCenterAndExtent::FBoxCenterAndExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 59 · function

```
FBoxCenterAndExtent::FBoxCenterAndExtent(const FBox & Box)
```

AST · строки 59–65

```
61 Объявляет — FVector C, E;
62 Вызывает Box.GetCenterAndExtents(C,E)
63 Записывает в Center значение FVector4(C, 0)
64 Записывает в Extent значение FVector4(E, 0)
```

<a id="sym-1218919"></a>

## FBoxCenterAndExtent::FBoxCenterAndExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 69 · function

```
FBoxCenterAndExtent::FBoxCenterAndExtent(const UE::Math::TBoxSphereBounds<FReal,TExtent> & BoxSphere)
```

AST · строки 69–74

```
71 Записывает в Center значение BoxSphere.Origin
72 Записывает в Extent значение FVector(BoxSphere.BoxExtent)
73 Записывает в Center.W значение Extent.W = 0
```

<a id="sym-1218920"></a>

## FBoxCenterAndExtent::FBoxCenterAndExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 77 · function

```
FBoxCenterAndExtent::FBoxCenterAndExtent(const float PositionRadius[4])
```

AST · строки 77–81

```
79 Записывает в Center значение FVector4(PositionRadius[0],PositionRadius[1],PositionRadius[2], 0)
80 Записывает в Extent значение FVector4(PositionRadius[3],PositionRadius[3],PositionRadius[3], 0)
```

<a id="sym-1218921"></a>

## FBoxCenterAndExtent::GetBox

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 84 · function

```
FBox FBoxCenterAndExtent::GetBox() const
```

Возвращает результат FBox с аргументами Center - Extent,Center + Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FBox(Center - Extent,Center + Extent)
```

<a id="sym-1218922"></a>

## FBoxCenterAndExtent::operator ==

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 91 · function

```
bool FBoxCenterAndExtent::operator ==(const FBoxCenterAndExtent & Other) const
```

AST · строки 91–94

```
93 Возвращает Center == Other.Center && Extent == Other.Extent
```

<a id="sym-1218923"></a>

## Intersect

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 101 · function

```
bool Intersect(const FBoxCenterAndExtent & A,const FBoxCenterAndExtent & B)
```

AST · строки 101–112

```
104 Объявляет — const VectorRegister CenterDifference = VectorAbs(VectorSubtract(VectorLoadAligned(&A.Center),VectorLoadAligned(&B.Center)));
107 Объявляет — const VectorRegister CompositeExtent = VectorAdd(VectorLoadAligned(&A.Extent),VectorLoadAligned(&B.Extent));
111 Возвращает VectorAnyGreaterThan(CenterDifference,CompositeExtent) == false
```

<a id="sym-1218924"></a>

## Intersect

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 119 · function

```
bool Intersect(const UE::Math::TBoxSphereBounds<FReal,TExtent> & A,const FBoxCenterAndExtent & B)
```

AST · строки 119–130

```
122 Объявляет — const VectorRegister CenterDifference = VectorAbs(VectorSubtract(VectorLoadFloat3_W0(&A.Origin),VectorLoadAligned(&B.Center)));
125 Объявляет — const VectorRegister CompositeExtent = VectorAdd(VectorLoadFloat3_W0(&A.BoxExtent),VectorLoadAligned(&B.Extent));
129 Возвращает VectorAnyGreaterThan(CenterDifference,CompositeExtent) == false
```

<a id="sym-1218925"></a>

## Intersect

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 137 · function

```
bool Intersect(const float A[4],const FBoxCenterAndExtent & B)
```

AST · строки 137–148

```
140 Объявляет — const VectorRegister CenterDifference = VectorAbs(VectorSubtract(VectorLoadFloat3_W0(A),VectorLoadAligned(&B.Center)));
143 Объявляет — const VectorRegister CompositeExtent = VectorAdd(VectorSet_W0(VectorLoadFloat1(A+3)),VectorLoadAligned(&B.Extent));
147 Возвращает VectorAnyGreaterThan(CenterDifference,CompositeExtent) == false
```

<a id="sym-1218926"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 150 · function

```
uint32 GetTypeHash(const FBoxCenterAndExtent & Box)
```

AST · строки 150–153

```
152 Возвращает HashCombine(GetTypeHash(Box.Center), GetTypeHash(Box.Extent))
```

<a id="sym-1218927"></a>

## FOctreeChildNodeRef::FOctreeChildNodeRef

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 163 · function

```
FOctreeChildNodeRef::FOctreeChildNodeRef(int8 InX,int8 InY,int8 InZ)
```

AST · строки 163–169

```
165 Вызывает checkSlow(InX >= 0 && InX <= 1)
166 Вызывает checkSlow(InY >= 0 && InY <= 1)
167 Вызывает checkSlow(InZ >= 0 && InZ <= 1)
168 Записывает в Index значение int8(InX << 0) | int8(InY << 1) | int8(InZ << 2)
```

<a id="sym-1218928"></a>

## FOctreeChildNodeRef::FOctreeChildNodeRef

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 172 · function

```
FOctreeChildNodeRef::FOctreeChildNodeRef(int8 InIndex=0)
```

AST · строки 172–176

```
173 Инициализирует — : Index(InIndex)
175 Вызывает checkSlow(Index < 8)
```

<a id="sym-1218929"></a>

## FOctreeChildNodeRef::Advance

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 179 · function

```
UE_FORCEINLINE_HINT void FOctreeChildNodeRef::Advance()
```

AST · строки 179–182

```
181 Операция — ++Index
```

<a id="sym-1218930"></a>

## FOctreeChildNodeRef::IsNULL

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 185 · function

```
UE_FORCEINLINE_HINT bool FOctreeChildNodeRef::IsNULL() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 8.

AST · строки 185–188

```
187 Возвращает Index >= 8
```

<a id="sym-1218931"></a>

## FOctreeChildNodeRef::SetNULL

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 190 · function

```
UE_FORCEINLINE_HINT void FOctreeChildNodeRef::SetNULL()
```

Выполняет присваивание Index из 8. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в Index значение 8
```

<a id="sym-1218932"></a>

## FOctreeChildNodeRef::X

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 195 · function

```
UE_FORCEINLINE_HINT int32 FOctreeChildNodeRef::X() const
```

AST · строки 195–198

```
197 Возвращает (Index >> 0) & 1
```

<a id="sym-1218933"></a>

## FOctreeChildNodeRef::Y

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 200 · function

```
UE_FORCEINLINE_HINT int32 FOctreeChildNodeRef::Y() const
```

AST · строки 200–203

```
202 Возвращает (Index >> 1) & 1
```

<a id="sym-1218934"></a>

## FOctreeChildNodeRef::Z

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 205 · function

```
UE_FORCEINLINE_HINT int32 FOctreeChildNodeRef::Z() const
```

AST · строки 205–208

```
207 Возвращает (Index >> 2) & 1
```

<a id="sym-1218935"></a>

## FOctreeChildNodeSubset::FOctreeChildNodeSubset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 245 · function

```
FOctreeChildNodeSubset::FOctreeChildNodeSubset()
```

AST · строки 245–247

```
246 Инициализирует — : AllBits(0)
247 Пустое тело функции.
```

<a id="sym-1218936"></a>

## FOctreeChildNodeSubset::FOctreeChildNodeSubset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 250 · function

```
FOctreeChildNodeSubset::FOctreeChildNodeSubset(FOctreeChildNodeRef ChildRef)
```

AST · строки 250–256

```
251 Инициализирует — : AllBits(0)
254 Записывает в PositiveChildBits значение ChildRef.Index
255 Записывает в NegativeChildBits значение ~ChildRef.Index
```

<a id="sym-1218937"></a>

## FOctreeChildNodeSubset::Contains

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 259 · prototype

```
bool FOctreeChildNodeSubset::Contains(FOctreeChildNodeRef ChildRef) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219040)

Комментарий исходника

```
Determines whether the subset contains a specific node.
```

<a id="sym-1218938"></a>

## FOctreeNodeContext::FOctreeNodeContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 288 · function

```
FOctreeNodeContext::FOctreeNodeContext()
```

AST · строки 288–289

```
289 Пустое тело функции.
```

<a id="sym-1218939"></a>

## FOctreeNodeContext::FOctreeNodeContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 292 · function

```
FOctreeNodeContext::FOctreeNodeContext(uint32 InInCullBits,uint32 InOutCullBits)
```

AST · строки 292–296

```
293 Инициализирует — : InCullBits(InInCullBits) , OutCullBits(InOutCullBits)
295 Пустое тело функции.
```

<a id="sym-1218940"></a>

## FOctreeNodeContext::FOctreeNodeContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 299 · function

```
FOctreeNodeContext::FOctreeNodeContext(const FBoxCenterAndExtent & InBounds)
```

AST · строки 299–308

```
300 Инициализирует — : Bounds(InBounds)
303 Объявляет — const FReal TightChildExtent = Bounds.Extent.X * 0.5f;
304 Объявляет — const FReal LooseChildExtent = TightChildExtent * (1.0f + 1.0f / (FReal)LoosenessDenominator);
306 Записывает в ChildExtent значение LooseChildExtent
307 Записывает в ChildCenterOffset значение Bounds.Extent.X - LooseChildExtent
```

<a id="sym-1218941"></a>

## FOctreeNodeContext::FOctreeNodeContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 311 · function

```
FOctreeNodeContext::FOctreeNodeContext(const FBoxCenterAndExtent & InBounds,uint32 InInCullBits,uint32 InOutCullBits)
```

AST · строки 311–322

```
312 Инициализирует — : Bounds(InBounds) , InCullBits(InInCullBits) , OutCullBits(InOutCullBits)
317 Объявляет — const FReal TightChildExtent = Bounds.Extent.X * 0.5f;
318 Объявляет — const FReal LooseChildExtent = TightChildExtent * (1.0f + 1.0f / (FReal)LoosenessDenominator);
320 Записывает в ChildExtent значение LooseChildExtent
321 Записывает в ChildCenterOffset значение Bounds.Extent.X - LooseChildExtent
```

<a id="sym-1218942"></a>

## FOctreeNodeContext::GetChildOffsetVec

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 324 · function

```
VectorRegister FOctreeNodeContext::GetChildOffsetVec(int i) const
```

AST · строки 324–335

```
327 Объявляет — union MaskType { VectorRegister4Float v; VectorRegister4Int i; } Mask;
330 Записывает в Mask.v значение MakeVectorRegister(1u, 2u, 4u, 8u)
331 Объявляет — VectorRegister4Int X = VectorIntLoad1(&i);
332 Объявляет — VectorRegister4Int A = VectorIntAnd(X, Mask.i);
333 Записывает в Mask.i значение VectorIntCompareEQ(Mask.i, A)
334 Возвращает VectorSelect(Mask.v, VectorSetFloat1(ChildCenterOffset), VectorSetFloat1(-ChildCenterOffset))
```

<a id="sym-1218943"></a>

## FOctreeNodeContext::GetChildContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 338 · function

```
FOctreeNodeContext FOctreeNodeContext::GetChildContext(FOctreeChildNodeRef ChildRef) const
```

AST · строки 338–345

```
340 Объявляет — FBoxCenterAndExtent LocalBounds;
341 Объявляет — VectorRegister ZeroW = MakeVectorRegister(1.0f, 1.0f, 1.0f, 0.0f);
342 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorAdd(VectorLoadAligned(&Bounds.Center), GetChildOffsetVec(ChildRef.Index))), &(LocalBounds.Center.X))
343 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorSetFloat1(ChildExtent)), &(LocalBounds.Extent.X))
344 Возвращает FOctreeNodeContext(LocalBounds)
```

<a id="sym-1218944"></a>

## FOctreeNodeContext::GetChildContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 348 · function

```
void FOctreeNodeContext::GetChildContext(FOctreeChildNodeRef ChildRef,FOctreeNodeContext * ChildContext) const
```

AST · строки 348–358

```
350 Объявляет — VectorRegister ZeroW = MakeVectorRegister(1.0f, 1.0f, 1.0f, 0.0f);
351 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorAdd(VectorLoadAligned(&Bounds.Center), GetChildOffsetVec(ChildRef.Index))), &(ChildContext->Bounds.Center.X))
352 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorSetFloat1(ChildExtent)), &(ChildContext->Bounds.Extent.X))
354 Объявляет — const FReal TightChildExtent = ChildExtent * 0.5f;
355 Объявляет — const FReal LooseChildExtent = TightChildExtent * (1.0f + 1.0f / (FReal)LoosenessDenominator);
356 Записывает в ChildContext->ChildExtent значение LooseChildExtent
357 Записывает в ChildContext->ChildCenterOffset значение ChildExtent - LooseChildExtent
```

<a id="sym-1218945"></a>

## FOctreeNodeContext::GetChildContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 361 · function

```
FOctreeNodeContext FOctreeNodeContext::GetChildContext(FOctreeChildNodeRef ChildRef,uint32 InInCullBits,uint32 InOutCullBits) const
```

AST · строки 361–368

```
363 Объявляет — FBoxCenterAndExtent LocalBounds;
364 Объявляет — VectorRegister ZeroW = MakeVectorRegister(1.0f, 1.0f, 1.0f, 0.0f);
365 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorAdd(VectorLoadAligned(&Bounds.Center), GetChildOffsetVec(ChildRef.Index))), &(LocalBounds.Center.X))
366 Вызывает VectorStoreAligned(VectorMultiply(ZeroW, VectorSetFloat1(ChildExtent)), &(LocalBounds.Extent.X))
367 Возвращает FOctreeNodeContext(LocalBounds, InInCullBits, InOutCullBits)
```

<a id="sym-1218946"></a>

## FOctreeNodeContext::GetIntersectingChildren

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 374 · prototype

```
FOctreeChildNodeSubset FOctreeNodeContext::GetIntersectingChildren(const FBoxCenterAndExtent & BoundingBox) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219041)

Комментарий исходника

```
Determines which of the octree node's children intersect with a bounding box.
@param BoundingBox - The bounding box to check for intersection with.
@return A subset of the children's nodes that intersect the bounding box.
```

<a id="sym-1218947"></a>

## FOctreeNodeContext::GetContainingChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 382 · prototype

```
FOctreeChildNodeRef FOctreeNodeContext::GetContainingChild(const FBoxCenterAndExtent & BoundingBox) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219042)

Комментарий исходника

```
Determines which of the octree node's children contain the whole bounding box, if any.
@param BoundingBox - The bounding box to check for intersection with.
@return The octree's node that the bounding box is farthest from the outside edge of, or an invalid node ref if it's not contained
		by any of the children.
```

<a id="sym-1218948"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 385 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGenericOctree,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1218949"></a>

## TOctree2::FNode::IsLeaf

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 402 · function

```
bool TOctree2::FNode::IsLeaf() const
```

Результат определяет оператор == для левого операнда ChildNodes и правого операнда INDEX_NONE.

AST · строки 402–405

```
404 Возвращает ChildNodes == INDEX_NONE
```

<a id="sym-1218950"></a>

## TOctree2::FFreeList::FFreeList

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 424 · function

```
TOctree2::FFreeList::FFreeList()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 424–427

```
426 Вызывает Reset()
```

<a id="sym-1218951"></a>

## TOctree2::FFreeList::Push

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 429 · function

```
void TOctree2::FFreeList::Push(FNodeIndex NodeIndex)
```

AST · строки 429–481

```
432 Объявляет — int Index = 1;
433 Объявляет — int Size = FreeList.Num() - 1;
436 Цикл с условием — while (Size > 32)
438   Объявляет — const int LeftoverSize = Size % 2;
439   Записывает в Size значение Size / 2
441   Объявляет — const int CheckIndex = Index + Size;
442   Объявляет — const int IndexIfLess = CheckIndex + LeftoverSize;
444   Записывает в Index значение FreeList[CheckIndex].Start > NodeIndex ? IndexIfLess : Index
448 Объявляет — int ArrayEnd = FMath::Min(Index + Size + 1, FreeList.Num());
449 Цикл с условием — while (Index < ArrayEnd)
451   Если (FreeList[Index].Start < NodeIndex)
453     Выходит из ближайшего цикла или switch — break;
455   Операция — Index++
459 Если (Index < FreeList.Num() && FreeList[Index].End + 1 == NodeIndex)
461   Записывает в FreeList[Index].End значение NodeIndex
464   Если (FreeList[Index - 1].Start - 1 == NodeIndex)
466     Записывает в FreeList[Index - 1].Start значение FreeList[Index].Start
467     Вызывает FreeList.RemoveAt(Index)
469   Завершает вызов без значения
473 Если (FreeList[Index - 1].Start - 1 == NodeIndex)
475   Записывает в FreeList[Index - 1].Start значение NodeIndex
476   Завершает вызов без значения
480 Вызывает FreeList.Insert(FSpan{ NodeIndex , NodeIndex }, Index)
```

<a id="sym-1218952"></a>

## TOctree2::FFreeList::Pop

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 483 · function

```
FNodeIndex TOctree2::FFreeList::Pop()
```

AST · строки 483–498

```
485 Объявляет — FSpan& Span = FreeList.Last();
486 Объявляет — FNodeIndex Index = Span.Start;
487 Вызывает checkSlow(Index != INDEX_NONE)
488 Если (Span.Start == Span.End)
490   Вызывает FreeList.Pop()
491   Возвращает Index
493 Иначе
495   Операция — Span.Start++
496   Возвращает Index
```

<a id="sym-1218953"></a>

## TOctree2::FFreeList::Reset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 500 · function

```
void TOctree2::FFreeList::Reset()
```

AST · строки 500–505

```
502 Вызывает FreeList.Reset(1)
504 Вызывает FreeList.Push(FSpan{ INDEX_NONE, INDEX_NONE })
```

<a id="sym-1218954"></a>

## TOctree2::FFreeList::Num

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 507 · function

```
int TOctree2::FFreeList::Num() const
```

AST · строки 507–511

```
510 Возвращает FreeList.Num() - 1
```

<a id="sym-1218955"></a>

## TOctree2::AllocateEightNodes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 518 · function

```
FNodeIndex TOctree2::AllocateEightNodes()
```

AST · строки 518–533

```
520 Объявляет — FNodeIndex Index = INDEX_NONE;
521 Если (FreeList.Num())
523   Записывает в Index значение (FreeList.Pop() * 8) + 1
525 Иначе
527   Записывает в Index значение TreeNodes.AddDefaulted(8)
528   Вызывает ParentLinks.AddDefaulted()
529   Объявляет — FNodeIndex ElementIndex = TreeElements.AddDefaulted(8);
530   Вызывает checkSlow(Index == ElementIndex)
532 Возвращает Index
```

<a id="sym-1218956"></a>

## TOctree2::FreeEightNodes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 535 · function

```
void TOctree2::FreeEightNodes(FNodeIndex Index)
```

AST · строки 535–546

```
537 Вызывает checkSlow(Index != INDEX_NONE && Index != 0)
538 Цикл — for (int8 i = 0; i < 8; i++)
540   Записывает в TreeNodes[Index + i] значение FNode()
541   Вызывает checkSlow(TreeElements[Index + i].Num() == 0)
543 Записывает в ParentLinks[(Index - 1) / 8] значение INDEX_NONE
545 Вызывает FreeList.Push((Index - 1) / 8)
```

<a id="sym-1218957"></a>

## TOctree2::AddElementInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 548 · function

```
void TOctree2::AddElementInternal(FNodeIndex CurrentNodeIndex,const FOctreeNodeContext & NodeContext,const FBoxCenterAndExtent & ElementBounds,typename TCallTraits<ElementType>::ConstReference Element,ElementArrayType & TempElementStorage)
```

AST · строки 548–598

```
550 Вызывает checkSlow(CurrentNodeIndex != INDEX_NONE)
551 Операция — TreeNodes[CurrentNodeIndex].InclusiveNumElements++
552 Если (TreeNodes[CurrentNodeIndex].IsLeaf())
554   Если (TreeElements[CurrentNodeIndex].Num() + 1 > OctreeSemantics::MaxElementsPerLeaf && NodeContext.Bounds.Extent.X > MinLeafExtent)
556     Записывает в TempElementStorage значение MoveTemp(TreeElements[CurrentNodeIndex])
558     Объявляет — FNodeIndex ChildStartIndex = AllocateEightNodes();
559     Записывает в ParentLinks[(ChildStartIndex - 1) / 8] значение CurrentNodeIndex
560     Записывает в TreeNodes[CurrentNodeIndex].ChildNodes значение ChildStartIndex
561     Записывает в TreeNodes[CurrentNodeIndex].InclusiveNumElements значение 0
563     Перебор — for (typename TCallTraits<ElementType>::ConstReference ChildElement : TempElementStorage)
565       Объявляет — const FBoxCenterAndExtent ChildElementBounds(OctreeSemantics::GetBoundingBox(ChildElement));
566       Вызывает AddElementInternal(CurrentNodeIndex, NodeContext, ChildElementBounds, ChildElement, TempElementStorage)
569     Вызывает TempElementStorage.Reset()
570     Вызывает AddElementInternal(CurrentNodeIndex, NodeContext, ElementBounds, Element, TempElementStorage)
571     Завершает вызов без значения
573   Иначе
575     Объявляет — int ElementIndex = TreeElements[CurrentNodeIndex].Emplace(Element);
577     Вызывает SetElementId(Element, FOctreeElementId2(CurrentNodeIndex, ElementIndex))
578     Завершает вызов без значения
581 Иначе
583   Объявляет — const FOctreeChildNodeRef ChildRef = NodeContext.GetContainingChild(ElementBounds);
584   Если (ChildRef.IsNULL())
586     Объявляет — int ElementIndex = TreeElements[CurrentNodeIndex].Emplace(Element);
587     Вызывает SetElementId(Element, FOctreeElementId2(CurrentNodeIndex, ElementIndex))
588     Завершает вызов без значения
590   Иначе
592     Объявляет — FNodeIndex ChildNodeIndex = TreeNodes[CurrentNodeIndex].ChildNodes + ChildRef.Index;
593     Объявляет — FOctreeNodeContext ChildNodeContext = NodeContext.GetChildContext(ChildRef);
594     Вызывает AddElementInternal(ChildNodeIndex, ChildNodeContext, ElementBounds, Element, TempElementStorage)
595     Завершает вызов без значения
```

<a id="sym-1218958"></a>

## TOctree2::CollapseNodesInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 600 · function

```
void TOctree2::CollapseNodesInternal(FNodeIndex CurrentNodeIndex,ElementArrayType & CollapsedNodeElements)
```

AST · строки 600–618

```
602 Вызывает CollapsedNodeElements.Append(MoveTemp(TreeElements[CurrentNodeIndex]))
603 Вызывает TreeElements[CurrentNodeIndex].Reset()
605 Если (!TreeNodes[CurrentNodeIndex].IsLeaf())
607   Объявляет — FNodeIndex ChildStartIndex = TreeNodes[CurrentNodeIndex].ChildNodes;
608   Цикл — for (int8 i = 0; i < 8; i++)
610     Вызывает CollapseNodesInternal(ChildStartIndex + i, CollapsedNodeElements)
614   Записывает в TreeNodes[CurrentNodeIndex].ChildNodes значение INDEX_NONE
616   Вызывает FreeEightNodes(ChildStartIndex)
```

<a id="sym-1218959"></a>

## TOctree2::FindNodesWithPredicateInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 621 · function

```
void TOctree2::FindNodesWithPredicateInternal(FNodeIndex ParentNodeIndex,FNodeIndex CurrentNodeIndex,const FOctreeNodeContext & NodeContext,const PredicateFunc & Predicate,const IterateFunc & Func) const
```

AST · строки 621–639

```
623 Если (TreeNodes[CurrentNodeIndex].InclusiveNumElements > 0)
625   Если (Predicate(ParentNodeIndex, CurrentNodeIndex, NodeContext.Bounds))
627     Вызывает Func(ParentNodeIndex, CurrentNodeIndex, NodeContext.Bounds)
629     Если (!TreeNodes[CurrentNodeIndex].IsLeaf())
631       Объявляет — FNodeIndex ChildStartIndex = TreeNodes[CurrentNodeIndex].ChildNodes;
632       Цикл — for (int8 i = 0; i < 8; i++)
634         Вызывает FindNodesWithPredicateInternal(CurrentNodeIndex, ChildStartIndex + i, NodeContext.GetChildContext(FOctreeChildNodeRef(i)), Predicate, Func)
```

<a id="sym-1218960"></a>

## TOctree2::FindElementsWithBoundsTestInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 642 · function

```
void TOctree2::FindElementsWithBoundsTestInternal(FNodeIndex CurrentNodeIndex,const FOctreeNodeContext & NodeContext,const FBoxCenterAndExtent & BoxBounds,const IterateFunc & Func) const
```

AST · строки 642–667

```
644 Если (TreeNodes[CurrentNodeIndex].InclusiveNumElements > 0)
646   Перебор — for (typename TCallTraits<ElementType>::ConstReference Element : TreeElements[CurrentNodeIndex])
648     Если (Intersect(OctreeSemantics::GetBoundingBox(Element), BoxBounds))
650       Вызывает Func(Element)
654   Если (!TreeNodes[CurrentNodeIndex].IsLeaf())
656     Объявляет — const FOctreeChildNodeSubset IntersectingChildSubset = NodeContext.GetIntersectingChildren(BoxBounds);
657     Объявляет — FNodeIndex ChildStartIndex = TreeNodes[CurrentNodeIndex].ChildNodes;
658     Цикл — for (int8 i = 0; i < 8; i++)
660       Если (IntersectingChildSubset.Contains(FOctreeChildNodeRef(i)))
662         Вызывает FindElementsWithBoundsTestInternal(ChildStartIndex + i, NodeContext.GetChildContext(FOctreeChildNodeRef(i)), BoxBounds, Func)
```

<a id="sym-1218961"></a>

## TOctree2::FindFirstElementWithBoundsTestInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 670 · function

```
FOctreeElementId2 TOctree2::FindFirstElementWithBoundsTestInternal(FNodeIndex CurrentNodeIndex,const FOctreeNodeContext & NodeContext,const FBoxCenterAndExtent & BoxBounds,const IterateFunc & Func) const
```

AST · строки 670–706

```
672 Если (TreeNodes[CurrentNodeIndex].InclusiveNumElements > 0)
674   Цикл — for (int Index = 0; Index < TreeElements[CurrentNodeIndex].Num(); Index++)
676     Объявляет — typename TCallTraits<ElementType>::ConstReference Element = TreeElements[CurrentNodeIndex][Index];
677     Если (Intersect(OctreeSemantics::GetBoundingBox(Element), BoxBounds))
679       Если (!Func(Element))
681         Возвращает FOctreeElementId2(CurrentNodeIndex, Index)
686   Если (!TreeNodes[CurrentNodeIndex].IsLeaf())
688     Объявляет — const FOctreeChildNodeSubset IntersectingChildSubset = NodeContext.GetIntersectingChildren(BoxBounds);
689     Объявляет — FNodeIndex ChildStartIndex = TreeNodes[CurrentNodeIndex].ChildNodes;
690     Цикл — for (int8 i = 0; i < 8; i++)
692       Если (IntersectingChildSubset.Contains(FOctreeChildNodeRef(i)))
694         Объявляет — FOctreeElementId2 FoundIndex = FindFirstElementWithBoundsTestInternal(ChildStartIndex + i, NodeContext.GetChildContext(FOctreeChildNodeRef(i)), BoxBounds, Func);
695         Если (FoundIndex.IsValidId())
697           Возвращает FoundIndex
705 Возвращает FOctreeElementId2()
```

<a id="sym-1218962"></a>

## TOctree2::FindNearbyElementsInternal

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 709 · function

```
void TOctree2::FindNearbyElementsInternal(FNodeIndex CurrentNodeIndex,const FOctreeNodeContext & NodeContext,const FBoxCenterAndExtent & BoxBounds,const IterateFunc & Func) const
```

AST · строки 709–742

```
711 Если (TreeNodes[CurrentNodeIndex].InclusiveNumElements > 0)
713   Цикл — for (int Index = 0; Index < TreeElements[CurrentNodeIndex].Num(); Index++)
715     Вызывает Func(TreeElements[CurrentNodeIndex][Index])
718   Если (!TreeNodes[CurrentNodeIndex].IsLeaf())
721     Объявляет — FOctreeChildNodeRef ChildRef = NodeContext.GetContainingChild(BoxBounds);
722     Если (!ChildRef.IsNULL())
724       Объявляет — FNodeIndex ChildStartIndex = TreeNodes[CurrentNodeIndex].ChildNodes;
726       Если (TreeNodes[ChildStartIndex + ChildRef.Index].InclusiveNumElements > 0)
728         Вызывает FindNearbyElementsInternal(ChildStartIndex + ChildRef.Index, NodeContext.GetChildContext(ChildRef), BoxBounds, Func)
732       Иначе
734         Цикл — for (int8 i = 0; i < 8; i++)
736           Вызывает FindNearbyElementsInternal(ChildStartIndex + i, NodeContext.GetChildContext(FOctreeChildNodeRef(i)), BoxBounds, Func)
```

<a id="sym-1218963"></a>

## TOctree2::GetNumNodes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 745 · function

```
int32 TOctree2::GetNumNodes() const
```

Возвращает результат TreeNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–748

```
747 Возвращает TreeNodes.Num()
```

<a id="sym-1218964"></a>

## TOctree2::FindAllElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 755 · function

```
void TOctree2::FindAllElements(const IterateAllElementsFunc & Func) const
```

AST · строки 755–764

```
757 Перебор — for (const ElementArrayType& Elements : TreeElements)
759   Перебор — for (typename TCallTraits<ElementType>::ConstReference Element : Elements)
761     Вызывает Func(Element)
```

<a id="sym-1218965"></a>

## TOctree2::FindNodesWithPredicate

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 772 · function

```
void TOctree2::FindNodesWithPredicate(const PredicateFunc & Predicate,const IterateFunc & Func) const
```

Передаёт управление FindNodesWithPredicateInternal с аргументами INDEX_NONE, 0, RootNodeContext, Predicate, Func. Сам вызов записан как отдельная инструкция.

AST · строки 772–775

```
774 Вызывает FindNodesWithPredicateInternal(INDEX_NONE, 0, RootNodeContext, Predicate, Func)
```

<a id="sym-1218966"></a>

## TOctree2::FindElementsWithPredicate

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 783 · function

```
void TOctree2::FindElementsWithPredicate(const PredicateFunc & Predicate,const IterateFunc & Func) const
```

AST · строки 783–792

```
785 Вызывает FindNodesWithPredicateInternal(INDEX_NONE, 0, RootNodeContext, Predicate, [&Func, this](FNodeIndex /*ParentNodeIndex*/, FNodeIndex NodeIndex, const FBoxCenterAndExtent& /*NodeBounds*/ ) { for (typename TCallTraits<ElementType>::ConstReference Element : TreeElements[NodeIndex]) { Func(NodeIndex, Element); } })
```

<a id="sym-1218967"></a>

## TOctree2::FindElementsWithPredicate::__anon47b9b66c0502

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 786 · function

```
TOctree2::FindElementsWithPredicate::__anon47b9b66c0502(FNodeIndex , FNodeIndex NodeIndex, const FBoxCenterAndExtent& )
```

Лямбда AST · строки 786–791

```
785 Захват лямбды — [&Func, this]
787 Перебор — for (typename TCallTraits<ElementType>::ConstReference Element : TreeElements[NodeIndex])
789   Вызывает Func(NodeIndex, Element)
```

<a id="sym-1218968"></a>

## TOctree2::FindElementsWithBoundsTest

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 800 · function

```
void TOctree2::FindElementsWithBoundsTest(const FBoxCenterAndExtent & BoxBounds,const IterateBoundsFunc & Func) const
```

Передаёт управление FindElementsWithBoundsTestInternal с аргументами 0, RootNodeContext, BoxBounds, Func. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает FindElementsWithBoundsTestInternal(0, RootNodeContext, BoxBounds, Func)
```

<a id="sym-1218969"></a>

## TOctree2::FindFirstElementWithBoundsTest

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 812 · function

```
FOctreeElementId2 TOctree2::FindFirstElementWithBoundsTest(const FBoxCenterAndExtent & BoxBounds,const IterateBoundsFunc & Func) const
```

Возвращает результат FindFirstElementWithBoundsTestInternal с аргументами 0, RootNodeContext, BoxBounds, Func. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает FindFirstElementWithBoundsTestInternal(0, RootNodeContext, BoxBounds, Func)
```

<a id="sym-1218970"></a>

## TOctree2::FindNearbyElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 823 · function

```
void TOctree2::FindNearbyElements(const FVector & Position,const IterateBoundsFunc & Func) const
```

AST · строки 823–826

```
825 Вызывает FindNearbyElementsInternal(0, RootNodeContext, FBoxCenterAndExtent(Position, FVector::ZeroVector), Func)
```

<a id="sym-1218971"></a>

## TOctree2::AddElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 833 · function

```
void TOctree2::AddElement(typename TCallTraits<ElementType>::ConstReference Element)
```

AST · строки 833–838

```
835 Объявляет — ElementArrayType TempElementStorage;
836 Объявляет — const FBoxCenterAndExtent ElementBounds(OctreeSemantics::GetBoundingBox(Element));
837 Вызывает AddElementInternal(0, RootNodeContext, ElementBounds, Element, TempElementStorage)
```

<a id="sym-1218972"></a>

## TOctree2::RemoveElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 844 · function

```
void TOctree2::RemoveElement(FOctreeElementId2 ElementId)
```

AST · строки 844–897

```
846 Вызывает checkSlow(ElementId.IsValidId())
849 Вызывает TreeElements[ElementId.NodeIndex].RemoveAtSwap(ElementId.ElementIndex, EAllowShrinking::No)
851 Если (ElementId.ElementIndex < TreeElements[ElementId.NodeIndex].Num())
854   Вызывает SetElementId(TreeElements[ElementId.NodeIndex][ElementId.ElementIndex], ElementId)
857 Объявляет — FNodeIndex CollapseNodeIndex = INDEX_NONE;
861 Объявляет — FNodeIndex NodeIndex = ElementId.NodeIndex;
862 Цикл с условием — while (true)
864   Операция — TreeNodes[NodeIndex].InclusiveNumElements--
865   Если (TreeNodes[NodeIndex].InclusiveNumElements < OctreeSemantics::MinInclusiveElementsPerNode)
867     Записывает в CollapseNodeIndex значение NodeIndex
870   Если (NodeIndex == 0)
872     Выходит из ближайшего цикла или switch — break;
875   Записывает в NodeIndex значение ParentLinks[(NodeIndex - 1) / 8]
880 Если (CollapseNodeIndex != INDEX_NONE && !TreeNodes[CollapseNodeIndex].IsLeaf())
882   Если (TreeElements[CollapseNodeIndex].Num() < (int32)TreeNodes[CollapseNodeIndex].InclusiveNumElements)
884     Объявляет — ElementArrayType TempElementStorage;
885     Вызывает TempElementStorage.Reserve(TreeNodes[CollapseNodeIndex].InclusiveNumElements)
887     Вызывает CollapseNodesInternal(CollapseNodeIndex, TempElementStorage)
888     Записывает в TreeElements[CollapseNodeIndex] значение MoveTemp(TempElementStorage)
890     Цикл — for (int ElementIndex = 0; ElementIndex < TreeElements[CollapseNodeIndex].Num(); ElementIndex++)
893       Вызывает SetElementId(TreeElements[CollapseNodeIndex][ElementIndex], FOctreeElementId2(CollapseNodeIndex, ElementIndex))
```

<a id="sym-1218973"></a>

## TOctree2::Destroy

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 902 · function

```
void TOctree2::Destroy()
```

AST · строки 902–910

```
904 Вызывает TreeNodes.Reset(1)
905 Вызывает TreeElements.Reset(1)
906 Вызывает FreeList.Reset()
907 Вызывает ParentLinks.Reset()
908 Вызывает TreeNodes.AddDefaulted()
909 Вызывает TreeElements.AddDefaulted()
```

<a id="sym-1218974"></a>

## TOctree2::GetElementById

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 913 · function

```
ElementType & TOctree2::GetElementById(FOctreeElementId2 ElementId)
```

Границы Ctags · строки 913–916

```
915 Возвращает TreeElements[ElementId.NodeIndex][ElementId.ElementIndex]
```

<a id="sym-1218975"></a>

## TOctree2::GetElementById

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 919 · function

```
const ElementType & TOctree2::GetElementById(FOctreeElementId2 ElementId) const
```

Границы Ctags · строки 919–922

```
921 Возвращает TreeElements[ElementId.NodeIndex][ElementId.ElementIndex]
```

<a id="sym-1218976"></a>

## TOctree2::IsValidElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 928 · function

```
bool TOctree2::IsValidElementId(FOctreeElementId2 ElementId) const
```

AST · строки 928–931

```
930 Возвращает ElementId.IsValidId() && ElementId.ElementIndex < TreeElements[ElementId.NodeIndex].Num()
```

<a id="sym-1218977"></a>

## TOctree2::GetElementsForNode

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 937 · function

```
TArrayView<const ElementType> TOctree2::GetElementsForNode(FNodeIndex NodeIndex) const
```

Возвращает результат индексирования TreeElements значением NodeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа TreeElements.

AST · строки 937–940

```
939 Возвращает TreeElements[NodeIndex]
```

<a id="sym-1218978"></a>

## TOctree2::DumpStats

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 943 · function

```
void TOctree2::DumpStats() const
```

AST · строки 943–984

```
945 Объявляет — int32 NumNodes = 0;
946 Объявляет — int32 NumLeaves = 0;
947 Объявляет — int32 NumElements = 0;
948 Объявляет — int32 MaxElementsPerNode = 0;
949 Объявляет — TArray<int32> NodeElementDistribution;
951 Вызывает FindNodesWithPredicateInternal(INDEX_NONE, 0, RootNodeContext, [](FNodeIndex /*ParentNodeIndex*/, FNodeIndex /*NodeIndex*/, const FBoxCenterAndExtent&) { return true; }, [&, this](FNodeIndex /*ParentNodeIndex*/, FNodeIndex NodeIndex, const FBoxCenterAndExtent&) { const int32 CurrentNodeElementCount = GetElementsForNode(NodeIndex).Num(); NumNodes++; if (TreeNodes[NodeIndex].IsLeaf()) { NumLeaves++; } NumElements += CurrentNodeElementCount; MaxElementsPerNode = FMath::Max(MaxElementsPerNode, CurrentNodeElementCount); if (CurrentNodeElementCount >= NodeElementDistribution.Num()) { NodeElementDistribution.AddZeroed(CurrentNodeElementCount - NodeElementDistribution.Num() + 1); } NodeElementDistribution[CurrentNodeElementCount]++; })
971 Вызывает UE_LOGF(LogGenericOctree, Log, "Octree overview:")
972 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i nodes", NumNodes)
973 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i leaves", NumLeaves)
974 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i elements", NumElements)
975 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i >= elements per node", MaxElementsPerNode)
976 Вызывает UE_LOGF(LogGenericOctree, Log, "Octree node element distribution:")
977 Цикл — for (int32 i = 0; i < NodeElementDistribution.Num(); i++)
979   Если (NodeElementDistribution[i] > 0)
981     Вызывает UE_LOGF(LogGenericOctree, Log, "\tElements: %3i, Nodes: %3i", i, NodeElementDistribution[i])
```

<a id="sym-1218979"></a>

## TOctree2::DumpStats::__anon47b9b66c0602

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 951 · function

```
TOctree2::DumpStats::__anon47b9b66c0602(FNodeIndex , FNodeIndex , const FBoxCenterAndExtent&)
```

Лямбда AST · строки 951–951

```
951 Захват лямбды — []
951 Возвращает true
```

<a id="sym-1218980"></a>

## TOctree2::DumpStats::__anon47b9b66c0702

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 952 · function

```
TOctree2::DumpStats::__anon47b9b66c0702(FNodeIndex , FNodeIndex NodeIndex, const FBoxCenterAndExtent&)
```

Лямбда AST · строки 952–969

```
951 Захват лямбды — [&, this]
953 Объявляет — const int32 CurrentNodeElementCount = GetElementsForNode(NodeIndex).Num();
955 Операция — NumNodes++
956 Если (TreeNodes[NodeIndex].IsLeaf())
958   Операция — NumLeaves++
961 Обновляет NumElements операцией += с CurrentNodeElementCount
962 Записывает в MaxElementsPerNode значение FMath::Max(MaxElementsPerNode, CurrentNodeElementCount)
964 Если (CurrentNodeElementCount >= NodeElementDistribution.Num())
966   Вызывает NodeElementDistribution.AddZeroed(CurrentNodeElementCount - NodeElementDistribution.Num() + 1)
968 Операция — NodeElementDistribution[CurrentNodeElementCount]++
```

<a id="sym-1218981"></a>

## TOctree2::GetSizeBytes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 986 · function

```
SIZE_T TOctree2::GetSizeBytes() const
```

AST · строки 986–992

```
988 Объявляет — SIZE_T TotalSizeBytes = TreeNodes.GetAllocatedSize();
989 Обновляет TotalSizeBytes операцией += с TreeElements.GetAllocatedSize()
990 Обновляет TotalSizeBytes операцией += с TreeNodes[0].InclusiveNumElements * sizeof(ElementType)
991 Возвращает TotalSizeBytes
```

<a id="sym-1218982"></a>

## TOctree2::GetNodeLevelExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 994 · function

```
FReal TOctree2::GetNodeLevelExtent(int32 Level) const
```

AST · строки 994–998

```
996 Объявляет — const int32 ClampedLevel = FMath::Clamp<uint32>(Level, 0, OctreeSemantics::MaxNodeDepth);
997 Возвращает RootNodeContext.Bounds.Extent.X * FMath::Pow((1.0f + 1.0f / (FReal)FOctreeNodeContext::LoosenessDenominator) / 2.0f, FReal(ClampedLevel))
```

<a id="sym-1218983"></a>

## TOctree2::GetRootBounds

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1000 · function

```
FBoxCenterAndExtent TOctree2::GetRootBounds() const
```

AST · строки 1000–1003

```
1002 Возвращает RootNodeContext.Bounds
```

<a id="sym-1218984"></a>

## TOctree2::ShrinkElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1005 · function

```
void TOctree2::ShrinkElements()
```

AST · строки 1005–1011

```
1007 Перебор — for (ElementArrayType& Elements : TreeElements)
1009   Вызывает Elements.Shrink()
```

<a id="sym-1218985"></a>

## TOctree2::ApplyOffset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1019 · function

```
void TOctree2::ApplyOffset(const FVector & InOffset,bool bGlobalOctree=false)
```

AST · строки 1019–1040

```
1021 Объявляет — ElementArrayType TempElementStorage;
1022 Вызывает TempElementStorage.Reserve(TreeNodes[0].InclusiveNumElements)
1025 Вызывает CollapseNodesInternal(0, TempElementStorage)
1026 Вызывает checkSlow(TreeNodes[0].IsLeaf())
1027 Вызывает Destroy()
1029 Если (!bGlobalOctree)
1031   Обновляет RootNodeContext.Bounds.Center операцией += с FVector4(InOffset, 0.0f)
1035 Перебор — for (ElementType& Element : TempElementStorage)
1037   Вызывает OctreeSemantics::ApplyOffset(Element, InOffset)
1038   Вызывает AddElement(Element)
```

<a id="sym-1218986"></a>

## TOctree2::TOctree2

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1043 · function

```
TOctree2::TOctree2(const FVector & InOrigin,FVector::FReal InExtent)
```

AST · строки 1043–1049

```
1044 Инициализирует — : RootNodeContext(FBoxCenterAndExtent(InOrigin, FVector(InExtent, InExtent, InExtent)), 0, 0) , MinLeafExtent(InExtent* FMath::Pow((1.0f + 1.0f / (FReal)FOctreeNodeContext::LoosenessDenominator) / 2.0f, FReal(OctreeSemantics::MaxNodeDepth)))
1047 Вызывает TreeNodes.AddDefaulted()
1048 Вызывает TreeElements.AddDefaulted()
```

<a id="sym-1218987"></a>

## TOctree2::TOctree2

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1052 · function

```
TOctree2::TOctree2()
```

AST · строки 1052–1056

```
1054 Вызывает TreeNodes.AddDefaulted()
1055 Вызывает TreeElements.AddDefaulted()
```

<a id="sym-1218988"></a>

## TOctree2::COctreeSemanticsV2::Requires

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1065 · prototype

```
decltype(Semantics::SetElementId (OctreeInstance,Element,Id)) TOctree2::COctreeSemanticsV2::Requires(typename Semantics::FOctree & OctreeInstance,const ElementType & Element,FOctreeElementId2 Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1218989"></a>

## TOctree2::SetOctreeSemanticsElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1071 · function

```
void TOctree2::SetOctreeSemanticsElementId(const ElementType & Element,FOctreeElementId2 Id)
```

AST · строки 1071–1081

```
1073 Если (TModels_V<COctreeSemanticsV2, Semantics>)
1075   Вызывает Semantics::SetElementId(static_cast<typename Semantics::FOctree&>(*this), Element, Id)
1077 Иначе
1079   Вызывает Semantics::SetElementId(Element, Id)
```

<a id="sym-1218990"></a>

## TOctree2::SetElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1085 · function

```
void TOctree2::SetElementId(const ElementType & Element,FOctreeElementId2 Id)
```

AST · строки 1085–1088

```
1087 Вызывает SetOctreeSemanticsElementId<OctreeSemantics>(Element, Id)
```

<a id="sym-1218991"></a>

## TOctree_DEPRECATED::FNode::FNode

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1109 · function

```
TOctree_DEPRECATED::FNode::FNode(const FNode * InParent)
```

AST · строки 1109–1118

```
1110 Инициализирует — : Parent(InParent) , InclusiveNumElements(0) , bIsLeaf(true)
1114 Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
```

<a id="sym-1218992"></a>

## TOctree_DEPRECATED::FNode::~FNode

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1121 · function

```
TOctree_DEPRECATED::FNode::~FNode()
```

AST · строки 1121–1127

```
1123 Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
```

<a id="sym-1218993"></a>

## TOctree_DEPRECATED::FNode::GetElementIt

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1130 · function

```
UE_FORCEINLINE_HINT ElementConstIt TOctree_DEPRECATED::FNode::GetElementIt() const
```

Возвращает результат ElementConstIt с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1133

```
1132 Возвращает ElementConstIt(Elements)
```

<a id="sym-1218994"></a>

## TOctree_DEPRECATED::FNode::IsLeaf

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1134 · function

```
UE_FORCEINLINE_HINT bool TOctree_DEPRECATED::FNode::IsLeaf() const
```

AST · строки 1134–1137

```
1136 Возвращает bIsLeaf
```

<a id="sym-1218995"></a>

## TOctree_DEPRECATED::FNode::HasChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1138 · function

```
UE_FORCEINLINE_HINT bool TOctree_DEPRECATED::FNode::HasChild(FOctreeChildNodeRef ChildRef) const
```

AST · строки 1138–1141

```
1140 Возвращает Children[ChildRef.Index] != NULL && Children[ChildRef.Index]->InclusiveNumElements > 0
```

<a id="sym-1218996"></a>

## TOctree_DEPRECATED::FNode::GetChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1142 · function

```
UE_FORCEINLINE_HINT FNode * TOctree_DEPRECATED::FNode::GetChild(FOctreeChildNodeRef ChildRef) const
```

Возвращает результат индексирования Children значением ChildRef.Index. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 1142–1145

```
1144 Возвращает Children[ChildRef.Index]
```

<a id="sym-1218997"></a>

## TOctree_DEPRECATED::FNode::GetElementCount

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1146 · function

```
UE_FORCEINLINE_HINT int32 TOctree_DEPRECATED::FNode::GetElementCount() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1146–1149

```
1148 Возвращает Elements.Num()
```

<a id="sym-1218998"></a>

## TOctree_DEPRECATED::FNode::GetInclusiveElementCount

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1150 · function

```
UE_FORCEINLINE_HINT int32 TOctree_DEPRECATED::FNode::GetInclusiveElementCount() const
```

AST · строки 1150–1153

```
1152 Возвращает InclusiveNumElements
```

<a id="sym-1218999"></a>

## TOctree_DEPRECATED::FNode::GetElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1154 · function

```
UE_FORCEINLINE_HINT const ElementArrayType & TOctree_DEPRECATED::FNode::GetElements() const
```

Границы Ctags · строки 1154–1157

```
1156 Возвращает Elements
```

<a id="sym-1219000"></a>

## TOctree_DEPRECATED::FNode::ShrinkElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1158 · function

```
void TOctree_DEPRECATED::FNode::ShrinkElements()
```

AST · строки 1158–1168

```
1160 Вызывает Elements.Shrink()
1161 Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
```

