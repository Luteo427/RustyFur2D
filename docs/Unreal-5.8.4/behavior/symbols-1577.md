# Записи 1576001–1577000

[По модулям](README.md) · [Предыдущий том](symbols-1576.md) · [Следующий том](symbols-1578.md)

<a id="sym-1576001"></a>

## uLang::STextRange::IsInRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 108 · function

```
bool uLang::STextRange::IsInRange(const STextPosition & Position) const
```

AST · строки 108–108

```
108 Возвращает _Begin <= Position && Position < _End
```

<a id="sym-1576002"></a>

## uLang::STextRange::IsInRangeInclusive

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 109 · function

```
bool uLang::STextRange::IsInRangeInclusive(const STextPosition & Position) const
```

AST · строки 109–109

```
109 Возвращает _Begin <= Position && Position <= _End
```

<a id="sym-1576003"></a>

## uLang::STextRange::operator |

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 114 · function

```
STextRange uLang::STextRange::operator |(const STextRange & Other) const
```

Возвращает результат STextRange с аргументами  _Begin < Other._Begin ? _Begin : Other._Begin, _End > Other._End ? _End : Other._End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–119

```
116 Возвращает STextRange( _Begin < Other._Begin ? _Begin : Other._Begin, _End > Other._End ? _End : Other._End)
```

<a id="sym-1576004"></a>

## uLang::STextRange::operator |=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/TextRange.h, строка 122 · function

```
STextRange & uLang::STextRange::operator |=(const STextRange & Other)
```

Границы Ctags · строки 122–135

```
124 Если (Other._Begin < _Begin)
126   Записывает в _Begin значение Other._Begin
129 Если (Other._End > _End)
131   Записывает в _End значение Other._End
134 Возвращает *this
```

<a id="sym-1576005"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 26 · function

```
uLang::TUTF8String::TUTF8String()
```

AST · строки 26–26

```
26 Инициализирует — : AllocatorType(DefaultInit)
26 Пустое тело функции.
```

<a id="sym-1576006"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 27 · prototype

```
uLang::TUTF8String::TUTF8String(const char * NullTerminatedString,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576061)

<a id="sym-1576007"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 28 · prototype

```
uLang::TUTF8String::TUTF8String(const CUTF8StringView & StringView,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576062)

<a id="sym-1576008"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 30 · prototype

```
uLang::TUTF8String::TUTF8String(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576063)

<a id="sym-1576009"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 31 · prototype

```
uLang::TUTF8String::TUTF8String(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,va_list FormatterArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576064)

<a id="sym-1576010"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 33 · prototype

```
uLang::TUTF8String::TUTF8String(size_t ByteLength,InitializerFunctorType && InitializerFunctor,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576065)

<a id="sym-1576011"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 34 · prototype

```
uLang::TUTF8String::TUTF8String(const TUTF8String & Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576066)

<a id="sym-1576012"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 36 · prototype

```
uLang::TUTF8String::TUTF8String(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576067)

<a id="sym-1576013"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 37 · prototype

```
uLang::TUTF8String::TUTF8String(TUTF8String && Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576068)

<a id="sym-1576014"></a>

## uLang::TUTF8String::~TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 39 · function

```
uLang::TUTF8String::~TUTF8String()
```

AST · строки 39–39

```
39 Если (_String._Begin)
39   Вызывает Release()
```

<a id="sym-1576015"></a>

## uLang::TUTF8String::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 40 · function

```
void uLang::TUTF8String::Reset()
```

AST · строки 40–40

```
40 Если (_String._Begin)
40   Вызывает Release()
40   Вызывает _String.Reset()
```

<a id="sym-1576016"></a>

## uLang::TUTF8String::Empty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 41 · function

```
void uLang::TUTF8String::Empty()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает Reset()
```

<a id="sym-1576017"></a>

## uLang::TUTF8String::Resize

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 42 · function

```
UTF8Char * uLang::TUTF8String::Resize(int32_t NewByteLen)
```

Возвращает результат Reallocate с аргументами NewByteLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Reallocate(NewByteLen)
```

<a id="sym-1576018"></a>

## uLang::TUTF8String::ByteLen

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 46 · function

```
int32_t uLang::TUTF8String::ByteLen() const
```

Возвращает результат _String.ByteLen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает _String.ByteLen()
```

<a id="sym-1576019"></a>

## uLang::TUTF8String::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 47 · function

```
bool uLang::TUTF8String::IsEmpty() const
```

Возвращает результат _String.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _String.IsEmpty()
```

<a id="sym-1576020"></a>

## uLang::TUTF8String::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 48 · function

```
bool uLang::TUTF8String::IsFilled() const
```

Возвращает результат _String.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает _String.IsFilled()
```

<a id="sym-1576021"></a>

## uLang::TUTF8String::AsUTF8

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 49 · function

```
const UTF8Char * uLang::TUTF8String::AsUTF8() const
```

AST · строки 49–49

```
49 Возвращает _String._Begin ? _String._Begin : (const UTF8Char*)""
```

<a id="sym-1576022"></a>

## uLang::TUTF8String::AsCString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 50 · function

```
const char * uLang::TUTF8String::AsCString() const
```

AST · строки 50–50

```
50 Возвращает _String._Begin ? (char*)_String._Begin : ""
```

<a id="sym-1576023"></a>

## uLang::TUTF8String::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 51 · function

```
const char * uLang::TUTF8String::operator *() const
```

AST · строки 51–51

```
51 Возвращает _String._Begin ? (char*)_String._Begin : ""
```

<a id="sym-1576024"></a>

## uLang::TUTF8String::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 54 · function

```
const UTF8Char & uLang::TUTF8String::operator [](int32_t ByteIndex) const
```

Границы Ctags · строки 54–58

```
56 Вызывает ULANG_ASSERTF(ByteIndex >= 0 && _String._Begin + ByteIndex < _String._End, "Invalid index: Index=%i, ByteLen()=%i", ByteIndex, ByteLen())
57 Возвращает _String._Begin[ByteIndex]
```

<a id="sym-1576025"></a>

## uLang::TUTF8String::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 63 · function

```
bool uLang::TUTF8String::operator ==(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _String и правого операнда Other._String.

AST · строки 63–63

```
63 Возвращает _String == Other._String
```

<a id="sym-1576026"></a>

## uLang::TUTF8String::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 65 · function

```
bool uLang::TUTF8String::operator !=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _String и правого операнда Other._String.

AST · строки 65–65

```
65 Возвращает _String != Other._String
```

<a id="sym-1576027"></a>

## uLang::TUTF8String::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 67 · function

```
bool uLang::TUTF8String::operator <(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор < для левого операнда _String и правого операнда Other._String.

AST · строки 67–67

```
67 Возвращает _String < Other._String
```

<a id="sym-1576028"></a>

## uLang::TUTF8String::operator <=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 69 · function

```
bool uLang::TUTF8String::operator <=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор <= для левого операнда _String и правого операнда Other._String.

AST · строки 69–69

```
69 Возвращает _String <= Other._String
```

<a id="sym-1576029"></a>

## uLang::TUTF8String::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 71 · function

```
bool uLang::TUTF8String::operator >(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор > для левого операнда _String и правого операнда Other._String.

AST · строки 71–71

```
71 Возвращает _String > Other._String
```

<a id="sym-1576030"></a>

## uLang::TUTF8String::operator >=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 73 · function

```
bool uLang::TUTF8String::operator >=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор >= для левого операнда _String и правого операнда Other._String.

AST · строки 73–73

```
73 Возвращает _String >= Other._String
```

<a id="sym-1576031"></a>

## uLang::TUTF8String::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 74 · function

```
bool uLang::TUTF8String::operator ==(const CUTF8StringView & StringView) const
```

Результат определяет оператор == для левого операнда _String и правого операнда StringView.

AST · строки 74–74

```
74 Возвращает _String == StringView
```

<a id="sym-1576032"></a>

## uLang::TUTF8String::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 75 · function

```
bool uLang::TUTF8String::operator !=(const CUTF8StringView & StringView) const
```

Результат определяет оператор != для левого операнда _String и правого операнда StringView.

AST · строки 75–75

```
75 Возвращает _String != StringView
```

<a id="sym-1576033"></a>

## uLang::TUTF8String::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 79 · prototype

```
TUTF8String & uLang::TUTF8String::operator =(const TUTF8String & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576034"></a>

## uLang::TUTF8String::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 80 · prototype

```
TUTF8String & uLang::TUTF8String::operator =(TUTF8String && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576035"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 83 · prototype

```
TUTF8String & uLang::TUTF8String::operator +=(const CUTF8StringView & OtherStringView)
```

Комментарий исходника

```
Append
```

<a id="sym-1576036"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 85 · prototype

```
TUTF8String & uLang::TUTF8String::operator +=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576037"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 86 · prototype

```
TUTF8String & uLang::TUTF8String::operator +=(const char * OtherNullTerminatedString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576038"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 88 · prototype

```
TUTF8String uLang::TUTF8String::operator +(const CUTF8StringView & OtherStringView) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1576039"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 90 · prototype

```
TUTF8String uLang::TUTF8String::operator +(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1576040"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 91 · prototype

```
TUTF8String uLang::TUTF8String::operator +(const char * OtherNullTerminatedString) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1576041"></a>

## uLang::TUTF8String::operator const CUTF8StringView&

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 95 · function

```
uLang::TUTF8String::operator const CUTF8StringView&() const
```

Границы Ctags · строки 95–95

```
95 Возвращает _String
```

<a id="sym-1576042"></a>

## uLang::TUTF8String::ToStringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 96 · function

```
const CUTF8StringView & uLang::TUTF8String::ToStringView() const
```

Границы Ctags · строки 96–96

```
96 Возвращает _String
```

<a id="sym-1576043"></a>

## uLang::TUTF8String::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 100 · function

```
CUTF8StringView::UnicodeConstIterator uLang::TUTF8String::begin() const
```

Возвращает результат _String.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает _String.begin()
```

<a id="sym-1576044"></a>

## uLang::TUTF8String::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 101 · function

```
CUTF8StringView::UnicodeConstIterator uLang::TUTF8String::end() const
```

Возвращает результат _String.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает _String.end()
```

<a id="sym-1576045"></a>

## uLang::TUTF8String::Replace

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 105 · function

```
TUTF8String uLang::TUTF8String::Replace(UTF8Char Old,UTF8Char New) const
```

AST · строки 105–114

```
107 Возвращает TUTF8String(ByteLen(), [this, Old, New](UTF8Char* Memory) { for (const UTF8Char* OldCh = _String._Begin; OldCh < _String._End; ++OldCh) { *Memory++ = (*OldCh == Old) ? New : *OldCh; } })
```

<a id="sym-1576046"></a>

## uLang::TUTF8String::Replace::__anon6dfbe9e70102

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 108 · function

```
uLang::TUTF8String::Replace::__anon6dfbe9e70102(UTF8Char* Memory)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — [this, Old, New]
109 Цикл — for (const UTF8Char* OldCh = _String._Begin; OldCh < _String._End; ++OldCh)
111   Записывает в *Memory++ значение (*OldCh == Old) ? New : *OldCh
```

<a id="sym-1576047"></a>

## uLang::TUTF8String::Replace

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 116 · function

```
TUTF8String uLang::TUTF8String::Replace(const CUTF8StringView & Old,const CUTF8StringView & New) const
```

AST · строки 116–182

```
119 Если (IsEmpty() || Old.IsEmpty())
121   Возвращает *this
124 Объявляет — TUTF8String Result(NoInit, GetAllocator());
125 Вызывает Result.AllocateUninitialized(ByteLen() * 2)
126 Объявляет — UTF8Char* DstChar = const_cast<UTF8Char*>(Result._String._Begin);
129 Объявляет — const UTF8Char* BeginChar = _String._Begin;
130 Объявляет — const UTF8Char* EndChar = _String._End - Old.ByteLen();
131 Цикл — for (const UTF8Char* ThisChar = BeginChar; ThisChar <= EndChar; ++ThisChar)
133   Объявляет — const UTF8Char* SubChar = ThisChar;
134   Цикл — for (const UTF8Char* OldChar = Old._Begin; OldChar < Old._End; ++OldChar, ++SubChar)
136     Если (*SubChar != *OldChar)
138       Переходит к метке — goto Continue;
147   Объявляет — intptr_t BytesNeeded = (ThisChar - BeginChar + New.ByteLen()) + (_String._End - SubChar);
148   Если (DstChar + BytesNeeded > Result._String._End)
151     Объявляет — intptr_t DstOffset = DstChar - Result._String._Begin;
152     Записывает в Result._String._End значение DstChar
153     Вызывает Result.Reallocate(Result.ByteLen() * 2 + BytesNeeded)
154     Записывает в DstChar значение const_cast<UTF8Char*>(Result._String._Begin + DstOffset)
159   Вызывает ::memcpy(DstChar, BeginChar, ThisChar - BeginChar)
160   Обновляет DstChar операцией += с (ThisChar - BeginChar)
161   Если (New.ByteLen())
163     Вызывает ::memcpy(DstChar, New._Begin, New.ByteLen())
165   Обновляет DstChar операцией += с New.ByteLen()
168   Записывает в BeginChar значение ThisChar = SubChar
169   Операция — --ThisChar
171   Операция — Continue:;
176 Вызывает ::memcpy(DstChar, BeginChar, _String._End - BeginChar)
177 Обновляет DstChar операцией += с (_String._End - BeginChar)
180 Вызывает Result.Reallocate(DstChar - Result._String._Begin)
181 Возвращает Result
```

<a id="sym-1576048"></a>

## uLang::TUTF8String::GetEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 184 · prototype

```
const TUTF8String & uLang::TUTF8String::GetEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1576049"></a>

## uLang::TUTF8String::InputByteIdxToDirectIdx

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 188 · function

```
int32_t uLang::TUTF8String::InputByteIdxToDirectIdx(int32_t InIdx) const
```

Возвращает результат _String.InputByteIdxToDirectIdx с аргументами InIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает _String.InputByteIdxToDirectIdx(InIdx)
```

<a id="sym-1576050"></a>

## uLang::TUTF8String::InputByteIdxSpan

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 189 · function

```
bool uLang::TUTF8String::InputByteIdxSpan(int32_t & InOutIdx,int32_t & InOutSpan) const
```

Возвращает результат _String.InputByteIdxSpan с аргументами InOutIdx, InOutSpan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает _String.InputByteIdxSpan(InOutIdx, InOutSpan)
```

<a id="sym-1576051"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 196 · function

```
uLang::TUTF8String::TUTF8String(ENoInit)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-1576052"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 197 · function

```
uLang::TUTF8String::TUTF8String(ENoInit,const AllocatorType & Allocator)
```

AST · строки 197–197

```
197 Инициализирует — : AllocatorType(Allocator), _String(NoInit)
197 Пустое тело функции.
```

<a id="sym-1576053"></a>

## uLang::TUTF8String::AllocateUninitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 199 · function

```
UTF8Char * uLang::TUTF8String::AllocateUninitialized(size_t ByteLength)
```

AST · строки 199–206

```
201 Объявляет — UTF8Char* Memory = (UTF8Char*)GetAllocator().Allocate(ByteLength + 1);
202 Записывает в _String._Begin значение Memory
203 Записывает в _String._End значение Memory + ByteLength
205 Возвращает Memory
```

<a id="sym-1576054"></a>

## uLang::TUTF8String::Reallocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 208 · function

```
UTF8Char * uLang::TUTF8String::Reallocate(size_t ByteLength)
```

AST · строки 208–238

```
210 Объявляет — size_t OldLength = ByteLen();
212 Объявляет — UTF8Char* NewMemory = (UTF8Char*)GetAllocator().Allocate(ByteLength + 1);
214 Если (ULANG_UNLIKELY(ByteLength < OldLength))
216   Вызывает ::memcpy(NewMemory, _String._Begin, ByteLength)
219   Записывает в NewMemory[ByteLength] значение 0
221 Иначе
223   Если (ULANG_LIKELY(OldLength > 0))
226     Вызывает ::memcpy(NewMemory, _String._Begin, OldLength)
230   Вызывает ::memset(NewMemory + OldLength, 0, (ByteLength + 1) - OldLength)
233 Вызывает Release()
234 Записывает в _String._Begin значение NewMemory
235 Записывает в _String._End значение NewMemory + ByteLength
237 Возвращает NewMemory
```

<a id="sym-1576055"></a>

## uLang::TUTF8String::AllocateInitialized

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 241 · function

```
void uLang::TUTF8String::AllocateInitialized(const UTF8Char * String,size_t ByteLength)
```

AST · строки 241–250

```
243 Объявляет — UTF8Char* Memory = AllocateUninitialized(ByteLength);
245 Если (ByteLength)
247   Вызывает ::memcpy(Memory, String, ByteLength)
249 Записывает в Memory[ByteLength] значение 0
```

<a id="sym-1576056"></a>

## uLang::TUTF8String::Release

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 253 · function

```
void uLang::TUTF8String::Release()
```

AST · строки 253–256

```
255 Вызывает GetAllocator().Deallocate((void*)_String._Begin)
```

<a id="sym-1576057"></a>

## uLang::TUTF8String::GetAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 258 · function

```
AllocatorType & uLang::TUTF8String::GetAllocator()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 258–261

```
260 Возвращает *this
```

<a id="sym-1576058"></a>

## uLang::TUTF8String::GetAllocator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 263 · function

```
const AllocatorType & uLang::TUTF8String::GetAllocator() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 263–266

```
265 Возвращает *this
```

<a id="sym-1576059"></a>

## uLang::TUTF8String::GetEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 273 · function

```
const TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::GetEmpty()
```

Границы Ctags · строки 273–277

```
275 Объявляет — static TUTF8String Empty;
276 Возвращает Empty
```

<a id="sym-1576060"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 287 · function

```
uint32_t uLang::GetTypeHash(const TUTF8String<AllocatorType,AllocatorArgsType...> & String)
```

AST · строки 287–287

```
287 Возвращает GetTypeHash(String.ToStringView())
```

<a id="sym-1576061"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 294 · function

```
uLang::TUTF8String::TUTF8String(const char * NullTerminatedString,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 294–299

```
295 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
298 Вызывает AllocateInitialized((const UTF8Char*)NullTerminatedString, ::strlen(NullTerminatedString))
```

<a id="sym-1576062"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 302 · function

```
uLang::TUTF8String::TUTF8String(const CUTF8StringView & StringView,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 302–307

```
303 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
306 Вызывает AllocateInitialized(StringView._Begin, StringView.ByteLen())
```

<a id="sym-1576063"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 311 · function

```
uLang::TUTF8String::TUTF8String(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

AST · строки 311–330

```
312 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
316 Объявляет — size_t ByteLength = ::snprintf(nullptr, 0, NullTerminatedFormat, FormatterArgs...);
319 Вызывает ULANG_ASSERTF(ByteLength != size_t(-1), "Invalid format string: %s", NullTerminatedFormat)
322 Объявляет — size_t AllocBytes = ByteLength + 1;
323 Объявляет — UTF8Char* Text = (UTF8Char*)GetAllocator().Allocate(AllocBytes);
326 Вызывает ::snprintf((char*)Text, AllocBytes, NullTerminatedFormat, FormatterArgs...)
329 Записывает в _String значение CUTF8StringView(Text, Text + ByteLength)
```

<a id="sym-1576064"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 333 · function

```
uLang::TUTF8String::TUTF8String(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,va_list FormatterArgs)
```

AST · строки 333–358

```
334 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
337 Объявляет — va_list FormatterArgsLocal;
340 Вызывает va_copy(FormatterArgsLocal, FormatterArgs)
341 Объявляет — size_t ByteLength = ::vsnprintf(nullptr, 0, NullTerminatedFormat, FormatterArgsLocal);
342 Вызывает va_end(FormatterArgsLocal)
345 Вызывает ULANG_ASSERTF(ByteLength != size_t(-1), "Invalid format string: %s", NullTerminatedFormat)
348 Объявляет — size_t AllocBytes = ByteLength + 1;
349 Объявляет — UTF8Char* Text = (UTF8Char*)GetAllocator().Allocate(AllocBytes);
352 Вызывает va_copy(FormatterArgsLocal, FormatterArgs)
353 Вызывает ::vsnprintf((char*)Text, AllocBytes, NullTerminatedFormat, FormatterArgsLocal)
354 Вызывает va_end(FormatterArgsLocal)
357 Записывает в _String значение CUTF8StringView(Text, Text + ByteLength)
```

<a id="sym-1576065"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 362 · function

```
uLang::TUTF8String::TUTF8String(size_t ByteLength,InitializerFunctorType && InitializerFunctor,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 362–373

```
363 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
366 Вызывает ULANG_ASSERTF(ByteLength <= INT32_MAX, "TUTF8String doesn't support ByteLength > INT32_MAX. (ByteLength=%zu)", ByteLength)
368 Объявляет — UTF8Char* Memory = (UTF8Char*)GetAllocator().Allocate(ByteLength + 1);
369 Записывает в _String._Begin значение Memory
370 Записывает в _String._End значение Memory + ByteLength
371 Вызывает InitializerFunctor(Memory)
372 Записывает в Memory[ByteLength] значение 0
```

<a id="sym-1576066"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 376 · function

```
uLang::TUTF8String::TUTF8String(const TUTF8String & Other)
```

AST · строки 376–381

```
377 Инициализирует — : AllocatorType(Other.GetAllocator()) , _String(NoInit)
380 Вызывает AllocateInitialized(Other._String._Begin, Other.ByteLen())
```

<a id="sym-1576067"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 385 · function

```
uLang::TUTF8String::TUTF8String(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 385–390

```
386 Инициализирует — : AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...) , _String(NoInit)
389 Вызывает AllocateInitialized(Other._String._Begin, Other.ByteLen())
```

<a id="sym-1576068"></a>

## uLang::TUTF8String::TUTF8String

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 393 · function

```
uLang::TUTF8String::TUTF8String(TUTF8String && Other)
```

AST · строки 393–398

```
394 Инициализирует — : AllocatorType(Other.GetAllocator()) , _String(Other._String)
397 Вызывает Other._String.Reset()
```

<a id="sym-1576069"></a>

## uLang::TUTF8String::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 401 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::operator =(const TUTF8String & Other)
```

Границы Ctags · строки 401–407

```
403 Если (_String._Begin)
403   Вызывает Release()
404 Записывает в GetAllocator() значение Other.GetAllocator()
405 Вызывает AllocateInitialized(Other._String._Begin, Other.ByteLen())
406 Возвращает *this
```

<a id="sym-1576070"></a>

## uLang::TUTF8String::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 410 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::operator =(TUTF8String && Other)
```

Границы Ctags · строки 410–417

```
412 Если (_String._Begin)
412   Вызывает Release()
413 Записывает в GetAllocator() значение Other.GetAllocator()
414 Записывает в _String значение Other._String
415 Вызывает Other._String.Reset()
416 Возвращает *this
```

<a id="sym-1576071"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 420 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::operator +=(const CUTF8StringView & OtherStringView)
```

Границы Ctags · строки 420–432

```
422 Объявляет — size_t OldStringLength = ByteLen();
423 Объявляет — size_t NewStringLength = OldStringLength + OtherStringView.ByteLen();
425 Объявляет — UTF8Char* NewMemory = Reallocate(NewStringLength);
426 Если (OtherStringView.ByteLen())
428   Вызывает memcpy(NewMemory + OldStringLength, OtherStringView.Data(), OtherStringView.ByteLen())
431 Возвращает *this
```

<a id="sym-1576072"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 436 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::operator +=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other)
```

Границы Ctags · строки 436–439

```
438 Возвращает (*this) += Other.ToStringView()
```

<a id="sym-1576073"></a>

## uLang::TUTF8String::operator +=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 442 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> & uLang::TUTF8String::operator +=(const char * OtherNullTerminatedString)
```

Границы Ctags · строки 442–446

```
444 Объявляет — size_t OtherStringLength = ::strlen(OtherNullTerminatedString);
445 Возвращает (*this) += CUTF8StringView(OtherNullTerminatedString, OtherStringLength)
```

<a id="sym-1576074"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 449 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> uLang::TUTF8String::operator +(const CUTF8StringView & OtherStringView) const
```

AST · строки 449–453

```
451 Объявляет — TUTF8String<AllocatorType, AllocatorArgsType...> Result = *this;
452 Возвращает Result += OtherStringView
```

<a id="sym-1576075"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 457 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> uLang::TUTF8String::operator +(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

AST · строки 457–460

```
459 Возвращает (*this) + Other.ToStringView()
```

<a id="sym-1576076"></a>

## uLang::TUTF8String::operator +

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8String.h, строка 463 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> uLang::TUTF8String::operator +(const char * OtherNullTerminatedString) const
```

AST · строки 463–467

```
465 Объявляет — size_t OtherStringLength = ::strlen(OtherNullTerminatedString);
466 Возвращает (*this) + CUTF8StringView(OtherNullTerminatedString, OtherStringLength)
```

<a id="sym-1576077"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 31 · function

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(uint32_t ReserveBytes=0)
```

AST · строки 31–31

```
31 Инициализирует — : _AllocatedBytes(0)
31 Если (ReserveBytes)
31   Вызывает EnsureAllocated(ReserveBytes + 1)
```

<a id="sym-1576078"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 32 · prototype

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(const char * NullTerminatedString,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576121)

<a id="sym-1576079"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 33 · prototype

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(const CUTF8StringView & StringView,AllocatorArgsType &&...AllocatorArgs)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576122)

<a id="sym-1576080"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 35 · prototype

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576081"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 36 · prototype

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(const TUTF8StringBuilder & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576082"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 37 · prototype

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(TUTF8StringBuilder && Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576125)

<a id="sym-1576083"></a>

## uLang::TUTF8StringBuilder::~TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 39 · prototype

```
uLang::TUTF8StringBuilder::~TUTF8StringBuilder()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576084"></a>

## uLang::TUTF8StringBuilder::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 41 · function

```
void uLang::TUTF8StringBuilder::Reset()
```

Выполняет присваивание _String._String._End из _String._String._Begin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в _String._String._End значение _String._String._Begin
```

<a id="sym-1576085"></a>

## uLang::TUTF8StringBuilder::EnsureAllocatedExtra

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 42 · function

```
void uLang::TUTF8StringBuilder::EnsureAllocatedExtra(size_t ExtraBytes)
```

AST · строки 42–42

```
42 Вызывает EnsureAllocated(_String.ByteLen() + ExtraBytes)
```

<a id="sym-1576086"></a>

## uLang::TUTF8StringBuilder::ByteLen

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 47 · function

```
int32_t uLang::TUTF8StringBuilder::ByteLen() const
```

Возвращает результат _String.ByteLen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _String.ByteLen()
```

<a id="sym-1576087"></a>

## uLang::TUTF8StringBuilder::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 48 · function

```
bool uLang::TUTF8StringBuilder::IsEmpty() const
```

Возвращает результат _String.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает _String.IsEmpty()
```

<a id="sym-1576088"></a>

## uLang::TUTF8StringBuilder::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 49 · function

```
bool uLang::TUTF8StringBuilder::IsFilled() const
```

Возвращает результат _String.IsFilled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает _String.IsFilled()
```

<a id="sym-1576089"></a>

## uLang::TUTF8StringBuilder::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 52 · function

```
const UTF8Char & uLang::TUTF8StringBuilder::operator [](int32_t ByteIndex) const
```

Возвращает результат индексирования _String значением ByteIndex. Проверка допустимости индекса внутри оператора [] зависит от типа _String.

Границы Ctags · строки 52–55

```
54 Возвращает _String[ByteIndex]
```

<a id="sym-1576090"></a>

## uLang::TUTF8StringBuilder::LastByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 58 · function

```
UTF8Char uLang::TUTF8StringBuilder::LastByte() const
```

AST · строки 58–58

```
58 Возвращает _String.ToStringView().LastByte()
```

<a id="sym-1576091"></a>

## uLang::TUTF8StringBuilder::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 63 · function

```
bool uLang::TUTF8StringBuilder::operator ==(const TUTF8StringBuilder<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _String и правого операнда Other._String.

AST · строки 63–63

```
63 Возвращает _String == Other._String
```

<a id="sym-1576092"></a>

## uLang::TUTF8StringBuilder::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 65 · function

```
bool uLang::TUTF8StringBuilder::operator !=(const TUTF8StringBuilder<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _String и правого операнда Other._String.

AST · строки 65–65

```
65 Возвращает _String != Other._String
```

<a id="sym-1576093"></a>

## uLang::TUTF8StringBuilder::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 67 · function

```
bool uLang::TUTF8StringBuilder::operator ==(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор == для левого операнда _String и правого операнда Other.

AST · строки 67–67

```
67 Возвращает _String == Other
```

<a id="sym-1576094"></a>

## uLang::TUTF8StringBuilder::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 69 · function

```
bool uLang::TUTF8StringBuilder::operator !=(const TUTF8String<OtherAllocatorType,OtherAllocatorArgsType...> & Other) const
```

Результат определяет оператор != для левого операнда _String и правого операнда Other.

AST · строки 69–69

```
69 Возвращает _String != Other
```

<a id="sym-1576095"></a>

## uLang::TUTF8StringBuilder::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 70 · function

```
bool uLang::TUTF8StringBuilder::operator ==(const CUTF8StringView & StringView) const
```

Результат определяет оператор == для левого операнда _String и правого операнда StringView.

AST · строки 70–70

```
70 Возвращает _String == StringView
```

<a id="sym-1576096"></a>

## uLang::TUTF8StringBuilder::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 71 · function

```
bool uLang::TUTF8StringBuilder::operator !=(const CUTF8StringView & StringView) const
```

Результат определяет оператор != для левого операнда _String и правого операнда StringView.

AST · строки 71–71

```
71 Возвращает _String != StringView
```

<a id="sym-1576097"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 75 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::operator =(const TUTF8StringBuilder & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576098"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 76 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::operator =(TUTF8StringBuilder && Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576099"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 77 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::operator =(const CUTF8StringView & StringView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576100"></a>

## uLang::TUTF8StringBuilder::operator const CUTF8StringView&

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 81 · function

```
uLang::TUTF8StringBuilder::operator const CUTF8StringView&() const
```

Границы Ctags · строки 81–81

```
81 Возвращает _String
```

<a id="sym-1576101"></a>

## uLang::TUTF8StringBuilder::ToStringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 82 · function

```
const CUTF8StringView & uLang::TUTF8StringBuilder::ToStringView() const
```

Границы Ctags · строки 82–82

```
82 Возвращает _String
```

<a id="sym-1576102"></a>

## uLang::TUTF8StringBuilder::AsCString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 83 · function

```
const char * uLang::TUTF8StringBuilder::AsCString() const
```

Возвращает результат _String.AsCString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает _String.AsCString()
```

<a id="sym-1576103"></a>

## uLang::TUTF8StringBuilder::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 84 · function

```
const char * uLang::TUTF8StringBuilder::operator *() const
```

Возвращает результат _String.AsCString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает _String.AsCString()
```

<a id="sym-1576104"></a>

## uLang::TUTF8StringBuilder::MoveToString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 86 · prototype

```
StringType uLang::TUTF8StringBuilder::MoveToString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1576105"></a>

## uLang::TUTF8StringBuilder::CopyToString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 87 · function

```
StringType uLang::TUTF8StringBuilder::CopyToString() const
```

AST · строки 87–87

```
87 Возвращает _String
```

<a id="sym-1576106"></a>

## uLang::TUTF8StringBuilder::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 91 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::Append(UTF8Char Char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576107"></a>

## uLang::TUTF8StringBuilder::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 92 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::Append(const CUTF8StringView & String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576108"></a>

## uLang::TUTF8StringBuilder::AppendFormat

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 94 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::AppendFormat(const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576109"></a>

## uLang::TUTF8StringBuilder::AppendBuffer

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 104 · prototype

```
UTF8Char * uLang::TUTF8StringBuilder::AppendBuffer(size_t ByteSize)
```

Комментарий исходника

```
Grows the String for serialization purposes -- the _End pointer is moved
to the end of the buffer, expecting serialization to occur immediately following this call.

NOTE: This inserts a terminating '\0' character preliminary into the
      buffer, but expects serialization to overwrite it with a '\0' of its own.

@return A pointer to the appended buffer's start -- useful for subsequent serialization.
```

<a id="sym-1576110"></a>

## uLang::TUTF8StringBuilder::TrimEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 107 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::TrimEnd(UTF8Char Ch)
```

Комментарий исходника

```
Trim character from end if exists
```

<a id="sym-1576111"></a>

## uLang::TUTF8StringBuilder::ReplaceRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 110 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::ReplaceRange(SIdxRange ToBeReplaced,const CUTF8StringView & Replacement)
```

Комментарий исходника

```
Replace a range of bytes with the provided replacement string
```

<a id="sym-1576112"></a>

## uLang::TUTF8StringBuilder::ReplaceAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 113 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::ReplaceAt(int32_t Index,const UTF8Char Replacement)
```

Комментарий исходника

```
Replace a single character with the provided character
```

<a id="sym-1576113"></a>

## uLang::TUTF8StringBuilder::ReplaceAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 116 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::ReplaceAll(const UTF8Char Search,const UTF8Char Replacement)
```

Комментарий исходника

```
Replace all instances of a single character with the provided character
```

<a id="sym-1576114"></a>

## uLang::TUTF8StringBuilder::InsertAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 119 · prototype

```
TUTF8StringBuilder & uLang::TUTF8StringBuilder::InsertAt(int32_t Index,const CUTF8StringView & StringToInsert)
```

Комментарий исходника

```
Inserts a string before the given index.
```

<a id="sym-1576115"></a>

## uLang::TUTF8StringBuilder::LineIndentEditor

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 137 · prototype

```
int32_t uLang::TUTF8StringBuilder::LineIndentEditor(int32_t Idx=0,int32_t SpanCount=-1,int32_t SpaceCount=DefaultIndentEffectiveSpaceCount)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576139)

Комментарий исходника

```
Indents rows/lines by specified `SpaceCount` spaces from `Idx` over the span of
`Count` characters using behavior similar to the MS Visual Studio editor.
Works on line breaks that are in Unix style `\n` or DOS style `\r\n`.

@returns: number of line breaks over the specified range
@param: StartIdx - starting index to begin indentation. If negative it indicates index position from end of string - so -1 = last char, -2 = char before last, etc.
@param: SpanCount - Span of characters to indent. If negative it indicates remainder of string after `Idx` - so -1 = include last, -2 = include char before last, etc.
@param: SpaceCount - number of space characters to indent
@notes:
    - Spaces inserted at the beginning of each row.
    - Rows with no non-space characters are not indented.
    - If the range ends just after a line break, the following row is not indented - at
      least one character on a row must be included for it to be indented
    - Similar to Visual Studio editor behavior.
```

<a id="sym-1576116"></a>

## uLang::TUTF8StringBuilder::InputByteIdxToDirectIdx

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 141 · function

```
int32_t uLang::TUTF8StringBuilder::InputByteIdxToDirectIdx(int32_t InIdx) const
```

Возвращает результат _String._String.InputByteIdxToDirectIdx с аргументами InIdx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает _String._String.InputByteIdxToDirectIdx(InIdx)
```

<a id="sym-1576117"></a>

## uLang::TUTF8StringBuilder::InputByteIdxSpan

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 142 · function

```
bool uLang::TUTF8StringBuilder::InputByteIdxSpan(int32_t & InOutIdx,int32_t & InOutSpan) const
```

Возвращает результат _String._String.InputByteIdxSpan с аргументами InOutIdx, InOutSpan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает _String._String.InputByteIdxSpan(InOutIdx, InOutSpan)
```

<a id="sym-1576118"></a>

## uLang::TUTF8StringBuilder::CalculateBytesToAllocate

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 147 · function

```
size_t uLang::TUTF8StringBuilder::CalculateBytesToAllocate(size_t RequestedBytes)
```

AST · строки 147–153

```
151 Объявляет — constexpr size_t Alignment = 1 << 11;
152 Возвращает (RequestedBytes + (Alignment - 1)) & ~(Alignment - 1)
```

<a id="sym-1576119"></a>

## uLang::TUTF8StringBuilder::Construct

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 156 · function

```
void uLang::TUTF8StringBuilder::Construct(const UTF8Char * String,size_t ByteLength,const AllocatorType & Allocator)
```

AST · строки 156–169

```
158 Объявляет — size_t BytesToAllocate = CalculateBytesToAllocate(ByteLength + 1);
159 Объявляет — UTF8Char* Memory = (UTF8Char*)Allocator.Allocate(BytesToAllocate);
160 Записывает в _String._String._Begin значение Memory
161 Записывает в _String._String._End значение Memory + ByteLength
162 Если (ByteLength)
164   Вызывает memcpy(Memory, String, ByteLength)
166 Записывает в Memory[ByteLength] значение 0
167 Записывает в _String.GetAllocator() значение Allocator
168 Записывает в _AllocatedBytes значение uint32_t(BytesToAllocate)
```

<a id="sym-1576120"></a>

## uLang::TUTF8StringBuilder::EnsureAllocated

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 172 · function

```
void uLang::TUTF8StringBuilder::EnsureAllocated(size_t BytesNeeded)
```

AST · строки 172–184

```
175 Записывает в BytesNeeded значение CalculateBytesToAllocate(BytesNeeded)
176 Если (BytesNeeded > _AllocatedBytes)
179   Объявляет — UTF8Char* Memory = (UTF8Char*)_String.GetAllocator().Reallocate((void*)_String._String._Begin, BytesNeeded);
180   Записывает в _String._String._End значение Memory + _String.ByteLen()
181   Записывает в _String._String._Begin значение Memory
182   Записывает в _AllocatedBytes значение uint32_t(BytesNeeded)
```

<a id="sym-1576121"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 204 · function

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(const char * NullTerminatedString,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 204–208

```
205 Инициализирует — : _String(NoInit)
207 Вызывает Construct((const UTF8Char*)NullTerminatedString, ::strlen(NullTerminatedString), AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...))
```

<a id="sym-1576122"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 211 · function

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(const CUTF8StringView & StringView,AllocatorArgsType &&...AllocatorArgs)
```

AST · строки 211–215

```
212 Инициализирует — : _String(NoInit)
214 Вызывает Construct(StringView._Begin, StringView.ByteLen(), AllocatorType(uLang::ForwardArg<AllocatorArgsType>(AllocatorArgs)...))
```

<a id="sym-1576123"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 220 · function

```
ULANG_SILENCE_SECURITY_WARNING_START uLang::TUTF8StringBuilder::TUTF8StringBuilder(AllocatorArgsType &&...AllocatorArgs,const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

AST · строки 220–238

```
221 Инициализирует — : _String(NoInit)
224 Объявляет — size_t ByteLength = ::snprintf(nullptr, 0, NullTerminatedFormat, FormatterArgs...);
227 Объявляет — AllocatorType Allocator(AllocatorArgs...);
228 Объявляет — size_t BytesToAllocate = CalculateBytesToAllocate(ByteLength + 1);
229 Объявляет — UTF8Char* Text = (UTF8Char*)Allocator.Allocate(BytesToAllocate);
232 Вызывает ::snprintf((char*)Text, BytesToAllocate, NullTerminatedFormat, FormatterArgs...)
235 Записывает в _String._String значение CUTF8StringView(Text, Text + ByteLength)
236 Записывает в _String.GetAllocator() значение Allocator
237 Записывает в _AllocatedBytes значение uint32_t(BytesToAllocate)
```

<a id="sym-1576124"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 242 · function

```
ULANG_SILENCE_SECURITY_WARNING_END uLang::TUTF8StringBuilder::TUTF8StringBuilder(const TUTF8StringBuilder & Other)
```

AST · строки 242–246

```
243 Инициализирует — : _String(NoInit)
245 Вызывает Construct(Other._String._String._Begin, Other.ByteLen(), Other._String.GetAllocator())
```

<a id="sym-1576125"></a>

## uLang::TUTF8StringBuilder::TUTF8StringBuilder

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 249 · function

```
uLang::TUTF8StringBuilder::TUTF8StringBuilder(TUTF8StringBuilder && Other)
```

AST · строки 249–254

```
250 Инициализирует — : _String(ForwardArg<StringType>(Other._String)) , _AllocatedBytes(Other._AllocatedBytes)
253 Записывает в Other._AllocatedBytes значение 0
```

<a id="sym-1576126"></a>

## uLang::TUTF8StringBuilder::MoveToString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 257 · function

```
TUTF8String<AllocatorType,AllocatorArgsType...> uLang::TUTF8StringBuilder::MoveToString()
```

AST · строки 257–278

```
259 Объявляет — StringType String(NoInit);
260 Если (_String.IsFilled())
262   Объявляет — size_t ByteLength = ByteLen();
263   Объявляет — UTF8Char* Memory = (UTF8Char*)_String.GetAllocator().Reallocate((void*)_String._String._Begin, ByteLength + 1);
264   Записывает в String._String._Begin значение Memory
265   Записывает в String._String._End значение Memory + ByteLength
266   Вызывает _String._String.Reset()
268 Иначе
270   Вызывает _String.Reset()
271   Вызывает String._String.Reset()
274 Записывает в String.GetAllocator() значение _String.GetAllocator()
275 Записывает в _AllocatedBytes значение 0
277 Возвращает String
```

<a id="sym-1576127"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 281 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::operator =(const TUTF8StringBuilder & Other)
```

Границы Ctags · строки 281–293

```
283 Объявляет — int32_t ByteLen = Other.ByteLen();
284 Если (ByteLen)
286   Вызывает EnsureAllocated(ByteLen + 1u)
287   Вызывает memcpy(const_cast<UTF8Char*>(_String._String._Begin), Other._String._String._Begin, ByteLen + 1u)
290 Записывает в _String._String._End значение (UTF8Char*)_String._String._Begin + ByteLen
291 Записывает в _String.GetAllocator() значение Other._String.GetAllocator()
292 Возвращает *this
```

<a id="sym-1576128"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 296 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::operator =(TUTF8StringBuilder && Other)
```

Границы Ctags · строки 296–302

```
298 Записывает в _String значение Move(Other._String)
299 Записывает в _AllocatedBytes значение Other._AllocatedBytes
300 Записывает в Other._AllocatedBytes значение 0
301 Возвращает *this
```

<a id="sym-1576129"></a>

## uLang::TUTF8StringBuilder::operator =

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 305 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::operator =(const CUTF8StringView & StringView)
```

Границы Ctags · строки 305–320

```
307 Объявляет — int32_t ByteLen = StringView.ByteLen();
308 Если (ByteLen)
310   Вызывает EnsureAllocated(ByteLen + 1u)
311   Вызывает memcpy((UTF8Char*)_String._String._Begin, StringView._Begin, ByteLen)
312   Объявляет — UTF8Char* WritableEnd = (UTF8Char*)_String._String._Begin + ByteLen;
313   Записывает в *WritableEnd значение 0
314   Записывает в _String._String._End значение WritableEnd
315   Возвращает *this
318 Записывает в _String._String._End значение (UTF8Char*)_String._String._Begin
319 Возвращает *this
```

<a id="sym-1576130"></a>

## uLang::TUTF8StringBuilder::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 323 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::Append(UTF8Char Char)
```

Границы Ctags · строки 323–331

```
325 Вызывает EnsureAllocated(ByteLen() + 2)
326 Объявляет — UTF8Char* WritableEnd = (UTF8Char*)_String._String._End;
327 Записывает в *WritableEnd++ значение Char
328 Записывает в *WritableEnd значение 0
329 Записывает в _String._String._End значение WritableEnd
330 Возвращает *this
```

<a id="sym-1576131"></a>

## uLang::TUTF8StringBuilder::Append

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 334 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::Append(const CUTF8StringView & String)
```

Границы Ctags · строки 334–347

```
336 Объявляет — size_t OtherLength = String.ByteLen();
337 Если (OtherLength)
339   Вызывает EnsureAllocated(ByteLen() + OtherLength + 1)
340   Объявляет — UTF8Char* WritableEnd = (UTF8Char*)_String._String._End;
341   Вызывает memcpy(WritableEnd, String._Begin, OtherLength)
342   Обновляет WritableEnd операцией += с OtherLength
343   Записывает в *WritableEnd значение 0
344   Записывает в _String._String._End значение WritableEnd
346 Возвращает *this
```

<a id="sym-1576132"></a>

## uLang::TUTF8StringBuilder::AppendFormat

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 352 · function

```
ULANG_SILENCE_SECURITY_WARNING_START TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::AppendFormat(const char * NullTerminatedFormat,FormatterArgsType &&...FormatterArgs)
```

Границы Ctags · строки 352–367

```
355 Объявляет — size_t ByteLength = ::snprintf(nullptr, 0, NullTerminatedFormat, FormatterArgs...);
358 Вызывает EnsureAllocated(ByteLen() + ByteLength + 1)
361 Вызывает ::snprintf((char*)_String._String._End, _AllocatedBytes, NullTerminatedFormat, FormatterArgs...)
364 Обновляет _String._String._End операцией += с ByteLength
366 Возвращает *this
```

<a id="sym-1576133"></a>

## uLang::TUTF8StringBuilder::AppendBuffer

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 371 · function

```
ULANG_SILENCE_SECURITY_WARNING_END UTF8Char * uLang::TUTF8StringBuilder::AppendBuffer(size_t ByteSize)
```

AST · строки 371–386

```
373 Вызывает EnsureAllocated(ByteLen() + ByteSize + 1)
374 Объявляет — UTF8Char* BufferStart = (UTF8Char*)_String._String._End;
378 Объявляет — UTF8Char* NewEnd = (UTF8Char*)( ((uint8_t*)BufferStart) + ByteSize );
379 Записывает в _String._String._End значение NewEnd
382 Записывает в *BufferStart значение 0
383 Записывает в *NewEnd значение 0
385 Возвращает BufferStart
```

<a id="sym-1576134"></a>

## uLang::TUTF8StringBuilder::ReplaceRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 389 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::ReplaceRange(SIdxRange ToBeReplaced,const CUTF8StringView & Replacement)
```

Границы Ctags · строки 389–402

```
391 Вызывает ULANG_ASSERTF(ToBeReplaced._Begin <= uint32_t(ByteLen()) && ToBeReplaced._End <= uint32_t(ByteLen()) && ToBeReplaced._Begin <= ToBeReplaced._End, "Malformed index range.")
393 Объявляет — size_t NewLength = ByteLen() - ToBeReplaced.GetLength() + Replacement.ByteLen();
394 Вызывает EnsureAllocated(NewLength + 1)
395 Вызывает memmove(const_cast<UTF8Char*>(_String._String._Begin) + ToBeReplaced._Begin + Replacement.ByteLen(), _String._String._Begin + ToBeReplaced._End, ByteLen() + 1 - ToBeReplaced._End)
396 Если (Replacement.ByteLen())
398   Вызывает memcpy(const_cast<UTF8Char*>(_String._String._Begin) + ToBeReplaced._Begin, Replacement._Begin, Replacement.ByteLen())
400 Записывает в _String._String._End значение _String._String._Begin + NewLength
401 Возвращает *this
```

<a id="sym-1576135"></a>

## uLang::TUTF8StringBuilder::ReplaceAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 405 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::ReplaceAt(int32_t Index,const UTF8Char Replacement)
```

Границы Ctags · строки 405–410

```
407 Вызывает ULANG_ASSERTF(Index >= 0 && Index <= ByteLen(), "Out-of-bounds index.")
408 Записывает в const_cast<UTF8Char*>(_String._String._Begin)[Index] значение Replacement
409 Возвращает *this
```

<a id="sym-1576136"></a>

## uLang::TUTF8StringBuilder::ReplaceAll

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 413 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::ReplaceAll(const UTF8Char Search,const UTF8Char Replacement)
```

Границы Ctags · строки 413–423

```
415 Цикл — for (UTF8Char* Ch = const_cast<UTF8Char*>(_String._String._Begin); Ch < _String._String._End; ++Ch)
417   Если (*Ch == Search)
419     Записывает в *Ch значение Replacement
422 Возвращает *this
```

<a id="sym-1576137"></a>

## uLang::TUTF8StringBuilder::InsertAt

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 426 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::InsertAt(int32_t Index,const CUTF8StringView & StringToInsert)
```

Границы Ctags · строки 426–439

```
428 Вызывает ULANG_ASSERTF(Index >= 0 && Index <= ByteLen(), "Out-of-bounds index.")
430 Объявляет — size_t NewLength = ByteLen() + StringToInsert.ByteLen();
431 Вызывает EnsureAllocated(NewLength + 1)
432 Вызывает memmove(const_cast<UTF8Char*>(_String._String._Begin) + Index + StringToInsert.ByteLen(), _String._String._Begin + Index, ByteLen() + 1 - Index)
433 Если (StringToInsert.ByteLen())
435   Вызывает memcpy(const_cast<UTF8Char*>(_String._String._Begin) + Index, StringToInsert._Begin, StringToInsert.ByteLen())
437 Записывает в _String._String._End значение _String._String._Begin + NewLength
438 Возвращает *this
```

<a id="sym-1576138"></a>

## uLang::TUTF8StringBuilder::TrimEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 442 · function

```
TUTF8StringBuilder<AllocatorType,AllocatorArgsType...> & uLang::TUTF8StringBuilder::TrimEnd(UTF8Char Ch)
```

Границы Ctags · строки 442–449

```
444 Если (_String._String.IsFilled() && _String._String._End[-1] == Ch)
446   Записывает в ((UTF8Char*)(--_String._String._End))[0] значение 0
448 Возвращает *this
```

<a id="sym-1576139"></a>

## uLang::TUTF8StringBuilder::LineIndentEditor

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringBuilder.h, строка 452 · function

```
int32_t uLang::TUTF8StringBuilder::LineIndentEditor(int32_t Idx,int32_t SpanCount,int32_t SpaceCount)
```

AST · строки 452–569

```
456 Если (!InputByteIdxSpan(Idx, SpanCount))
458   Возвращает 0
463 Объявляет — UTF8Char* CStr = const_cast<UTF8Char*>(_String._String._Begin) + Idx;
464 Объявляет — UTF8Char* CStrEnd = CStr + SpanCount;
465 Объявляет — int32_t LineCount = 1;
466 Объявляет — int32_t IndentCount = 0;
467 Объявляет — bool bNonWS = false;
469 Цикл с условием — while (CStr < CStrEnd)
471   Выбор ветви — switch (*CStr)
473     Ветка '\n'
474       Если (bNonWS)
476         Операция — IndentCount++
477         Записывает в bNonWS значение false
480       Операция — LineCount++
481       Выходит из ближайшего цикла или switch — break;
483     Ветка ' '
484     Ветка '\t'
485     Ветка '\r'
487       Выходит из ближайшего цикла или switch — break;
489     Ветка default
491       Записывает в bNonWS значение true
494   Операция — CStr++
497 Если (bNonWS)
499   Операция — IndentCount++
504 Объявляет — int32_t ExtraBytes = IndentCount * SpaceCount;
506 Вызывает EnsureAllocatedExtra(ExtraBytes)
510 Объявляет — size_t Bytes = ByteLen() - (Idx + SpanCount) + 1u;
511 Объявляет — UTF8Char* CStrStart = const_cast<UTF8Char*>(_String._String._Begin);
512 Записывает в CStrEnd значение CStrStart + Idx + SpanCount
513 Объявляет — UTF8Char* CStrDest = CStrEnd + ExtraBytes;
514 Вызывает memmove(CStrDest, CStrEnd, Bytes)
518 Объявляет — UTF8Char* CStrResume;
519 Объявляет — UTF8Char* CStrBegin = CStrStart + Idx;
520 Записывает в CStr значение CStrEnd - 1
521 Тело цикла — do
524   Записывает в bNonWS значение false
525   Цикл с условием — while ((CStr > CStrBegin) && (*CStr != '\n'))
527     Если ((*CStr != ' ') && (*CStr != '\t') && (*CStr != '\r'))
529       Записывает в bNonWS значение true
532     Операция — CStr--
535   Записывает в CStrResume значение CStr
537   Если (*CStr == '\n')
540     Операция — CStr++
543   Записывает в Bytes значение size_t(CStrEnd - CStr)
546   Обновляет CStrDest операцией -= с Bytes
547   Обновляет CStrEnd операцией -= с Bytes
548   Вызывает memmove(CStrDest, CStr, Bytes)
551   Если (bNonWS)
554     Обновляет CStrDest операцией -= с SpaceCount
555     Если (SpaceCount)
557       Вызывает memset(CStrDest, ' ', SpaceCount)
562   Записывает в CStr значение CStrResume - 1
521 Условие продолжения — (CStr >= CStrBegin)
566 Обновляет _String._String._End операцией += с ExtraBytes
568 Возвращает LineCount
```

<a id="sym-1576140"></a>

## uLang::CUTF8StringView::CUTF8StringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 24 · function

```
uLang::CUTF8StringView::CUTF8StringView()
```

AST · строки 24–24

```
24 Инициализирует — : _Begin(nullptr), _End(nullptr)
24 Пустое тело функции.
```

<a id="sym-1576141"></a>

## uLang::CUTF8StringView::CUTF8StringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 25 · function

```
uLang::CUTF8StringView::CUTF8StringView(ENoInit)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1576142"></a>

## uLang::CUTF8StringView::CUTF8StringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 26 · function

```
uLang::CUTF8StringView::CUTF8StringView(const UTF8Char * Begin,const UTF8Char * End)
```

AST · строки 26–26

```
26 Инициализирует — : _Begin(Begin), _End(End)
26 Пустое тело функции.
```

<a id="sym-1576143"></a>

## uLang::CUTF8StringView::CUTF8StringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 27 · function

```
uLang::CUTF8StringView::CUTF8StringView(const char * NullterminatedString)
```

AST · строки 27–27

```
27 Инициализирует — : _Begin((UTF8Char *)NullterminatedString), _End((UTF8Char *)NullterminatedString + ::strlen(NullterminatedString))
27 Пустое тело функции.
```

<a id="sym-1576144"></a>

## uLang::CUTF8StringView::CUTF8StringView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 28 · function

```
uLang::CUTF8StringView::CUTF8StringView(const char * String,size_t ByteLen)
```

AST · строки 28–28

```
28 Инициализирует — : _Begin((UTF8Char *)String), _End((UTF8Char *)String + ByteLen)
28 Пустое тело функции.
```

<a id="sym-1576145"></a>

## uLang::CUTF8StringView::Reset

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 30 · function

```
void uLang::CUTF8StringView::Reset()
```

AST · строки 30–30

```
30 Записывает в _Begin значение _End = nullptr
```

<a id="sym-1576146"></a>

## uLang::CUTF8StringView::Set

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 31 · function

```
void uLang::CUTF8StringView::Set(const UTF8Char * Begin,const UTF8Char * End)
```

AST · строки 31–31

```
31 Записывает в _Begin значение Begin
31 Записывает в _End значение End
```

<a id="sym-1576147"></a>

## uLang::CUTF8StringView::Data

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 34 · function

```
const UTF8Char * uLang::CUTF8StringView::Data() const
```

AST · строки 34–34

```
34 Возвращает _Begin
```

<a id="sym-1576148"></a>

## uLang::CUTF8StringView::ByteLen

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 35 · function

```
int32_t uLang::CUTF8StringView::ByteLen() const
```

Возвращает результат int32_t с аргументами _End - _Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает int32_t(_End - _Begin)
```

<a id="sym-1576149"></a>

## uLang::CUTF8StringView::IsEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 36 · function

```
bool uLang::CUTF8StringView::IsEmpty() const
```

Результат определяет оператор >= для левого операнда _Begin и правого операнда _End.

AST · строки 36–36

```
36 Возвращает _Begin >= _End
```

<a id="sym-1576150"></a>

## uLang::CUTF8StringView::IsFilled

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 37 · function

```
bool uLang::CUTF8StringView::IsFilled() const
```

Результат определяет оператор < для левого операнда _Begin и правого операнда _End.

AST · строки 37–37

```
37 Возвращает _Begin < _End
```

<a id="sym-1576151"></a>

## uLang::CUTF8StringView::operator []

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 40 · function

```
const UTF8Char & uLang::CUTF8StringView::operator [](int32_t ByteIndex) const
```

Границы Ctags · строки 40–44

```
42 Вызывает ULANG_ASSERTF(ByteIndex >= 0 && _Begin + ByteIndex < _End, "Invalid index: ByteIndex=%i ByteLen()=%i", ByteIndex, ByteLen())
43 Возвращает _Begin[ByteIndex]
```

<a id="sym-1576152"></a>

## uLang::CUTF8StringView::FirstByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 47 · function

```
UTF8Char uLang::CUTF8StringView::FirstByte() const
```

AST · строки 47–50

```
49 Возвращает (_End > _Begin) ? *_Begin : 0u
```

<a id="sym-1576153"></a>

## uLang::CUTF8StringView::SecondByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 53 · function

```
UTF8Char uLang::CUTF8StringView::SecondByte() const
```

AST · строки 53–56

```
55 Возвращает (_End > (_Begin + 1)) ? *(_Begin + 1) : 0u
```

<a id="sym-1576154"></a>

## uLang::CUTF8StringView::LastByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 59 · function

```
UTF8Char uLang::CUTF8StringView::LastByte() const
```

AST · строки 59–62

```
61 Возвращает (_End > _Begin) ? *(_End - 1) : 0u
```

<a id="sym-1576155"></a>

## uLang::CUTF8StringView::NextByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 65 · function

```
UTF8Char uLang::CUTF8StringView::NextByte(const CUTF8StringView & Enclosing) const
```

AST · строки 65–68

```
67 Возвращает (_End < Enclosing._End) ? *_End : 0u
```

<a id="sym-1576156"></a>

## uLang::CUTF8StringView::NextNextByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 71 · function

```
UTF8Char uLang::CUTF8StringView::NextNextByte(const CUTF8StringView & Enclosing) const
```

AST · строки 71–74

```
73 Возвращает ((_End + 1) < Enclosing._End) ? *(_End + 1) : 0u
```

<a id="sym-1576157"></a>

## uLang::CUTF8StringView::FirstCodePoint

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 77 · function

```
SUniCodePointLength uLang::CUTF8StringView::FirstCodePoint() const
```

Возвращает результат CUnicode::DecodeUTF8 с аргументами _Begin, _End - _Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает CUnicode::DecodeUTF8(_Begin, _End - _Begin)
```

<a id="sym-1576158"></a>

## uLang::CUTF8StringView::StartsWith

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 82 · function

```
bool uLang::CUTF8StringView::StartsWith(const CUTF8StringView & Text) const
```

AST · строки 82–89

```
84 Цикл — for (const UTF8Char *ThisChar = _Begin, *TextChar = Text._Begin; TextChar < Text._End; ++ThisChar, ++TextChar)
86   Если (ThisChar >= _End || *ThisChar != *TextChar)
86     Возвращает false
88 Возвращает true
```

<a id="sym-1576159"></a>

## uLang::CUTF8StringView::EndsWith

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 91 · function

```
bool uLang::CUTF8StringView::EndsWith(const CUTF8StringView & Text) const
```

AST · строки 91–103

```
93 Если (Text.ByteLen() > ByteLen())
95   Возвращает false
98 Цикл — for (const UTF8Char* ThisChar = _End - Text.ByteLen(), *TextChar = Text._Begin; ThisChar < _End; ++ThisChar, ++TextChar)
100   Если (*ThisChar != *TextChar)
100     Возвращает false
102 Возвращает true
```

<a id="sym-1576160"></a>

## uLang::CUTF8StringView::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 105 · function

```
int32_t uLang::CUTF8StringView::Find(UTF8Char Char) const
```

AST · строки 105–115

```
107 Цикл — for (const UTF8Char* ThisChar = _Begin; ThisChar < _End; ++ThisChar)
109   Если (*ThisChar == Char)
111     Возвращает int32_t(ThisChar - _Begin)
114 Возвращает IndexNone
```

<a id="sym-1576161"></a>

## uLang::CUTF8StringView::Find

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 117 · function

```
int32_t uLang::CUTF8StringView::Find(const CUTF8StringView & Text) const
```

AST · строки 117–139

```
119 Если (_Begin == _End)
121   Возвращает IndexNone
123 Объявляет — const UTF8Char* EndChar = _End - Text.ByteLen();
124 Цикл — for (const UTF8Char* ThisChar = _Begin; ThisChar <= EndChar; ++ThisChar)
126   Цикл — for (const UTF8Char *SubChar = ThisChar, *TextChar = Text._Begin; TextChar < Text._End; ++TextChar, ++SubChar)
128     Если (*SubChar != *TextChar)
130       Переходит к метке — goto Continue;
133   Возвращает int32_t(ThisChar - _Begin)
135   Операция — Continue:;
138 Возвращает IndexNone
```

<a id="sym-1576162"></a>

## uLang::CUTF8StringView::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 141 · function

```
bool uLang::CUTF8StringView::Contains(UTF8Char Char) const
```

AST · строки 141–144

```
143 Возвращает Find(Char) != IndexNone
```

<a id="sym-1576163"></a>

## uLang::CUTF8StringView::Contains

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 146 · function

```
bool uLang::CUTF8StringView::Contains(const CUTF8StringView & Text) const
```

AST · строки 146–149

```
148 Возвращает Find(Text) != IndexNone
```

<a id="sym-1576164"></a>

## uLang::CUTF8StringView::ContainsCaseIndependent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 151 · function

```
bool uLang::CUTF8StringView::ContainsCaseIndependent(const CUTF8StringView & Text) const
```

AST · строки 151–169

```
153 Объявляет — const UTF8Char* EndChar = _End - Text.ByteLen();
154 Цикл — for (const UTF8Char* ThisChar = _Begin; ThisChar <= EndChar; ++ThisChar)
156   Цикл — for (const UTF8Char* SubChar = ThisChar, *TextChar = Text._Begin; TextChar < Text._End; ++TextChar, ++SubChar)
158     Если (CUnicode::ToLower_ASCII(*SubChar) != CUnicode::ToLower_ASCII(*TextChar))
160       Переходит к метке — goto Continue;
163   Возвращает true
165   Операция — Continue:;
168 Возвращает false
```

<a id="sym-1576165"></a>

## uLang::CUTF8StringView::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 173 · function

```
bool uLang::CUTF8StringView::operator ==(const CUTF8StringView & Other) const
```

AST · строки 173–181

```
175 Если (_End - _Begin != Other._End - Other._Begin)
175   Возвращает false
176 Цикл — for (const UTF8Char *ThisChar = _Begin, *OtherChar = Other._Begin; ThisChar < _End; ++ThisChar, ++OtherChar)
178   Если (*ThisChar != *OtherChar)
178     Возвращает false
180 Возвращает true
```

<a id="sym-1576166"></a>

## uLang::CUTF8StringView::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 183 · function

```
bool uLang::CUTF8StringView::operator !=(const CUTF8StringView & Other) const
```

AST · строки 183–186

```
185 Возвращает !(*this == Other)
```

<a id="sym-1576167"></a>

## uLang::CUTF8StringView::operator <

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 188 · function

```
bool uLang::CUTF8StringView::operator <(const CUTF8StringView & Other) const
```

AST · строки 188–196

```
190 Цикл — for (const UTF8Char *ThisChar = _Begin, *OtherChar = Other._Begin; ThisChar < _End && OtherChar < Other._End; ++ThisChar, ++OtherChar)
192   Если (*ThisChar < *OtherChar)
192     Возвращает true
193   Если (*ThisChar > *OtherChar)
193     Возвращает false
195 Возвращает (_End - _Begin < Other._End - Other._Begin)
```

<a id="sym-1576168"></a>

## uLang::CUTF8StringView::operator >

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 198 · function

```
bool uLang::CUTF8StringView::operator >(const CUTF8StringView & Other) const
```

AST · строки 198–206

```
200 Цикл — for (const UTF8Char *ThisChar = _Begin, *OtherChar = Other._Begin; ThisChar < _End && OtherChar < Other._End; ++ThisChar, ++OtherChar)
202   Если (*ThisChar < *OtherChar)
202     Возвращает false
203   Если (*ThisChar > *OtherChar)
203     Возвращает true
205 Возвращает (_End - _Begin > Other._End - Other._Begin)
```

<a id="sym-1576169"></a>

## uLang::CUTF8StringView::operator <=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 208 · function

```
bool uLang::CUTF8StringView::operator <=(const CUTF8StringView & Other) const
```

AST · строки 208–211

```
210 Возвращает !(*this > Other)
```

<a id="sym-1576170"></a>

## uLang::CUTF8StringView::operator >=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 213 · function

```
bool uLang::CUTF8StringView::operator >=(const CUTF8StringView & Other) const
```

AST · строки 213–216

```
215 Возвращает !(*this < Other)
```

<a id="sym-1576171"></a>

## uLang::CUTF8StringView::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 218 · function

```
bool uLang::CUTF8StringView::operator ==(const char * NullTerminatedString) const
```

AST · строки 218–226

```
220 Объявляет — const UTF8Char* OtherChar = (UTF8Char*)NullTerminatedString;
221 Цикл — for (const UTF8Char *ThisChar = _Begin; ThisChar < _End; ++ThisChar, ++OtherChar)
223   Если (*OtherChar == 0 || *ThisChar != *OtherChar)
223     Возвращает false
225 Возвращает *OtherChar == 0
```

<a id="sym-1576172"></a>

## uLang::CUTF8StringView::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 228 · function

```
bool uLang::CUTF8StringView::operator !=(const char * NullterminatedString) const
```

AST · строки 228–231

```
230 Возвращает !(*this == NullterminatedString)
```

<a id="sym-1576173"></a>

## uLang::CUTF8StringView::IsEqualCaseIndependent

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 233 · function

```
bool uLang::CUTF8StringView::IsEqualCaseIndependent(const CUTF8StringView & Other) const
```

AST · строки 233–241

```
235 Если (_End - _Begin != Other._End - Other._Begin)
235   Возвращает false
236 Цикл — for (const UTF8Char* ThisChar = _Begin, *OtherChar = Other._Begin; ThisChar < _End; ++ThisChar, ++OtherChar)
238   Если (CUnicode::ToLower_ASCII(*ThisChar) != CUnicode::ToLower_ASCII(*OtherChar))
238     Возвращает false
240 Возвращает true
```

<a id="sym-1576174"></a>

## uLang::CUTF8StringView::PopFirstByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 246 · function

```
UTF8Char uLang::CUTF8StringView::PopFirstByte()
```

AST · строки 246–250

```
248 Вызывает ULANG_ASSERTF(_End > _Begin, "Can't pop front from empty string!")
249 Возвращает *_Begin++
```

<a id="sym-1576175"></a>

## uLang::CUTF8StringView::PopFirstCodePoint

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 253 · function

```
SUniCodePointLength uLang::CUTF8StringView::PopFirstCodePoint()
```

AST · строки 253–258

```
255 Объявляет — SUniCodePointLength CodePoint = CUnicode::DecodeUTF8(_Begin, _End - _Begin);
256 Обновляет _Begin операцией += с CodePoint._ByteLengthUTF8
257 Возвращает CodePoint
```

<a id="sym-1576176"></a>

## uLang::CUTF8StringView::SubViewBegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 263 · function

```
CUTF8StringView uLang::CUTF8StringView::SubViewBegin(int32_t ByteCount) const
```

AST · строки 263–266

```
265 Возвращает { _Begin, CMath::Clamp(_Begin + ByteCount, _Begin, _End) }
```

<a id="sym-1576177"></a>

## uLang::CUTF8StringView::SubViewEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 269 · function

```
CUTF8StringView uLang::CUTF8StringView::SubViewEnd(int32_t ByteCount) const
```

AST · строки 269–272

```
271 Возвращает { CMath::Clamp(_End - ByteCount, _Begin, _End), _End }
```

<a id="sym-1576178"></a>

## uLang::CUTF8StringView::SubViewTrimBegin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 275 · function

```
CUTF8StringView uLang::CUTF8StringView::SubViewTrimBegin(int32_t ByteIndex) const
```

AST · строки 275–278

```
277 Возвращает { CMath::Clamp(_Begin + ByteIndex, _Begin, _End), _End }
```

<a id="sym-1576179"></a>

## uLang::CUTF8StringView::SubViewTrimEnd

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 281 · function

```
CUTF8StringView uLang::CUTF8StringView::SubViewTrimEnd(int32_t ByteCount) const
```

AST · строки 281–284

```
283 Возвращает { _Begin, CMath::Clamp(_End - ByteCount, _Begin, _End) }
```

<a id="sym-1576180"></a>

## uLang::CUTF8StringView::SubView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 287 · function

```
CUTF8StringView uLang::CUTF8StringView::SubView(int32_t ByteIndex,int32_t ByteCount=INT32_MAX) const
```

AST · строки 287–293

```
289 Вызывает ULANG_ASSERTF(ByteCount >= 0, "ByteCount must be non-negative.")
290 Объявляет — const UTF8Char* MidBegin = CMath::Clamp(_Begin + ByteIndex, _Begin, _End);
291 Объявляет — const UTF8Char* MidEnd = MidBegin + CMath::Min(ByteCount, int32_t(_End - MidBegin));
292 Возвращает { MidBegin, MidEnd }
```

<a id="sym-1576181"></a>

## uLang::CUTF8StringView::SubView

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 296 · function

```
CUTF8StringView uLang::CUTF8StringView::SubView(const SIdxRange & Range) const
```

AST · строки 296–300

```
298 Вызывает ULANG_ASSERTF(Range._Begin <= uint32_t(ByteLen()) && Range._End <= uint32_t(ByteLen()), "Range must be contained in string view.")
299 Возвращает { _Begin + Range._Begin, _Begin + Range._End }
```

<a id="sym-1576182"></a>

## uLang::CUTF8StringView::SubViewEmpty

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 303 · function

```
CUTF8StringView uLang::CUTF8StringView::SubViewEmpty(int32_t ByteIndex) const
```

AST · строки 303–308

```
305 Объявляет — const UTF8Char* NewBegin = _Begin + ByteIndex;
306 Вызывает ULANG_ASSERTF(ByteIndex >= 0 && NewBegin <= _End, "Index of of Bounds.")
307 Возвращает { NewBegin, NewBegin }
```

<a id="sym-1576183"></a>

## uLang::CUTF8StringView::SubRange

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 311 · function

```
SIdxRange uLang::CUTF8StringView::SubRange(const CUTF8StringView & SubView) const
```

AST · строки 311–315

```
313 Вызывает ULANG_ASSERTF(SubView._Begin >= _Begin && SubView._End <= _End, "Index of of Bounds.")
314 Возвращает {uint32_t(SubView._Begin - _Begin), uint32_t(SubView._End - _Begin)}
```

<a id="sym-1576184"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::UnicodeConstIterator

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 322 · function

```
uLang::CUTF8StringView::UnicodeConstIterator::UnicodeConstIterator(const UTF8Char * CurrentByte,size_t CurrentByteLen)
```

AST · строки 322–327

```
323 Инициализирует — : _CurrentByte(CurrentByte) , _CurrentByteLen(CurrentByteLen)
326 Вызывает Eval()
```

<a id="sym-1576185"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 329 · function

```
UnicodeConstIterator uLang::CUTF8StringView::UnicodeConstIterator::operator ++(int)
```

AST · строки 329–334

```
331 Объявляет — UnicodeConstIterator temp(*this);
332 Операция — ++*this
333 Возвращает temp
```

<a id="sym-1576186"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::operator ++

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 336 · function

```
UnicodeConstIterator & uLang::CUTF8StringView::UnicodeConstIterator::operator ++()
```

Границы Ctags · строки 336–342

```
338 Обновляет _CurrentByte операцией += с _CurrentValue._ByteLengthUTF8
339 Обновляет _CurrentByteLen операцией -= с _CurrentValue._ByteLengthUTF8
340 Вызывает Eval()
341 Возвращает *this
```

<a id="sym-1576187"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::operator *

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 344 · function

```
UniCodePoint uLang::CUTF8StringView::UnicodeConstIterator::operator *() const
```

AST · строки 344–344

```
344 Возвращает _CurrentValue._CodePoint
```

<a id="sym-1576188"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::operator ==

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 346 · function

```
bool uLang::CUTF8StringView::UnicodeConstIterator::operator ==(const UnicodeConstIterator & Other) const
```

Результат определяет оператор == для левого операнда _CurrentByte и правого операнда Other._CurrentByte.

AST · строки 346–346

```
346 Возвращает _CurrentByte == Other._CurrentByte
```

<a id="sym-1576189"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::operator !=

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 347 · function

```
bool uLang::CUTF8StringView::UnicodeConstIterator::operator !=(const UnicodeConstIterator & Other) const
```

Результат определяет оператор != для левого операнда _CurrentByte и правого операнда Other._CurrentByte.

AST · строки 347–347

```
347 Возвращает _CurrentByte != Other._CurrentByte
```

<a id="sym-1576190"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::CurrentByte

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 348 · function

```
const UTF8Char * uLang::CUTF8StringView::UnicodeConstIterator::CurrentByte() const
```

AST · строки 348–348

```
348 Возвращает this->_CurrentByte
```

<a id="sym-1576191"></a>

## uLang::CUTF8StringView::UnicodeConstIterator::Eval

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 352 · function

```
void uLang::CUTF8StringView::UnicodeConstIterator::Eval()
```

AST · строки 352–355

```
354 Записывает в _CurrentValue значение _CurrentByteLen > 0 ? CUnicode::DecodeUTF8(_CurrentByte, _CurrentByteLen) : SUniCodePointLength{}
```

<a id="sym-1576192"></a>

## uLang::CUTF8StringView::begin

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 362 · function

```
UnicodeConstIterator uLang::CUTF8StringView::begin() const
```

Возвращает результат UnicodeConstIterator с аргументами _Begin, _End - _Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает UnicodeConstIterator(_Begin, _End - _Begin)
```

<a id="sym-1576193"></a>

## uLang::CUTF8StringView::end

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 363 · function

```
UnicodeConstIterator uLang::CUTF8StringView::end() const
```

Возвращает результат UnicodeConstIterator с аргументами _End, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает UnicodeConstIterator(_End, 0)
```

<a id="sym-1576194"></a>

## uLang::CUTF8StringView::InputByteIdxToDirectIdx

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 372 · function

```
int32_t uLang::CUTF8StringView::InputByteIdxToDirectIdx(int32_t InIdx) const
```

AST · строки 372–383

```
374 Если (InIdx < 0)
376   Объявляет — int32_t ByteLen = int32_t(_End - _Begin);
377   Вызывает ULANG_ASSERTF((ByteLen + InIdx) >= 0, "Index `%i` from end of string is out of bounds and resolved to `%i` bytes before the start of the string!", InIdx, -(ByteLen + InIdx))
378   Возвращает ByteLen + InIdx
381 Вызывает ULANG_ASSERTF(InIdx < int32_t(_End - _Begin), "Index `%i` is out of bounds in `%i` byte string!", InIdx, int32_t(_End - _Begin))
382 Возвращает InIdx
```

<a id="sym-1576195"></a>

## uLang::CUTF8StringView::InputByteIdxSpan

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 392 · function

```
bool uLang::CUTF8StringView::InputByteIdxSpan(int32_t & InOutIdx,int32_t & InOutSpan) const
```

AST · строки 392–421

```
394 Объявляет — int32_t ByteLen = int32_t(_End - _Begin);
396 Если ((ByteLen <= 0) || (InOutSpan == 0))
398   Возвращает false
401 Если (InOutIdx < 0)
403   Вызывает ULANG_ASSERTF((ByteLen + InOutIdx) >= 0, "Index `%i` from end of string is out of bounds and resolved to `%i` bytes before the start of the string!", InOutIdx, -(ByteLen + InOutIdx))
404   Обновляет InOutIdx операцией += с ByteLen
408 Вызывает ULANG_ASSERTF(InOutIdx <= ByteLen, "Index `%i` is out of bounds in `%i` byte string!", InOutIdx, ByteLen)
410 Объявляет — int32_t CountMax = ByteLen - InOutIdx;
412 Если (InOutSpan < 0)
414   Обновляет InOutSpan операцией += с CountMax + 1
418 Записывает в InOutSpan значение CMath::Clamp(InOutSpan, 0, CountMax)
420 Возвращает InOutSpan != 0
```

<a id="sym-1576196"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/UTF8StringView.h, строка 431 · function

```
uint32_t uLang::GetTypeHash(const CUTF8StringView & String)
```

Возвращает результат CCRC32::Generate с аргументами String._Begin, String._End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–431

```
431 Возвращает CCRC32::Generate(String._Begin, String._End)
```

<a id="sym-1576197"></a>

## uLang::CUnicode::IsWhitespaceASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 48 · function

```
bool uLang::CUnicode::IsWhitespaceASCII(const UTF8Char Ch)
```

Возвращает результат индексирования _ASCIITable_Whitespace значением Ch. Проверка допустимости индекса внутри оператора [] зависит от типа _ASCIITable_Whitespace.

AST · строки 48–48

```
48 Возвращает _ASCIITable_Whitespace[Ch]
```

<a id="sym-1576198"></a>

## uLang::CUnicode::IsDigitASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 49 · function

```
bool uLang::CUnicode::IsDigitASCII(const UTF8Char Ch)
```

AST с фрагментами · строки 49–49

```
49 Возвращает (unsigned(Ch) - unsigned('0')) < 10u
```

<a id="sym-1576199"></a>

## uLang::CUnicode::IsUpperASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 50 · function

```
bool uLang::CUnicode::IsUpperASCII(const UTF8Char Ch)
```

AST с фрагментами · строки 50–50

```
50 Возвращает (unsigned(Ch) - unsigned('A')) < 26u
```

<a id="sym-1576200"></a>

## uLang::CUnicode::IsLowerASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 51 · function

```
bool uLang::CUnicode::IsLowerASCII(const UTF8Char Ch)
```

AST с фрагментами · строки 51–51

```
51 Возвращает (unsigned(Ch) - unsigned('a')) < 26u
```

<a id="sym-1576201"></a>

## uLang::CUnicode::IsAlphaASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 52 · function

```
bool uLang::CUnicode::IsAlphaASCII(const UTF8Char Ch)
```

AST с фрагментами · строки 52–52

```
52 Возвращает ((unsigned(Ch) - unsigned('a')) < 26u) || ((unsigned(Ch) - unsigned('A')) < 26u)
```

<a id="sym-1576202"></a>

## uLang::CUnicode::ToLower_ASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 53 · function

```
UTF8Char uLang::CUnicode::ToLower_ASCII(const UTF8Char Ch)
```

AST · строки 53–53

```
53 Возвращает IsUpperASCII(Ch) ? Ch + ('a' - 'A') : Ch
```

<a id="sym-1576203"></a>

## uLang::CUnicode::ToUpper_ASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 54 · function

```
UTF8Char uLang::CUnicode::ToUpper_ASCII(const UTF8Char Ch)
```

AST · строки 54–54

```
54 Возвращает IsLowerASCII(Ch) ? Ch - ('a' - 'A') : Ch
```

<a id="sym-1576204"></a>

## uLang::CUnicode::DecodeUTF8

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 56 · prototype

```
SUniCodePointLength uLang::CUnicode::DecodeUTF8(const UTF8Char * Text,size_t TextByteLength)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576211)

<a id="sym-1576205"></a>

## uLang::CUnicode::EncodeUTF8

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 57 · prototype

```
UE_API SUTF8CodePoint uLang::CUnicode::EncodeUTF8(UniCodePoint CodePoint)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574819)

<a id="sym-1576206"></a>

## uLang::CUnicode::IsIdentifierStart

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 60 · prototype

```
bool uLang::CUnicode::IsIdentifierStart(UniCodePoint CodePoint)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576212)

Комментарий исходника

```
uLang-specific detection of identifier code points
```

<a id="sym-1576207"></a>

## uLang::CUnicode::IsIdentifierTail

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 61 · prototype

```
bool uLang::CUnicode::IsIdentifierTail(UniCodePoint CodePoint)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576213)

<a id="sym-1576208"></a>

## uLang::CUnicode::DecodeUTF8NonASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 66 · prototype

```
UE_API SUniCodePointLength uLang::CUnicode::DecodeUTF8NonASCII(const UTF8Char * Text,size_t TextByteLength)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574820)

<a id="sym-1576209"></a>

## uLang::CUnicode::IsIdentifierStartNonASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 68 · prototype

```
UE_API bool uLang::CUnicode::IsIdentifierStartNonASCII(UniCodePoint CodePoint)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574821)

<a id="sym-1576210"></a>

## uLang::CUnicode::IsIdentifierTailNonASCII

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 69 · prototype

```
UE_API bool uLang::CUnicode::IsIdentifierTailNonASCII(UniCodePoint CodePoint)
```

[Разбор связанной реализации](symbols-1575.md#sym-1574822)

<a id="sym-1576211"></a>

## uLang::CUnicode::DecodeUTF8

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 79 · function

```
SUniCodePointLength uLang::CUnicode::DecodeUTF8(const UTF8Char * Text,size_t TextByteLength)
```

AST · строки 79–93

```
81 Вызывает ULANG_ASSERTF(TextByteLength > 0, "Can't decode UTF8 from empty string!")
84 Объявляет — UniCodePoint FirstByte = *Text;
85 Если (FirstByte < ASCII_RANGE)
88   Возвращает { FirstByte, 1 }
92 Возвращает DecodeUTF8NonASCII(Text, TextByteLength)
```

<a id="sym-1576212"></a>

## uLang::CUnicode::IsIdentifierStart

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 97 · function

```
bool uLang::CUnicode::IsIdentifierStart(UniCodePoint CodePoint)
```

AST · строки 97–108

```
100 Если (CodePoint < ASCII_RANGE)
103   Возвращает ((CodePoint >= 'A' && CodePoint <= 'z' && (CodePoint <= 'Z' || CodePoint >= 'a')) || CodePoint == '_')
107 Возвращает IsIdentifierStartNonASCII(CodePoint)
```

<a id="sym-1576213"></a>

## uLang::CUnicode::IsIdentifierTail

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/Unicode.h, строка 112 · function

```
bool uLang::CUnicode::IsIdentifierTail(UniCodePoint CodePoint)
```

AST · строки 112–123

```
115 Если (CodePoint < ASCII_RANGE)
118   Возвращает _ASCIITable_Identifier[CodePoint]
122 Возвращает IsIdentifierTailNonASCII(CodePoint)
```

<a id="sym-1576214"></a>

## uLang::VerseStringEscaping::EscapeString

Source/Runtime/Solaris/uLangCore/Public/uLang/Common/Text/VerseStringEscaping.h, строка 13 · prototype

```
CUTF8String uLang::VerseStringEscaping::EscapeString(const CUTF8StringView & StringView)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576215"></a>

## uLang::EscapeJSON

Source/Runtime/Solaris/uLangJSON/Private/uLang/JSON/JSON.cpp, строка 9 · function

```
CUTF8String uLang::EscapeJSON(const UTF8Char Ch)
```

AST · строки 9–39

```
11 Выбор ветви — switch (Ch)
13   Ветка '\b'
14     Возвращает "\\b"
15   Ветка '\f'
16     Возвращает "\\f"
17   Ветка '\n'
18     Возвращает "\\n"
19   Ветка '\r'
20     Возвращает "\\r"
21   Ветка '\t'
22     Возвращает "\\t"
23   Ветка '\"'
24     Возвращает "\\\""
25   Ветка '\\'
26     Возвращает "\\\\"
27   Ветка default
28     Если (Ch < 0x20u)
30       Возвращает CUTF8String("\\u%04X", Ch)
32     Иначе
34       Объявляет — CUTF8StringBuilder StringBuilder;
35       Вызывает StringBuilder.Append(Ch)
36       Возвращает StringBuilder.MoveToString()
```

<a id="sym-1576216"></a>

## uLang::EscapeJSON

Source/Runtime/Solaris/uLangJSON/Private/uLang/JSON/JSON.cpp, строка 41 · function

```
CUTF8String uLang::EscapeJSON(const CUTF8StringView & RawText)
```

AST · строки 41–68

```
43 Объявляет — CUTF8StringBuilder EscapedText;
44 Цикл — for (const UTF8Char* Ch = RawText._Begin; Ch < RawText._End; ++Ch)
46   Выбор ветви — switch (*Ch)
48     Ветка '\b'
48       Вызывает EscapedText.Append("\\b")
48       Выходит из ближайшего цикла или switch — break;
49     Ветка '\f'
49       Вызывает EscapedText.Append("\\f")
49       Выходит из ближайшего цикла или switch — break;
50     Ветка '\n'
50       Вызывает EscapedText.Append("\\n")
50       Выходит из ближайшего цикла или switch — break;
51     Ветка '\r'
51       Вызывает EscapedText.Append("\\r")
51       Выходит из ближайшего цикла или switch — break;
52     Ветка '\t'
52       Вызывает EscapedText.Append("\\t")
52       Выходит из ближайшего цикла или switch — break;
53     Ветка '\"'
53       Вызывает EscapedText.Append("\\\"")
53       Выходит из ближайшего цикла или switch — break;
54     Ветка '\\'
54       Вызывает EscapedText.Append("\\\\")
54       Выходит из ближайшего цикла или switch — break;
55     Ветка default
56       Если (*Ch < 0x20u)
58         Вызывает EscapedText.AppendFormat("\\u%04X", *Ch)
60       Иначе
62         Вызывает EscapedText.Append(*Ch)
64       Выходит из ближайшего цикла или switch — break;
67 Возвращает EscapedText.MoveToString()
```

<a id="sym-1576217"></a>

## uLang::JSONAllocator::Malloc

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 27 · function

```
void * uLang::JSONAllocator::Malloc(size_t Size)
```

AST · строки 27–30

```
29 Возвращает GetSystemParams()._HeapMalloc(Size)
```

<a id="sym-1576218"></a>

## uLang::JSONAllocator::Realloc

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 31 · function

```
void * uLang::JSONAllocator::Realloc(void * OriginalPtr,size_t OriginalSize,size_t NewSize)
```

AST · строки 31–34

```
33 Возвращает GetSystemParams()._HeapRealloc(OriginalPtr, NewSize)
```

<a id="sym-1576219"></a>

## uLang::JSONAllocator::Free

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 35 · function

```
void uLang::JSONAllocator::Free(void * Ptr)
```

AST · строки 35–38

```
37 Вызывает GetSystemParams()._HeapFree(Ptr)
```

<a id="sym-1576220"></a>

## uLang::EscapeJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 56 · prototype

```
CUTF8String uLang::EscapeJSON(const CUTF8StringView & RawText)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576216)

Комментарий исходника

```
Given a raw string, return the escaped JSON encoded string (using backslashes)
```

<a id="sym-1576221"></a>

## uLang::EscapeJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 59 · prototype

```
CUTF8String uLang::EscapeJSON(const UTF8Char Ch)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576215)

Комментарий исходника

```
@overload
```

<a id="sym-1576222"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 71 · function

```
bool uLang::FromJSON(const JSONValue & JSON,bool * Value)
```

AST · строки 71–79

```
73 Если (JSON.IsBool())
75   Записывает в *Value значение JSON.GetBool()
76   Возвращает true
78 Возвращает false
```

<a id="sym-1576223"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 84 · function

```
bool uLang::FromJSON(const JSONValue & JSON,int * Value)
```

AST · строки 84–92

```
86 Если (JSON.IsInt())
88   Записывает в *Value значение JSON.GetInt()
89   Возвращает true
91 Возвращает false
```

<a id="sym-1576224"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 97 · function

```
bool uLang::FromJSON(const JSONValue & JSON,uint32_t * Value)
```

AST · строки 97–105

```
99 Если (JSON.IsUint())
101   Записывает в *Value значение JSON.GetUint()
102   Возвращает true
104 Возвращает false
```

<a id="sym-1576225"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 110 · function

```
bool uLang::FromJSON(const JSONValue & JSON,uint64_t * Value)
```

AST · строки 110–118

```
112 Если (JSON.IsUint64())
114   Записывает в *Value значение JSON.GetUint64()
115   Возвращает true
117 Возвращает false
```

<a id="sym-1576226"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 123 · function

```
bool uLang::FromJSON(const JSONValue & JSON,CUTF8String * Value)
```

AST · строки 123–131

```
125 Если (JSON.IsString())
127   Записывает в *Value значение CUTF8StringView(JSON.GetString(), JSON.GetStringLength())
128   Возвращает true
130 Возвращает false
```

<a id="sym-1576227"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 133 · function

```
bool uLang::FromJSON(const JSONValue & JSON,CUTF8StringView * Value)
```

AST · строки 133–141

```
135 Если (JSON.IsString())
137   Записывает в *Value значение CUTF8StringView(JSON.GetString(), JSON.GetStringLength())
138   Возвращает true
140 Возвращает false
```

<a id="sym-1576228"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 147 · function

```
bool uLang::FromJSON(const JSONValue & JSON,TOptional<T> * OptionalValue)
```

AST · строки 147–163

```
149 Если (JSON.IsNull())
151   Записывает в *OptionalValue значение EResult::Unspecified
152   Возвращает true
155 Объявляет — T Value;
156 Если (FromJSON(JSON, &Value))
158   Записывает в *OptionalValue значение Value
159   Возвращает true
162 Возвращает false
```

<a id="sym-1576229"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 169 · function

```
bool uLang::FromJSON(const JSONValue & JSON,TArray<T> * ArrayValue)
```

AST · строки 169–185

```
171 Если (JSON.IsArray())
173   Вызывает ArrayValue->SetNum(JSON.Size())
174   Цикл — for (uint32_t i = 0; i < JSON.Size(); ++i)
176     Если (!FromJSON(JSON[i], &(*ArrayValue)[i]))
178       Возвращает false
181   Возвращает true
184 Возвращает false
```

<a id="sym-1576230"></a>

## uLang::FromJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 191 · function

```
bool uLang::FromJSON(const JSONValue & JSON,const char * MemberName,T * MemberValue,TOptional<bool> bRequired=EResult::Unspecified)
```

AST · строки 191–206

```
193 Если (!JSON.IsObject())
195   Возвращает false
198 Объявляет — auto Member = JSON.FindMember(MemberName);
199 Если (Member != JSON.MemberEnd())
201   Возвращает FromJSON(Member->value, MemberValue)
205 Возвращает bRequired ? !*bRequired : bool(TIsOptional<typename TRemovePointer<T>::Type>::Value)
```

<a id="sym-1576231"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 211 · function

```
bool uLang::ToJSON(bool Value,JSONValue * JSON,JSONMemoryPoolAllocator &)
```

AST · строки 211–220

```
213 Если (!JSON)
215   Возвращает false
218 Вызывает JSON->SetBool(Value)
219 Возвращает true
```

<a id="sym-1576232"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 225 · function

```
bool uLang::ToJSON(int Value,JSONValue * JSON,JSONMemoryPoolAllocator &)
```

AST · строки 225–234

```
227 Если (!JSON)
229   Возвращает false
232 Вызывает JSON->SetInt(Value)
233 Возвращает true
```

<a id="sym-1576233"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 239 · function

```
bool uLang::ToJSON(uint32_t Value,JSONValue * JSON,JSONMemoryPoolAllocator &)
```

AST · строки 239–248

```
241 Если (!JSON)
243   Возвращает false
246 Вызывает JSON->SetUint(Value)
247 Возвращает true
```

<a id="sym-1576234"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 253 · function

```
bool uLang::ToJSON(CUTF8StringView Value,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 253–262

```
255 Если (!JSON)
257   Возвращает false
260 Вызывает JSON->SetString((const char*)Value._Begin, Value.ByteLen(), Allocator)
261 Возвращает true
```

<a id="sym-1576235"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 268 · function

```
bool uLang::ToJSON(const TOptional<T> & OptionalValue,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 268–281

```
270 Если (!OptionalValue.IsSet())
272   Возвращает true
275 Если (ToJSON(*OptionalValue, JSON, Allocator))
277   Возвращает true
280 Возвращает false
```

<a id="sym-1576236"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 287 · function

```
bool uLang::ToJSON(const TArray<T> & ArrayValue,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 287–309

```
289 Если (!JSON)
291   Возвращает false
294 Вызывает JSON->SetArray()
295 Вызывает JSON->Reserve(ArrayValue.Num(), Allocator)
297 Перебор — for (const T& i : ArrayValue)
299   Объявляет — JSONValue Elem;
300   Если (!ToJSON(i, &Elem, Allocator))
302     Возвращает false
305   Вызывает JSON->PushBack(Elem, Allocator)
308 Возвращает true
```

<a id="sym-1576237"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 315 · function

```
bool uLang::ToJSON(const T & MemberValue,const char * MemberName,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 315–331

```
317 Если (!JSON)
319   Возвращает false
322 Объявляет — JSONValue Member;
323 Если (!ToJSON(MemberValue, &Member, Allocator))
325   Возвращает false
328 Вызывает JSON->AddMember(JSONStringRef(MemberName), Member, Allocator)
330 Возвращает true
```

<a id="sym-1576238"></a>

## uLang::ToJSON

Source/Runtime/Solaris/uLangJSON/Public/uLang/JSON/JSON.h, строка 337 · function

```
bool uLang::ToJSON(const TOptional<T> & MemberValue,const char * MemberName,JSONValue * JSON,JSONMemoryPoolAllocator & Allocator)
```

AST · строки 337–350

```
339 Если (!JSON)
341   Возвращает false
344 Если (!MemberValue.IsSet())
346   Возвращает true
349 Возвращает ToJSON(MemberValue.GetValue(), MemberName, JSON, Allocator)
```

<a id="sym-1576239"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogSolaris)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1576240"></a>

## uLangUE_Impl::AssertFailed

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 22 · function

```
uLang::EErrorAction uLangUE_Impl::AssertFailed(uLang::EAssertSeverity Severity,const ANSICHAR * ExprText,const ANSICHAR * FileText,int32_t Line,const ANSICHAR * Format,...)
```

AST · строки 22–41

```
24 Объявляет — va_list Args;
25 Вызывает va_start(Args, Format)
26 Объявляет — uLang::CUTF8String Message(Format, Args);
27 Вызывает va_end(Args)
29 Ветка препроцессора — #if DO_CHECK || DO_GUARD_SLOW || DO_ENSURE
30   Вызывает FDebug::EnsureFailed(ExprText, FileText, Line, nullptr, UTF8_TO_TCHAR(*Message))
31   Ветка препроцессора — #else
35     Вызывает UE_LOGF(LogSolaris, Error, "%ls", UTF8_TO_TCHAR(*Message))
38 Возвращает (Severity == uLang::EAssertSeverity::Fatal || FPlatformMisc::IsDebuggerPresent()) ? uLang::EErrorAction::Break : uLang::EErrorAction::Continue
```

<a id="sym-1576241"></a>

## uLangUE_Impl::LogMessage

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 44 · function

```
void uLangUE_Impl::LogMessage(uLang::ELogVerbosity Verbosity,const char * Format,...)
```

AST · строки 44–80

```
46 Ветка препроцессора — #if !NO_LOGGING
47   Объявляет — va_list Args;
48   Вызывает va_start(Args, Format)
49   Объявляет — uLang::CUTF8String Message(Format, Args);
50   Вызывает va_end(Args)
53   Если (uLang::GetSystemParams()._Verbosity < Verbosity)
55     Завершает вызов без значения
58   Объявляет — ELogVerbosity::Type UEVerbosity;
59   Выбор ветви — switch (Verbosity)
61     Ветка uLang::ELogVerbosity::Error
61       Записывает в UEVerbosity значение ELogVerbosity::Error
61       Выходит из ближайшего цикла или switch — break;
62     Ветка uLang::ELogVerbosity::Warning
62       Записывает в UEVerbosity значение ELogVerbosity::Warning
62       Выходит из ближайшего цикла или switch — break;
63     Ветка uLang::ELogVerbosity::Log
63       Записывает в UEVerbosity значение ELogVerbosity::Log
63       Выходит из ближайшего цикла или switch — break;
64     Ветка uLang::ELogVerbosity::Verbose
64       Записывает в UEVerbosity значение ELogVerbosity::Verbose
64       Выходит из ближайшего цикла или switch — break;
65     Ветка uLang::ELogVerbosity::Display
66     Ветка default
66       Записывает в UEVerbosity значение ELogVerbosity::Display
66       Выходит из ближайшего цикла или switch — break;
70   Если (Verbosity <= uLang::ELogVerbosity::Verbose)
72     Объявляет — FILE* Out = Verbosity <= uLang::ELogVerbosity::Warning ? stderr : stdout;
73     Вызывает ::fprintf(Out, "%s\n", *Message)
77   Объявляет — FString MessageW(*Message);
78   Вызывает GLog->Serialize(*MessageW, UEVerbosity, LogSolaris.GetCategoryName())
```

<a id="sym-1576242"></a>

## uLangUE::Initialize

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 83 · function

```
void uLangUE::Initialize()
```

AST · строки 83–101

```
86 Объявляет — const size_t PreviousNumActiveInitializations = uLangUE_Impl::NumActiveInitializations++;
87 Если (!PreviousNumActiveInitializations)
90   Объявляет — uLang::SSystemParams SystemParams = { ULANG_API_VERSION, [](size_t NumBytes) -> void* { return FMemory::Malloc(NumBytes); }, [](void* Memory, size_t NumBytes) -> void* { return FMemory::Realloc(Memory, NumBytes); }, &FMemory::Free, uLangUE_Impl::AssertFailedFn, &uLangUE_Impl::LogMessage, };
99   Вызывает uLang::Initialize(SystemParams)
```

<a id="sym-1576243"></a>

## uLangUE::Initialize::__anon296fce900102

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 92 · function

```
void * uLangUE::Initialize::__anon296fce900102()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FMemory::Malloc(NumBytes)
```

<a id="sym-1576244"></a>

## uLangUE::Initialize::__anon296fce900202

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 93 · function

```
void * uLangUE::Initialize::__anon296fce900202()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Возвращает FMemory::Realloc(Memory, NumBytes)
```

<a id="sym-1576245"></a>

## uLangUE::DeInitialize

Source/Runtime/Solaris/uLangUE/Private/ULangUE.cpp, строка 103 · function

```
void uLangUE::DeInitialize()
```

AST · строки 103–112

```
106 Объявляет — const size_t PreviousNumActiveInitializations = uLangUE_Impl::NumActiveInitializations--;
107 Вызывает ULANG_ASSERT(PreviousNumActiveInitializations > 0)
108 Если (PreviousNumActiveInitializations == 1)
110   Вызывает uLang::DeInitialize()
```

<a id="sym-1576246"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Solaris/uLangUE/Public/SolarisLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSolaris,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1576247"></a>

## uLangUE::Initialize

Source/Runtime/Solaris/uLangUE/Public/ULangUE.h, строка 8 · prototype

```
void uLangUE::Initialize()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576242)

<a id="sym-1576248"></a>

## uLangUE::DeInitialize

Source/Runtime/Solaris/uLangUE/Public/ULangUE.h, строка 9 · prototype

```
void uLangUE::DeInitialize()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576245)

<a id="sym-1576249"></a>

## FULangConversionUtils::FStringToULangStr

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 21 · function

```
uLang::CUTF8String FULangConversionUtils::FStringToULangStr(const FString & String)
```

AST · строки 21–27

```
24 Объявляет — FTCHARToUTF8 UFT8String(*String, String.Len());
25 Объявляет — const uLang::UTF8Char* UTF8CStr = (const uLang::UTF8Char*)UFT8String.Get();
26 Возвращает uLang::CUTF8String(uLang::CUTF8StringView(UTF8CStr, UTF8CStr + UFT8String.Length()))
```

<a id="sym-1576250"></a>

## FULangConversionUtils::FUtf8StringToULangStr

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 29 · function

```
uLang::CUTF8String FULangConversionUtils::FUtf8StringToULangStr(const FUtf8String & String)
```

AST · строки 29–32

```
31 Возвращает FUtf8StringViewToULangString(FUtf8StringView(*String, String.Len()))
```

<a id="sym-1576251"></a>

## FULangConversionUtils::TCharToULangStr

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 34 · function

```
uLang::CUTF8String FULangConversionUtils::TCharToULangStr(const TCHAR * Text)
```

AST · строки 34–39

```
36 Объявляет — FTCHARToUTF8 UFT8String(Text);
37 Объявляет — const uLang::UTF8Char* UTF8CStr = (const uLang::UTF8Char*)UFT8String.Get();
38 Возвращает uLang::CUTF8String(uLang::CUTF8StringView(UTF8CStr, UTF8CStr + UFT8String.Length()))
```

<a id="sym-1576252"></a>

## FULangConversionUtils::FNameToULangStr

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 41 · function

```
uLang::CUTF8String FULangConversionUtils::FNameToULangStr(const FName & NameId)
```

AST · строки 41–44

```
43 Возвращает FUtf8StringViewToULangString(WriteToUtf8String<FName::StringBufferSize>(NameId).ToView())
```

<a id="sym-1576253"></a>

## FULangConversionUtils::FNameToULangSymbol

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 46 · function

```
uLang::CSymbol FULangConversionUtils::FNameToULangSymbol(const FName & NameId,uLang::CSymbolTable & uLangSymTable)
```

AST · строки 46–49

```
48 Возвращает uLangSymTable.AddChecked(FUtf8StringViewToULangStringView(WriteToUtf8String<FName::StringBufferSize>(NameId).ToView()))
```

<a id="sym-1576254"></a>

## FULangConversionUtils::TCharToULangSymbol

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 51 · function

```
uLang::CSymbol FULangConversionUtils::TCharToULangSymbol(const TCHAR * Text,uLang::CSymbolTable & uLangSymTable)
```

AST · строки 51–55

```
53 Объявляет — FTCHARToUTF8 UFT8String(Text);
54 Возвращает uLangSymTable.AddChecked(UFT8String.Get())
```

<a id="sym-1576255"></a>

## FULangConversionUtils::FStringToULangSymbol

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 57 · function

```
uLang::CSymbol FULangConversionUtils::FStringToULangSymbol(const FString & String,uLang::CSymbolTable & uLangSymTable)
```

AST · строки 57–64

```
59 Объявляет — FTCHARToUTF8 UFT8String(*String, String.Len());
60 Объявляет — const uLang::UTF8Char* UTF8Start = (const uLang::UTF8Char*)UFT8String.Get();
61 Объявляет — uLang::CUTF8StringView StrView(UTF8Start, UTF8Start + UFT8String.Length());
63 Возвращает uLangSymTable.AddChecked(StrView)
```

<a id="sym-1576256"></a>

## FULangConversionUtils::FUtf8StringViewToULangStringView

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 66 · function

```
uLang::CUTF8StringView FULangConversionUtils::FUtf8StringViewToULangStringView(const FUtf8StringView & StringView)
```

AST · строки 66–69

```
68 Возвращает uLang::CUTF8StringView((const uLang::UTF8Char*)StringView.GetData(), (const uLang::UTF8Char*)StringView.GetData() + StringView.Len())
```

<a id="sym-1576257"></a>

## FULangConversionUtils::FUtf8StringViewToULangString

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 71 · function

```
uLang::CUTF8String FULangConversionUtils::FUtf8StringViewToULangString(const FUtf8StringView & StringView)
```

Возвращает результат FUtf8StringViewToULangStringView с аргументами StringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FUtf8StringViewToULangStringView(StringView)
```

<a id="sym-1576258"></a>

## FULangConversionUtils::ULangStrToFString

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 78 · function

```
FString FULangConversionUtils::ULangStrToFString(const uLang::CUTF8String & ULangString)
```

AST · строки 78–81

```
80 Возвращает UTF8_TO_TCHAR(ULangString.AsUTF8())
```

<a id="sym-1576259"></a>

## FULangConversionUtils::ULangStrToFUtf8String

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 83 · function

```
FUtf8String FULangConversionUtils::ULangStrToFUtf8String(const uLang::CUTF8String & ULangString)
```

AST · строки 83–86

```
85 Возвращает FUtf8String::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(ULangString.AsUTF8()), ULangString.ByteLen())
```

<a id="sym-1576260"></a>

## FULangConversionUtils::ULangStrToTString

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 89 · prototype

```
TString<CharType> FULangConversionUtils::ULangStrToTString(const uLang::CUTF8String & ULangString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1576261"></a>

## FULangConversionUtils::ULangStrToTString

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 92 · function

```
TString<TCHAR> FULangConversionUtils::ULangStrToTString(const uLang::CUTF8String & ULangString)
```

Возвращает результат ULangStrToFString с аргументами ULangString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает ULangStrToFString(ULangString)
```

<a id="sym-1576262"></a>

## FULangConversionUtils::ULangStrToTString

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 98 · function

```
TString<UTF8CHAR> FULangConversionUtils::ULangStrToTString(const uLang::CUTF8String & ULangString)
```

Возвращает результат ULangStrToFUtf8String с аргументами ULangString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает ULangStrToFUtf8String(ULangString)
```

<a id="sym-1576263"></a>

## FULangConversionUtils::ULangStrToFName

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 103 · function

```
FName FULangConversionUtils::ULangStrToFName(const uLang::CUTF8String & ULangString)
```

AST с фрагментами · строки 103–108

```
105 Объявляет — FName Result;
106 Операция — UE_AUTORTFM_OPEN{ Result = FName(UTF8_TO_TCHAR(ULangString.AsUTF8())); }
107 Возвращает Result
```

<a id="sym-1576264"></a>

## FULangConversionUtils::ULangStringViewToFUtf8StringView

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 110 · function

```
FUtf8StringView FULangConversionUtils::ULangStringViewToFUtf8StringView(const uLang::CUTF8StringView & ULangStringView)
```

AST · строки 110–113

```
112 Возвращает FUtf8StringView((const UTF8CHAR*)ULangStringView.Data(), ULangStringView.ByteLen())
```

<a id="sym-1576265"></a>

## FULangConversionUtils::ULangStrToFUtf8StringView

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 115 · function

```
FUtf8StringView FULangConversionUtils::ULangStrToFUtf8StringView(const uLang::CUTF8String & ULangString)
```

AST · строки 115–118

```
117 Возвращает ULangStringViewToFUtf8StringView(ULangString.ToStringView())
```

<a id="sym-1576266"></a>

## FULangConversionUtils::UeToULangFunctionName

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 123 · function

```
FString FULangConversionUtils::UeToULangFunctionName(const FString & UEFunctionName)
```

AST · строки 123–127

```
126 Возвращает UEFunctionName
```

<a id="sym-1576267"></a>

## FULangConversionUtils::UeToULangDataName

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 130 · function

```
FString FULangConversionUtils::UeToULangDataName(const FString & UEDataName)
```

AST · строки 130–134

```
133 Возвращает UEDataName
```

<a id="sym-1576268"></a>

## FULangConversionUtils::UeToULangLocalVarName

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 136 · function

```
FString FULangConversionUtils::UeToULangLocalVarName(const FString & UELocalVarName)
```

AST · строки 136–140

```
139 Возвращает UELocalVarName
```

<a id="sym-1576269"></a>

## TuLangSymbolKeyFuncs::GetSetKey

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 148 · function

```
const uLang::CSymbol & TuLangSymbolKeyFuncs::GetSetKey(typename Super::ElementInitType Element)
```

Границы Ctags · строки 148–151

```
150 Возвращает Element.Key
```

<a id="sym-1576270"></a>

## TuLangSymbolKeyFuncs::Matches

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 152 · function

```
bool TuLangSymbolKeyFuncs::Matches(const uLang::CSymbol & A,const uLang::CSymbol & B)
```

AST · строки 152–155

```
154 Возвращает (A == B)
```

<a id="sym-1576271"></a>

## TuLangSymbolKeyFuncs::GetKeyHash

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 156 · function

```
uint32 TuLangSymbolKeyFuncs::GetKeyHash(const uLang::CSymbol & Key)
```

AST · строки 156–159

```
158 Возвращает GetTypeHash(Key.GetId())
```

<a id="sym-1576272"></a>

## uLang::GetTypeHash

Source/Runtime/Solaris/uLangUE/Public/ULangUEUtils.h, строка 168 · function

```
uint32 uLang::GetTypeHash(const STextPosition & TextPosition)
```

AST · строки 168–171

```
170 Возвращает ::GetTypeHash(TextPosition._Row) ^ ::GetTypeHash(TextPosition._Column)
```

<a id="sym-1576273"></a>

## FSoundFieldDecoder::FSoundFieldDecoder

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 12 · function

```
FSoundFieldDecoder::FSoundFieldDecoder()
```

AST с фрагментами · строки 12–83

```
15 Объявляет — constexpr const float DEG_2_RAD = PI / 180.0f;
16 Объявляет — const int32 NumVirtualChannels = 9;
17 Объявляет — const int32 NumAmbiChannels = 4;
20 Объявляет — const float G = FMath::Sqrt(1.0f / 7.0f);
23 Вызывает FoaVirtualSpeakerWordLockedGains.Reset()
24 Вызывает FoaVirtualSpeakerWordLockedGains.AddZeroed(NumVirtualChannels * NumAmbiChannels)
25 Объявляет — float* RESTRICT SpeakerGainsPtr = FoaVirtualSpeakerWordLockedGains.GetData();
27 Цикл — for (int32 OutChan = 0; OutChan < NumVirtualChannels; ++OutChan)
29   Объявляет — const Audio::FChannelPositionInfo& CurrSpeakerPos = VirtualSpeakerLocationsHorzOnly[OutChan];
32   Если (CurrSpeakerPos.Channel == EAudioMixerChannel::LowFrequency)
34     Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
35     Переходит к следующей итерации — continue;
38   Объявляет — const float Azimuth = CurrSpeakerPos.Azimuth * DEG_2_RAD;
39   Объявляет — const float Elevation = CurrSpeakerPos.Elevation * DEG_2_RAD;
42   Вызывает FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(1/*first order*/, Azimuth, Elevation, SpeakerGainsPtr)
45   Цикл — for (int i = 0; i < NumAmbiChannels; ++i)
47     Обновляет SpeakerGainsPtr[i] операцией *= с G
49   Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
53 Записывает в SpeakerGainsPtr значение FoaVirtualSpeakerWordLockedGains.GetData()
56 Объявляет — constexpr const int32 FrontRightOffset = NumAmbiChannels * EAudioMixerChannel::FrontRight;
57 Объявляет — constexpr const int32 FrontCenterOffset = NumAmbiChannels * EAudioMixerChannel::FrontCenter;
58 Объявляет — constexpr const int32 BackLeftOffest = NumAmbiChannels * EAudioMixerChannel::BackLeft;
59 Объявляет — constexpr const int32 BackRightOffset = NumAmbiChannels * EAudioMixerChannel::BackRight;
60 Объявляет — constexpr const int32 BackCenterOffset = NumAmbiChannels * EAudioMixerChannel::BackCenter;
62 Объявляет — VectorRegister FrontLeftGains = VectorLoadAligned(SpeakerGainsPtr);
63 Объявляет — VectorRegister FrontRightGains = VectorLoadAligned(SpeakerGainsPtr + FrontRightOffset);
64 Объявляет — VectorRegister FrontCenterGains = VectorLoadAligned(SpeakerGainsPtr + FrontCenterOffset);
65 Объявляет — VectorRegister BackLeftGains = VectorLoadAligned(SpeakerGainsPtr + BackLeftOffest);
66 Объявляет — VectorRegister BackRightGains = VectorLoadAligned(SpeakerGainsPtr + BackRightOffset);
67 Объявляет — VectorRegister BackCenterGains = VectorLoadAligned(SpeakerGainsPtr + BackCenterOffset);
69 Записывает в FrontLeftGains значение VectorMultiplyAdd(Sqrt2Over2Vec, FrontCenterGains, FrontLeftGains)
70 Записывает в FrontRightGains значение VectorMultiplyAdd(Sqrt2Over2Vec, FrontCenterGains, FrontRightGains)
71 Вызывает VectorStoreAligned(FrontLeftGains, SpeakerGainsPtr)
72 Вызывает VectorStoreAligned(FrontRightGains, SpeakerGainsPtr + FrontRightOffset)
74 Записывает в BackLeftGains значение VectorMultiplyAdd(Sqrt2Over2Vec, BackCenterGains, BackLeftGains)
75 Записывает в BackRightGains значение VectorMultiplyAdd(Sqrt2Over2Vec, BackCenterGains, BackRightGains)
76 Вызывает VectorStoreAligned(BackLeftGains, SpeakerGainsPtr + BackLeftOffest)
77 Вызывает VectorStoreAligned(BackRightGains, SpeakerGainsPtr + BackRightOffset)
79 Вызывает VectorStoreAligned(VectorZero(), SpeakerGainsPtr + FrontCenterOffset)
80 Вызывает VectorStoreAligned(VectorZero(), SpeakerGainsPtr + BackCenterOffset)
82 Записывает в TargetSpeakerGains значение FoaVirtualSpeakerWordLockedGains
```

<a id="sym-1576274"></a>

## FSoundFieldDecoder::DecodeAudioDirectlyToDeviceOutputPositions

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 85 · function

```
void FSoundFieldDecoder::DecodeAudioDirectlyToDeviceOutputPositions(const FAmbisonicsSoundfieldBuffer & InputData,const FSoundfieldSpeakerPositionalData & OutputPositions,Audio::FAlignedFloatBuffer & OutputData)
```

AST с фрагментами · строки 85–202

```
87 Если (InputData.NumChannels == 0 || InputData.AudioBuffer.Num() == 0)
89   Вызывает FMemory::Memzero(OutputData.GetData(), OutputData.Num() * sizeof(float))
90   Завершает вызов без значения
93 Объявляет — constexpr const float DEG_2_RAD = PI / 180.0f;
95 Объявляет — const int32 NumFrames = InputData.AudioBuffer.Num() / InputData.NumChannels;
96 Объявляет — const int32 NumOutputChannels = OutputPositions.NumChannels;
97 Объявляет — const int32 NumAmbiChannels = InputData.NumChannels;
99 Объявляет — int32 AmbiOrder = 0;
100 Если (NumAmbiChannels == 4)
102   Записывает в AmbiOrder значение 1
104 Иначе
104   Если (NumAmbiChannels == 9)
106     Записывает в AmbiOrder значение 2
108   Иначе
108     Если (NumAmbiChannels == 16)
110       Записывает в AmbiOrder значение 3
112     Иначе
112       Если (NumAmbiChannels == 25)
114         Записывает в AmbiOrder значение 4
116       Иначе
116         Если (NumAmbiChannels == 36)
118           Записывает в AmbiOrder значение 5
120         Иначе
123           Вызывает checkNoEntry()
126 Вызывает check(NumOutputChannels > 0)
127 Вызывает check(OutputData.Num() == NumFrames * NumOutputChannels)
129 Записывает в CurrentSpeakerGains значение TargetSpeakerGains
130 Вызывает TargetSpeakerGains.Reset()
131 Вызывает TargetSpeakerGains.AddZeroed(NumOutputChannels * NumAmbiChannels)
135 Объявляет — float* RESTRICT SpeakerGainsPtr = TargetSpeakerGains.GetData();
136 Объявляет — float* RESTRICT OutputBufferPtrBuffer = OutputData.GetData();
137 Объявляет — const float* RESTRICT pAmbiFrame = InputData.AudioBuffer.GetData();
140 Вызывает FMemory::Memzero(OutputData.GetData(), sizeof(float) * OutputData.Num())
143 Объявляет — const float G = FMath::Sqrt(1.0f / static_cast<float>(NumOutputChannels));
147 Объявляет — FVector2D ListenerRotationSphericalCoord = OutputPositions.Rotation.Vector().UnitCartesianToSpherical();
148 Вызывает FSphericalHarmonicCalculator::AdjustUESphericalCoordinatesForAmbisonics(ListenerRotationSphericalCoord)
149 Вызывает check(OutputPositions.ChannelPositions)
152 Объявляет — bool bShouldInterpolate = TargetSpeakerGains.Num() == CurrentSpeakerGains.Num();
153 Обновляет bShouldInterpolate операцией |= с !FMath::IsNearlyEqual(ListenerRotationSphericalCoord.X, LastListenerRotationSphericalCoord.X)
154 Обновляет bShouldInterpolate операцией |= с !FMath::IsNearlyEqual(ListenerRotationSphericalCoord.Y, LastListenerRotationSphericalCoord.Y)
157 Цикл — for (int32 OutChan = 0; OutChan < NumOutputChannels; ++OutChan)
160   Объявляет — const Audio::FChannelPositionInfo& CurrSpeakerPos = (*OutputPositions.ChannelPositions)[OutChan];
163   Если (CurrSpeakerPos.Channel == EAudioMixerChannel::LowFrequency || CurrSpeakerPos.Channel == EAudioMixerChannel::FrontCenter)
165     Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
166     Переходит к следующей итерации — continue;
169   Объявляет — const float Theta = ListenerRotationSphericalCoord.X - CurrSpeakerPos.Azimuth * DEG_2_RAD;
170   Объявляет — const float Phi = ListenerRotationSphericalCoord.Y - CurrSpeakerPos.Elevation * DEG_2_RAD;
173   Вызывает FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(AmbiOrder, Theta, Phi, SpeakerGainsPtr)
176   Цикл — for (int i = 0; i < NumAmbiChannels; ++i)
178     Обновляет SpeakerGainsPtr[i] операцией *= с G
181   Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
185 Записывает в SpeakerGainsPtr значение TargetSpeakerGains.GetData()
188 Если (NumAmbiChannels == 4)
190   Вызывает FirstOrderDecodeLoop(NumFrames, NumOutputChannels, pAmbiFrame, NumAmbiChannels, SpeakerGainsPtr, OutputBufferPtrBuffer)
192 Иначе
192   Если (NumAmbiChannels % 4 == 0)
195     Вызывает OddOrderDecodeLoop(NumFrames, NumOutputChannels, pAmbiFrame, NumAmbiChannels, SpeakerGainsPtr, OutputBufferPtrBuffer)
197   Иначе
199     Вызывает EvenOrderDecodeLoop(NumFrames, NumOutputChannels, pAmbiFrame, NumAmbiChannels, SpeakerGainsPtr, OutputBufferPtrBuffer)
```

<a id="sym-1576275"></a>

## FSoundFieldDecoder::FirstOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 204 · function

```
void FSoundFieldDecoder::FirstOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

AST · строки 204–221

```
206 Объявляет — VectorRegister CurrSpeakerGain = VectorRegister();
207 Объявляет — VectorRegister CurrAmbiFrame = VectorRegister();
209 Цикл — for (int32 OutFrame = 0; OutFrame < NumFrames; ++OutFrame)
211   Записывает в CurrAmbiFrame значение VectorLoadAligned(pAmbiFrame + OutFrame * NumAmbiChannels)
214   Цикл — for (int32 OutChannel = 0; OutChannel < NumOutputChannels; ++OutChannel)
216     Объявляет — const int32 FrameOffset = OutFrame * NumOutputChannels;
217     Записывает в CurrSpeakerGain значение VectorLoadAligned(SpeakerGainsPtr + (OutChannel * NumAmbiChannels))
218     Обновляет OutputBufferPtrBuffer[FrameOffset + OutChannel] операцией += с VectorGetComponent(VectorDot4(CurrAmbiFrame, CurrSpeakerGain), 0)
```

<a id="sym-1576276"></a>

## FSoundFieldDecoder::OddOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 223 · function

```
void FSoundFieldDecoder::OddOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

AST · строки 223–247

```
225 Объявляет — VectorRegister CurrSpeakerGain = VectorRegister();
226 Объявляет — VectorRegister CurrAmbiVector = VectorRegister();
228 Объявляет — const int32 NumAmbiVectors = NumAmbiChannels / 4;
230 Цикл — for (int32 OutFrame = 0; OutFrame < NumFrames; ++OutFrame)
232   Объявляет — const int32 FrameOffset = OutFrame * NumOutputChannels;
233   Объявляет — const int32 AmbiFrameOffset = (OutFrame * NumAmbiChannels);
235   Цикл — for (int32 AmbiVectorOffset = 0; AmbiVectorOffset < NumAmbiChannels; AmbiVectorOffset+= 4)
237     Записывает в CurrAmbiVector значение VectorLoadAligned(pAmbiFrame + AmbiFrameOffset + AmbiVectorOffset)
240     Цикл — for (int32 Channel = 0; Channel < NumOutputChannels; ++Channel)
242       Записывает в CurrSpeakerGain значение VectorLoadAligned(SpeakerGainsPtr + (Channel * NumAmbiChannels) + AmbiVectorOffset)
243       Обновляет OutputBufferPtrBuffer[FrameOffset + Channel] операцией += с VectorGetComponent(VectorDot4(CurrAmbiVector, CurrSpeakerGain), 0)
```

<a id="sym-1576277"></a>

## FSoundFieldDecoder::EvenOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 249 · function

```
void FSoundFieldDecoder::EvenOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

AST · строки 249–286

```
251 Объявляет — VectorRegister CurrSpeakerGain = VectorRegister();
252 Объявляет — VectorRegister CurrAmbiVector = VectorRegister();
254 Объявляет — const int32 NumAmbiVectors = NumAmbiChannels / 4;
255 Объявляет — const int32 VectorizedAmbiChannels = NumAmbiVectors * 4;
257 Цикл — for (int32 OutFrame = 0; OutFrame < NumFrames; ++OutFrame)
259   Объявляет — const int32 FrameOffset = OutFrame * NumOutputChannels;
260   Объявляет — const int32 AmbiFrameOffset = (OutFrame * NumAmbiChannels);
262   Цикл — for (int32 AmbiVectorOffset = 0; AmbiVectorOffset < VectorizedAmbiChannels; AmbiVectorOffset += 4)
264     Записывает в CurrAmbiVector значение VectorLoad(pAmbiFrame + AmbiFrameOffset + AmbiVectorOffset)
267     Цикл — for (int32 Channel = 0; Channel < NumOutputChannels; ++Channel)
269       Записывает в CurrSpeakerGain значение VectorLoad(SpeakerGainsPtr + (Channel * NumAmbiChannels) + AmbiVectorOffset)
270       Обновляет OutputBufferPtrBuffer[FrameOffset + Channel] операцией += с VectorGetComponent(VectorDot4(CurrAmbiVector, CurrSpeakerGain), 0)
275   Цикл — for (int32 AmbiCh = VectorizedAmbiChannels; AmbiCh < NumAmbiChannels; ++AmbiCh)
277     Объявляет — const float AmbiSample = pAmbiFrame[AmbiFrameOffset + AmbiCh];
279     Цикл — for (int32 Channel = 0; Channel < NumOutputChannels; ++Channel)
281       Объявляет — const float SpeakerGain = SpeakerGainsPtr[(Channel * NumAmbiChannels) + AmbiCh];
282       Обновляет OutputBufferPtrBuffer[FrameOffset + Channel] операцией += с SpeakerGain * AmbiSample
```

<a id="sym-1576278"></a>

## FSoundFieldDecoder::DecodeAudioToSevenOneAndDownmixToDevice

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 290 · function

```
void FSoundFieldDecoder::DecodeAudioToSevenOneAndDownmixToDevice(const FAmbisonicsSoundfieldBuffer & InputData,const FSoundfieldSpeakerPositionalData & OutputPositions,Audio::FAlignedFloatBuffer & OutputData)
```

AST с фрагментами · строки 290–429

```
292 Если (InputData.NumChannels == 0 || InputData.AudioBuffer.Num() == 0)
294   Вызывает FMemory::Memzero(OutputData.GetData(), OutputData.Num() * sizeof(float))
295   Завершает вызов без значения
298 Объявляет — constexpr const float DEG_2_RAD = PI / 180.0f;
300 Объявляет — const int32 NumFrames = InputData.AudioBuffer.Num() / InputData.NumChannels;
301 Объявляет — const int32 NumOutputSamples = OutputData.Num();
302 Объявляет — const int32 NumAmbiChannels = InputData.NumChannels;
303 Объявляет — const int32 NumVirtualOutputSamples = NumFrames * 8;
305 Объявляет — const int32 NumOutputChannels = OutputPositions.NumChannels;
306 Объявляет — const int32 NumVirtualChannels = VirtualSpeakerLocationsHorzOnly.Num();
308 Объявляет — int32 AmbiOrder = 0;
309 Если (NumAmbiChannels == 4)
311   Записывает в AmbiOrder значение 1
313 Иначе
313   Если (NumAmbiChannels == 9)
315     Записывает в AmbiOrder значение 2
317   Иначе
317     Если (NumAmbiChannels == 16)
319       Записывает в AmbiOrder значение 3
321     Иначе
321       Если (NumAmbiChannels == 25)
323         Записывает в AmbiOrder значение 4
325       Иначе
325         Если (NumAmbiChannels == 36)
327           Записывает в AmbiOrder значение 5
329         Иначе
332           Вызывает checkNoEntry()
336 Объявляет — const bool bDecodeDirectToOutBuffer = (NumOutputChannels == (NumVirtualChannels - 1));
337 Вызывает check(NumVirtualChannels == 9)
340 Объявляет — FQuat RelativeRotation = OutputPositions.Rotation * InputData.Rotation;
341 Объявляет — FVector2D ListenerRotationSphericalCoord = RelativeRotation.Vector().UnitCartesianToSpherical();
342 Вызывает FSphericalHarmonicCalculator::AdjustUESphericalCoordinatesForAmbisonics(ListenerRotationSphericalCoord)
345 Вызывает VirtualSpeakerScratchBuffers.Reset()
346 Вызывает VirtualSpeakerScratchBuffers.AddZeroed(NumFrames * 8)
349 Объявляет — bool bShouldInterpolate = !FMath::IsNearlyEqual(ListenerRotationSphericalCoord.X, LastListenerRotationSphericalCoord.X);
350 Обновляет bShouldInterpolate операцией |= с !FMath::IsNearlyEqual(ListenerRotationSphericalCoord.Y, LastListenerRotationSphericalCoord.Y)
352 Если (bShouldInterpolate)
354   Записывает в CurrentSpeakerGains значение TargetSpeakerGains
355   Записывает в TargetSpeakerGains значение FoaVirtualSpeakerWordLockedGains
356   Объявляет — FVector ListenerRot = RelativeRotation.Euler();
357   Вызывает FoaRotationInPlace(TargetSpeakerGains, ListenerRot.X, ListenerRot.Y, ListenerRot.Z)
360   Если (CurrentSpeakerGains.Num() != TargetSpeakerGains.Num())
362     Записывает в CurrentSpeakerGains значение TargetSpeakerGains
363     Записывает в bShouldInterpolate значение false
368 Объявляет — float* RESTRICT SpeakerGainsPtr = bShouldInterpolate? CurrentSpeakerGains.GetData() : TargetSpeakerGains.GetData();
369 Объявляет — const float* RESTRICT AmbiInputBufferPtr = InputData.AudioBuffer.GetData();
370 Объявляет — float* RESTRICT OutputBufferPtr = bDecodeDirectToOutBuffer ? OutputData.GetData() : VirtualSpeakerScratchBuffers.GetData();
371 Объявляет — VectorRegister CurrSpeakerGain = VectorRegister();
372 Объявляет — VectorRegister CurrAmbiFrame = VectorRegister();
373 Объявляет — constexpr const int32 OutputChannelIndexWrapMask = 0x00000007;
374 Объявляет — constexpr const int32 AmbiChannelIndexWrapMask = ~0x3;
376 Если (!bShouldInterpolate)
379   Цикл — for (uint64 OutSample = 0; OutSample < NumVirtualOutputSamples; ++OutSample)
381     Объявляет — const uint64 ChannelOffset = OutSample & OutputChannelIndexWrapMask;
386     Записывает в CurrAmbiFrame значение VectorLoadAligned(AmbiInputBufferPtr + ((OutSample >> 1) & AmbiChannelIndexWrapMask))
387     Записывает в CurrSpeakerGain значение VectorLoadAligned(SpeakerGainsPtr + (ChannelOffset << 2))
389     Записывает в OutputBufferPtr[OutSample] значение VectorGetComponent(VectorDot4(CurrAmbiFrame, CurrSpeakerGain), 0)
392 Иначе
394   Вызывает SpeakerGainLerper.Init(CurrentSpeakerGains, TargetSpeakerGains, NumFrames)
395   Объявляет — const Audio::FAlignedFloatBuffer& SpeakerGainLerpDeltas = SpeakerGainLerper.GetDeltaBuffer();
396   Объявляет — const float* RESTRICT SpeakerGainLerpDeltasPtr = SpeakerGainLerpDeltas.GetData();
397   Объявляет — VectorRegister CurrSpeakerGainDelta = VectorRegister();
400   Цикл — for (uint64 OutSample = 0; OutSample < NumVirtualOutputSamples; ++OutSample)
402     Объявляет — const uint64 ChannelOffset = OutSample & OutputChannelIndexWrapMask;
403     Объявляет — const uint64 SpeakerGainOffset = ChannelOffset << 2;
408     Записывает в CurrAmbiFrame значение VectorLoadAligned(AmbiInputBufferPtr + ((OutSample >> 1) & AmbiChannelIndexWrapMask))
409     Записывает в CurrSpeakerGain значение VectorLoadAligned(SpeakerGainsPtr + SpeakerGainOffset)
410     Записывает в CurrSpeakerGainDelta значение VectorLoadAligned(SpeakerGainLerpDeltasPtr + SpeakerGainOffset)
412     Записывает в OutputBufferPtr[OutSample] значение VectorGetComponent(VectorDot4(CurrAmbiFrame, CurrSpeakerGain), 0)
415     Объявляет — VectorRegister UpdatedSpeakerGain = VectorAdd(CurrSpeakerGain, CurrSpeakerGainDelta);
416     Вызывает VectorStoreAligned(UpdatedSpeakerGain, SpeakerGainsPtr + SpeakerGainOffset)
421 Если (!bDecodeDirectToOutBuffer)
423   Вызывает FMemory::Memzero(OutputData.GetData(), OutputData.Num() * sizeof(float))
424   Вызывает Audio::FMixerDevice::Get2DChannelMap(false, 8, NumOutputChannels, false, MixdownGainsMap)
425   Вызывает Audio::DownmixAndSumIntoBuffer(8, NumOutputChannels, VirtualSpeakerScratchBuffers, OutputData, MixdownGainsMap.GetData())
428 Записывает в LastListenerRotationSphericalCoord значение ListenerRotationSphericalCoord
```

<a id="sym-1576279"></a>

## FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 431 · function

```
void FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(const FAmbisonicsSoundfieldBuffer & InputData,FAmbisonicsSoundfieldBuffer & OutputData,const FQuat & DestinationRotation,const FQuat & PreviousRotation)
```

AST с фрагментами · строки 431–528

```
433 Вызывает check(InputData.NumChannels == 4)
434 Объявляет — const int32 NumFrames = InputData.AudioBuffer.Num() / InputData.NumChannels;
436 Объявляет — VectorRegister InputAmbiFrame = VectorRegister();
437 Объявляет — const float* RESTRICT InputBufferPtr = InputData.AudioBuffer.GetData();
438 Объявляет — float* RESTRICT OutputBufferPtr = OutputData.AudioBuffer.GetData();
440 Объявляет — FVector CurrentEulerRotationVector = PreviousRotation.Euler();
441 Объявляет — FVector TargetEulerRotationVector = DestinationRotation.Euler();
444 Объявляет — bool bHasRotated = !FMath::IsNearlyEqual(CurrentEulerRotationVector.X, TargetEulerRotationVector.X);
445 Обновляет bHasRotated операцией |= с !FMath::IsNearlyEqual(CurrentEulerRotationVector.Y, TargetEulerRotationVector.Y)
446 Обновляет bHasRotated операцией |= с !FMath::IsNearlyEqual(CurrentEulerRotationVector.Z, TargetEulerRotationVector.Z)
449 Объявляет — FMatrix TargetRotationMatrix;
450 Вызывает SphereHarmCalc.GenerateFirstOrderRotationMatrixGivenDegrees(TargetEulerRotationVector.X, TargetEulerRotationVector.Y, TargetEulerRotationVector.Z, TargetRotationMatrix)
452 Объявляет — VectorRegister RotMatrixRow0 = VectorLoadAligned(TargetRotationMatrix.M[0]);
453 Объявляет — VectorRegister RotMatrixRow1 = VectorLoadAligned(TargetRotationMatrix.M[1]);
454 Объявляет — VectorRegister RotMatrixRow2 = VectorLoadAligned(TargetRotationMatrix.M[2]);
455 Объявляет — VectorRegister RotMatrixRow3 = VectorLoadAligned(TargetRotationMatrix.M[3]);
459 Если (!bHasRotated)
461   Цикл — for (int32 i = 0; i < NumFrames; ++i)
463     Записывает в InputAmbiFrame значение VectorLoadAligned(InputBufferPtr)
465     Записывает в OutputBufferPtr[0] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow0), 0)
466     Записывает в OutputBufferPtr[1] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow1), 0)
467     Записывает в OutputBufferPtr[2] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow2), 0)
468     Записывает в OutputBufferPtr[3] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow3), 0)
470     Обновляет OutputBufferPtr операцией += с 4
471     Обновляет InputBufferPtr операцией += с 4
474 Иначе
476   Объявляет — FMatrix CurrentRotationMatrix;
480   Вызывает SphereHarmCalc.GenerateFirstOrderRotationMatrixGivenDegrees(CurrentEulerRotationVector.X, CurrentEulerRotationVector.Y, CurrentEulerRotationVector.Z, CurrentRotationMatrix)
482   Объявляет — const float NumFramesFloat = static_cast<float>(NumFrames);
483   Объявляет — VectorRegister NumFramesVec = MakeVectorRegister(NumFramesFloat, NumFramesFloat, NumFramesFloat, NumFramesFloat);
486   Объявляет — VectorRegister RotMatrixDeltaRow0 = VectorLoadAligned(CurrentRotationMatrix.M[0]);
487   Объявляет — VectorRegister RotMatrixDeltaRow1 = VectorLoadAligned(CurrentRotationMatrix.M[1]);
488   Объявляет — VectorRegister RotMatrixDeltaRow2 = VectorLoadAligned(CurrentRotationMatrix.M[2]);
489   Объявляет — VectorRegister RotMatrixDeltaRow3 = VectorLoadAligned(CurrentRotationMatrix.M[3]);
491   Записывает в RotMatrixDeltaRow0 значение VectorSubtract(RotMatrixRow0, RotMatrixDeltaRow0)
492   Записывает в RotMatrixDeltaRow1 значение VectorSubtract(RotMatrixRow1, RotMatrixDeltaRow1)
493   Записывает в RotMatrixDeltaRow2 значение VectorSubtract(RotMatrixRow2, RotMatrixDeltaRow2)
494   Записывает в RotMatrixDeltaRow3 значение VectorSubtract(RotMatrixRow3, RotMatrixDeltaRow3)
496   Записывает в RotMatrixDeltaRow0 значение VectorDivide(RotMatrixDeltaRow0, NumFramesVec)
497   Записывает в RotMatrixDeltaRow1 значение VectorDivide(RotMatrixDeltaRow1, NumFramesVec)
498   Записывает в RotMatrixDeltaRow2 значение VectorDivide(RotMatrixDeltaRow2, NumFramesVec)
499   Записывает в RotMatrixDeltaRow3 значение VectorDivide(RotMatrixDeltaRow3, NumFramesVec)
502   Записывает в RotMatrixRow0 значение VectorLoadAligned(CurrentRotationMatrix.M[0])
503   Записывает в RotMatrixRow1 значение VectorLoadAligned(CurrentRotationMatrix.M[1])
504   Записывает в RotMatrixRow2 значение VectorLoadAligned(CurrentRotationMatrix.M[2])
505   Записывает в RotMatrixRow3 значение VectorLoadAligned(CurrentRotationMatrix.M[3])
507   Цикл — for (int32 i = 0; i < NumFrames; ++i)
510     Записывает в InputAmbiFrame значение VectorLoadAligned(InputBufferPtr)
513     Записывает в OutputBufferPtr[0] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow0), 0)
514     Записывает в OutputBufferPtr[1] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow1), 0)
515     Записывает в OutputBufferPtr[2] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow2), 0)
516     Записывает в OutputBufferPtr[3] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow3), 0)
519     Записывает в RotMatrixRow0 значение VectorAdd(RotMatrixRow0, RotMatrixDeltaRow0)
520     Записывает в RotMatrixRow1 значение VectorAdd(RotMatrixRow1, RotMatrixDeltaRow1)
521     Записывает в RotMatrixRow2 значение VectorAdd(RotMatrixRow2, RotMatrixDeltaRow2)
522     Записывает в RotMatrixRow3 значение VectorAdd(RotMatrixRow3, RotMatrixDeltaRow3)
524     Обновляет OutputBufferPtr операцией += с 4
525     Обновляет InputBufferPtr операцией += с 4
```

<a id="sym-1576280"></a>

## FSoundFieldDecoder::GetDefaultChannelPositions

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 530 · function

```
TArray<Audio::FChannelPositionInfo> * FSoundFieldDecoder::GetDefaultChannelPositions(int32 InNumChannels)
```

AST · строки 530–544

```
533 Если (GEngine)
535   Объявляет — FAudioDevice* AudioDevice = GEngine->GetMainAudioDeviceRaw();
536   Объявляет — Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(AudioDevice);
537   Если (MixerDevice)
539     Возвращает MixerDevice->GetDefaultPositionMap(InNumChannels)
543 Возвращает nullptr
```

<a id="sym-1576281"></a>

## FSoundFieldDecoder::FoaRotationInPlace

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 546 · function

```
void FSoundFieldDecoder::FoaRotationInPlace(Audio::FAlignedFloatBuffer & InOutBuffer,const float XRotDegrees,const float YRotDegrees,const float ZRotDegrees)
```

AST · строки 546–570

```
548 Объявляет — const int32 NumSamples = InOutBuffer.Num();
549 Объявляет — const int32 NumFrames = NumSamples / 4;
550 Объявляет — float* InOutBufferPtr = InOutBuffer.GetData();
551 Объявляет — VectorRegister InputAmbiFrame = VectorRegister();
553 Объявляет — FMatrix RotationMatrix;
554 Вызывает SphereHarmCalc.GenerateFirstOrderRotationMatrixGivenDegrees(-XRotDegrees + 180.0f, -YRotDegrees, ZRotDegrees, RotationMatrix)
556 Объявляет — VectorRegister RotMatrixRow0 = VectorLoadAligned(RotationMatrix.M[0]);
557 Объявляет — VectorRegister RotMatrixRow1 = VectorLoadAligned(RotationMatrix.M[1]);
558 Объявляет — VectorRegister RotMatrixRow2 = VectorLoadAligned(RotationMatrix.M[2]);
559 Объявляет — VectorRegister RotMatrixRow3 = VectorLoadAligned(RotationMatrix.M[3]);
561 Цикл — for (int32 i = 0; i < NumSamples; i += 4)
563   Записывает в InputAmbiFrame значение VectorLoadAligned(&InOutBufferPtr[i])
565   Записывает в InOutBufferPtr[i + 0] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow0), 0)
566   Записывает в InOutBufferPtr[i + 1] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow1), 0)
567   Записывает в InOutBufferPtr[i + 2] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow2), 0)
568   Записывает в InOutBufferPtr[i + 3] значение VectorGetComponent(VectorDot4(InputAmbiFrame, RotMatrixRow3), 0)
```

<a id="sym-1576282"></a>

## FSoundFieldEncoder::FSoundFieldEncoder

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 590 · function

```
FSoundFieldEncoder::FSoundFieldEncoder()
```

AST · строки 590–592

```
591 Пустое тело функции.
```

<a id="sym-1576283"></a>

## FSoundFieldEncoder::EncodeAudioDirectlyFromOutputPositions

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 594 · function

```
void FSoundFieldEncoder::EncodeAudioDirectlyFromOutputPositions(const Audio::FAlignedFloatBuffer & InputData,const FSoundfieldSpeakerPositionalData & InputPositions,const FAmbisonicsSoundfieldSettings & Settings,FAmbisonicsSoundfieldBuffer & OutputData)
```

AST · строки 594–663

```
596 Объявляет — constexpr const float DEG_2_RAD = PI / 180.0f;
598 Объявляет — const int32 NumInputChannels = InputPositions.NumChannels;
599 Объявляет — const int32 NumFrames = InputData.Num() / InputPositions.NumChannels;
601 Объявляет — const int32 NumAmbiChannels = (Settings.Order + 1) * (Settings.Order + 1);
603 Вызывает check(NumInputChannels > 0 && NumAmbiChannels > 0)
605 Вызывает SpeakerGains.Reset()
606 Вызывает SpeakerGains.AddZeroed(NumInputChannels * NumAmbiChannels)
608 Вызывает OutputData.AudioBuffer.Reset()
609 Вызывает OutputData.AudioBuffer.AddZeroed(NumFrames * NumAmbiChannels)
610 Записывает в OutputData.NumChannels значение NumAmbiChannels
611 Записывает в OutputData.Rotation значение FQuat::Identity
613 Объявляет — float* SpeakerGainsPtr = SpeakerGains.GetData();
614 Объявляет — const float* InputBufferPtrBuffer = InputData.GetData();
615 Объявляет — float* pAmbiFrame = OutputData.AudioBuffer.GetData();
618 Объявляет — const float G = FMath::Sqrt(1.0f / static_cast<float>(NumAmbiChannels));
622 Объявляет — FVector2D ListenerRotationSphericalCoord = InputPositions.Rotation.Vector().UnitCartesianToSpherical();
623 Вызывает FSphericalHarmonicCalculator::AdjustUESphericalCoordinatesForAmbisonics(ListenerRotationSphericalCoord)
625 Вызывает check(InputPositions.ChannelPositions)
627 Объявляет — const bool bIsMono = NumInputChannels == 1;
630 Цикл — for (int InChan = 0; InChan < NumInputChannels; ++InChan)
632   Объявляет — const Audio::FChannelPositionInfo& CurrSpeakerPos = (*InputPositions.ChannelPositions)[InChan];
636   Объявляет — const bool bSkipChannel = CurrSpeakerPos.Channel == EAudioMixerChannel::LowFrequency || (!bIsMono && (CurrSpeakerPos.Channel == EAudioMixerChannel::FrontCenter));
638   Если (bSkipChannel)
640     Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
641     Переходит к следующей итерации — continue;
644   Объявляет — const float Theta = -(ListenerRotationSphericalCoord.Y + (float)CurrSpeakerPos.Azimuth * DEG_2_RAD);
645   Объявляет — const float Phi = -(ListenerRotationSphericalCoord.X + (float)CurrSpeakerPos.Elevation * DEG_2_RAD);
648   Вызывает FSphericalHarmonicCalculator::ComputeSoundfieldChannelGains(Settings.Order, Theta, Phi, SpeakerGainsPtr)
651   Цикл — for (int i = 0; i < NumAmbiChannels; ++i)
653     Обновляет SpeakerGainsPtr[i] операцией *= с G
656   Обновляет SpeakerGainsPtr операцией += с NumAmbiChannels
660 Записывает в SpeakerGainsPtr значение SpeakerGains.GetData()
662 Вызывает EncodeLoop(NumFrames, NumInputChannels, InputBufferPtrBuffer, NumAmbiChannels, SpeakerGainsPtr, pAmbiFrame)
```

<a id="sym-1576284"></a>

## FSoundFieldEncoder::EncodeLoop

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 665 · function

```
void FSoundFieldEncoder::EncodeLoop(const int32 NumFrames,const int32 NumInputChannels,const float * RESTRICT InputAudioPtr,const int32 NumAmbiChannels,float * RESTRICT SpeakerGainsPtr,float * RESTRICT OutputAmbiBuffer)
```

AST · строки 665–682

```
668 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
670   Цикл — for (int32 AmbiChannelIndex = 0; AmbiChannelIndex < NumAmbiChannels; AmbiChannelIndex++)
672     Объявляет — const int32 OutAmbiSampleOffset = FrameIndex * NumAmbiChannels + AmbiChannelIndex;
673     Записывает в OutputAmbiBuffer[OutAmbiSampleOffset] значение 0.0f
675     Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < NumInputChannels; InputChannelIndex++)
677       Объявляет — float& CurrentSpeakerGain = SpeakerGainsPtr[InputChannelIndex * NumAmbiChannels + AmbiChannelIndex];
678       Обновляет OutputAmbiBuffer[OutAmbiSampleOffset] операцией += с InputAudioPtr[FrameIndex * NumInputChannels + InputChannelIndex] * CurrentSpeakerGain
```

<a id="sym-1576285"></a>

## FAmbisonicsSoundfieldBuffer::Serialize

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 684 · function

```
void FAmbisonicsSoundfieldBuffer::Serialize(FArchive & Ar)
```

AST · строки 684–688

```
686 Операция — Ar << AudioBuffer
687 Операция — Ar << NumChannels
```

<a id="sym-1576286"></a>

## FAmbisonicsSoundfieldBuffer::Duplicate

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 690 · function

```
TUniquePtr<ISoundfieldAudioPacket> FAmbisonicsSoundfieldBuffer::Duplicate() const
```

AST · строки 690–693

```
692 Возвращает TUniquePtr<ISoundfieldAudioPacket>(new FAmbisonicsSoundfieldBuffer(*this))
```

<a id="sym-1576287"></a>

## FAmbisonicsSoundfieldBuffer::Reset

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 695 · function

```
void FAmbisonicsSoundfieldBuffer::Reset()
```

AST · строки 695–699

```
697 Вызывает AudioBuffer.Reset()
698 Записывает в NumChannels значение 0
```

<a id="sym-1576288"></a>

## FAmbisonicsSoundfieldSettings::GetUniqueId

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 701 · function

```
uint32 FAmbisonicsSoundfieldSettings::GetUniqueId() const
```

AST · строки 701–705

```
704 Возвращает Order
```

<a id="sym-1576289"></a>

## FAmbisonicsSoundfieldSettings::Duplicate

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 707 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> FAmbisonicsSoundfieldSettings::Duplicate() const
```

AST · строки 707–712

```
709 Объявляет — FAmbisonicsSoundfieldSettings* Proxy = new FAmbisonicsSoundfieldSettings();
710 Записывает в Proxy->Order значение Order
711 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(Proxy)
```

<a id="sym-1576290"></a>

## GetUnrealAmbisonicsFormatName

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 714 · function

```
FName GetUnrealAmbisonicsFormatName()
```

AST · строки 714–718

```
716 Объявляет — static FName AmbisonicsSoundfieldFormatName = FName("Unreal Ambisonics");
717 Возвращает AmbisonicsSoundfieldFormatName
```

<a id="sym-1576291"></a>

## CreateDefaultSourceAmbisonicsDecoder

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 720 · function

```
TUniquePtr<ISoundfieldDecoderStream> CreateDefaultSourceAmbisonicsDecoder(Audio::FMixerDevice * InDevice)
```

AST · строки 720–739

```
722 Вызывает check(InDevice)
724 Объявляет — ISoundfieldFactory* UnrealAmbisonicsFactory = ISoundfieldFactory::Get(GetUnrealAmbisonicsFormatName());
725 Если (UnrealAmbisonicsFactory)
727   Объявляет — FAudioPluginInitializationParams InitParams;
728   Записывает в InitParams.AudioDevicePtr значение InDevice
729   Записывает в InitParams.BufferLength значение InDevice->GetNumOutputFrames()
730   Записывает в InitParams.NumOutputChannels значение InDevice->GetNumDeviceChannels()
731   Записывает в InitParams.NumSources значение InDevice->GetMaxSources()
732   Записывает в InitParams.SampleRate значение InDevice->GetSampleRate()
733   Возвращает UnrealAmbisonicsFactory->CreateDecoderStream(InitParams, GetAmbisonicsSourceDefaultSettings())
735 Иначе
737   Возвращает nullptr
```

<a id="sym-1576292"></a>

## GetAmbisonicsSourceDefaultSettings

Source/Runtime/SoundFieldRendering/Private/SoundFieldRendering.cpp, строка 741 · function

```
ISoundfieldEncodingSettingsProxy & GetAmbisonicsSourceDefaultSettings()
```

Границы Ctags · строки 741–747

```
743 Объявляет — static FAmbisonicsSoundfieldSettings DefaultSettings;
744 Записывает в DefaultSettings.Order значение 1
746 Возвращает DefaultSettings
```

<a id="sym-1576293"></a>

## FSoundFieldRenderingModule::StartupModule

Source/Runtime/SoundFieldRendering/Private/SoundFieldRenderingModule.cpp, строка 7 · function

```
void FSoundFieldRenderingModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1576294"></a>

## FSoundFieldRenderingModule::ShutdownModule

Source/Runtime/SoundFieldRendering/Private/SoundFieldRenderingModule.cpp, строка 11 · function

```
void FSoundFieldRenderingModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1576295"></a>

## GetUnrealAmbisonicsFormatName

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 10 · prototype

```
FName GetUnrealAmbisonicsFormatName()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576290)

<a id="sym-1576296"></a>

## CreateDefaultSourceAmbisonicsDecoder

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 11 · prototype

```
TUniquePtr<ISoundfieldDecoderStream> CreateDefaultSourceAmbisonicsDecoder(Audio::FMixerDevice * InDevice)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576291)

<a id="sym-1576297"></a>

## GetAmbisonicsSourceDefaultSettings

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 12 · prototype

```
ISoundfieldEncodingSettingsProxy & GetAmbisonicsSourceDefaultSettings()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576292)

<a id="sym-1576298"></a>

## FAmbisonicsSoundfieldBuffer::FAmbisonicsSoundfieldBuffer

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 30 · function

```
FAmbisonicsSoundfieldBuffer::FAmbisonicsSoundfieldBuffer()
```

AST · строки 30–34

```
31 Инициализирует — : NumChannels(0) , Rotation(FQuat::Identity) , PreviousRotation(FQuat::Identity)
34 Пустое тело функции.
```

<a id="sym-1576299"></a>

## FAmbisonicsSoundfieldBuffer::~FAmbisonicsSoundfieldBuffer

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 36 · prototype

```
FAmbisonicsSoundfieldBuffer::~FAmbisonicsSoundfieldBuffer()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576300"></a>

## FAmbisonicsSoundfieldBuffer::Serialize

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 38 · prototype

```
void FAmbisonicsSoundfieldBuffer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576285)

<a id="sym-1576301"></a>

## FAmbisonicsSoundfieldBuffer::Duplicate

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 39 · prototype

```
TUniquePtr<ISoundfieldAudioPacket> FAmbisonicsSoundfieldBuffer::Duplicate() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576286)

<a id="sym-1576302"></a>

## FAmbisonicsSoundfieldBuffer::Reset

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 40 · prototype

```
void FAmbisonicsSoundfieldBuffer::Reset()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576287)

<a id="sym-1576303"></a>

## FAmbisonicsSoundfieldSettings::GetUniqueId

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 49 · prototype

```
uint32 FAmbisonicsSoundfieldSettings::GetUniqueId() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576288)

<a id="sym-1576304"></a>

## FAmbisonicsSoundfieldSettings::Duplicate

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 50 · prototype

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> FAmbisonicsSoundfieldSettings::Duplicate() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576289)

<a id="sym-1576305"></a>

## FSoundFieldDecoder::FSoundFieldDecoder

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 57 · prototype

```
FSoundFieldDecoder::FSoundFieldDecoder()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576273)

<a id="sym-1576306"></a>

## FSoundFieldDecoder::DecodeAudioDirectlyToDeviceOutputPositions

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 59 · prototype

```
void FSoundFieldDecoder::DecodeAudioDirectlyToDeviceOutputPositions(const FAmbisonicsSoundfieldBuffer & InputData,const FSoundfieldSpeakerPositionalData & OutputPositions,Audio::FAlignedFloatBuffer & OutputData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576274)

<a id="sym-1576307"></a>

## FSoundFieldDecoder::DecodeAudioToSevenOneAndDownmixToDevice

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 60 · prototype

```
void FSoundFieldDecoder::DecodeAudioToSevenOneAndDownmixToDevice(const FAmbisonicsSoundfieldBuffer & InputData,const FSoundfieldSpeakerPositionalData & OutputPositions,Audio::FAlignedFloatBuffer & OutputData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576278)

<a id="sym-1576308"></a>

## FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 61 · prototype

```
void FSoundFieldDecoder::RotateFirstOrderAmbisonicsBed(const FAmbisonicsSoundfieldBuffer & InputData,FAmbisonicsSoundfieldBuffer & OutputData,const FQuat & DestinationRotation,const FQuat & PreviousRotation)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576279)

<a id="sym-1576309"></a>

## FSoundFieldDecoder::FoaRotationInPlace

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 63 · prototype

```
void FSoundFieldDecoder::FoaRotationInPlace(Audio::FAlignedFloatBuffer & InOutFrames,const float XRotDegrees,const float YRotDegrees,const float ZRotDegrees)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576281)

<a id="sym-1576310"></a>

## FSoundFieldDecoder::FirstOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 67 · prototype

```
void FSoundFieldDecoder::FirstOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576275)

Комментарий исходника

```
Special cased, vectorized versions of first order operations.
```

<a id="sym-1576311"></a>

## FSoundFieldDecoder::OddOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 70 · prototype

```
void FSoundFieldDecoder::OddOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576276)

Комментарий исходника

```
Special cased vectorized versions of 3rd and fifth order operations.
```

<a id="sym-1576312"></a>

## FSoundFieldDecoder::EvenOrderDecodeLoop

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 73 · prototype

```
void FSoundFieldDecoder::EvenOrderDecodeLoop(const int32 NumFrames,const int32 NumOutputChannels,const float * pAmbiFrame,const int32 NumAmbiChannels,float * SpeakerGainsPtr,float * OutputBufferPtrBuffer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576277)

Комментарий исходника

```
Partially vectorized decode operations for 2nd and 4th order operations.
```

<a id="sym-1576313"></a>

## FSoundFieldDecoder::GetDefaultChannelPositions

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 77 · prototype

```
TArray<Audio::FChannelPositionInfo> * FSoundFieldDecoder::GetDefaultChannelPositions(int32 InNumChannels)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576280)

Комментарий исходника

```
Helper function to get the default channel positions for a channel array.
```

<a id="sym-1576314"></a>

## FSoundFieldEncoder::FSoundFieldEncoder

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 99 · prototype

```
FSoundFieldEncoder::FSoundFieldEncoder()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576282)

<a id="sym-1576315"></a>

## FSoundFieldEncoder::EncodeAudioDirectlyFromOutputPositions

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 100 · prototype

```
void FSoundFieldEncoder::EncodeAudioDirectlyFromOutputPositions(const Audio::FAlignedFloatBuffer & InputData,const FSoundfieldSpeakerPositionalData & InputPositions,const FAmbisonicsSoundfieldSettings & Settings,FAmbisonicsSoundfieldBuffer & OutputData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576283)

<a id="sym-1576316"></a>

## FSoundFieldEncoder::EncodeLoop

Source/Runtime/SoundFieldRendering/Public/SoundFieldRendering.h, строка 103 · prototype

```
void FSoundFieldEncoder::EncodeLoop(const int32 NumFrames,const int32 NumInputChannels,const float * RESTRICT InputAudioPtr,const int32 NumAmbiChannels,float * RESTRICT SpeakerGainsPtr,float * RESTRICT OutputAmbiBuffer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576284)

<a id="sym-1576317"></a>

## FSoundFieldRenderingModule::StartupModule

Source/Runtime/SoundFieldRendering/Public/SoundFieldRenderingModule.h, строка 13 · prototype

```
void FSoundFieldRenderingModule::StartupModule()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576293)

<a id="sym-1576318"></a>

## FSoundFieldRenderingModule::ShutdownModule

Source/Runtime/SoundFieldRendering/Public/SoundFieldRenderingModule.h, строка 15 · prototype

```
void FSoundFieldRenderingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576294)

<a id="sym-1576319"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 9 · function

```
FStateStreamHandle::FStateStreamHandle(const FStateStreamHandle & Other)
```

AST · строки 9–18

```
10 Инициализирует — : Owner(Other.Owner) , IsInternal(Other.IsInternal) , Id(Other.Id)
14 Если (Owner && !IsInternal)
16   Вызывает Owner->Game_AddRef(Id)
```

<a id="sym-1576320"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 20 · function

```
FStateStreamHandle::FStateStreamHandle(FStateStreamHandle && Other)
```

AST · строки 20–27

```
22 Записывает в Owner значение Other.Owner
23 Записывает в IsInternal значение Other.IsInternal
24 Записывает в Id значение Other.Id
25 Записывает в Other.Owner значение nullptr
26 Записывает в Other.Id значение 0
```

<a id="sym-1576321"></a>

## FStateStreamHandle::operator =

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 29 · function

```
FStateStreamHandle & FStateStreamHandle::operator =(FStateStreamHandle && Other)
```

Границы Ctags · строки 29–41

```
31 Если (Owner && !IsInternal)
33   Вызывает Owner->Game_Release(Id)
35 Записывает в Owner значение Other.Owner
36 Записывает в IsInternal значение Other.IsInternal
37 Записывает в Id значение Other.Id
38 Записывает в Other.Owner значение nullptr
39 Записывает в Other.Id значение 0
40 Возвращает *this
```

<a id="sym-1576322"></a>

## FStateStreamHandle::operator =

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 43 · function

```
FStateStreamHandle & FStateStreamHandle::operator =(const FStateStreamHandle & Other)
```

Границы Ctags · строки 43–59

```
45 Если (Owner == Other.Owner && Id == Other.Id)
47   Возвращает *this
49 Если (Owner && !IsInternal)
51   Вызывает Owner->Game_Release(Id)
53 Записывает в Owner значение Other.Owner
54 Записывает в IsInternal значение Other.IsInternal
55 Записывает в Id значение Other.Id
56 Если (Owner && !IsInternal)
57   Вызывает Owner->Game_AddRef(Id)
58 Возвращает *this
```

<a id="sym-1576323"></a>

## FStateStreamHandle::~FStateStreamHandle

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 61 · function

```
FStateStreamHandle::~FStateStreamHandle()
```

AST · строки 61–67

```
63 Если (Owner && !IsInternal)
65   Вызывает Owner->Game_Release(Id)
```

<a id="sym-1576324"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 69 · function

```
FStateStreamHandle::FStateStreamHandle(IStateStreamHandleOwner & O,uint32 I)
```

AST · строки 69–73

```
70 Инициализирует — : Owner(&O) , Id(I)
72 Пустое тело функции.
```

<a id="sym-1576325"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 75 · function

```
FStateStreamHandle::FStateStreamHandle(FStateStreamCopyContext & Context,const FStateStreamHandle & Other)
```

AST · строки 75–84

```
76 Инициализирует — : Owner(Other.Owner) , IsInternal(Context.IsInternal) , Id(Other.Id)
80 Если (Owner && !IsInternal)
82   Вызывает Owner->Game_AddRef(Id)
```

<a id="sym-1576326"></a>

## FStateStreamHandle::Apply

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 86 · function

```
void FStateStreamHandle::Apply(FStateStreamCopyContext & Context,const FStateStreamHandle & Other)
```

AST · строки 86–103

```
88 Если (!IsInternal)
90   Вызывает check(!Other.IsInternal)
91   Если (Other.Owner)
93     Вызывает Other.Owner->Game_AddRef(Other.Id)
95   Если (Owner)
97     Вызывает Owner->Game_Release(Id)
101 Записывает в Owner значение Other.Owner
102 Записывает в Id значение Other.Id
```

<a id="sym-1576327"></a>

## FStateStreamHandle::operator ==

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 105 · function

```
bool FStateStreamHandle::operator ==(const FStateStreamHandle & Other) const
```

AST · строки 105–108

```
107 Возвращает Id == Other.Id && Owner == Other.Owner
```

<a id="sym-1576328"></a>

## FStateStreamHandle::Render_GetUserData

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 110 · function

```
void * FStateStreamHandle::Render_GetUserData() const
```

AST · строки 110–118

```
112 Если (Owner && Id)
114   Вызывает check(IsInternal)
115   Возвращает Owner->Render_GetUserData(Id)
117 Возвращает nullptr
```

<a id="sym-1576329"></a>

## FStateStreamHandle::MakeInternal

Source/Runtime/StateStream/Private/StateStreamHandle.cpp, строка 120 · function

```
void FStateStreamHandle::MakeInternal()
```

AST · строки 120–127

```
122 Если (Owner && !IsInternal)
124   Вызывает Owner->Game_Release(Id)
126 Записывает в IsInternal значение true
```

<a id="sym-1576330"></a>

## FStateStreamManagerImpl::Game_CreateLane

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 11 · function

```
uint32 FStateStreamManagerImpl::Game_CreateLane()
```

AST · строки 11–14

```
13 Возвращает 0
```

<a id="sym-1576331"></a>

## FStateStreamManagerImpl::Game_SetLaneUserData

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 15 · function

```
void FStateStreamManagerImpl::Game_SetLaneUserData(uint32 LaneId,void * UserData)
```

AST · строки 15–21

```
17 Перебор — for (const StateStreamRec& Rec : StateStreams)
19   Вызывает Rec.Stream->Game_SetLaneUserData(LaneId, UserData)
```

<a id="sym-1576332"></a>

## FStateStreamManagerImpl::Game_DestroyLane

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 23 · function

```
void FStateStreamManagerImpl::Game_DestroyLane(uint32 LaneId)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1576333"></a>

## FStateStreamManagerImpl::Game_BeginTick

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 27 · function

```
void FStateStreamManagerImpl::Game_BeginTick(uint32 LaneId)
```

AST · строки 27–36

```
29 Вызывает check(!bIsInTick)
30 Вызывает check (!bGameExited)
31 Записывает в bIsInTick значение true
32 Перебор — for (const StateStreamRec& Rec : StateStreams)
34   Вызывает Rec.Stream->Game_BeginTick(LaneId)
```

<a id="sym-1576334"></a>

## FStateStreamManagerImpl::Game_EndTick

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 38 · function

```
void FStateStreamManagerImpl::Game_EndTick(double AbsoluteTime,uint32 LaneId)
```

AST · строки 38–46

```
40 Вызывает check(bIsInTick)
41 Записывает в bIsInTick значение false
42 Перебор — for (const StateStreamRec& Rec : StateStreams)
44   Вызывает Rec.Stream->Game_EndTick(AbsoluteTime, LaneId)
```

<a id="sym-1576335"></a>

## FStateStreamManagerImpl::Game_Exit

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 48 · function

```
void FStateStreamManagerImpl::Game_Exit()
```

AST · строки 48–56

```
50 Вызывает check(!bIsInTick)
51 Перебор — for (const StateStreamRec& Rec : StateStreams)
53   Вызывает Rec.Stream->Game_Exit()
55 Записывает в bGameExited значение true
```

<a id="sym-1576336"></a>

## FStateStreamManagerImpl::Game_IsInTick

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 58 · function

```
bool FStateStreamManagerImpl::Game_IsInTick(uint32 LaneId)
```

AST · строки 58–61

```
60 Возвращает bIsInTick
```

<a id="sym-1576337"></a>

## FStateStreamManagerImpl::Game_SetDefaultLane

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 63 · function

```
uint32 FStateStreamManagerImpl::Game_SetDefaultLane(uint32 LaneId)
```

AST · строки 63–72

```
65 Объявляет — uint32 OldLaneId = ActiveDefaultLaneId;
66 Записывает в ActiveDefaultLaneId значение LaneId
67 Перебор — for (const StateStreamRec& Rec : StateStreams)
69   Вызывает Rec.Stream->Game_SetDefaultLane(LaneId)
71 Возвращает OldLaneId
```

<a id="sym-1576338"></a>

## FStateStreamManagerImpl::Game_GetStreamPointer

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 74 · function

```
void * FStateStreamManagerImpl::Game_GetStreamPointer(uint32 Id)
```

AST · строки 74–78

```
76 Вызывает check(Id < uint32(StateStreamsLookup.Num()))
77 Возвращает StateStreamsLookup[Id]->Game_GetVoidPointer()
```

<a id="sym-1576339"></a>

## FStateStreamManagerImpl::Render_Register

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 80 · function

```
void FStateStreamManagerImpl::Render_Register(IStateStream & Stream,bool TakeOwnership)
```

AST · строки 80–92

```
82 Объявляет — StateStreamRec Rec { &Stream, TakeOwnership };
83 Вызывает StateStreams.Add(Rec)
85 Объявляет — uint32 Id = Stream.GetId();
86 Если (uint32(StateStreamsLookup.Num()) <= Id)
88   Вызывает StateStreamsLookup.SetNum(Id+1)
90 Вызывает check(StateStreamsLookup[Id] == nullptr)
91 Записывает в StateStreamsLookup[Id] значение &Stream
```

<a id="sym-1576340"></a>

## FStateStreamManagerImpl::Render_RegisterDependency

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 94 · function

```
void FStateStreamManagerImpl::Render_RegisterDependency(uint32 FromId,uint32 ToId)
```

AST · строки 94–97

```
95 Пустое тело функции.
```

<a id="sym-1576341"></a>

## FStateStreamManagerImpl::Render_RegisterDependency

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 99 · function

```
void FStateStreamManagerImpl::Render_RegisterDependency(IStateStream & From,IStateStream & To)
```

AST · строки 99–102

```
101 Вызывает Render_RegisterDependency(From.GetId(), To.GetId())
```

<a id="sym-1576342"></a>

## FStateStreamManagerImpl::Render_Update

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 104 · function

```
void FStateStreamManagerImpl::Render_Update(double AbsoluteTime)
```

AST · строки 104–124

```
106 Ветка препроцессора — #if STATE_STREAM_DEBUG_CREATE_DESTROY
107   Объявляет — static uint32 Counter = 0;
108   Операция — ++Counter
109   Перебор — for (const StateStreamRec& Rec : StateStreams)
111     Вызывает Rec.Stream->Render_Enable(((Counter/100) % 2) ? true : false)
115 Перебор — for (const StateStreamRec& Rec : StateStreams)
117   Вызывает Rec.Stream->Render_Update(AbsoluteTime)
120 Перебор — for (const StateStreamRec& Rec : StateStreams)
122   Вызывает Rec.Stream->Render_PostUpdate()
```

<a id="sym-1576343"></a>

## FStateStreamManagerImpl::Render_Exit

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 126 · function

```
void FStateStreamManagerImpl::Render_Exit()
```

AST · строки 126–135

```
128 Вызывает GarbageCollectTask.Wait()
130 Перебор — for (const StateStreamRec& Rec : StateStreams)
132   Вызывает Rec.Stream->Render_Exit()
134 Записывает в bRenderExited значение true
```

<a id="sym-1576344"></a>

## FStateStreamManagerImpl::Render_GarbageCollect

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 137 · function

```
void FStateStreamManagerImpl::Render_GarbageCollect(bool AsTask)
```

AST · строки 137–156

```
139 Вызывает GarbageCollectTask.Wait()
141 Объявляет — auto Func = [this]() { for (const StateStreamRec& Rec : StateStreams) { Rec.Stream->Render_GarbageCollect(); } };
148 Если (AsTask)
150   Записывает в GarbageCollectTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Func))
152 Иначе
154   Вызывает Func()
```

<a id="sym-1576345"></a>

## FStateStreamManagerImpl::Render_GarbageCollect::__anon0e8b01090102

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 142 · function

```
FStateStreamManagerImpl::Render_GarbageCollect::__anon0e8b01090102()
```

Лямбда AST · строки 142–147

```
141 Захват лямбды — [this]
143 Перебор — for (const StateStreamRec& Rec : StateStreams)
145   Вызывает Rec.Stream->Render_GarbageCollect()
```

<a id="sym-1576346"></a>

## FStateStreamManagerImpl::Render_GetStream

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 158 · function

```
IStateStream * FStateStreamManagerImpl::Render_GetStream(uint32 Id)
```

AST · строки 158–162

```
160 Вызывает check(Id < uint32(StateStreamsLookup.Num()))
161 Возвращает StateStreamsLookup[Id]
```

<a id="sym-1576347"></a>

## FStateStreamManagerImpl::Game_DebugRender

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 164 · function

```
void FStateStreamManagerImpl::Game_DebugRender(IStateStreamDebugRenderer & Renderer,uint32 LaneId)
```

AST · строки 164–178

```
166 Объявляет — TStringBuilder<1024> DebugLine;
169 Вызывает DebugLine.Reset()
170 Вызывает DebugLine.Appendf(TEXT("Num State streams = %d"), StateStreams.Num())
171 Вызывает Renderer.DrawText(*DebugLine, FColor::Blue)
174 Перебор — for (const StateStreamRec& Rec : StateStreams)
176   Вызывает Rec.Stream->Game_DebugRender(Renderer)
```

<a id="sym-1576348"></a>

## FStateStreamManagerImpl::~FStateStreamManagerImpl

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 180 · function

```
FStateStreamManagerImpl::~FStateStreamManagerImpl()
```

AST · строки 180–189

```
182 Перебор — for (const StateStreamRec& Rec : StateStreams)
184   Если (Rec.Owned)
186     Операция — delete Rec.Stream
```

<a id="sym-1576349"></a>

## FStateStreamCreator::FStateStreamCreator

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 195 · function

```
FStateStreamCreator::FStateStreamCreator(uint32 Id_,FRegisterFunction && InRegisterFunction,FUnregisterFunction && InUnregisterFunction)
```

AST · строки 195–223

```
196 Инициализирует — : RegisterFunction(MoveTemp(InRegisterFunction)) , UnregisterFunction(MoveTemp(InUnregisterFunction)) , Id(Id_)
200 Записывает в Prev значение nullptr
201 Цикл — for (FStateStreamCreator* It=First; It; It=It->Next)
203   Если (Id < It->Id)
204     Выходит из ближайшего цикла или switch — break;
205   Записывает в Prev значение It
208 Если (!Prev)
210   Записывает в Next значение First
211   Записывает в First значение this
213 Иначе
215   Записывает в Next значение Prev->Next
216   Записывает в Prev->Next значение this
219 Если (Next)
221   Записывает в Next->Prev значение this
```

<a id="sym-1576350"></a>

## FStateStreamCreator::~FStateStreamCreator

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 225 · function

```
FStateStreamCreator::~FStateStreamCreator()
```

AST · строки 225–243

```
227 Если (Next)
229   Записывает в Next->Prev значение Prev
232 Если (Prev)
234   Записывает в Prev->Next значение Next
236 Иначе
238   Записывает в First значение Next
241 Записывает в Next значение nullptr
242 Записывает в Prev значение nullptr
```

<a id="sym-1576351"></a>

## FStateStreamCreator::RegisterStateStreams

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 245 · function

```
void FStateStreamCreator::RegisterStateStreams(const FStateStreamRegisterContext & Context)
```

AST · строки 245–251

```
247 Цикл — for (FStateStreamCreator* It=First; It; It=It->Next)
249   Вызывает It->RegisterFunction(Context)
```

<a id="sym-1576352"></a>

## FStateStreamCreator::UnregisterStateStreams

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 253 · function

```
void FStateStreamCreator::UnregisterStateStreams(const FStateStreamUnregisterContext & Context)
```

AST · строки 253–259

```
255 Цикл — for (FStateStreamCreator* It=First; It; It=It->Next)
257   Вызывает It->UnregisterFunction(Context)
```

<a id="sym-1576353"></a>

## FStateStreamRegisterContext::Register

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 261 · function

```
void FStateStreamRegisterContext::Register(IStateStream & StateStream,bool TakeOwnership) const
```

Передаёт управление Manager.Render_Register с аргументами StateStream, TakeOwnership. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает Manager.Render_Register(StateStream, TakeOwnership)
```

<a id="sym-1576354"></a>

## FStateStreamRegisterContext::RegisterDependency

Source/Runtime/StateStream/Private/StateStreamManagerImpl.cpp, строка 266 · function

```
void FStateStreamRegisterContext::RegisterDependency(uint32 FromId,uint32 ToId) const
```

Передаёт управление Manager.Render_RegisterDependency с аргументами FromId, ToId. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает Manager.Render_RegisterDependency(FromId, ToId)
```

<a id="sym-1576355"></a>

## FTransformObject::~FTransformObject

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 8 · function

```
FTransformObject::~FTransformObject()
```

AST · строки 8–16

```
10 Если (Parent)
12   Вызывает Parent->RemoveListener(this)
13   Записывает в Parent значение nullptr
15 Вызывает check(!First)
```

<a id="sym-1576356"></a>

## FTransformObject::GetInfo

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 18 · function

```
FTransformObject::Info FTransformObject::GetInfo()
```

AST · строки 18–37

```
21 Если (bDirty)
23   Записывает в WorldTransform значение LocalState->GetLocalTransform()
24   Записывает в bVisible значение LocalState->GetVisible()
26   Если (Parent)
28     Объявляет — Info ParentInfo = Parent->GetInfo();
29     Обновляет WorldTransform операцией *= с ParentInfo.WorldTransform
30     Обновляет bVisible операцией |= с ParentInfo.bVisible
33   Записывает в bDirty значение false
36 Возвращает { WorldTransform, LocalState->GetBoneTransforms(), bVisible }
```

<a id="sym-1576357"></a>

## FTransformObject::AddListener

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 39 · function

```
void FTransformObject::AddListener(FTransformObjectListener * Listener)
```

AST · строки 39–51

```
41 Если (!First)
43   Записывает в First значение Listener
45 Иначе
47   Записывает в Listener->Next значение First
48   Записывает в First->Prev значение Listener
49   Записывает в First значение Listener
```

<a id="sym-1576358"></a>

## FTransformObject::RemoveListener

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 53 · function

```
void FTransformObject::RemoveListener(FTransformObjectListener * Listener)
```

AST · строки 53–71

```
55 Если (Listener->Prev)
57   Записывает в Listener->Prev->Next значение Listener->Next
59 Иначе
61   Записывает в First значение Listener->Next
64 Если (Listener->Next)
66   Записывает в Listener->Next->Prev значение Listener->Prev
69 Записывает в Listener->Next значение nullptr
70 Записывает в Listener->Prev значение nullptr
```

<a id="sym-1576359"></a>

## FTransformObject::CallListeners

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 73 · function

```
void FTransformObject::CallListeners()
```

AST · строки 73–79

```
75 Цикл — for (FTransformObjectListener* It = First; It; It = It->Next)
77   Вызывает It->OnTransformObjectDirty()
```

<a id="sym-1576360"></a>

## FTransformObject::OnTransformObjectDirty

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 81 · function

```
void FTransformObject::OnTransformObjectDirty()
```

AST · строки 81–85

```
83 Записывает в bDirty значение true
84 Вызывает CallListeners()
```

<a id="sym-1576361"></a>

## FTransformStateStreamImpl::SetParent

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 89 · function

```
void FTransformStateStreamImpl::SetParent(FTransformObject * Object,const FTransformDynamicState & Ds)
```

AST · строки 89–110

```
91 Объявляет — const FTransformHandle& ParentHandle = Ds.GetParent();
92 Если (!ParentHandle.IsValid() || Object->Parent)
94   Завершает вызов без значения
97 Объявляет — FTransformObject*& ParentUserData = Render_GetUserData(ParentHandle);
98 Объявляет — FTransformObject* ParentObject = ParentUserData;
99 Если (!ParentObject)
101   Записывает в ParentObject значение new FTransformObject()
102   Вызывает ParentObject->AddRef()
103   Записывает в ParentUserData значение ParentObject
105   Вызывает SetParent(ParentObject, Render_GetDynamicState(ParentHandle))
108 Вызывает ParentObject->AddListener(Object)
109 Записывает в Object->Parent значение ParentObject
```

<a id="sym-1576362"></a>

## FTransformStateStreamImpl::Render_OnCreate

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 112 · function

```
void FTransformStateStreamImpl::Render_OnCreate(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData,bool IsDestroyedInSameFrame)
```

AST · строки 112–124

```
114 Объявляет — FTransformObject* Object = UserData;
115 Если (!Object)
117   Записывает в Object значение new FTransformObject()
118   Вызывает Object->AddRef()
119   Записывает в Object->LocalState значение &Ds
120   Записывает в UserData значение Object
123 Вызывает SetParent(Object, Ds)
```

<a id="sym-1576363"></a>

## FTransformStateStreamImpl::Render_OnUpdate

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 126 · function

```
void FTransformStateStreamImpl::Render_OnUpdate(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData)
```

AST · строки 126–138

```
128 Объявляет — FTransformObject* Object = UserData;
129 Если (Ds.LocalTransformModified() || Ds.VisibleModified() || Ds.BoneTransformsModified())
131   Вызывает Object->OnTransformObjectDirty()
134 Если (Ds.ParentModified())
136   Вызывает SetParent(Object, Ds)
```

<a id="sym-1576364"></a>

## FTransformStateStreamImpl::Render_OnDestroy

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 140 · function

```
void FTransformStateStreamImpl::Render_OnDestroy(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData)
```

AST · строки 140–144

```
142 Вызывает UserData->Release()
143 Записывает в UserData значение nullptr
```

<a id="sym-1576365"></a>

## __anonc67ac48a0102

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 149 · function

```
__anonc67ac48a0102(const FStateStreamRegisterContext& Context)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Вызывает Context.Register(*new FTransformStateStreamImpl(), true)
```

<a id="sym-1576366"></a>

## __anonc67ac48a0202

Source/Runtime/StateStream/Private/TransformStateStreamImpl.cpp, строка 150 · function

```
__anonc67ac48a0202(const FStateStreamUnregisterContext& Context)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Пустое тело функции.
```

<a id="sym-1576367"></a>

## TStateStream::Game_CreateInstance

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 61 · prototype

```
FHandle TStateStream::Game_CreateInstance(const FStaticState & Ss,const FDynamicState & Ds,uint32 LaneId=DefaultLaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576409)

Комментарий исходника

```
~ Begin InterfaceType interface
```

<a id="sym-1576368"></a>

## TStateStream::Game_AddRef

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 65 · prototype

```
void TStateStream::Game_AddRef(uint32 HandleId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576410)

Комментарий исходника

```
~ Begin IStateStreamHandleOwner interface (used by state stream handles on game side)
```

<a id="sym-1576369"></a>

## TStateStream::Game_Release

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 66 · prototype

```
void TStateStream::Game_Release(uint32 HandleId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576411)

<a id="sym-1576370"></a>

## TStateStream::Game_Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 67 · prototype

```
void TStateStream::Game_Update(uint32 HandleId,const void * Ds,double TimeFactor,uint64 UserData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576412)

<a id="sym-1576371"></a>

## TStateStream::Game_Edit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 68 · prototype

```
void * TStateStream::Game_Edit(uint32 HandleId,double TimeFactor,uint64 UserData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576413)

<a id="sym-1576372"></a>

## TStateStream::Render_GetUserData

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 69 · prototype

```
void * TStateStream::Render_GetUserData(uint32 HandleId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576416)

<a id="sym-1576373"></a>

## TStateStream::Game_CreateLane

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 73 · function

```
void TStateStream::Game_CreateLane()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1576374"></a>

## TStateStream::Game_SetLaneUserData

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 74 · function

```
void TStateStream::Game_SetLaneUserData(uint32 LaneId,void * UserData)
```

AST · строки 74–74

```
74 Записывает в LaneUserData значение (FLaneUserDataType*)UserData
```

<a id="sym-1576375"></a>

## TStateStream::Game_DestroyLane

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 75 · function

```
void TStateStream::Game_DestroyLane(uint32 LaneId)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1576376"></a>

## TStateStream::Game_BeginTick

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 76 · prototype

```
void TStateStream::Game_BeginTick(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576417)

<a id="sym-1576377"></a>

## TStateStream::Game_EndTick

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 77 · prototype

```
void TStateStream::Game_EndTick(StateStreamTime AbsoluteTime,uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576418)

<a id="sym-1576378"></a>

## TStateStream::Game_SetDefaultLane

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 78 · prototype

```
void TStateStream::Game_SetDefaultLane(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576419)

<a id="sym-1576379"></a>

## TStateStream::Game_Exit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 79 · prototype

```
void TStateStream::Game_Exit()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576420)

<a id="sym-1576380"></a>

## TStateStream::Game_GetVoidPointer

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 80 · prototype

```
void * TStateStream::Game_GetVoidPointer()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576421)

<a id="sym-1576381"></a>

## TStateStream::Game_DebugRender

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 81 · prototype

```
void TStateStream::Game_DebugRender(IStateStreamDebugRenderer & Renderer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576429)

<a id="sym-1576382"></a>

## TStateStream::Render_Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 82 · prototype

```
void TStateStream::Render_Update(StateStreamTime AbsoluteTime)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576423)

<a id="sym-1576383"></a>

## TStateStream::Render_PostUpdate

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 83 · prototype

```
void TStateStream::Render_PostUpdate()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576424)

<a id="sym-1576384"></a>

## TStateStream::Render_Exit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 84 · prototype

```
void TStateStream::Render_Exit()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576425)

<a id="sym-1576385"></a>

## TStateStream::Render_GarbageCollect

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 85 · prototype

```
void TStateStream::Render_GarbageCollect()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576426)

<a id="sym-1576386"></a>

## TStateStream::Render_Enable

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 86 · prototype

```
void TStateStream::Render_Enable(bool Enable)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576427)

<a id="sym-1576387"></a>

## TStateStream::GetDebugName

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 87 · prototype

```
const TCHAR * TStateStream::GetDebugName()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576428)

<a id="sym-1576388"></a>

## TStateStream::GetId

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 88 · prototype

```
uint32 TStateStream::GetId()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576422)

<a id="sym-1576389"></a>

## TStateStream::Render_GetUserData

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 92 · prototype

```
FInstanceUserDataType * & TStateStream::Render_GetUserData(const FHandle & Handle)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576430)

Комментарий исходника

```
Get the instance user data on the render side
```

<a id="sym-1576390"></a>

## TStateStream::Render_GetDynamicState

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 95 · prototype

```
const FDynamicState & TStateStream::Render_GetDynamicState(const FHandle & Handle)
```

Комментарий исходника

```
Get the instance interpolated dynamic state on the render side
```

<a id="sym-1576391"></a>

## TStateStream::Render_OnCreate

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 98 · function

```
void TStateStream::Render_OnCreate(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData,bool IsDestroyedInSameFrame)
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1576392"></a>

## TStateStream::Render_OnUpdate

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 99 · function

```
void TStateStream::Render_OnUpdate(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1576393"></a>

## TStateStream::Render_OnDestroy

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 100 · function

```
void TStateStream::Render_OnDestroy(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1576394"></a>

## TStateStream::Render_OnCreateInline

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 103 · function

```
void TStateStream::Render_OnCreateInline(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData,bool IsDestroyedInSameFrame)
```

Передаёт управление Render_OnCreate с аргументами Ss, Ds, UserData, IsDestroyedInSameFrame. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает Render_OnCreate(Ss, Ds, UserData, IsDestroyedInSameFrame)
```

<a id="sym-1576395"></a>

## TStateStream::Render_OnUpdateInline

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 104 · function

```
void TStateStream::Render_OnUpdateInline(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData)
```

Передаёт управление Render_OnUpdate с аргументами Ss, Ds, UserData. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает Render_OnUpdate(Ss, Ds, UserData)
```

<a id="sym-1576396"></a>

## TStateStream::Render_OnDestroyInline

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 105 · function

```
void TStateStream::Render_OnDestroyInline(const FStaticState & Ss,const FDynamicState & Ds,FInstanceUserDataType * & UserData)
```

Передаёт управление Render_OnDestroy с аргументами Ss, Ds, UserData. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает Render_OnDestroy(Ss, Ds, UserData)
```

<a id="sym-1576397"></a>

## TStateStream::GetUsedInstancesCount

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 108 · function

```
uint32 TStateStream::GetUsedInstancesCount() const
```

Возвращает результат Instances.GetUsedCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Instances.GetUsedCount()
```

<a id="sym-1576398"></a>

## TStateStream::GetUsedDynamicStatesCount

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 111 · function

```
uint32 TStateStream::GetUsedDynamicStatesCount() const
```

Возвращает результат DynamicStates.GetUsedCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает DynamicStates.GetUsedCount()
```

<a id="sym-1576399"></a>

## TStateStream::TStateStream

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 113 · prototype

```
TStateStream::TStateStream()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576400"></a>

## TStateStream::~TStateStream

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 114 · prototype

```
TStateStream::~TStateStream()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576401"></a>

## TStateStream::FInstance::FInstance

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 121 · prototype

```
TStateStream::FInstance::FInstance()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576402"></a>

## TStateStream::FInstance::FInstance

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 122 · function

```
TStateStream::FInstance::FInstance(const FStaticState & Ss,uint32 Rc,uint32 Ct)
```

AST · строки 122–122

```
122 Инициализирует — : StaticState(Ss), RefCount(Rc), CreateTick(Ct)
122 Пустое тело функции.
```

<a id="sym-1576403"></a>

## TStateStream::Edit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 143 · prototype

```
FDynamicState & TStateStream::Edit(uint32 HandleId,double TimeFactor)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576414)

Комментарий исходника

```
Get the dynamic state to be edited on GT in between begin/end tick
```

<a id="sym-1576404"></a>

## TStateStream::Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 147 · prototype

```
void TStateStream::Update(uint32 HandleId,const InDynamicState & Ds,double TimeFactor)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576415)

Комментарий исходника

```
Update the editable dynamic state
```

<a id="sym-1576405"></a>

## TStateStream::ApplyChanges

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 150 · prototype

```
void TStateStream::ApplyChanges(const FTick & Tick,StateStreamTime Time,uint32 PrevTickIndex,StateStreamTime PrevTime,const TBitArray<> & ModifiedInstances)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576432)

Комментарий исходника

```
Interpolate and set the render dynamic states + call create / update / destroy callbacks. Called from the Render_Update
```

<a id="sym-1576406"></a>

## TStateStream::MakeInternal

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 154 · prototype

```
void TStateStream::MakeInternal(T & State)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576433)

Комментарий исходника

```
Make the state internal in case it has been released by its owner
```

<a id="sym-1576407"></a>

## TStateStream::TStateStream

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 196 · prototype

```
TStateStream::TStateStream(const TStateStream &)
```

Явное объявление · строки 196–196

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1576408"></a>

## TStateStream::operator =

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 197 · prototype

```
TStateStream & TStateStream::operator =(const TStateStream &)
```

Явное объявление · строки 197–197

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1576409"></a>

## TStateStream::Game_CreateInstance

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 203 · function

```
TStateStream<Settings>::FHandle TStateStream::Game_CreateInstance(const FStaticState & Ss,const FDynamicState & Ds,uint32 LaneId)
```

AST · строки 203–232

```
205 Если (LaneId == DefaultLaneId)
207   Вызывает check(ActiveDefaultLaneId != DefaultLaneId)
208   Записывает в LaneId значение ActiveDefaultLaneId
211 Вызывает check(CurrentTick)
215 Объявляет — const uint32 InstanceIndex = Instances.Emplace(Ss, 1, CurrentTick->Index);
216 Объявляет — const uint32 DynamicStateIndex = DynamicStates.Add(Ds);
218 Вызывает CurrentTickLock.WriteLock()
221 Если (static_cast<uint32>(CurrentTick->DynamicStates.Num()) <= InstanceIndex)
223   Вызывает CurrentTick->DynamicStates.SetNum(InstanceIndex + 1)
224   Вызывает CurrentTick->ModifiedInstances.SetNum(InstanceIndex + 1, false)
226 Записывает в CurrentTick->ModifiedInstances[InstanceIndex] значение true
227 Записывает в CurrentTick->DynamicStates[InstanceIndex] значение DynamicStateIndex
229 Вызывает CurrentTickLock.WriteUnlock()
231 Возвращает { *this, InstanceIndex + 1 }
```

<a id="sym-1576410"></a>

## TStateStream::Game_AddRef

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 235 · function

```
void TStateStream::Game_AddRef(uint32 HandleId)
```

AST · строки 235–243

```
237 Вызывает check(CurrentTick)
238 Вызывает check(HandleId != 0)
239 Объявляет — uint32 InstanceIndex = HandleId - 1;
240 Объявляет — FInstance& Instance = Instances[InstanceIndex];
241 Вызывает check(Instance.RefCount)
242 Операция — ++Instance.RefCount
```

<a id="sym-1576411"></a>

## TStateStream::Game_Release

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 246 · function

```
void TStateStream::Game_Release(uint32 HandleId)
```

AST · строки 246–271

```
248 Вызывает check(CurrentTick)
249 Вызывает check(HandleId != 0)
250 Объявляет — uint32 InstanceIndex = HandleId - 1;
251 Объявляет — FInstance& Instance = Instances[InstanceIndex];
252 Вызывает check(Instance.RefCount)
253 Если (--Instance.RefCount)
255   Завершает вызов без значения
260 Записывает в Instance.DeleteTick значение CurrentTick->Index
261 Вызывает MakeInternal(Instance.StaticState)
263 Вызывает CurrentTickLock.ReadLock()
265 Записывает в CurrentTick->ModifiedInstances[InstanceIndex] значение true
266 Объявляет — uint32 DsIndex = CurrentTick->DynamicStates[InstanceIndex];
268 Вызывает CurrentTickLock.ReadUnlock()
270 Вызывает MakeInternal(DynamicStates[DsIndex])
```

<a id="sym-1576412"></a>

## TStateStream::Game_Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 274 · function

```
void TStateStream::Game_Update(uint32 HandleId,const void * Ds,double TimeFactor,uint64 UserData)
```

AST · строки 274–280

```
276 Объявляет — FDynamicState& DsState = Edit(HandleId, TimeFactor);
277 Объявляет — FStateStreamCopyContext Context;
278 Записывает в Context.IsInternal значение 0
279 Вызывает DsState.Apply(Context, *static_cast<const FDynamicState*>(Ds))
```

<a id="sym-1576413"></a>

## TStateStream::Game_Edit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 283 · function

```
void * TStateStream::Game_Edit(uint32 HandleId,double TimeFactor,uint64 UserData)
```

AST · строки 283–286

```
285 Возвращает &Edit(HandleId, TimeFactor)
```

<a id="sym-1576414"></a>

## TStateStream::Edit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 289 · function

```
TStateStream<Settings>::FDynamicState & TStateStream::Edit(uint32 HandleId,double TimeFactor)
```

Границы Ctags · строки 289–329

```
291 Вызывает check(HandleId != 0)
292 Объявляет — uint32 InstanceIndex = HandleId - 1;
294 Вызывает check(CurrentTick)
295 Вызывает check(InstanceIndex < uint32(CurrentTick->DynamicStates.Num()))
297 Вызывает CurrentTickLock.ReadLock()
299 Объявляет — FDynamicState* DsState;
301 Если (CurrentTick->ModifiedInstances[InstanceIndex])
305   Объявляет — uint32 DsIndex = CurrentTick->DynamicStates[InstanceIndex];
306   Вызывает CurrentTickLock.ReadUnlock()
307   Записывает в DsState значение &DynamicStates[DsIndex]
309 Иначе
313   Объявляет — uint32& IndexRef = CurrentTick->DynamicStates[InstanceIndex];
314   Объявляет — uint32 OldIndex = IndexRef;
315   Записывает в CurrentTick->ModifiedInstances[InstanceIndex] значение true
316   Объявляет — uint32 DsIndex;
317   Объявляет — void* DsPtr = DynamicStates.AddUninitialized(DsIndex);
318   Записывает в IndexRef значение DsIndex
319   Вызывает CurrentTickLock.ReadUnlock()
321   Объявляет — FDynamicState& OldDs = DynamicStates[OldIndex];
322   Записывает в DsState значение new (DsPtr) FDynamicState(OldDs)
326   Вызывает MakeInternal(OldDs)
328 Возвращает *DsState
```

<a id="sym-1576415"></a>

## TStateStream::Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 333 · function

```
void TStateStream::Update(uint32 HandleId,const InDynamicState & Ds,double TimeFactor)
```

AST · строки 333–356

```
350 Объявляет — FStateStreamCopyContext Context;
351 Записывает в Context.IsInternal значение 0
354 Объявляет — InDynamicState& DsState = Edit(HandleId, TimeFactor);
355 Вызывает DsState.Apply(Context, Ds)
```

<a id="sym-1576416"></a>

## TStateStream::Render_GetUserData

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 359 · function

```
void * TStateStream::Render_GetUserData(uint32 HandleId)
```

AST · строки 359–364

```
361 Вызывает check(HandleId)
362 Объявляет — uint32 InstanceIndex = HandleId - 1;
363 Возвращает Instances[InstanceIndex].UserData
```

<a id="sym-1576417"></a>

## TStateStream::Game_BeginTick

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 367 · function

```
void TStateStream::Game_BeginTick(uint32 LaneId)
```

AST · строки 367–381

```
369 Вызывает check(!CurrentTick)
372 Записывает в CurrentTick значение new FTick()
373 Записывает в CurrentTick->Index значение TickCounter++
374 Если (NewestAvailableTick)
378   Записывает в CurrentTick->DynamicStates значение NewestAvailableTick->DynamicStates
379   Вызывает CurrentTick->ModifiedInstances.SetNum(CurrentTick->DynamicStates.Num(), false)
```

<a id="sym-1576418"></a>

## TStateStream::Game_EndTick

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 384 · function

```
void TStateStream::Game_EndTick(StateStreamTime AbsoluteTime,uint32 LaneId)
```

AST · строки 384–404

```
386 Вызывает check(CurrentTick)
388 Записывает в CurrentTick->Time значение AbsoluteTime
389 Записывает в CurrentTick->PrevTick значение NewestAvailableTick
390 Если (NewestAvailableTick)
392   Вызывает check(NewestAvailableTick->Time <= AbsoluteTime)
393   Записывает в NewestAvailableTick->NextTick значение CurrentTick
395 Иначе
397   Записывает в OldestAvailableTick значение CurrentTick
402 Записывает в NewestAvailableTick значение CurrentTick
403 Записывает в CurrentTick значение nullptr
```

<a id="sym-1576419"></a>

## TStateStream::Game_SetDefaultLane

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 407 · function

```
void TStateStream::Game_SetDefaultLane(uint32 LaneId)
```

Выполняет присваивание ActiveDefaultLaneId из LaneId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–410

```
409 Записывает в ActiveDefaultLaneId значение LaneId
```

<a id="sym-1576420"></a>

## TStateStream::Game_Exit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 413 · function

```
void TStateStream::Game_Exit()
```

Передаёт управление check с аргументами !CurrentTick. Сам вызов записан как отдельная инструкция.

AST · строки 413–422

```
415 Вызывает check(!CurrentTick)
```

<a id="sym-1576421"></a>

## TStateStream::Game_GetVoidPointer

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 425 · function

```
void * TStateStream::Game_GetVoidPointer()
```

AST · строки 425–428

```
427 Возвращает static_cast<InterfaceType*>(this)
```

<a id="sym-1576422"></a>

## TStateStream::GetId

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 431 · function

```
uint32 TStateStream::GetId()
```

AST · строки 431–434

```
433 Возвращает Id
```

<a id="sym-1576423"></a>

## TStateStream::Render_Update

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 437 · function

```
void TStateStream::Render_Update(StateStreamTime AbsoluteTime)
```

AST · строки 437–572

```
439 Объявляет — bool Requested = RendEnabledRequested;
440 Если (Requested != RendEnabled)
442   Записывает в RendEnabled значение Requested
447   Если (RendEnabled)
450     Вызывает check(NewestAvailableTick)
451     Объявляет — FTick* Tick = NewestAvailableTick;
452     Цикл с условием — while (true)
454       Если (AbsoluteTime >= Tick->Time || !Tick->PrevTick)
456         Выходит из ближайшего цикла или switch — break;
458       Записывает в Tick значение Tick->PrevTick
461     Записывает в RendTick значение Tick
462     Записывает в RendTime значение AbsoluteTime
464     Цикл — for (uint32 InstanceIndex = 0, E = RendTick->DynamicStates.Num(); InstanceIndex != E; ++InstanceIndex)
466       Объявляет — FInstance& Instance = Instances[InstanceIndex];
467       Если (Instance.CreateTick > Tick->Index || Instance.DeleteTick <= Tick->Index)
469         Переходит к следующей итерации — continue;
471       Вызывает check(!Instance.RendDynamicState.IsSet())
472       Объявляет — uint32 DynamicStateIndex = Tick->DynamicStates[InstanceIndex];
473       Объявляет — FStateStreamCopyContext Context;
476       Вызывает Instance.RendDynamicState.Emplace(Context, DynamicStates[DynamicStateIndex])
477       Вызывает Render_OnCreateInline(Instance.StaticState, *Instance.RendDynamicState, Instance.UserData, false)
482   Иначе
482     Если (RendTick)
485       Цикл — for (uint32 InstanceIndex = 0, E = RendTick->DynamicStates.Num(); InstanceIndex != E; ++InstanceIndex)
487         Объявляет — FInstance& Instance = Instances[InstanceIndex];
488         Если (!Instance.RendDynamicState)
490           Переходит к следующей итерации — continue;
492         Вызывает Render_OnDestroyInline(Instance.StaticState, *Instance.RendDynamicState, Instance.UserData)
493         Вызывает Instance.RendDynamicState.Reset()
494         Вызывает checkf(!Instance.UserData, TEXT("Make sure to clear UserData in Render_OnDestroy"))
496       Записывает в RendTick значение nullptr
498   Завершает вызов без значения
500 Иначе
500   Если (!RendEnabled)
502     Завершает вызов без значения
505 Если (!NewestAvailableTick || AbsoluteTime == RendTime)
507   Завершает вызов без значения
510 Вызывает check(AbsoluteTime > RendTime)
512 Объявляет — uint32 PrevTick = 0;
513 Объявляет — bool IsFirstTick = false;
514 Если (RendTick)
516   Записывает в PrevTick значение RendTick->Index
518 Иначе
520   Записывает в RendTick значение OldestAvailableTick
521   Записывает в IsFirstTick значение true
524 Объявляет — StateStreamTime PrevTime = RendTime;
525 Записывает в RendTime значение AbsoluteTime
528 Если (RendTime <= RendTick->Time)
531   Вызывает ApplyChanges(*RendTick, RendTime, PrevTick, PrevTime, RendTick->ModifiedInstances)
532   Завершает вызов без значения
536 Если (PrevTime == RendTick->Time)
538   Объявляет — FTick* NewRendTick = RendTick->NextTick;
540   Если (!NewRendTick)
542     Записывает в RendTime значение PrevTime
543     Завершает вызов без значения
546   Если (!IsFirstTick)
547     Записывает в RendTick значение NewRendTick
550   Если (RendTime <= RendTick->Time)
553     Вызывает ApplyChanges(*RendTick, RendTime, PrevTick, PrevTime, RendTick->ModifiedInstances)
554     Завершает вызов без значения
559 Объявляет — TBitArray<> ModifiedInstances(RendTick->ModifiedInstances);
560 Цикл с условием — while (RendTick->Time < RendTime)
562   Если (!RendTick->NextTick)
564     Записывает в RendTime значение RendTick->Time
565     Выходит из ближайшего цикла или switch — break;
567   Записывает в RendTick значение RendTick->NextTick
568   Вызывает ModifiedInstances.CombineWithBitwiseOR(RendTick->ModifiedInstances, EBitwiseOperatorFlags::MaxSize)
571 Вызывает ApplyChanges(*RendTick, RendTime, PrevTick, PrevTime, ModifiedInstances)
```

<a id="sym-1576424"></a>

## TStateStream::Render_PostUpdate

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 575 · function

```
void TStateStream::Render_PostUpdate()
```

AST · строки 575–584

```
577 Перебор — for (FInstance* Instance : DeferredDestroys)
579   Вызывает Render_OnDestroyInline(Instance->StaticState, *Instance->RendDynamicState, Instance->UserData)
580   Вызывает Instance->RendDynamicState.Reset()
581   Вызывает checkf(!Instance->UserData, TEXT("Make sure to clear UserData in Render_OnDestroy"))
583 Вызывает DeferredDestroys.SetNum(0)
```

<a id="sym-1576425"></a>

## TStateStream::Render_Exit

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 587 · function

```
void TStateStream::Render_Exit()
```

AST · строки 587–595

```
589 Если (NewestAvailableTick)
591   Объявляет — StateStreamTime maxTime = (StateStreamTime)std::numeric_limits<StateStreamTime>::max();
592   Вызывает Render_Update(maxTime)
```

<a id="sym-1576426"></a>

## TStateStream::Render_GarbageCollect

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 598 · function

```
void TStateStream::Render_GarbageCollect()
```

AST · строки 598–670

```
600 Если (!OldestAvailableTick)
602   Завершает вызов без значения
605 Объявляет — FTick* RendTickUsed = RendTick;
606 Если (RendTick && RendTick->Time != RendTime && RendTick->PrevTick)
607   Записывает в RendTickUsed значение RendTick->PrevTick
609 Если (!RendTickUsed)
611   Записывает в RendTickUsed значение OldestAvailableTick->NextTick
612   Если (!RendTickUsed)
614     Завершает вызов без значения
618 Объявляет — FTick* Tick = OldestAvailableTick;
619 Цикл с условием — while (Tick != RendTickUsed)
621   Объявляет — FTick* Next = Tick->NextTick;
622   Вызывает check (Next)
625   Цикл — for (TConstSetBitIterator<> It(Next->ModifiedInstances); It; ++It)
627     Объявляет — uint32 InstanceIndex = It.GetIndex();
628     Если (InstanceIndex >= uint32(Tick->DynamicStates.Num()))
630       Переходит к следующей итерации — continue;
634     Объявляет — FInstance& Instance = Instances[InstanceIndex];
635     Если (Instance.DeleteTick == Tick->Index || Instance.CreateTick == Next->Index)
637       Переходит к следующей итерации — continue;
640     Объявляет — uint32 DynamicStateIndex = Tick->DynamicStates[InstanceIndex];
641     Если (DynamicStateIndex == Next->DynamicStates[InstanceIndex])
643       Переходит к следующей итерации — continue;
646     Вызывает DynamicStates.Remove(DynamicStateIndex)
650   Цикл — for (TConstSetBitIterator<> It(Tick->ModifiedInstances); It; ++It)
652     Объявляет — uint32 InstanceIndex = It.GetIndex();
653     Объявляет — FInstance& Instance = Instances[InstanceIndex];
655     Если (Instance.DeleteTick != Tick->Index)
657       Переходит к следующей итерации — continue;
660     Вызывает DynamicStates.Remove(Tick->DynamicStates[InstanceIndex])
661     Вызывает Instance.RendDynamicState.Reset()
662     Вызывает Instances.Remove(InstanceIndex)
665   Операция — delete Tick
666   Записывает в Tick значение Next
668 Записывает в OldestAvailableTick значение Tick
```

<a id="sym-1576427"></a>

## TStateStream::Render_Enable

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 673 · function

```
void TStateStream::Render_Enable(bool Enable)
```

Выполняет присваивание RendEnabledRequested из Enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 673–676

```
675 Записывает в RendEnabledRequested значение Enable
```

<a id="sym-1576428"></a>

## TStateStream::GetDebugName

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 679 · function

```
const TCHAR * TStateStream::GetDebugName()
```

AST · строки 679–682

```
681 Возвращает Settings::DebugName
```

<a id="sym-1576429"></a>

## TStateStream::Game_DebugRender

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 685 · function

```
void TStateStream::Game_DebugRender(IStateStreamDebugRenderer & Renderer)
```

AST · строки 685–695

```
687 Объявляет — TStringBuilder<1024> DebugLine;
688 Объявляет — uint32 ModifiedCount = 0;
689 Если (FTick* Tick = NewestAvailableTick)
691   Записывает в ModifiedCount значение Tick->ModifiedInstances.CountSetBits()
693 Вызывает DebugLine.Appendf(TEXT("State stream : [%s | %u/%u modified]"), GetDebugName(), ModifiedCount, Instances.GetUsedCount())
694 Вызывает Renderer.DrawText(*DebugLine, FColor::Orange)
```

<a id="sym-1576430"></a>

## TStateStream::Render_GetUserData

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 698 · function

```
TStateStream<Settings>::FInstanceUserDataType * & TStateStream::Render_GetUserData(const FHandle & Handle)
```

Границы Ctags · строки 698–704

```
700 Объявляет — uint32 Id = Handle.GetId();
701 Вызывает check(Id)
702 Объявляет — uint32 InstanceIndex = Id - 1;
703 Возвращает Instances[InstanceIndex].UserData
```

<a id="sym-1576431"></a>

## TStateStream::Render_GetDynamicState

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 707 · function

```
const typename TStateStream<Settings>::FDynamicState & TStateStream::Render_GetDynamicState(const FHandle & Handle)
```

Границы Ctags · строки 707–713

```
709 Объявляет — uint32 Id = Handle.GetId();
710 Вызывает check(Id)
711 Объявляет — uint32 InstanceIndex = Id - 1;
712 Возвращает *Instances[InstanceIndex].RendDynamicState
```

<a id="sym-1576432"></a>

## TStateStream::ApplyChanges

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 716 · function

```
void TStateStream::ApplyChanges(const FTick & Tick,StateStreamTime Time,uint32 PrevTickIndex,StateStreamTime PrevTime,const TBitArray<> & ModifiedInstances)
```

AST · строки 716–825

```
719 Операция — struct FCreateInfo { FInstance* Instance; bool IsDestroyInSameFrame; }
720 Объявляет — TArray<FCreateInfo> Creates;
721 Объявляет — TArray<FInstance*> Updates;
722 Объявляет — TArray<FInstance*> Destroys;
724 Цикл — for (TConstSetBitIterator<> It(ModifiedInstances); It; ++It)
726   Объявляет — uint32 InstanceIndex = It.GetIndex();
727   Объявляет — FInstance& Instance = Instances[InstanceIndex];
729   Если (Instance.DeleteTick <= PrevTickIndex)
731     Переходит к следующей итерации — continue;
734   Объявляет — FStaticState& Ss = Instance.StaticState;
736   Объявляет — bool IsCreate = Instance.CreateTick > PrevTickIndex && Instance.CreateTick <= Tick.Index;
737   Объявляет — bool IsDestroy = Instance.DeleteTick > PrevTickIndex && Instance.DeleteTick <= Tick.Index;
739   Если (IsCreate)
741     Если (Settings::SkipCreatingDeletes && IsDestroy)
743       Переходит к следующей итерации — continue;
746     Вызывает check(!Instance.RendDynamicState.IsSet())
747     Объявляет — uint32 DynamicStateIndex = Tick.DynamicStates[InstanceIndex];
748     Объявляет — FStateStreamCopyContext Context;
749     Вызывает Instance.RendDynamicState.Emplace(Context, DynamicStates[DynamicStateIndex])
751   Иначе
751     Если (Instance.CreateTick == Tick.Index)
753       Переходит к следующей итерации — continue;
756   Объявляет — FDynamicState& Ds = *Instance.RendDynamicState;
758   Если (Tick.Time == Time || !Tick.PrevTick)
760     Если (!IsCreate)
762       Объявляет — FStateStreamCopyContext Context;
763       Вызывает Ds.Apply(Context, DynamicStates[Tick.DynamicStates[InstanceIndex]])
766   Иначе
768     Объявляет — const FTick& PrevTick = *Tick.PrevTick;
769     Объявляет — uint32 FromIndex = PrevTick.DynamicStates[InstanceIndex];
770     Объявляет — uint32 ToIndex = Tick.DynamicStates[InstanceIndex];
772     Объявляет — StateStreamTime DeltaTime = Tick.Time - PrevTick.Time;
773     Объявляет — StateStreamTime TimeInTo = Time - PrevTick.Time;
774     Объявляет — double Factor = (DeltaTime == 0.0) ? 0.0f : double(TimeInTo) / DeltaTime;
776     Объявляет — FDynamicState& From = DynamicStates[FromIndex];
777     Объявляет — FDynamicState& To = DynamicStates[ToIndex];
779     Объявляет — FStateStreamInterpolateContext Context;
780     Записывает в Context.Factor значение Factor
781     Вызывает Ds.Interpolate(Context, From, To)
784   Если (IsCreate)
786     Вызывает Creates.Add({&Instance, IsDestroy})
789   Если (IsDestroy)
791     Если (IsCreate)
793       Вызывает DeferredDestroys.Add(&Instance)
795     Иначе
797       Вызывает Destroys.Add(&Instance)
799     Переходит к следующей итерации — continue;
802   Если (!IsCreate)
804     Вызывает Updates.Add(&Instance)
808 Перебор — for (FCreateInfo& Info : Creates)
810   Объявляет — FInstance& Instance = *Info.Instance;
811   Вызывает Render_OnCreateInline(Instance.StaticState, *Instance.RendDynamicState, Instance.UserData, Info.IsDestroyInSameFrame)
814 Перебор — for (FInstance* Instance : Updates)
816   Вызывает Render_OnUpdateInline(Instance->StaticState, *Instance->RendDynamicState, Instance->UserData)
819 Перебор — for (FInstance* Instance : Destroys)
821   Вызывает Render_OnDestroyInline(Instance->StaticState, *Instance->RendDynamicState, Instance->UserData)
822   Вызывает Instance->RendDynamicState.Reset()
823   Вызывает checkf(!Instance->UserData, TEXT("Make sure to clear UserData in Render_OnDestroy"))
```

<a id="sym-1576433"></a>

## TStateStream::MakeInternal

Source/Runtime/StateStream/Public/GenericStateStream.h, строка 829 · function

```
void TStateStream::MakeInternal(T & State)
```

AST · строки 829–836

```
831 Объявляет — FStateStreamHandle* Deps[256];
832 Цикл — for (uint32 I=0, E=State.GetDependencies(Deps, UE_ARRAY_COUNT(Deps)); I!=E; ++I)
834   Вызывает Deps[I]->MakeInternal()
```

<a id="sym-1576434"></a>

## FPow2ChunkedArray::FPow2ChunkedArray

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 23 · prototype

```
FPow2ChunkedArray::FPow2ChunkedArray()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576447)

<a id="sym-1576435"></a>

## FPow2ChunkedArray::~FPow2ChunkedArray

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 24 · prototype

```
FPow2ChunkedArray::~FPow2ChunkedArray()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576448)

<a id="sym-1576436"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 26 · prototype

```
T & FPow2ChunkedArray::Add(const T & Value,uint32 & OutIndex)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576449)

<a id="sym-1576437"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 27 · prototype

```
T & FPow2ChunkedArray::Add(const T & Value)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576450)

<a id="sym-1576438"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 28 · prototype

```
T & FPow2ChunkedArray::Add(T && Value)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576451)

<a id="sym-1576439"></a>

## FPow2ChunkedArray::operator []

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 30 · prototype

```
const T & FPow2ChunkedArray::operator [](uint32 Index) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576452)

<a id="sym-1576440"></a>

## FPow2ChunkedArray::operator []

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 31 · prototype

```
T & FPow2ChunkedArray::operator [](uint32 Index)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576453)

<a id="sym-1576441"></a>

## FPow2ChunkedArray::Num

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 33 · prototype

```
uint32 FPow2ChunkedArray::Num() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576454)

<a id="sym-1576442"></a>

## FPow2ChunkedArray::GetElementAt

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 35 · prototype

```
const T & FPow2ChunkedArray::GetElementAt(uint32 Index) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576455)

<a id="sym-1576443"></a>

## FPow2ChunkedArray::AddUninitialized

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 37 · prototype

```
void * FPow2ChunkedArray::AddUninitialized(uint32 & OutIndex)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576456)

<a id="sym-1576444"></a>

## FPow2ChunkedArray::GetBucketIndex

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 39 · prototype

```
uint32 FPow2ChunkedArray::GetBucketIndex(uint32 Index) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576457)

<a id="sym-1576445"></a>

## FPow2ChunkedArray::GetBucketStart

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 40 · prototype

```
uint32 FPow2ChunkedArray::GetBucketStart(uint32 BucketIndex) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576458)

<a id="sym-1576446"></a>

## FPow2ChunkedArray::GetBucketSize

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 41 · prototype

```
uint32 FPow2ChunkedArray::GetBucketSize(uint32 BucketIndex) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576459)

<a id="sym-1576447"></a>

## FPow2ChunkedArray::FPow2ChunkedArray

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 53 · function

```
FPow2ChunkedArray::FPow2ChunkedArray()
```

AST · строки 53–56

```
55 Вызывает FMemory::Memset((int64*)Buckets, 0, sizeof(Buckets))
```

<a id="sym-1576448"></a>

## FPow2ChunkedArray::~FPow2ChunkedArray

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 59 · function

```
FPow2ChunkedArray::~FPow2ChunkedArray()
```

AST · строки 59–76

```
61 Объявляет — uint32 Left = Size;
62 Цикл — for (uint32 BucketIndex=0; Left; ++BucketIndex)
64   Объявляет — T* Elements = reinterpret_cast<T*>(Buckets[BucketIndex]);
65   Объявляет — uint32 LeftInBucket = FPlatformMath::Min(Left, GetBucketSize(BucketIndex));
66   Если (!std::is_trivially_destructible_v<T>)
68     Цикл — for (uint32 I=0, E=LeftInBucket; I!=E; ++I)
70       Вызывает Elements[I].~T()
73   Обновляет Left операцией -= с LeftInBucket
74   Вызывает FMemory::Free(Elements)
```

<a id="sym-1576449"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 79 · function

```
T & FPow2ChunkedArray::Add(const T & Value,uint32 & OutIndex)
```

Границы Ctags · строки 79–82

```
81 Возвращает *new (AddUninitialized(OutIndex)) T(Value)
```

<a id="sym-1576450"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 85 · function

```
T & FPow2ChunkedArray::Add(const T & Value)
```

Границы Ctags · строки 85–89

```
87 Объявляет — uint32 OutIndex;
88 Возвращает *new (AddUninitialized(OutIndex)) T(Value)
```

<a id="sym-1576451"></a>

## FPow2ChunkedArray::Add

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 92 · function

```
T & FPow2ChunkedArray::Add(T && Value)
```

Границы Ctags · строки 92–96

```
94 Объявляет — uint32 OutIndex;
95 Возвращает *new (AddUninitialized(OutIndex)) T(MoveTemp(Value))
```

<a id="sym-1576452"></a>

## FPow2ChunkedArray::operator []

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 99 · function

```
const T & FPow2ChunkedArray::operator [](uint32 Index) const
```

Возвращает результат GetElementAt с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает GetElementAt(Index)
```

<a id="sym-1576453"></a>

## FPow2ChunkedArray::operator []

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 105 · function

```
T & FPow2ChunkedArray::operator [](uint32 Index)
```

Границы Ctags · строки 105–108

```
107 Возвращает const_cast<T&>(GetElementAt(Index))
```

<a id="sym-1576454"></a>

## FPow2ChunkedArray::Num

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 111 · function

```
uint32 FPow2ChunkedArray::Num() const
```

AST · строки 111–114

```
113 Возвращает Size
```

<a id="sym-1576455"></a>

## FPow2ChunkedArray::GetElementAt

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 117 · function

```
const T & FPow2ChunkedArray::GetElementAt(uint32 Index) const
```

Границы Ctags · строки 117–124

```
119 Вызывает check(Index < Size)
120 Объявляет — uint32 BucketIndex = GetBucketIndex(Index);
121 Объявляет — uint32 BucketStart = GetBucketStart(BucketIndex);
122 Объявляет — uint32 BucketOffset = Index - BucketStart;
123 Возвращает reinterpret_cast<const T*>(Buckets[BucketIndex])[BucketOffset]
```

<a id="sym-1576456"></a>

## FPow2ChunkedArray::AddUninitialized

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 127 · function

```
void * FPow2ChunkedArray::AddUninitialized(uint32 & OutIndex)
```

AST · строки 127–155

```
129 Объявляет — uint32 Index = Size++;
130 Объявляет — uint32 BucketIndex = GetBucketIndex(Index);
132 Объявляет — volatile int64& BucketRef = Buckets[BucketIndex];
134 Объявляет — int64 BucketRes = FPlatformAtomics::AtomicRead(&BucketRef);
135 Если (!BucketRes)
137   Объявляет — void* NewPtr = FMemory::Malloc(GetBucketSize(BucketIndex) * sizeof(T), alignof(T));
138   Записывает в BucketRes значение FPlatformAtomics::InterlockedCompareExchange(&BucketRef, int64(NewPtr), 0)
139   Если (BucketRes)
141     Вызывает FMemory::Free(NewPtr)
143   Иначе
145     Записывает в BucketRes значение int64(NewPtr)
149 Объявляет — uint32 BucketStart = GetBucketStart(BucketIndex);
150 Объявляет — uint32 BucketOffset = Index - BucketStart;
152 Записывает в OutIndex значение Index
154 Возвращает reinterpret_cast<T*>(BucketRes) + BucketOffset
```

<a id="sym-1576457"></a>

## FPow2ChunkedArray::GetBucketIndex

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 158 · function

```
uint32 FPow2ChunkedArray::GetBucketIndex(uint32 Index) const
```

AST · строки 158–161

```
160 Возвращает uint32(FPlatformMath::FloorLog2(Index / 16 + 1))
```

<a id="sym-1576458"></a>

## FPow2ChunkedArray::GetBucketStart

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 164 · function

```
uint32 FPow2ChunkedArray::GetBucketStart(uint32 BucketIndex) const
```

AST · строки 164–167

```
166 Возвращает BucketIndex ? 16 * ((1 << BucketIndex) - 1) : 0
```

<a id="sym-1576459"></a>

## FPow2ChunkedArray::GetBucketSize

Source/Runtime/StateStream/Public/Pow2ChunkedArray.h, строка 170 · function

```
uint32 FPow2ChunkedArray::GetBucketSize(uint32 BucketIndex) const
```

AST · строки 170–173

```
172 Возвращает FPlatformMath::Max(MinSize, 1u << (BucketIndex + SkipCount))
```

<a id="sym-1576460"></a>

## IStateStream::Game_CreateLane

Source/Runtime/StateStream/Public/StateStream.h, строка 16 · function

```
void IStateStream::Game_CreateLane()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1576461"></a>

## IStateStream::Game_SetLaneUserData

Source/Runtime/StateStream/Public/StateStream.h, строка 17 · function

```
void IStateStream::Game_SetLaneUserData(uint32 LaneId,void * UserData)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1576462"></a>

## IStateStream::Game_DestroyLane

Source/Runtime/StateStream/Public/StateStream.h, строка 18 · function

```
void IStateStream::Game_DestroyLane(uint32 LaneId)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1576463"></a>

## IStateStream::Game_BeginTick

Source/Runtime/StateStream/Public/StateStream.h, строка 21 · prototype

```
void IStateStream::Game_BeginTick(uint32 LaneId)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576464"></a>

## IStateStream::Game_EndTick

Source/Runtime/StateStream/Public/StateStream.h, строка 24 · prototype

```
void IStateStream::Game_EndTick(StateStreamTime AbsoluteTime,uint32 LaneId)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576465"></a>

## IStateStream::Game_SetDefaultLane

Source/Runtime/StateStream/Public/StateStream.h, строка 27 · prototype

```
void IStateStream::Game_SetDefaultLane(uint32 LaneId)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576466"></a>

## IStateStream::Game_Exit

Source/Runtime/StateStream/Public/StateStream.h, строка 30 · prototype

```
void IStateStream::Game_Exit()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576467"></a>

## IStateStream::Game_GetVoidPointer

Source/Runtime/StateStream/Public/StateStream.h, строка 33 · prototype

```
void * IStateStream::Game_GetVoidPointer()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576468"></a>

## IStateStream::Game_DebugRender

Source/Runtime/StateStream/Public/StateStream.h, строка 36 · function

```
void IStateStream::Game_DebugRender(IStateStreamDebugRenderer & Renderer)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1576469"></a>

## IStateStream::Render_Update

Source/Runtime/StateStream/Public/StateStream.h, строка 39 · prototype

```
void IStateStream::Render_Update(StateStreamTime AbsoluteTime)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576470"></a>

## IStateStream::Render_PostUpdate

Source/Runtime/StateStream/Public/StateStream.h, строка 42 · prototype

```
void IStateStream::Render_PostUpdate()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576471"></a>

## IStateStream::Render_Exit

Source/Runtime/StateStream/Public/StateStream.h, строка 45 · prototype

```
void IStateStream::Render_Exit()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576472"></a>

## IStateStream::Render_GarbageCollect

Source/Runtime/StateStream/Public/StateStream.h, строка 48 · prototype

```
void IStateStream::Render_GarbageCollect()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576473"></a>

## IStateStream::Render_Enable

Source/Runtime/StateStream/Public/StateStream.h, строка 51 · prototype

```
void IStateStream::Render_Enable(bool Enable)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576474"></a>

## IStateStream::GetId

Source/Runtime/StateStream/Public/StateStream.h, строка 54 · prototype

```
uint32 IStateStream::GetId()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576475"></a>

## IStateStream::GetDebugName

Source/Runtime/StateStream/Public/StateStream.h, строка 57 · function

```
const TCHAR * IStateStream::GetDebugName()
```

Возвращает результат TEXT с аргументами "Unknown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает TEXT("Unknown")
```

<a id="sym-1576476"></a>

## IStateStream::~IStateStream

Source/Runtime/StateStream/Public/StateStream.h, строка 59 · prototype

```
IStateStream::~IStateStream()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576477"></a>

## FStateStreamRegisterContext::Register

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 18 · prototype

```
UE_API void FStateStreamRegisterContext::Register(IStateStream & StateStream,bool TakeOwnership) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576353)

<a id="sym-1576478"></a>

## FStateStreamRegisterContext::RegisterDependency

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 19 · prototype

```
UE_API void FStateStreamRegisterContext::RegisterDependency(uint32 FromId,uint32 ToId) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576354)

<a id="sym-1576479"></a>

## FStateStreamCreator::FStateStreamCreator

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 37 · prototype

```
UE_API FStateStreamCreator::FStateStreamCreator(uint32 Id,FRegisterFunction && InRegisterFunction,FUnregisterFunction && InUnregisterFunction)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576349)

<a id="sym-1576480"></a>

## FStateStreamCreator::~FStateStreamCreator

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 38 · prototype

```
UE_API FStateStreamCreator::~FStateStreamCreator()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576350)

<a id="sym-1576481"></a>

## FStateStreamCreator::RegisterStateStreams

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 41 · prototype

```
UE_API void FStateStreamCreator::RegisterStateStreams(const FStateStreamRegisterContext &)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576351)

Комментарий исходника

```
Called by system owning StateStreamManager
```

<a id="sym-1576482"></a>

## FStateStreamCreator::UnregisterStateStreams

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 42 · prototype

```
UE_API void FStateStreamCreator::UnregisterStateStreams(const FStateStreamUnregisterContext &)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576352)

<a id="sym-1576483"></a>

## FStateStreamCreator::FStateStreamCreator

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 45 · prototype

```
FStateStreamCreator::FStateStreamCreator(const FStateStreamCreator &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1576484"></a>

## FStateStreamCreator::operator =

Source/Runtime/StateStream/Public/StateStreamCreator.h, строка 46 · prototype

```
FStateStreamCreator & FStateStreamCreator::operator =(const FStateStreamCreator &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1576485"></a>

## IStateStreamDebugRenderer::DrawText

Source/Runtime/StateStream/Public/StateStreamDebugRenderer.h, строка 15 · prototype

```
void IStateStreamDebugRenderer::DrawText(const FStringView & Text,const FColor & Color)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576486"></a>

## IStateStreamDebugRenderer::DrawText

Source/Runtime/StateStream/Public/StateStreamDebugRenderer.h, строка 16 · prototype

```
void IStateStreamDebugRenderer::DrawText(uint32 X,uint32 Y,const FStringView & Text,const FColor & Color)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576487"></a>

## IStateStreamDebugRenderer::~IStateStreamDebugRenderer

Source/Runtime/StateStream/Public/StateStreamDebugRenderer.h, строка 17 · function

```
IStateStreamDebugRenderer::~IStateStreamDebugRenderer()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1576488"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/StateStreamDefinitions.h, строка 40 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,Type & Out,const Type & From,const Type & To)
```

Выполняет присваивание Out из To. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в Out значение To
```

<a id="sym-1576489"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/StateStreamDefinitions.h, строка 46 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,uint32 & Out,const uint32 & From,const uint32 & To)
```

AST · строки 46–49

```
48 Записывает в Out значение From + uint32(double(To - From)*Context.Factor)
```

<a id="sym-1576490"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/StateStreamDefinitions.h, строка 51 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,float & Out,const float & From,const float & To)
```

AST · строки 51–54

```
53 Записывает в Out значение From + float(double(To - From)*Context.Factor)
```

<a id="sym-1576491"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/StateStreamDefinitions.h, строка 56 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,double & Out,const double & From,const double & To)
```

AST · строки 56–59

```
58 Записывает в Out значение From + (To - From)*Context.Factor
```

<a id="sym-1576492"></a>

## StateStreamEquals

Source/Runtime/StateStream/Public/StateStreamDefinitions.h, строка 62 · function

```
bool StateStreamEquals(const Type & A,const Type & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 62–65

```
64 Возвращает A == B
```

<a id="sym-1576493"></a>

## FStateStreamHandle::MakeInternal

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 26 · prototype

```
UE_API void FStateStreamHandle::MakeInternal()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576329)

<a id="sym-1576494"></a>

## FStateStreamHandle::IsValid

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 28 · function

```
bool FStateStreamHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 28–28

```
28 Возвращает Id != 0
```

<a id="sym-1576495"></a>

## FStateStreamHandle::GetId

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 29 · function

```
uint32 FStateStreamHandle::GetId() const
```

AST · строки 29–29

```
29 Возвращает Id
```

<a id="sym-1576496"></a>

## FStateStreamHandle::Render_GetUserData

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 31 · prototype

```
UE_API void * FStateStreamHandle::Render_GetUserData() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576328)

<a id="sym-1576497"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 34 · prototype

```
FStateStreamHandle::FStateStreamHandle()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576498"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 35 · prototype

```
UE_API FStateStreamHandle::FStateStreamHandle(const FStateStreamHandle & Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576319)

<a id="sym-1576499"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 36 · prototype

```
UE_API FStateStreamHandle::FStateStreamHandle(FStateStreamHandle && Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576320)

<a id="sym-1576500"></a>

## FStateStreamHandle::operator =

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 37 · prototype

```
UE_API FStateStreamHandle & FStateStreamHandle::operator =(FStateStreamHandle && Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576321)

<a id="sym-1576501"></a>

## FStateStreamHandle::operator =

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 38 · prototype

```
UE_API FStateStreamHandle & FStateStreamHandle::operator =(const FStateStreamHandle & Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576322)

<a id="sym-1576502"></a>

## FStateStreamHandle::~FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 39 · prototype

```
UE_API FStateStreamHandle::~FStateStreamHandle()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576323)

<a id="sym-1576503"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 41 · prototype

```
UE_API FStateStreamHandle::FStateStreamHandle(IStateStreamHandleOwner & O,uint32 I)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576324)

<a id="sym-1576504"></a>

## FStateStreamHandle::FStateStreamHandle

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 42 · prototype

```
UE_API FStateStreamHandle::FStateStreamHandle(FStateStreamCopyContext & Context,const FStateStreamHandle & Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576325)

<a id="sym-1576505"></a>

## FStateStreamHandle::Apply

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 43 · prototype

```
UE_API void FStateStreamHandle::Apply(FStateStreamCopyContext & Context,const FStateStreamHandle & Other)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576326)

<a id="sym-1576506"></a>

## FStateStreamHandle::operator ==

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 45 · prototype

```
UE_API bool FStateStreamHandle::operator ==(const FStateStreamHandle & Other) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576327)

<a id="sym-1576507"></a>

## IStateStreamHandleOwner::Game_AddRef

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 59 · prototype

```
void IStateStreamHandleOwner::Game_AddRef(uint32 HandleId)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576508"></a>

## IStateStreamHandleOwner::Game_Release

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 60 · prototype

```
void IStateStreamHandleOwner::Game_Release(uint32 HandleId)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576509"></a>

## IStateStreamHandleOwner::Game_Update

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 61 · prototype

```
void IStateStreamHandleOwner::Game_Update(uint32 HandleId,const void * DynamicState,double TimeFactor,uint64 UserData)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576510"></a>

## IStateStreamHandleOwner::Game_Edit

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 62 · prototype

```
void * IStateStreamHandleOwner::Game_Edit(uint32 HandleId,double TimeFactor,uint64 UserData)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576511"></a>

## IStateStreamHandleOwner::Render_GetUserData

Source/Runtime/StateStream/Public/StateStreamHandle.h, строка 63 · prototype

```
void * IStateStreamHandleOwner::Render_GetUserData(uint32 HandleId)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576512"></a>

## IStateStreamManager::Game_CreateLane

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 15 · function

```
uint32 IStateStreamManager::Game_CreateLane()
```

AST · строки 15–15

```
15 Возвращает 0
```

<a id="sym-1576513"></a>

## IStateStreamManager::Game_SetLaneUserData

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 16 · function

```
void IStateStreamManager::Game_SetLaneUserData(uint32 LaneId,void * UserData)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1576514"></a>

## IStateStreamManager::Game_DestroyLane

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 17 · function

```
void IStateStreamManager::Game_DestroyLane(uint32 LaneId)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1576515"></a>

## IStateStreamManager::Game_BeginTick

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 21 · prototype

```
void IStateStreamManager::Game_BeginTick(uint32 LaneId)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576516"></a>

## IStateStreamManager::Game_EndTick

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 25 · prototype

```
void IStateStreamManager::Game_EndTick(double AbsoluteTime,uint32 LaneId)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576517"></a>

## IStateStreamManager::Game_Exit

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 28 · prototype

```
void IStateStreamManager::Game_Exit()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576518"></a>

## IStateStreamManager::Game_IsInTick

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 31 · prototype

```
bool IStateStreamManager::Game_IsInTick(uint32 LaneId)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576519"></a>

## IStateStreamManager::Game_SetDefaultLane

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 34 · prototype

```
uint32 IStateStreamManager::Game_SetDefaultLane(uint32 LaneId)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576520"></a>

## IStateStreamManager::Game_Get

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 38 · function

```
T & IStateStreamManager::Game_Get()
```

Границы Ctags · строки 38–38

```
38 Возвращает *static_cast<T*>(Game_GetStreamPointer(T::Id))
```

<a id="sym-1576521"></a>

## IStateStreamManager::Game_GetStreamPointer

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 39 · prototype

```
void * IStateStreamManager::Game_GetStreamPointer(uint32 Id)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576522"></a>

## IStateStreamManager::Game_DebugRender

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 42 · prototype

```
void IStateStreamManager::Game_DebugRender(IStateStreamDebugRenderer & Renderer,uint32 LaneId)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576523"></a>

## IStateStreamManager::~IStateStreamManager

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 45 · prototype

```
IStateStreamManager::~IStateStreamManager()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576524"></a>

## FStateStreamLaneScope::FStateStreamLaneScope

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 52 · function

```
FStateStreamLaneScope::FStateStreamLaneScope(IStateStreamManager * InManager,uint32 LaneId)
```

AST · строки 52–58

```
52 Инициализирует — : Manager(InManager)
54 Если (Manager)
56   Записывает в OldLaneId значение Manager->Game_SetDefaultLane(LaneId)
```

<a id="sym-1576525"></a>

## FStateStreamLaneScope::~FStateStreamLaneScope

Source/Runtime/StateStream/Public/StateStreamManager.h, строка 59 · function

```
FStateStreamLaneScope::~FStateStreamLaneScope()
```

AST · строки 59–65

```
61 Если (Manager)
63   Вызывает Manager->Game_SetDefaultLane(OldLaneId)
```

<a id="sym-1576526"></a>

## FStateStreamManagerImpl::Game_CreateLane

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 19 · prototype

```
UE_API uint32 FStateStreamManagerImpl::Game_CreateLane()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576330)

Комментарий исходника

```
~ Begin IStateStreamManager interface
```

<a id="sym-1576527"></a>

## FStateStreamManagerImpl::Game_SetLaneUserData

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 20 · prototype

```
UE_API void FStateStreamManagerImpl::Game_SetLaneUserData(uint32 LaneId,void * UserData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576331)

<a id="sym-1576528"></a>

## FStateStreamManagerImpl::Game_DestroyLane

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 21 · prototype

```
UE_API void FStateStreamManagerImpl::Game_DestroyLane(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576332)

<a id="sym-1576529"></a>

## FStateStreamManagerImpl::Game_BeginTick

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 22 · prototype

```
UE_API void FStateStreamManagerImpl::Game_BeginTick(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576333)

<a id="sym-1576530"></a>

## FStateStreamManagerImpl::Game_EndTick

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 23 · prototype

```
UE_API void FStateStreamManagerImpl::Game_EndTick(double AbsoluteTime,uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576334)

<a id="sym-1576531"></a>

## FStateStreamManagerImpl::Game_Exit

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 24 · prototype

```
UE_API void FStateStreamManagerImpl::Game_Exit()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576335)

<a id="sym-1576532"></a>

## FStateStreamManagerImpl::Game_IsInTick

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 25 · prototype

```
UE_API bool FStateStreamManagerImpl::Game_IsInTick(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576336)

<a id="sym-1576533"></a>

## FStateStreamManagerImpl::Game_SetDefaultLane

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 26 · prototype

```
UE_API uint32 FStateStreamManagerImpl::Game_SetDefaultLane(uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576337)

<a id="sym-1576534"></a>

## FStateStreamManagerImpl::Game_GetStreamPointer

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 27 · prototype

```
UE_API void * FStateStreamManagerImpl::Game_GetStreamPointer(uint32 Id)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576338)

<a id="sym-1576535"></a>

## FStateStreamManagerImpl::Game_DebugRender

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 28 · prototype

```
UE_API void FStateStreamManagerImpl::Game_DebugRender(IStateStreamDebugRenderer & Renderer,uint32 LaneId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576347)

<a id="sym-1576536"></a>

## FStateStreamManagerImpl::Render_Register

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 33 · prototype

```
UE_API void FStateStreamManagerImpl::Render_Register(IStateStream & Stream,bool TakeOwnership)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576339)

Комментарий исходника

```
Register new state streams into manager.
TakeOwnership true means that manager will delete stream when shutting down
```

<a id="sym-1576537"></a>

## FStateStreamManagerImpl::Render_RegisterDependency

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 36 · prototype

```
UE_API void FStateStreamManagerImpl::Render_RegisterDependency(uint32 FromId,uint32 ToId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576340)

Комментарий исходника

```
Register dependency between state streams given their ids. FromId will depend on ToId
```

<a id="sym-1576538"></a>

## FStateStreamManagerImpl::Render_RegisterDependency

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 39 · prototype

```
UE_API void FStateStreamManagerImpl::Render_RegisterDependency(IStateStream & From,IStateStream & To)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576341)

Комментарий исходника

```
Register dependency between state streams given their interfaces. From will depend on To
```

<a id="sym-1576539"></a>

## FStateStreamManagerImpl::Render_Update

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 42 · prototype

```
UE_API void FStateStreamManagerImpl::Render_Update(double AbsoluteTime)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576342)

Комментарий исходника

```
Called at the beginning of a render frame. AbsolutTime is the amount of time the render frame consumes
```

<a id="sym-1576540"></a>

## FStateStreamManagerImpl::Render_Exit

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 45 · prototype

```
UE_API void FStateStreamManagerImpl::Render_Exit()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576343)

Комментарий исходника

```
Called before Render thread exits
```

<a id="sym-1576541"></a>

## FStateStreamManagerImpl::Render_GarbageCollect

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 48 · prototype

```
UE_API void FStateStreamManagerImpl::Render_GarbageCollect(bool AsTask=false)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576344)

Комментарий исходника

```
Garbage collect all the unnecessary ticks/data within each streams
```

<a id="sym-1576542"></a>

## FStateStreamManagerImpl::Render_GetStream

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 51 · prototype

```
UE_API IStateStream * FStateStreamManagerImpl::Render_GetStream(uint32 Id)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576346)

Комментарий исходника

```
Get state stream from id
```

<a id="sym-1576543"></a>

## FStateStreamManagerImpl::~FStateStreamManagerImpl

Source/Runtime/StateStream/Public/StateStreamManagerImpl.h, строка 53 · prototype

```
UE_API FStateStreamManagerImpl::~FStateStreamManagerImpl()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576348)

<a id="sym-1576544"></a>

## TStateStreamStore::TStateStreamStore

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 17 · prototype

```
TStateStreamStore::TStateStreamStore()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576552)

<a id="sym-1576545"></a>

## TStateStreamStore::~TStateStreamStore

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 18 · prototype

```
TStateStreamStore::~TStateStreamStore()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576553)

<a id="sym-1576546"></a>

## TStateStreamStore::Add

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 20 · prototype

```
uint32 TStateStreamStore::Add(const T & Value)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576554)

<a id="sym-1576547"></a>

## TStateStreamStore::AddUninitialized

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 21 · prototype

```
void * TStateStreamStore::AddUninitialized(uint32 & OutIndex)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576555)

<a id="sym-1576548"></a>

## TStateStreamStore::Remove

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 22 · prototype

```
void TStateStreamStore::Remove(uint32 Index)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576556)

<a id="sym-1576549"></a>

## TStateStreamStore::Emplace

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 25 · prototype

```
uint32 TStateStreamStore::Emplace(ArgsType &&...Args)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576557)

<a id="sym-1576550"></a>

## TStateStreamStore::operator []

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 27 · prototype

```
T & TStateStreamStore::operator [](uint32 Index)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576558)

<a id="sym-1576551"></a>

## TStateStreamStore::GetUsedCount

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 29 · prototype

```
uint32 TStateStreamStore::GetUsedCount() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576559)

<a id="sym-1576552"></a>

## TStateStreamStore::TStateStreamStore

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 41 · function

```
TStateStreamStore::TStateStreamStore()
```

AST · строки 41–44

```
43 Операция — static_assert(sizeof(T) >= sizeof(uint32));
```

<a id="sym-1576553"></a>

## TStateStreamStore::~TStateStreamStore

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 47 · function

```
TStateStreamStore::~TStateStreamStore()
```

AST · строки 47–58

```
49 Если (!std::is_trivially_destructible_v<T>)
51   Цикл с условием — while (FirstFreeIndex != ~0u)
53     Объявляет — T& Element = Array[FirstFreeIndex];
54     Записывает в FirstFreeIndex значение *reinterpret_cast<uint32*>(&Element)
55     Операция — new (&Element) T()
```

<a id="sym-1576554"></a>

## TStateStreamStore::Add

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 61 · function

```
uint32 TStateStreamStore::Add(const T & Value)
```

AST · строки 61–66

```
63 Объявляет — uint32 Index;
64 Операция — new (AddUninitialized(Index)) T(Value)
65 Возвращает Index
```

<a id="sym-1576555"></a>

## TStateStreamStore::AddUninitialized

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 69 · function

```
void * TStateStreamStore::AddUninitialized(uint32 & OutIndex)
```

AST · строки 69–85

```
71 Вызывает Lock.WriteLock()
72 Если (FirstFreeIndex == ~0u)
74   Вызывает Lock.WriteUnlock()
75   Возвращает Array.AddUninitialized(OutIndex)
78 Объявляет — uint32 Index = FirstFreeIndex;
79 Объявляет — void* Element = &Array[Index];
80 Записывает в FirstFreeIndex значение *reinterpret_cast<uint32*>(Element)
81 Вызывает Lock.WriteUnlock()
83 Записывает в OutIndex значение Index
84 Возвращает &Array[Index]
```

<a id="sym-1576556"></a>

## TStateStreamStore::Remove

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 88 · function

```
void TStateStreamStore::Remove(uint32 Index)
```

AST · строки 88–96

```
90 Объявляет — T& Element = Array[Index];
91 Вызывает Element.~T()
92 Вызывает Lock.WriteLock()
93 Записывает в *reinterpret_cast<uint32*>(&Element) значение FirstFreeIndex
94 Записывает в FirstFreeIndex значение Index
95 Вызывает Lock.WriteUnlock()
```

<a id="sym-1576557"></a>

## TStateStreamStore::Emplace

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 100 · function

```
uint32 TStateStreamStore::Emplace(ArgsType &&...Args)
```

AST · строки 100–105

```
102 Объявляет — uint32 OutIndex;
103 Операция — new (AddUninitialized(OutIndex)) T(Forward<ArgsType>(Args)...)
104 Возвращает OutIndex
```

<a id="sym-1576558"></a>

## TStateStreamStore::operator []

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 108 · function

```
T & TStateStreamStore::operator [](uint32 Index)
```

Возвращает результат индексирования Array значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Array.

Границы Ctags · строки 108–111

```
110 Возвращает Array[Index]
```

<a id="sym-1576559"></a>

## TStateStreamStore::GetUsedCount

Source/Runtime/StateStream/Public/StateStreamStore.h, строка 114 · function

```
uint32 TStateStreamStore::GetUsedCount() const
```

AST · строки 114–124

```
116 Объявляет — uint32 UsedCount = Array.Num();
117 Объявляет — uint32 Index = FirstFreeIndex;
118 Цикл с условием — while (Index != ~0u)
120   Операция — --UsedCount
121   Записывает в Index значение *(uint32*)&Array[Index]
123 Возвращает UsedCount
```

<a id="sym-1576560"></a>

## FTransformDynamicState::GENERATED_USTRUCT_BODY

Source/Runtime/StateStream/Public/TransformStateStream.h, строка 26 · prototype

```
FTransformDynamicState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1576561"></a>

## ITransformStateStream::DECLARE_STATESTREAM

Source/Runtime/StateStream/Public/TransformStateStream.h, строка 67 · prototype

```
ITransformStateStream::DECLARE_STATESTREAM(Transform)
```

[Одноимённые определения макроса](macros.md#macro-366)

<a id="sym-1576562"></a>

## FTransformObjectListener::OnTransformObjectDirty

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 18 · prototype

```
void FTransformObjectListener::OnTransformObjectDirty()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576563"></a>

## FTransformObject::GetInfo

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 40 · prototype

```
UE_API Info FTransformObject::GetInfo()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576356)

<a id="sym-1576564"></a>

## FTransformObject::AddListener

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 42 · prototype

```
UE_API void FTransformObject::AddListener(FTransformObjectListener * Listener)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576357)

<a id="sym-1576565"></a>

## FTransformObject::RemoveListener

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 43 · prototype

```
UE_API void FTransformObject::RemoveListener(FTransformObjectListener * Listener)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576358)

<a id="sym-1576566"></a>

## FTransformObject::~FTransformObject

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 46 · prototype

```
FTransformObject::~FTransformObject()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576355)

<a id="sym-1576567"></a>

## FTransformObject::CallListeners

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 47 · prototype

```
void FTransformObject::CallListeners()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576359)

<a id="sym-1576568"></a>

## FTransformObject::OnTransformObjectDirty

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 48 · prototype

```
void FTransformObject::OnTransformObjectDirty()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576360)

<a id="sym-1576569"></a>

## FTransformStateStreamImpl::SetParent

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 67 · prototype

```
void FTransformStateStreamImpl::SetParent(FTransformObject * Object,const FTransformDynamicState & Ds)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576361)

<a id="sym-1576570"></a>

## FTransformStateStreamImpl::Render_OnCreate

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 68 · prototype

```
UE_API void FTransformStateStreamImpl::Render_OnCreate(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData,bool IsDestroyedInSameFrame)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576362)

<a id="sym-1576571"></a>

## FTransformStateStreamImpl::Render_OnUpdate

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 69 · prototype

```
UE_API void FTransformStateStreamImpl::Render_OnUpdate(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576363)

<a id="sym-1576572"></a>

## FTransformStateStreamImpl::Render_OnDestroy

Source/Runtime/StateStream/Public/TransformStateStreamImpl.h, строка 70 · prototype

```
UE_API void FTransformStateStreamImpl::Render_OnDestroy(const FTransformStaticState & Ss,const FTransformDynamicState & Ds,FTransformObject * & UserData)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576364)

<a id="sym-1576573"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/TransformStateStreamMath.h, строка 12 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,FTransform & Out,const FTransform & From,const FTransform & To)
```

Передаёт управление Out.Blend с аргументами From, To, Context.Factor. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Out.Blend(From, To, Context.Factor)
```

<a id="sym-1576574"></a>

## StateStreamEquals

Source/Runtime/StateStream/Public/TransformStateStreamMath.h, строка 17 · function

```
bool StateStreamEquals(const FTransform & A,const FTransform & B)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-1576575"></a>

## StateStreamInterpolate

Source/Runtime/StateStream/Public/TransformStateStreamMath.h, строка 22 · function

```
void StateStreamInterpolate(FStateStreamInterpolateContext & Context,TArray<FTransform> & Out,const TArray<FTransform> & From,const TArray<FTransform> & To)
```

AST · строки 22–31

```
24 Объявляет — int32 Num = To.Num();
25 Вызывает check(Num == From.Num())
26 Вызывает Out.SetNum(Num)
27 Цикл — for (int32 I=0; I!=Num; ++I)
29   Вызывает Out[I].Blend(From[I], To[I], Context.Factor)
```

<a id="sym-1576576"></a>

## StateStreamEquals

Source/Runtime/StateStream/Public/TransformStateStreamMath.h, строка 33 · function

```
bool StateStreamEquals(const TArray<FTransform> & A,const TArray<FTransform> & B)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1576577"></a>

## FStaticMeshAttributes::Register

Source/Runtime/StaticMeshDescription/Private/StaticMeshAttributes.cpp, строка 27 · function

```
void FStaticMeshAttributes::Register(bool bKeepExistingAttribute)
```

AST · строки 27–74

```
32 Если (!MeshDescription.VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::TextureCoordinate) || !bKeepExistingAttribute)
34   Объявляет — const int32 NumUVChannels = MeshDescription.GetNumUVElementChannels();
35   Вызывает MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate, NumUVChannels, FVector2f::ZeroVector, EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory)
38 Если (!MeshDescription.VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::Normal) || !bKeepExistingAttribute)
40   Вызывает MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector3f>(MeshAttribute::VertexInstance::Normal, 1, FVector3f::ZeroVector, EMeshAttributeFlags::AutoGenerated | EMeshAttributeFlags::Mandatory)
43 Если (!MeshDescription.VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::Tangent) || !bKeepExistingAttribute)
45   Вызывает MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector3f>(MeshAttribute::VertexInstance::Tangent, 1, FVector3f::ZeroVector, EMeshAttributeFlags::AutoGenerated | EMeshAttributeFlags::Mandatory)
48 Если (!MeshDescription.VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::BinormalSign) || !bKeepExistingAttribute)
50   Вызывает MeshDescription.VertexInstanceAttributes().RegisterAttribute<float>(MeshAttribute::VertexInstance::BinormalSign, 1, 0.0f, EMeshAttributeFlags::AutoGenerated | EMeshAttributeFlags::Mandatory)
53 Если (!MeshDescription.VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::Color) || !bKeepExistingAttribute)
55   Вызывает MeshDescription.VertexInstanceAttributes().RegisterAttribute<FVector4f>(MeshAttribute::VertexInstance::Color, 1, FVector4f(1.0f, 1.0f, 1.0f, 1.0f), EMeshAttributeFlags::Lerpable | EMeshAttributeFlags::Mandatory)
59 Если (!MeshDescription.EdgeAttributes().HasAttribute(MeshAttribute::Edge::IsHard) || !bKeepExistingAttribute)
61   Вызывает MeshDescription.EdgeAttributes().RegisterAttribute<bool>(MeshAttribute::Edge::IsHard, 1, false, EMeshAttributeFlags::Mandatory)
67 Если (!MeshDescription.PolygonGroupAttributes().HasAttribute(MeshAttribute::PolygonGroup::ImportedMaterialSlotName) || !bKeepExistingAttribute)
69   Вызывает MeshDescription.PolygonGroupAttributes().RegisterAttribute<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName, 1, NAME_None, EMeshAttributeFlags::Mandatory)
73 Вызывает FMeshAttributes::Register(bKeepExistingAttribute)
```

<a id="sym-1576578"></a>

## FStaticMeshAttributes::RegisterTriangleNormalAndTangentAttributes

Source/Runtime/StaticMeshDescription/Private/StaticMeshAttributes.cpp, строка 77 · function

```
void FStaticMeshAttributes::RegisterTriangleNormalAndTangentAttributes()
```

AST · строки 77–82

```
79 Вызывает MeshDescription.TriangleAttributes().RegisterAttribute<FVector3f>(MeshAttribute::Triangle::Normal, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Transient)
80 Вызывает MeshDescription.TriangleAttributes().RegisterAttribute<FVector3f>(MeshAttribute::Triangle::Tangent, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Transient)
81 Вызывает MeshDescription.TriangleAttributes().RegisterAttribute<FVector3f>(MeshAttribute::Triangle::Binormal, 1, FVector3f::ZeroVector, EMeshAttributeFlags::Transient)
```

<a id="sym-1576579"></a>

## FStaticMeshAttributes::UnregisterTriangleNormalAndTangentAttributes

Source/Runtime/StaticMeshDescription/Private/StaticMeshAttributes.cpp, строка 84 · function

```
void FStaticMeshAttributes::UnregisterTriangleNormalAndTangentAttributes()
```

AST · строки 84–89

```
86 Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Normal)
87 Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Tangent)
88 Вызывает MeshDescription.TriangleAttributes().UnregisterAttribute(MeshAttribute::Triangle::Binormal)
```

<a id="sym-1576580"></a>

## FStaticMeshAttributes::RegisterPolygonObjectNameAttribute

Source/Runtime/StaticMeshDescription/Private/StaticMeshAttributes.cpp, строка 92 · function

```
void FStaticMeshAttributes::RegisterPolygonObjectNameAttribute()
```

AST · строки 92–98

```
94 Если (!MeshDescription.PolygonAttributes().HasAttribute(MeshAttribute::Polygon::ObjectName))
96   Вызывает MeshDescription.PolygonAttributes().RegisterAttribute<FName>(MeshAttribute::Polygon::ObjectName, 1, NAME_None, EMeshAttributeFlags::AutoGenerated)
```

<a id="sym-1576581"></a>

## UStaticMeshDescription::RegisterAttributes

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 10 · function

```
void UStaticMeshDescription::RegisterAttributes()
```

AST · строки 10–14

```
12 Записывает в RequiredAttributes значение MakeUnique<FStaticMeshAttributes>(GetMeshDescription())
13 Вызывает RequiredAttributes->Register()
```

<a id="sym-1576582"></a>

## UStaticMeshDescription::GetVertexInstanceUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 17 · function

```
FVector2D UStaticMeshDescription::GetVertexInstanceUV(FVertexInstanceID VertexInstanceID,int32 UVIndex) const
```

AST · строки 17–32

```
19 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
21   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceUV: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
22   Возвращает FVector2D::ZeroVector
25 Если (!GetMeshDescription().VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::TextureCoordinate))
27   Вызывает UE_LOGF(LogMeshDescription, Warning, "GetVertexInstanceUV: VertexInstanceAttribute TextureCoordinate doesn't exist.")
28   Возвращает FVector2D::ZeroVector
31 Возвращает (FVector2D)GetMeshDescription().VertexInstanceAttributes().GetAttribute<FVector2f>(VertexInstanceID, MeshAttribute::VertexInstance::TextureCoordinate, UVIndex)
```

<a id="sym-1576583"></a>

## UStaticMeshDescription::SetVertexInstanceUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 35 · function

```
void UStaticMeshDescription::SetVertexInstanceUV(FVertexInstanceID VertexInstanceID,FVector2D UV,int32 UVIndex)
```

AST · строки 35–50

```
37 Если (!GetMeshDescription().IsVertexInstanceValid(VertexInstanceID))
39   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetVertexInstanceUV: VertexInstanceID %d doesn't exist.", VertexInstanceID.GetValue())
40   Завершает вызов без значения
43 Если (!GetMeshDescription().VertexInstanceAttributes().HasAttribute(MeshAttribute::VertexInstance::TextureCoordinate))
45   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetVertexInstanceUV: VertexInstanceAttribute TextureCoordinate doesn't exist.")
46   Завершает вызов без значения
49 Вызывает GetMeshDescription().VertexInstanceAttributes().SetAttribute(VertexInstanceID, MeshAttribute::VertexInstance::TextureCoordinate, UVIndex, FVector2f(UV))
```

<a id="sym-1576584"></a>

## UStaticMeshDescription::SetPolygonGroupMaterialSlotName

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 53 · function

```
void UStaticMeshDescription::SetPolygonGroupMaterialSlotName(FPolygonGroupID PolygonGroupID,const FName & SlotName)
```

AST · строки 53–68

```
55 Если (!GetMeshDescription().IsPolygonGroupValid(PolygonGroupID))
57   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonGroupMaterialSlotName: PolygonGroupID %d doesn't exist.", PolygonGroupID.GetValue())
58   Завершает вызов без значения
61 Если (!GetMeshDescription().PolygonGroupAttributes().HasAttribute(MeshAttribute::PolygonGroup::ImportedMaterialSlotName))
63   Вызывает UE_LOGF(LogMeshDescription, Warning, "SetPolygonGroupMaterialSlotName: PolygonGroupAttribute ImportedMaterialSlotName doesn't exist.")
64   Завершает вызов без значения
67 Вызывает GetMeshDescription().PolygonGroupAttributes().SetAttribute(PolygonGroupID, MeshAttribute::PolygonGroup::ImportedMaterialSlotName, 0, SlotName)
```

<a id="sym-1576585"></a>

## UStaticMeshDescription::CreateCube

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 71 · function

```
void UStaticMeshDescription::CreateCube(FVector Center,FVector HalfExtents,FPolygonGroupID PolygonGroup,FPolygonID & PolygonID_PlusX,FPolygonID & PolygonID_MinusX,FPolygonID & PolygonID_PlusY,FPolygonID & PolygonID_MinusY,FPolygonID & PolygonID_PlusZ,FPolygonID & PolygonID_MinusZ)
```

AST · строки 71–143

```
79 Объявляет — FMeshDescription& MeshDescription = GetMeshDescription();
80 Объявляет — TVertexAttributesRef<FVector3f> Positions = GetVertexPositions();
82 Объявляет — FVertexID VertexIDs[8];
84 Вызывает MeshDescription.ReserveNewVertices(8)
85 Цикл — for (int32 Index = 0; Index < 8; ++Index)
87   Записывает в VertexIDs[Index] значение MeshDescription.CreateVertex()
90 Объявляет — const FVector3f CenterPlusHalfExtent(Center + HalfExtents);
92 Записывает в Positions[VertexIDs[0]] значение CenterPlusHalfExtent * FVector3f( 1.0f, -1.0f, 1.0f)
93 Записывает в Positions[VertexIDs[1]] значение CenterPlusHalfExtent * FVector3f( 1.0f, 1.0f, 1.0f)
94 Записывает в Positions[VertexIDs[2]] значение CenterPlusHalfExtent * FVector3f(-1.0f, 1.0f, 1.0f)
95 Записывает в Positions[VertexIDs[3]] значение CenterPlusHalfExtent * FVector3f(-1.0f, -1.0f, 1.0f)
96 Записывает в Positions[VertexIDs[4]] значение CenterPlusHalfExtent * FVector3f(-1.0f, 1.0f, -1.0f)
97 Записывает в Positions[VertexIDs[5]] значение CenterPlusHalfExtent * FVector3f(-1.0f, -1.0f, -1.0f)
98 Записывает в Positions[VertexIDs[6]] значение CenterPlusHalfExtent * FVector3f( 1.0f, -1.0f, -1.0f)
99 Записывает в Positions[VertexIDs[7]] значение CenterPlusHalfExtent * FVector3f( 1.0f, 1.0f, -1.0f)
101 Объявляет — auto MakePolygon = [this, &MeshDescription, &VertexIDs, PolygonGroup](int32 P0, int32 P1, int32 P2, int32 P3) -> FPolygonID { FVertexInstanceID VertexInstanceIDs[4]; VertexInstanceIDs[0] = MeshDescription.CreateVertexInstance(VertexIDs[P0]); VertexInstanceIDs[1] = MeshDescription.CreateVertexInstance(VertexIDs[P1]); VertexInstanceIDs[2] = MeshDescription.CreateVertexInstance(VertexIDs[P2]); VertexInstanceIDs[3] = MeshDescription.CreateVertexInstance(VertexIDs[P3]); TVertexInstanceAttributesRef<FVector2f> UVs = GetVertexInstanceUVs(); UVs[VertexInstanceIDs[0]] = FVector2f(0.0f, 0.0f); UVs[VertexInstanceIDs[1]] = FVector2f(1.0f, 0.0f); UVs[VertexInstanceIDs[2]] = FVector2f(1.0f, 1.0f); UVs[VertexInstanceIDs[3]] = FVector2f(0.0f, 1.0f); TVertexInstanceAttributesRef<FVector4f> Colors = GetVertexInstanceColors(); Colors[VertexInstanceIDs[0]] = (FVector4f)FLinearColor::Red; Colors[VertexInstanceIDs[1]] = (FVector4f)FLinearColor::Green; Colors[VertexInstanceIDs[2]] = (FVector4f)FLinearColor::Blue; Colors[VertexInstanceIDs[3]] = (FVector4f)FLinearColor::White; TArray<FEdgeID> EdgeIDs; EdgeIDs.Reserve(4); FPolygonID PolygonID = MeshDescription.CreatePolygon(PolygonGroup, VertexInstanceIDs, &EdgeIDs); for (FEdgeID EdgeID : EdgeIDs) { GetEdgeHardnesses()[EdgeID] = true; } return PolygonID; };
134 Записывает в PolygonID_PlusX значение MakePolygon(0, 1, 7, 6)
135 Записывает в PolygonID_MinusX значение MakePolygon(2, 3, 5, 4)
136 Записывает в PolygonID_PlusY значение MakePolygon(1, 2, 4, 7)
137 Записывает в PolygonID_MinusY значение MakePolygon(3, 0, 6, 5)
138 Записывает в PolygonID_PlusZ значение MakePolygon(1, 0, 3, 2)
139 Записывает в PolygonID_MinusZ значение MakePolygon(6, 7, 4, 5)
141 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription)
142 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(MeshDescription, EComputeNTBsFlags::Normals | EComputeNTBsFlags::Tangents)
```

<a id="sym-1576586"></a>

## UStaticMeshDescription::CreateCube::__anon0b18a9f40102

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescription.cpp, строка 102 · function

```
FPolygonID UStaticMeshDescription::CreateCube::__anon0b18a9f40102(int32 P0, int32 P1, int32 P2, int32 P3)
```

Лямбда AST · строки 102–132

```
101 Захват лямбды — [this, &MeshDescription, &VertexIDs, PolygonGroup]
103 Объявляет — FVertexInstanceID VertexInstanceIDs[4];
104 Записывает в VertexInstanceIDs[0] значение MeshDescription.CreateVertexInstance(VertexIDs[P0])
105 Записывает в VertexInstanceIDs[1] значение MeshDescription.CreateVertexInstance(VertexIDs[P1])
106 Записывает в VertexInstanceIDs[2] значение MeshDescription.CreateVertexInstance(VertexIDs[P2])
107 Записывает в VertexInstanceIDs[3] значение MeshDescription.CreateVertexInstance(VertexIDs[P3])
109 Объявляет — TVertexInstanceAttributesRef<FVector2f> UVs = GetVertexInstanceUVs();
110 Записывает в UVs[VertexInstanceIDs[0]] значение FVector2f(0.0f, 0.0f)
111 Записывает в UVs[VertexInstanceIDs[1]] значение FVector2f(1.0f, 0.0f)
112 Записывает в UVs[VertexInstanceIDs[2]] значение FVector2f(1.0f, 1.0f)
113 Записывает в UVs[VertexInstanceIDs[3]] значение FVector2f(0.0f, 1.0f)
115 Объявляет — TVertexInstanceAttributesRef<FVector4f> Colors = GetVertexInstanceColors();
116 Записывает в Colors[VertexInstanceIDs[0]] значение (FVector4f)FLinearColor::Red
117 Записывает в Colors[VertexInstanceIDs[1]] значение (FVector4f)FLinearColor::Green
118 Записывает в Colors[VertexInstanceIDs[2]] значение (FVector4f)FLinearColor::Blue
119 Записывает в Colors[VertexInstanceIDs[3]] значение (FVector4f)FLinearColor::White
121 Объявляет — TArray<FEdgeID> EdgeIDs;
122 Вызывает EdgeIDs.Reserve(4)
124 Объявляет — FPolygonID PolygonID = MeshDescription.CreatePolygon(PolygonGroup, VertexInstanceIDs, &EdgeIDs);
126 Перебор — for (FEdgeID EdgeID : EdgeIDs)
128   Записывает в GetEdgeHardnesses()[EdgeID] значение true
131 Возвращает PolygonID
```

<a id="sym-1576587"></a>

## FStaticMeshUtilitiesModule::FStaticMeshUtilitiesModule

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescriptionModule.cpp, строка 10 · function

```
FStaticMeshUtilitiesModule::FStaticMeshUtilitiesModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1576588"></a>

## FStaticMeshUtilitiesModule::StartupModule

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescriptionModule.cpp, строка 14 · function

```
void FStaticMeshUtilitiesModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает FModuleManager::Get().LoadModule("GeometryProcessingInterfaces")
```

<a id="sym-1576589"></a>

## FStaticMeshUtilitiesModule::ShutdownModule

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescriptionModule.cpp, строка 19 · function

```
void FStaticMeshUtilitiesModule::ShutdownModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-1576590"></a>

## IMPLEMENT_MODULE

Source/Runtime/StaticMeshDescription/Private/StaticMeshDescriptionModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FStaticMeshUtilitiesModule,StaticMeshDescription)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1576591"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogStaticMeshOperations)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1576592"></a>

## GetTriangleTangentsAndNormalsWithUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 31 · function

```
TTuple<FVector3f,FVector3f,FVector3f> GetTriangleTangentsAndNormalsWithUV(float ComparisonThreshold,TArrayView<const FVector3f> VertexPositions,TArrayView<const FVector2D> VertexUVs)
```

AST · строки 31–91

```
34 Объявляет — const float SquareComparisonThreshold = FMath::Max(ComparisonThreshold * ComparisonThreshold, MIN_flt);
36 Объявляет — const FVector3f Position0 = VertexPositions[0];
38 Объявляет — const FVector3f DPosition1 = VertexPositions[1] - Position0;
39 Объявляет — const FVector3f DPosition2 = VertexPositions[2] - Position0;
41 Объявляет — const FVector2f UV0 = FVector2f(VertexUVs[0]);
42 Объявляет — const FVector2f DUV1 = FVector2f(VertexUVs[1]) - UV0;
43 Объявляет — const FVector2f DUV2 = FVector2f(VertexUVs[2]) - UV0;
48 Объявляет — FVector3f Normal = FVector3f::CrossProduct(DPosition2, DPosition1).GetSafeNormal(SquareComparisonThreshold);
49 Если (!Normal.IsNearlyZero(ComparisonThreshold))
51   Объявляет — FMatrix44f ParameterToLocal( DPosition1, DPosition2, Position0, FVector3f::ZeroVector );
58   Объявляет — FMatrix44f ParameterToTexture( FPlane4f(DUV1.X, DUV1.Y, 0, 0), FPlane4f(DUV2.X, DUV2.Y, 0, 0), FPlane4f(UV0.X, UV0.Y, 1, 0), FPlane4f(0, 0, 0, 1) );
66   Объявляет — const FMatrix44f TextureToLocal = ParameterToTexture.Inverse() * ParameterToLocal;
68   Объявляет — FVector3f Tangent = TextureToLocal.TransformVector(FVector3f(1, 0, 0)).GetSafeNormal();
69   Объявляет — FVector3f Binormal = TextureToLocal.TransformVector(FVector3f(0, 1, 0)).GetSafeNormal();
70   Вызывает FVector3f::CreateOrthonormalBasis(Tangent, Binormal, Normal)
72   Если (Tangent.IsNearlyZero() || Tangent.ContainsNaN() || Binormal.IsNearlyZero() || Binormal.ContainsNaN())
75     Записывает в Tangent значение FVector3f::ZeroVector
76     Записывает в Binormal значение FVector3f::ZeroVector
79   Если (Normal.IsNearlyZero() || Normal.ContainsNaN())
81     Записывает в Normal значение FVector3f::ZeroVector
84   Возвращает MakeTuple(Normal.GetSafeNormal(), Tangent.GetSafeNormal(), Binormal.GetSafeNormal())
86 Иначе
89   Возвращает MakeTuple(FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector)
```

<a id="sym-1576593"></a>

## GetTriangleTangentsAndNormalsWithNoUVs

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 95 · function

```
TTuple<FVector3f,FVector3f,FVector3f> GetTriangleTangentsAndNormalsWithNoUVs(float ComparisonThreshold,TArrayView<const FVector3f> VertexPositions)
```

AST · строки 95–134

```
98 Объявляет — const float SquareComparisonThreshold = FMath::Max(ComparisonThreshold * ComparisonThreshold, MIN_flt);
100 Объявляет — const FVector3f Position0 = VertexPositions[0];
102 Объявляет — const FVector3f DPosition1 = VertexPositions[1] - Position0;
103 Объявляет — const FVector3f DPosition2 = VertexPositions[2] - Position0;
108 Объявляет — FVector3f Normal = FVector3f::CrossProduct(DPosition2, DPosition1).GetSafeNormal(SquareComparisonThreshold);
109 Если (!Normal.Normalize(ComparisonThreshold))
111   Возвращает MakeTuple(FVector3f::ZeroVector, FVector3f::ZeroVector, FVector3f::ZeroVector)
114 Объявляет — FVector3f Tangent, Binormal;
115 Если (Normal.Z < 0.0f)
117   Объявляет — const float A = 1.0f / (1.0f - Normal.Z);
118   Объявляет — const float B = Normal.X * Normal.Y * A;
120   Записывает в Tangent значение FVector3f(1.0f - Normal.X * Normal.X * A, -B, Normal.X)
121   Записывает в Binormal значение FVector3f(B, Normal.Y * Normal.Y * A - 1.0f, -Normal.Y)
123 Иначе
125   Объявляет — const float A = 1.0f / (1.0f + Normal.Z);
126   Объявляет — const float B = -Normal.X * Normal.Y * A;
128   Записывает в Tangent значение FVector3f(1.0f - Normal.X * Normal.X * A, B, -Normal.X)
129   Записывает в Binormal значение FVector3f(B, 1.0f - Normal.Y * Normal.Y * A, -Normal.Y)
133 Возвращает MakeTuple(Normal, Tangent, Binormal)
```

<a id="sym-1576594"></a>

## FStaticMeshOperations::ComputeTriangleTangentsAndNormals

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 137 · function

```
void FStaticMeshOperations::ComputeTriangleTangentsAndNormals(FMeshDescription & MeshDescription,float ComparisonThreshold,const TCHAR * DebugName)
```

AST · строки 137–281

```
139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ComputeTriangleTangentsAndNormals_Selection)
141 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
142 Вызывает Attributes.RegisterTriangleNormalAndTangentAttributes()
145 Объявляет — const int32 NumTriangles = MeshDescription.Triangles().Num();
146 Если (MeshDescription.NeedsCompact())
148   Объявляет — FElementIDRemappings Remappings;
149   Вызывает MeshDescription.Compact(Remappings)
153 Объявляет — const int32 BatchSize = 8 * 1024;
154 Объявляет — const int32 BatchCount = (NumTriangles + BatchSize - 1) / BatchSize;
156 Вызывает ParallelFor( TEXT("ComputeTriangleTangentsAndNormals.PF"), BatchCount,1, [BatchSize, ComparisonThreshold, NumTriangles, &Attributes, DebugName](int32 BatchIndex) { TArrayView<const FVector3f> VertexPositions = Attributes.GetVertexPositions().GetRawArray(); TArrayView<const FVector2f> VertexUVs; TArrayView<const FVertexID> TriangleVertexIDs = Attributes.GetTriangleVertexIndices().GetRawArray(); TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = Attributes.GetTriangleVertexInstanceIndices().GetRawArray(); TArrayView<FVector3f> TriangleNormals = Attributes.GetTriangleNormals().GetRawArray(); TArrayView<FVector3f> TriangleTangents = Attributes.GetTriangleTangents().GetRawArray(); TArrayView<FVector3f> TriangleBinormals = Attributes.GetTriangleBinormals().GetRawArray(); if (Attributes.GetVertexInstanceUVs().IsValid() && Attributes.GetVertexInstanceUVs().GetNumChannels() > 0) { VertexUVs = Attributes.GetVertexInstanceUVs().GetRawArray(0); } int32 StartIndex = BatchIndex * BatchSize; int32 TriIndex = StartIndex * 3; int32 EndIndex = FMath::Min(StartIndex + BatchSize, NumTriangles); for (; StartIndex < EndIndex; ++StartIndex, TriIndex += 3) { if (!TriangleNormals[StartIndex].IsNearlyZero()) { // Bypass normal calculation if it's already done
					continue;
				}

				if (!TriangleVertexIDs.IsValidIndex(TriIndex + 2))
				{
					UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid TriangleVertexIDs length! TriIndex %d. Skipping",
						DebugName ? DebugName : TEXT("UnknownMesh"), TriIndex + 2);
					TriangleNormals[StartIndex] = FVector3f(1, 0, 0);
					TriangleTangents[StartIndex] = FVector3f(0, 1, 0);
					TriangleBinormals[StartIndex] = FVector3f(0, 0, 1);
					continue;
				}

				if (!VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex]) ||
					!VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex + 1]) ||
					!VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex + 2])
					)
				{
					UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid vertex ids! StartIndex %d. VertId0=%d, VertId1=%d, VertId2=%d. Skipping",
						DebugName ? DebugName : TEXT("UnknownMesh"), StartIndex, TriangleVertexIDs[TriIndex].GetValue(), TriangleVertexIDs[TriIndex + 1].GetValue(), TriangleVertexIDs[TriIndex + 2].GetValue());
					TriangleNormals[StartIndex] = FVector3f(1, 0, 0);
					TriangleTangents[StartIndex] = FVector3f(0, 1, 0);
					TriangleBinormals[StartIndex] = FVector3f(0, 0, 1);
					continue;
				}

				FVector3f TriangleVertexPositions[3] =
				{
					VertexPositions[TriangleVertexIDs[TriIndex]],
					VertexPositions[TriangleVertexIDs[TriIndex + 1]],
					VertexPositions[TriangleVertexIDs[TriIndex + 2]]
				};

				if (TriangleVertexPositions[0].ContainsNaN() ||
					TriangleVertexPositions[1].ContainsNaN() ||
					TriangleVertexPositions[2].ContainsNaN())
				{
					UE_CLOGF(DebugName != nullptr, LogStaticMeshOperations, Warning, "Static Mesh %ls has NaNs in it's vertex positions! Triangle index %d -- using identity for tangent basis.", DebugName, StartIndex);
					TriangleNormals[StartIndex] = FVector3f(1, 0, 0);
					TriangleTangents[StartIndex] = FVector3f(0, 1, 0);
					TriangleBinormals[StartIndex] = FVector3f(0, 0, 1);
					continue;
				}

				TTuple<FVector3f, FVector3f, FVector3f> Result;
				if (!VertexUVs.IsEmpty())
				{
					if (!TriangleVertexInstanceIDs.IsValidIndex(TriIndex + 2))
					{
						UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid TriangleVertexInstanceIDs length! TriIndex %d. Skipping",
							DebugName ? DebugName : TEXT("UnknownMesh"), TriIndex + 2);
						TriangleNormals[StartIndex] = FVector3f(1, 0, 0);
						TriangleTangents[StartIndex] = FVector3f(0, 1, 0);
						TriangleBinormals[StartIndex] = FVector3f(0, 0, 1);
						continue;
					}

					if (!VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex]) ||
						!VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex + 1]) ||
						!VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex + 2])
						)
					{
						UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid vertex instance ids! Triangle index %d. InstanceId0=%d, InstanceId1=%d, InstanceId2=%d. Skipping",
							DebugName ? DebugName : TEXT("UnknownMesh"), StartIndex, TriangleVertexInstanceIDs[TriIndex].GetValue(), TriangleVertexInstanceIDs[TriIndex + 1].GetValue(), TriangleVertexInstanceIDs[TriIndex + 2].GetValue());
						TriangleNormals[StartIndex] = FVector3f(1, 0, 0);
						TriangleTangents[StartIndex] = FVector3f(0, 1, 0);
						TriangleBinormals[StartIndex] = FVector3f(0, 0, 1);
						continue;
					}

					FVector2D TriangleUVs[3] =
					{
						FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex]]),
						FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex + 1]]),
						FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex + 2]])
					};

					if (TriangleUVs[0].ContainsNaN() ||
						TriangleUVs[1].ContainsNaN() ||
						TriangleUVs[2].ContainsNaN())
					{
						UE_CLOGF(DebugName != nullptr, LogStaticMeshOperations, Warning, "Static Mesh %ls has NaNs in it's vertex uvs! Triangle index %d -- using identity for tangent basis.", DebugName, StartIndex); TriangleNormals[StartIndex] = FVector3f(1, 0, 0); TriangleTangents[StartIndex] = FVector3f(0, 1, 0); TriangleBinormals[StartIndex] = FVector3f(0, 0, 1); continue; } Result = GetTriangleTangentsAndNormalsWithUV(ComparisonThreshold, TriangleVertexPositions, TriangleUVs); } else { Result = GetTriangleTangentsAndNormalsWithNoUVs(ComparisonThreshold, TriangleVertexPositions); } TriangleNormals[StartIndex] = Result.Get<0>(); TriangleTangents[StartIndex] = Result.Get<1>(); TriangleBinormals[StartIndex] = Result.Get<2>(); } } )
```

<a id="sym-1576595"></a>

## FStaticMeshOperations::ComputeTriangleTangentsAndNormals::__anon2fe41cf40102

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 158 · function

```
FStaticMeshOperations::ComputeTriangleTangentsAndNormals::__anon2fe41cf40102(int32 BatchIndex)
```

Лямбда AST · строки 158–279

```
157 Захват лямбды — [BatchSize, ComparisonThreshold, NumTriangles, &Attributes, DebugName]
159 Объявляет — TArrayView<const FVector3f> VertexPositions = Attributes.GetVertexPositions().GetRawArray();
160 Объявляет — TArrayView<const FVector2f> VertexUVs;
161 Объявляет — TArrayView<const FVertexID> TriangleVertexIDs = Attributes.GetTriangleVertexIndices().GetRawArray();
162 Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstanceIDs = Attributes.GetTriangleVertexInstanceIndices().GetRawArray();
164 Объявляет — TArrayView<FVector3f> TriangleNormals = Attributes.GetTriangleNormals().GetRawArray();
165 Объявляет — TArrayView<FVector3f> TriangleTangents = Attributes.GetTriangleTangents().GetRawArray();
166 Объявляет — TArrayView<FVector3f> TriangleBinormals = Attributes.GetTriangleBinormals().GetRawArray();
168 Если (Attributes.GetVertexInstanceUVs().IsValid() && Attributes.GetVertexInstanceUVs().GetNumChannels() > 0)
170   Записывает в VertexUVs значение Attributes.GetVertexInstanceUVs().GetRawArray(0)
173 Объявляет — int32 StartIndex = BatchIndex * BatchSize;
174 Объявляет — int32 TriIndex = StartIndex * 3;
175 Объявляет — int32 EndIndex = FMath::Min(StartIndex + BatchSize, NumTriangles);
176 Цикл — for (; StartIndex < EndIndex; ++StartIndex, TriIndex += 3)
178   Если (!TriangleNormals[StartIndex].IsNearlyZero())
181     Переходит к следующей итерации — continue;
184   Если (!TriangleVertexIDs.IsValidIndex(TriIndex + 2))
186     Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid TriangleVertexIDs length! TriIndex %d. Skipping", DebugName ? DebugName : TEXT("UnknownMesh"), TriIndex + 2)
188     Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
189     Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
190     Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
191     Переходит к следующей итерации — continue;
194   Если (!VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex]) || !VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex + 1]) || !VertexPositions.IsValidIndex(TriangleVertexIDs[TriIndex + 2]) )
199     Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid vertex ids! StartIndex %d. VertId0=%d, VertId1=%d, VertId2=%d. Skipping", DebugName ? DebugName : TEXT("UnknownMesh"), StartIndex, TriangleVertexIDs[TriIndex].GetValue(), TriangleVertexIDs[TriIndex + 1].GetValue(), TriangleVertexIDs[TriIndex + 2].GetValue())
201     Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
202     Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
203     Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
204     Переходит к следующей итерации — continue;
207   Объявляет — FVector3f TriangleVertexPositions[3] = { VertexPositions[TriangleVertexIDs[TriIndex]], VertexPositions[TriangleVertexIDs[TriIndex + 1]], VertexPositions[TriangleVertexIDs[TriIndex + 2]] };
214   Если (TriangleVertexPositions[0].ContainsNaN() || TriangleVertexPositions[1].ContainsNaN() || TriangleVertexPositions[2].ContainsNaN())
218     Вызывает UE_CLOGF(DebugName != nullptr, LogStaticMeshOperations, Warning, "Static Mesh %ls has NaNs in it's vertex positions! Triangle index %d -- using identity for tangent basis.", DebugName, StartIndex)
219     Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
220     Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
221     Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
222     Переходит к следующей итерации — continue;
225   Объявляет — TTuple<FVector3f, FVector3f, FVector3f> Result;
226   Если (!VertexUVs.IsEmpty())
228     Если (!TriangleVertexInstanceIDs.IsValidIndex(TriIndex + 2))
230       Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid TriangleVertexInstanceIDs length! TriIndex %d. Skipping", DebugName ? DebugName : TEXT("UnknownMesh"), TriIndex + 2)
232       Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
233       Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
234       Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
235       Переходит к следующей итерации — continue;
238     Если (!VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex]) || !VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex + 1]) || !VertexUVs.IsValidIndex(TriangleVertexInstanceIDs[TriIndex + 2]) )
243       Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "Static Mesh %ls has invalid vertex instance ids! Triangle index %d. InstanceId0=%d, InstanceId1=%d, InstanceId2=%d. Skipping", DebugName ? DebugName : TEXT("UnknownMesh"), StartIndex, TriangleVertexInstanceIDs[TriIndex].GetValue(), TriangleVertexInstanceIDs[TriIndex + 1].GetValue(), TriangleVertexInstanceIDs[TriIndex + 2].GetValue())
245       Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
246       Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
247       Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
248       Переходит к следующей итерации — continue;
251     Объявляет — FVector2D TriangleUVs[3] = { FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex]]), FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex + 1]]), FVector2D(VertexUVs[TriangleVertexInstanceIDs[TriIndex + 2]]) };
258     Если (TriangleUVs[0].ContainsNaN() || TriangleUVs[1].ContainsNaN() || TriangleUVs[2].ContainsNaN())
262       Вызывает UE_CLOGF(DebugName != nullptr, LogStaticMeshOperations, Warning, "Static Mesh %ls has NaNs in it's vertex uvs! Triangle index %d -- using identity for tangent basis.", DebugName, StartIndex)
263       Записывает в TriangleNormals[StartIndex] значение FVector3f(1, 0, 0)
264       Записывает в TriangleTangents[StartIndex] значение FVector3f(0, 1, 0)
265       Записывает в TriangleBinormals[StartIndex] значение FVector3f(0, 0, 1)
266       Переходит к следующей итерации — continue;
269     Записывает в Result значение GetTriangleTangentsAndNormalsWithUV(ComparisonThreshold, TriangleVertexPositions, TriangleUVs)
271   Иначе
273     Записывает в Result значение GetTriangleTangentsAndNormalsWithNoUVs(ComparisonThreshold, TriangleVertexPositions)
275   Записывает в TriangleNormals[StartIndex] значение Result.Get<0>()
276   Записывает в TriangleTangents[StartIndex] значение Result.Get<1>()
277   Записывает в TriangleBinormals[StartIndex] значение Result.Get<2>()
```

<a id="sym-1576596"></a>

## FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 284 · function

```
void FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals(FMeshDescription & MeshDescription,float Tolerance)
```

AST · строки 284–346

```
286 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
288 Объявляет — TVertexInstanceAttributesRef<const FVector3f> VertexNormals = Attributes.GetVertexInstanceNormals();
289 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
292 Объявляет — TArray<FVertexInstanceID> UniqueVertexInstanceIDs;
294 Перебор — for (const FEdgeID EdgeID : MeshDescription.Edges().GetElementIDs())
297   Объявляет — TArray<FPolygonID, TInlineAllocator<2>> ConnectedPolygonIDs = MeshDescription.GetEdgeConnectedPolygons<TInlineAllocator<2>>(EdgeID);
298   Если (ConnectedPolygonIDs.Num() == 0)
301     Переходит к следующей итерации — continue;
307   Объявляет — bool bEdgeIsHard = (ConnectedPolygonIDs.Num() == 1);
310   Цикл — for (int32 VertexIndex = 0; !bEdgeIsHard && VertexIndex < 2; ++VertexIndex)
312     Объявляет — const FVertexID VertexID = MeshDescription.GetEdgeVertex(EdgeID, VertexIndex);
314     Объявляет — const int32 ReservedElements = 4;
315     Вызывает UniqueVertexInstanceIDs.Reset(ReservedElements)
318     Перебор — for (const FVertexInstanceID& VertexInstanceID : MeshDescription.GetVertexVertexInstanceIDs(VertexID))
320       Перебор — for (const FPolygonID& PolygonID : MeshDescription.GetVertexInstanceConnectedPolygons<TInlineAllocator<8>>(VertexInstanceID))
322         Если (ConnectedPolygonIDs.Contains(PolygonID))
324           Вызывает UniqueVertexInstanceIDs.AddUnique(VertexInstanceID)
325           Выходит из ближайшего цикла или switch — break;
329     Вызывает check(UniqueVertexInstanceIDs.Num() > 0)
333     Объявляет — const FVector3f ReferenceNormal = VertexNormals[UniqueVertexInstanceIDs[0]];
334     Цикл — for (int32 Index = 1; Index < UniqueVertexInstanceIDs.Num(); ++Index)
336       Если (!VertexNormals[UniqueVertexInstanceIDs[Index]].Equals(ReferenceNormal, Tolerance))
338         Записывает в bEdgeIsHard значение true
339         Выходит из ближайшего цикла или switch — break;
344   Записывает в EdgeHardnesses[EdgeID] значение bEdgeIsHard
```

<a id="sym-1576597"></a>

## FVertexInfo::FVertexInfo

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 353 · function

```
FVertexInfo::FVertexInfo()
```

AST · строки 353–358

```
355 Записывает в TriangleID значение INDEX_NONE
356 Записывает в VertexInstanceID значение INDEX_NONE
357 Записывает в UVs значение FVector2f(0.0f, 0.0f)
```

<a id="sym-1576598"></a>

## MeshDescriptionOperationNamespace::FIndexAndZ::FIndexAndZ

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 377 · function

```
MeshDescriptionOperationNamespace::FIndexAndZ::FIndexAndZ()
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-1576599"></a>

## MeshDescriptionOperationNamespace::FIndexAndZ::FIndexAndZ

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 380 · function

```
MeshDescriptionOperationNamespace::FIndexAndZ::FIndexAndZ(int32 InIndex,const FVector3f & V)
```

AST · строки 380–385

```
382 Записывает в Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
383 Записывает в Index значение InIndex
384 Записывает в OriginalVector значение &V
```

<a id="sym-1576600"></a>

## MeshDescriptionOperationNamespace::FCompareIndexAndZ::operator ()

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 390 · function

```
bool MeshDescriptionOperationNamespace::FCompareIndexAndZ::operator ()(const FIndexAndZ & A,const FIndexAndZ & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 390–390

```
390 Возвращает A.Z < B.Z
```

<a id="sym-1576601"></a>

## FStaticMeshOperations::ConvertHardEdgesToSmoothGroup

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 394 · function

```
void FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(const FMeshDescription & SourceMeshDescription,TArray<uint32> & FaceSmoothingMasks)
```

AST · строки 394–526

```
396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ConvertHardEdgesToSmoothGroup)
398 Объявляет — TMap<FPolygonID, uint32> PolygonSmoothGroup;
399 Вызывает PolygonSmoothGroup.Reserve(SourceMeshDescription.Polygons().GetArraySize())
400 Объявляет — TArray<bool> ConsumedPolygons;
401 Вызывает ConsumedPolygons.AddZeroed(SourceMeshDescription.Polygons().GetArraySize())
403 Объявляет — TMap < FPolygonID, uint32> PolygonAvoidances;
405 Объявляет — TEdgeAttributesConstRef<bool> EdgeHardnesses = SourceMeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
406 Объявляет — int32 TriangleCount = 0;
407 Объявляет — TArray<FPolygonID> SoftEdgeNeigbors;
408 Объявляет — TArray<FEdgeID> PolygonEdges;
409 Объявляет — TArray<FPolygonID> EdgeConnectedPolygons;
410 Объявляет — TArray<FPolygonID> ConnectedPolygons;
411 Объявляет — TArray<FPolygonID> LastConnectedPolygons;
413 Перебор — for (const FPolygonID PolygonID : SourceMeshDescription.Polygons().GetElementIDs())
415   Обновляет TriangleCount операцией += с SourceMeshDescription.GetPolygonTriangles(PolygonID).Num()
416   Если (ConsumedPolygons[PolygonID.GetValue()])
418     Переходит к следующей итерации — continue;
421   Вызывает ConnectedPolygons.Reset()
422   Вызывает LastConnectedPolygons.Reset()
423   Вызывает ConnectedPolygons.Add(PolygonID)
424   Вызывает LastConnectedPolygons.Add(INDEX_NONE)
425   Цикл с условием — while (ConnectedPolygons.Num() > 0)
427     Вызывает check(LastConnectedPolygons.Num() == ConnectedPolygons.Num())
428     Объявляет — FPolygonID LastPolygonID = LastConnectedPolygons.Pop(EAllowShrinking::No);
429     Объявляет — FPolygonID CurrentPolygonID = ConnectedPolygons.Pop(EAllowShrinking::No);
430     Если (ConsumedPolygons[CurrentPolygonID.GetValue()])
432       Переходит к следующей итерации — continue;
434     Вызывает SoftEdgeNeigbors.Reset()
435     Объявляет — uint32& SmoothGroup = PolygonSmoothGroup.FindOrAdd(CurrentPolygonID);
436     Объявляет — uint32 AvoidSmoothGroup = 0;
437     Объявляет — uint32 NeighborSmoothGroup = 0;
438     Объявляет — const uint32 LastSmoothGroupValue = (LastPolygonID == INDEX_NONE) ? 0 : PolygonSmoothGroup[LastPolygonID];
439     Вызывает PolygonEdges.Reset()
440     Вызывает SourceMeshDescription.GetPolygonPerimeterEdges(CurrentPolygonID, PolygonEdges)
441     Перебор — for (const FEdgeID& EdgeID : PolygonEdges)
443       Объявляет — bool bIsHardEdge = EdgeHardnesses[EdgeID];
444       Вызывает EdgeConnectedPolygons.Reset()
445       Вызывает SourceMeshDescription.GetEdgeConnectedPolygons(EdgeID, EdgeConnectedPolygons)
446       Перебор — for (const FPolygonID& EdgePolygonID : EdgeConnectedPolygons)
448         Если (EdgePolygonID == CurrentPolygonID)
450           Переходит к следующей итерации — continue;
452         Объявляет — uint32 SmoothValue = 0;
453         Если (PolygonSmoothGroup.Contains(EdgePolygonID))
455           Записывает в SmoothValue значение PolygonSmoothGroup[EdgePolygonID]
458         Если (bIsHardEdge)
460           Обновляет AvoidSmoothGroup операцией |= с SmoothValue
462         Иначе
464           Обновляет NeighborSmoothGroup операцией |= с SmoothValue
466           Если (!ConsumedPolygons[EdgePolygonID.GetValue()])
468             Вызывает ConnectedPolygons.Add(EdgePolygonID)
469             Вызывает LastConnectedPolygons.Add(CurrentPolygonID)
471           Иначе
473             Вызывает SoftEdgeNeigbors.Add(EdgePolygonID)
479     Если (AvoidSmoothGroup != 0)
481       Записывает в PolygonAvoidances.FindOrAdd(CurrentPolygonID) значение AvoidSmoothGroup
483       Перебор — for (FPolygonID& NeighborID : SoftEdgeNeigbors)
485         Если (!PolygonAvoidances.Contains(NeighborID))
487           Переходит к следующей итерации — continue;
489         Обновляет AvoidSmoothGroup операцией |= с PolygonAvoidances[NeighborID]
491       Объявляет — uint32 NewSmoothGroup = 1;
492       Цикл с условием — while ((NewSmoothGroup & AvoidSmoothGroup) != 0 && NewSmoothGroup < MAX_uint32)
495         Записывает в NewSmoothGroup значение NewSmoothGroup << 1
497       Записывает в SmoothGroup значение NewSmoothGroup
499       Перебор — for (FPolygonID& NeighborID : SoftEdgeNeigbors)
501         Обновляет PolygonSmoothGroup[NeighborID] операцией |= с NewSmoothGroup
504     Иначе
504       Если (NeighborSmoothGroup != 0)
506         Обновляет SmoothGroup операцией |= с LastSmoothGroupValue | NeighborSmoothGroup
508       Иначе
510         Записывает в SmoothGroup значение 1
512     Записывает в ConsumedPolygons[CurrentPolygonID.GetValue()] значение true
516 Вызывает check(FaceSmoothingMasks.Num() == TriangleCount)
517 Объявляет — int32 TriangleIndex = 0;
518 Перебор — for (const FPolygonID PolygonID : SourceMeshDescription.Polygons().GetElementIDs())
520   Объявляет — const uint32 PolygonSmoothValue = PolygonSmoothGroup[PolygonID];
521   Цикл — for (int32 i = 0, Num = SourceMeshDescription.GetPolygonTriangles(PolygonID).Num(); i < Num; ++i)
523     Записывает в FaceSmoothingMasks[TriangleIndex++] значение PolygonSmoothValue
```

<a id="sym-1576602"></a>

## FStaticMeshOperations::ConvertSmoothGroupToHardEdges

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 528 · function

```
void FStaticMeshOperations::ConvertSmoothGroupToHardEdges(const TArray<uint32> & FaceSmoothingMasks,FMeshDescription & DestinationMeshDescription)
```

AST · строки 528–581

```
530 Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = DestinationMeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard);
532 Объявляет — TArray<bool> ConsumedPolygons;
533 Вызывает ConsumedPolygons.AddZeroed(DestinationMeshDescription.Polygons().Num())
534 Перебор — for (const FPolygonID PolygonID : DestinationMeshDescription.Polygons().GetElementIDs())
536   Если (ConsumedPolygons[PolygonID.GetValue()])
538     Переходит к следующей итерации — continue;
540   Объявляет — TArray<FPolygonID> ConnectedPolygons;
541   Вызывает ConnectedPolygons.Add(PolygonID)
542   Цикл с условием — while (ConnectedPolygons.Num() > 0)
544     Объявляет — FPolygonID CurrentPolygonID = ConnectedPolygons.Pop(EAllowShrinking::No);
545     Объявляет — int32 CurrentPolygonIDValue = CurrentPolygonID.GetValue();
546     Вызывает check(FaceSmoothingMasks.IsValidIndex(CurrentPolygonIDValue))
547     Объявляет — const uint32 ReferenceSmoothGroup = FaceSmoothingMasks[CurrentPolygonIDValue];
548     Объявляет — TArray<FEdgeID> PolygonEdges;
549     Вызывает DestinationMeshDescription.GetPolygonPerimeterEdges(CurrentPolygonID, PolygonEdges)
550     Перебор — for (const FEdgeID& EdgeID : PolygonEdges)
552       Объявляет — const bool bIsHardEdge = EdgeHardnesses[EdgeID];
553       Если (bIsHardEdge)
555         Переходит к следующей итерации — continue;
557       Объявляет — const TArray<FPolygonID>& EdgeConnectedPolygons = DestinationMeshDescription.GetEdgeConnectedPolygons(EdgeID);
558       Перебор — for (const FPolygonID& EdgePolygonID : EdgeConnectedPolygons)
560         Объявляет — int32 EdgePolygonIDValue = EdgePolygonID.GetValue();
561         Если (EdgePolygonID == CurrentPolygonID || ConsumedPolygons[EdgePolygonIDValue])
563           Переходит к следующей итерации — continue;
565         Вызывает check(FaceSmoothingMasks.IsValidIndex(EdgePolygonIDValue))
566         Объявляет — const uint32 TestSmoothGroup = FaceSmoothingMasks[EdgePolygonIDValue];
567         Если ((TestSmoothGroup & ReferenceSmoothGroup) == 0)
569           Записывает в EdgeHardnesses[EdgeID] значение true
570           Выходит из ближайшего цикла или switch — break;
572         Иначе
574           Вызывает ConnectedPolygons.Add(EdgePolygonID)
578     Записывает в ConsumedPolygons[CurrentPolygonID.GetValue()] значение true
```

<a id="sym-1576603"></a>

## FStaticMeshOperations::ConvertToRawMesh

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 583 · function

```
void FStaticMeshOperations::ConvertToRawMesh(const FMeshDescription & SourceMeshDescription,FRawMesh & DestinationRawMesh,const TMap<FName,int32> & MaterialMap)
```

AST · строки 583–672

```
585 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ConvertToRawMesh)
587 Вызывает DestinationRawMesh.Empty()
590 Объявляет — FStaticMeshConstAttributes Attributes(SourceMeshDescription);
591 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
592 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
593 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
594 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
595 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
596 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
597 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupMaterialSlotName = Attributes.GetPolygonGroupMaterialSlotNames();
599 Вызывает DestinationRawMesh.VertexPositions.AddZeroed(SourceMeshDescription.Vertices().Num())
600 Объявляет — TArray<int32> RemapVerts;
601 Вызывает RemapVerts.AddZeroed(SourceMeshDescription.Vertices().GetArraySize())
602 Объявляет — int32 VertexIndex = 0;
603 Перебор — for (const FVertexID VertexID : SourceMeshDescription.Vertices().GetElementIDs())
605   Записывает в DestinationRawMesh.VertexPositions[VertexIndex] значение VertexPositions[VertexID]
606   Записывает в RemapVerts[VertexID.GetValue()] значение VertexIndex
607   Операция — ++VertexIndex
610 Объявляет — int32 TriangleNumber = SourceMeshDescription.Triangles().Num();
611 Вызывает DestinationRawMesh.FaceMaterialIndices.AddZeroed(TriangleNumber)
612 Вызывает DestinationRawMesh.FaceSmoothingMasks.AddZeroed(TriangleNumber)
614 Объявляет — bool bHasVertexColor = HasVertexColor(SourceMeshDescription);
616 Объявляет — int32 WedgeIndexNumber = TriangleNumber * 3;
617 Если (bHasVertexColor)
619   Вызывает DestinationRawMesh.WedgeColors.AddZeroed(WedgeIndexNumber)
621 Вызывает DestinationRawMesh.WedgeIndices.AddZeroed(WedgeIndexNumber)
622 Вызывает DestinationRawMesh.WedgeTangentX.AddZeroed(WedgeIndexNumber)
623 Вызывает DestinationRawMesh.WedgeTangentY.AddZeroed(WedgeIndexNumber)
624 Вызывает DestinationRawMesh.WedgeTangentZ.AddZeroed(WedgeIndexNumber)
625 Объявляет — int32 ExistingUVCount = VertexInstanceUVs.GetNumChannels();
626 Цикл — for (int32 UVIndex = 0; UVIndex < ExistingUVCount; ++UVIndex)
628   Вызывает DestinationRawMesh.WedgeTexCoords[UVIndex].AddZeroed(WedgeIndexNumber)
631 Объявляет — int32 TriangleIndex = 0;
632 Объявляет — int32 WedgeIndex = 0;
633 Перебор — for (const FPolygonID PolygonID : SourceMeshDescription.Polygons().GetElementIDs())
635   Объявляет — const FPolygonGroupID& PolygonGroupID = SourceMeshDescription.GetPolygonPolygonGroup(PolygonID);
636   Объявляет — int32 PolygonIDValue = PolygonID.GetValue();
637   Объявляет — TArrayView<const FTriangleID> TriangleIDs = SourceMeshDescription.GetPolygonTriangles(PolygonID);
638   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
640     Если (MaterialMap.Num() > 0 && MaterialMap.Contains(PolygonGroupMaterialSlotName[PolygonGroupID]))
642       Записывает в DestinationRawMesh.FaceMaterialIndices[TriangleIndex] значение MaterialMap[PolygonGroupMaterialSlotName[PolygonGroupID]]
644     Иначе
646       Записывает в DestinationRawMesh.FaceMaterialIndices[TriangleIndex] значение PolygonGroupID.GetValue()
648     Записывает в DestinationRawMesh.FaceSmoothingMasks[TriangleIndex] значение 0
649     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
651       Объявляет — const FVertexInstanceID VertexInstanceID = SourceMeshDescription.GetTriangleVertexInstance(TriangleID, Corner);
653       Если (bHasVertexColor)
655         Записывает в DestinationRawMesh.WedgeColors[WedgeIndex] значение FLinearColor(VertexInstanceColors[VertexInstanceID]).ToFColor(true)
657       Записывает в DestinationRawMesh.WedgeIndices[WedgeIndex] значение RemapVerts[SourceMeshDescription.GetVertexInstanceVertex(VertexInstanceID).GetValue()]
658       Записывает в DestinationRawMesh.WedgeTangentX[WedgeIndex] значение VertexInstanceTangents[VertexInstanceID]
659       Записывает в DestinationRawMesh.WedgeTangentY[WedgeIndex] значение FVector3f::CrossProduct(VertexInstanceNormals[VertexInstanceID], VertexInstanceTangents[VertexInstanceID]).GetSafeNormal() * VertexInstanceBinormalSigns[VertexInstanceID]
660       Записывает в DestinationRawMesh.WedgeTangentZ[WedgeIndex] значение VertexInstanceNormals[VertexInstanceID]
661       Цикл — for (int32 UVIndex = 0; UVIndex < ExistingUVCount; ++UVIndex)
663         Записывает в DestinationRawMesh.WedgeTexCoords[UVIndex][WedgeIndex] значение VertexInstanceUVs.Get(VertexInstanceID, UVIndex)
665       Операция — ++WedgeIndex
667     Операция — ++TriangleIndex
671 Вызывает ConvertHardEdgesToSmoothGroup(SourceMeshDescription, DestinationRawMesh.FaceSmoothingMasks)
```

<a id="sym-1576604"></a>

## FillMeshDescriptionVertexPositionNoDuplicate

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 676 · function

```
void FillMeshDescriptionVertexPositionNoDuplicate(const TArray<FVector3f> & RawMeshVertexPositions,FMeshDescription & DestinationMeshDescription,TArray<FVertexID> & RemapVertexPosition)
```

AST · строки 676–748

```
678 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = DestinationMeshDescription.GetVertexPositions();
680 Объявляет — const int32 NumVertex = RawMeshVertexPositions.Num();
682 Объявляет — TMap<int32, int32> TempRemapVertexPosition;
683 Вызывает TempRemapVertexPosition.Reserve(NumVertex)
686 Объявляет — TArray<MeshDescriptionOperationNamespace::FIndexAndZ> VertIndexAndZ;
687 Вызывает VertIndexAndZ.Reserve(NumVertex)
689 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertex; ++VertexIndex)
691   Вызывает VertIndexAndZ.Emplace(VertexIndex, RawMeshVertexPositions[VertexIndex])
695 Вызывает VertIndexAndZ.Sort(MeshDescriptionOperationNamespace::FCompareIndexAndZ())
697 Объявляет — int32 VertexCount = 0;
699 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
701   Объявляет — int32 Index_i = VertIndexAndZ[i].Index;
702   Если (TempRemapVertexPosition.Contains(Index_i))
704     Переходит к следующей итерации — continue;
706   Записывает в TempRemapVertexPosition.FindOrAdd(Index_i) значение VertexCount
708   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
710     Если (FMath::Abs(VertIndexAndZ[j].Z - VertIndexAndZ[i].Z) > SMALL_NUMBER)
711       Выходит из ближайшего цикла или switch — break;
713     Объявляет — const FVector3f& PositionA = *(VertIndexAndZ[i].OriginalVector);
714     Объявляет — const FVector3f& PositionB = *(VertIndexAndZ[j].OriginalVector);
716     Если (PositionA.Equals(PositionB, SMALL_NUMBER))
718       Записывает в TempRemapVertexPosition.FindOrAdd(VertIndexAndZ[j].Index) значение VertexCount
721   Операция — VertexCount++
727 Вызывает RemapVertexPosition.AddUninitialized(NumVertex)
728 Вызывает DestinationMeshDescription.ReserveNewVertices(VertexCount)
729 Объявляет — TArray<FVertexID> UniqueVertexDone;
730 Вызывает UniqueVertexDone.AddUninitialized(VertexCount)
731 Цикл — for (int32 VertexIndex = 0; VertexIndex < VertexCount; ++VertexIndex)
733   Записывает в UniqueVertexDone[VertexIndex] значение INDEX_NONE
735 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertex; ++VertexIndex)
737   Объявляет — int32 RealIndex = TempRemapVertexPosition[VertexIndex];
738   Если (UniqueVertexDone[RealIndex] != INDEX_NONE)
740     Записывает в RemapVertexPosition[VertexIndex] значение UniqueVertexDone[RealIndex]
741     Переходит к следующей итерации — continue;
743   Объявляет — FVertexID VertexID = DestinationMeshDescription.CreateVertex();
744   Записывает в UniqueVertexDone[RealIndex] значение VertexID
745   Записывает в VertexPositions[VertexID] значение RawMeshVertexPositions[VertexIndex]
746   Записывает в RemapVertexPosition[VertexIndex] значение VertexID
```

<a id="sym-1576605"></a>

## IsTriangleDegenerated

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 751 · function

```
bool IsTriangleDegenerated(const FRawMesh & SourceRawMesh,const TArray<FVertexID> & RemapVertexPosition,const int32 VerticeIndexBase)
```

AST · строки 751–760

```
753 Объявляет — FVertexID VertexIDs[3];
754 Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
756   Объявляет — int32 VerticeIndex = VerticeIndexBase + Corner;
757   Записывает в VertexIDs[Corner] значение RemapVertexPosition[SourceRawMesh.WedgeIndices[VerticeIndex]]
759 Возвращает (VertexIDs[0] == VertexIDs[1] || VertexIDs[0] == VertexIDs[2] || VertexIDs[1] == VertexIDs[2])
```

<a id="sym-1576606"></a>

## FStaticMeshOperations::ConvertFromRawMesh

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 762 · function

```
void FStaticMeshOperations::ConvertFromRawMesh(const FRawMesh & SourceRawMesh,FMeshDescription & DestinationMeshDescription,const TMap<int32,FName> & MaterialMap,bool bSkipNormalsAndTangents,const TCHAR * DebugName)
```

AST · строки 762–926

```
764 Вызывает DestinationMeshDescription.Empty()
766 Вызывает DestinationMeshDescription.ReserveNewVertexInstances(SourceRawMesh.WedgeIndices.Num())
767 Вызывает DestinationMeshDescription.ReserveNewPolygons(SourceRawMesh.WedgeIndices.Num() / 3)
769 Вызывает DestinationMeshDescription.ReserveNewEdges(SourceRawMesh.WedgeIndices.Num() * 2.5f / 3)
772 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = DestinationMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
773 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = DestinationMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
774 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = DestinationMeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign);
775 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = DestinationMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color);
776 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = DestinationMeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
778 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = DestinationMeshDescription.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
780 Объявляет — int32 NumTexCoords = 0;
781 Объявляет — int32 MaxTexCoords = MAX_MESH_TEXTURE_COORDS;
782 Объявляет — TArray<int32> TextureCoordinnateRemapIndex;
783 Вызывает TextureCoordinnateRemapIndex.AddZeroed(MaxTexCoords)
784 Цикл — for (int32 TextureCoordinnateIndex = 0; TextureCoordinnateIndex < MaxTexCoords; ++TextureCoordinnateIndex)
786   Записывает в TextureCoordinnateRemapIndex[TextureCoordinnateIndex] значение INDEX_NONE
787   Если (SourceRawMesh.WedgeTexCoords[TextureCoordinnateIndex].Num() == SourceRawMesh.WedgeIndices.Num())
789     Записывает в TextureCoordinnateRemapIndex[TextureCoordinnateIndex] значение NumTexCoords
790     Операция — NumTexCoords++
793 Вызывает VertexInstanceUVs.SetNumChannels(NumTexCoords)
796 Объявляет — TArray<FVertexID> RemapVertexPosition;
797 Вызывает FillMeshDescriptionVertexPositionNoDuplicate(SourceRawMesh.VertexPositions, DestinationMeshDescription, RemapVertexPosition)
799 Объявляет — bool bHasColors = SourceRawMesh.WedgeColors.Num() > 0;
800 Объявляет — bool bHasTangents = SourceRawMesh.WedgeTangentX.Num() > 0 && SourceRawMesh.WedgeTangentY.Num() > 0;
801 Объявляет — bool bHasNormals = SourceRawMesh.WedgeTangentZ.Num() > 0;
803 Объявляет — TArray<FPolygonGroupID> PolygonGroups;
804 Объявляет — TMap<int32, FPolygonGroupID> MaterialIndexToPolygonGroup;
807 Объявляет — int32 ActualPolygonSection = 0;
808 Перебор — for (int32 MaterialIndex : SourceRawMesh.FaceMaterialIndices)
810   Если (!MaterialIndexToPolygonGroup.Contains(MaterialIndex))
812     Объявляет — FPolygonGroupID PolygonGroupID(ActualPolygonSection);
813     Вызывает DestinationMeshDescription.CreatePolygonGroupWithID(PolygonGroupID)
814     Операция — ActualPolygonSection++
815     Если (MaterialMap.Contains(MaterialIndex))
817       Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение MaterialMap[MaterialIndex]
819     Иначе
821       Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение FName(*FString::Printf(TEXT("MaterialSlot_%d"), MaterialIndex))
823     Вызывает PolygonGroups.Add(PolygonGroupID)
824     Вызывает MaterialIndexToPolygonGroup.Add(MaterialIndex, PolygonGroupID)
829 Объявляет — int32 TriangleCount = SourceRawMesh.WedgeIndices.Num() / 3;
832 Вызывает DestinationMeshDescription.ReserveNewVertexInstances(SourceRawMesh.WedgeIndices.Num())
833 Вызывает DestinationMeshDescription.ReserveNewTriangles(TriangleCount)
834 Вызывает DestinationMeshDescription.ReserveNewPolygons(TriangleCount)
835 Вызывает DestinationMeshDescription.ReserveNewEdges(TriangleCount * 2)
837 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
839   Объявляет — int32 VerticeIndexBase = TriangleIndex * 3;
841   Если (IsTriangleDegenerated(SourceRawMesh, RemapVertexPosition, VerticeIndexBase))
843     Переходит к следующей итерации — continue;
847   Объявляет — FPolygonGroupID PolygonGroupID = INDEX_NONE;
848   Объявляет — FName PolygonGroupImportedMaterialSlotName = NAME_None;
849   Объявляет — int32 MaterialIndex = SourceRawMesh.FaceMaterialIndices[TriangleIndex];
850   Если (MaterialIndexToPolygonGroup.Contains(MaterialIndex))
852     Записывает в PolygonGroupID значение MaterialIndexToPolygonGroup[MaterialIndex]
854   Иначе
854     Если (MaterialMap.Num() > 0 && MaterialMap.Contains(MaterialIndex))
856       Записывает в PolygonGroupImportedMaterialSlotName значение MaterialMap[MaterialIndex]
857       Перебор — for (const FPolygonGroupID SearchPolygonGroupID : DestinationMeshDescription.PolygonGroups().GetElementIDs())
859         Если (PolygonGroupImportedMaterialSlotNames[SearchPolygonGroupID] == PolygonGroupImportedMaterialSlotName)
861           Записывает в PolygonGroupID значение SearchPolygonGroupID
862           Выходит из ближайшего цикла или switch — break;
867   Если (PolygonGroupID == INDEX_NONE)
869     Записывает в PolygonGroupID значение DestinationMeshDescription.CreatePolygonGroup()
870     Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение (PolygonGroupImportedMaterialSlotName == NAME_None) ? FName(*FString::Printf(TEXT("MaterialSlot_%d"), MaterialIndex)) : PolygonGroupImportedMaterialSlotName
871     Вызывает PolygonGroups.Add(PolygonGroupID)
872     Вызывает MaterialIndexToPolygonGroup.Add(MaterialIndex, PolygonGroupID)
874   Объявляет — FVertexInstanceID TriangleVertexInstanceIDs[3];
875   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
877     Объявляет — int32 VerticeIndex = VerticeIndexBase + Corner;
878     Объявляет — FVertexID VertexID = RemapVertexPosition[SourceRawMesh.WedgeIndices[VerticeIndex]];
879     Объявляет — FVertexInstanceID VertexInstanceID = DestinationMeshDescription.CreateVertexInstance(VertexID);
880     Записывает в TriangleVertexInstanceIDs[Corner] значение VertexInstanceID
881     Записывает в VertexInstanceColors[VertexInstanceID] значение bHasColors ? FVector4f(FLinearColor::FromSRGBColor(SourceRawMesh.WedgeColors[VerticeIndex])) : FVector4f(FLinearColor::White)
882     Записывает в VertexInstanceNormals[VertexInstanceID] значение bHasNormals ? SourceRawMesh.WedgeTangentZ[VerticeIndex] : FVector3f(ForceInitToZero)
884     Если (bHasTangents)
886       Записывает в VertexInstanceTangents[VertexInstanceID] значение SourceRawMesh.WedgeTangentX[VerticeIndex]
887       Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение FMatrix44f(SourceRawMesh.WedgeTangentX[VerticeIndex].GetSafeNormal(), SourceRawMesh.WedgeTangentY[VerticeIndex].GetSafeNormal(), SourceRawMesh.WedgeTangentZ[VerticeIndex].GetSafeNormal(), FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f
892     Иначе
894       Записывает в VertexInstanceTangents[VertexInstanceID] значение FVector3f(ForceInitToZero)
895       Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение 0.0f
898     Цикл — for (int32 TextureCoordinnateIndex = 0; TextureCoordinnateIndex < NumTexCoords; ++TextureCoordinnateIndex)
900       Объявляет — int32 TextureCoordIndex = TextureCoordinnateRemapIndex[TextureCoordinnateIndex];
901       Если (TextureCoordIndex == INDEX_NONE)
903         Переходит к следующей итерации — continue;
905       Вызывает VertexInstanceUVs.Set(VertexInstanceID, TextureCoordIndex, SourceRawMesh.WedgeTexCoords[TextureCoordinnateIndex][VerticeIndex])
909   Вызывает DestinationMeshDescription.CreateTriangle(PolygonGroupID, TriangleVertexInstanceIDs)
912 Вызывает ConvertSmoothGroupToHardEdges(SourceRawMesh.FaceSmoothingMasks, DestinationMeshDescription)
915 Если (!bSkipNormalsAndTangents && (!bHasNormals || !bHasTangents))
918   Вызывает ComputeTriangleTangentsAndNormals(DestinationMeshDescription, 0.0f, DebugName)
921   Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::Tangents | EComputeNTBsFlags::UseMikkTSpace | EComputeNTBsFlags::BlendOverlappingNormals;
922   Вызывает ComputeTangentsAndNormals(DestinationMeshDescription, ComputeNTBsOptions)
925 Вызывает DestinationMeshDescription.BuildIndexers()
```

<a id="sym-1576607"></a>

## FStaticMeshOperations::AppendMeshDescriptions

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 928 · function

```
void FStaticMeshOperations::AppendMeshDescriptions(const TArray<const FMeshDescription * > & SourceMeshes,FMeshDescription & TargetMesh,const FAppendSettings & AppendSettings)
```

AST · строки 928–1220

```
930 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::AppendMeshDescriptions)
932 Объявляет — FStaticMeshAttributes TargetAttributes(TargetMesh);
933 Объявляет — TVertexAttributesRef<FVector3f> TargetVertexPositions = TargetAttributes.GetVertexPositions();
934 Объявляет — TEdgeAttributesRef<bool> TargetEdgeHardnesses = TargetAttributes.GetEdgeHardnesses();
935 Объявляет — TPolygonGroupAttributesRef<FName> TargetImportedMaterialSlotNames = TargetAttributes.GetPolygonGroupMaterialSlotNames();
936 Объявляет — TVertexInstanceAttributesRef<FVector3f> TargetVertexInstanceNormals = TargetAttributes.GetVertexInstanceNormals();
937 Объявляет — TVertexInstanceAttributesRef<FVector3f> TargetVertexInstanceTangents = TargetAttributes.GetVertexInstanceTangents();
938 Объявляет — TVertexInstanceAttributesRef<float> TargetVertexInstanceBinormalSigns = TargetAttributes.GetVertexInstanceBinormalSigns();
939 Объявляет — TVertexInstanceAttributesRef<FVector4f> TargetVertexInstanceColors = TargetAttributes.GetVertexInstanceColors();
940 Объявляет — TVertexInstanceAttributesRef<FVector2f> TargetVertexInstanceUVs = TargetAttributes.GetVertexInstanceUVs();
942 Объявляет — TPolygonAttributesRef<FName> TargetPolygonObjectNames;
943 Если (AppendSettings.bMergeObjectName)
947   Если (!TargetAttributes.GetPolygonObjectNames().IsValid())
949     Перебор — for (const FMeshDescription* SourceMesh: SourceMeshes)
951       Объявляет — FStaticMeshConstAttributes SourceAttributes(*SourceMesh);
952       Если (SourceAttributes.GetPolygonObjectNames().IsValid())
954         Вызывает TargetAttributes.RegisterPolygonObjectNameAttribute()
955         Выходит из ближайшего цикла или switch — break;
959   Записывает в TargetPolygonObjectNames значение TargetAttributes.GetPolygonObjectNames()
962 Вызывает TargetMesh.SuspendVertexInstanceIndexing()
963 Вызывает TargetMesh.SuspendEdgeIndexing()
964 Вызывает TargetMesh.SuspendPolygonIndexing()
965 Вызывает TargetMesh.SuspendPolygonGroupIndexing()
966 Вызывает TargetMesh.SuspendUVIndexing()
968 Объявляет — int32 NumVertices = 0;
969 Объявляет — int32 NumVertexInstances = 0;
970 Объявляет — int32 NumEdges = 0;
971 Объявляет — int32 NumTriangles = 0;
973 Объявляет — int32 MaxNumVertexInstanceUVChannels = TargetVertexInstanceUVs.GetNumChannels();
974 Объявляет — int32 MaxNumUVChannels = TargetMesh.GetNumUVElementChannels();
975 Объявляет — int32 MaxNumPolygonGroups = 0;
976 Объявляет — int32 MaxNumMeshVertices = 0;
977 Объявляет — int32 MaxNumEdges = 0;
978 Объявляет — int32 MaxNumVertexInstances = 0;
980 Перебор — for (const FMeshDescription* SourceMeshPtr : SourceMeshes)
982   Объявляет — const FMeshDescription& SourceMesh = *SourceMeshPtr;
984   Обновляет NumVertices операцией += с SourceMesh.Vertices().Num()
985   Обновляет NumVertexInstances операцией += с SourceMesh.VertexInstances().Num()
986   Обновляет NumEdges операцией += с SourceMesh.Edges().Num()
987   Обновляет NumTriangles операцией += с SourceMesh.Triangles().Num()
989   Объявляет — FStaticMeshConstAttributes SourceAttributes(SourceMesh);
990   Объявляет — TVertexInstanceAttributesConstRef<FVector2f> SourceVertexInstanceUVs = SourceAttributes.GetVertexInstanceUVs();
991   Цикл — for (int32 ChannelIdx = MaxNumVertexInstanceUVChannels; ChannelIdx < SourceVertexInstanceUVs.GetNumChannels(); ++ChannelIdx)
993     Если (AppendSettings.bMergeUVChannels[ChannelIdx])
995       Записывает в MaxNumVertexInstanceUVChannels значение ChannelIdx + 1
998   Цикл — for (int32 ChannelIdx = MaxNumUVChannels; ChannelIdx < SourceMesh.GetNumUVElementChannels(); ++ChannelIdx)
1000     Если (AppendSettings.bMergeUVChannels[ChannelIdx])
1002       Записывает в MaxNumUVChannels значение ChannelIdx + 1
1006   Записывает в MaxNumPolygonGroups значение FMath::Max(MaxNumPolygonGroups, SourceMesh.PolygonGroups().Num())
1007   Записывает в MaxNumMeshVertices значение FMath::Max(MaxNumMeshVertices, SourceMesh.Vertices().Num())
1008   Записывает в MaxNumEdges значение FMath::Max(MaxNumEdges, SourceMesh.Edges().Num())
1009   Записывает в MaxNumVertexInstances значение FMath::Max(MaxNumVertexInstances, SourceMesh.VertexInstances().Num())
1013 Вызывает TargetMesh.ReserveNewVertices(NumVertices)
1014 Вызывает TargetMesh.ReserveNewVertexInstances(NumVertexInstances)
1015 Вызывает TargetMesh.ReserveNewEdges(NumEdges)
1016 Вызывает TargetMesh.ReserveNewTriangles(NumTriangles)
1018 Если (MaxNumVertexInstanceUVChannels > TargetVertexInstanceUVs.GetNumChannels())
1020   Вызывает TargetVertexInstanceUVs.SetNumChannels(MaxNumVertexInstanceUVChannels)
1022 Если (MaxNumUVChannels > TargetMesh.GetNumUVElementChannels())
1024   Вызывает TargetMesh.SetNumUVChannels(MaxNumUVChannels)
1027 Объявляет — PolygonGroupMap RemapPolygonGroup;
1029 Объявляет — TMap<FVertexID, FVertexID> SourceToTargetVertexID;
1030 Вызывает SourceToTargetVertexID.Reserve(MaxNumMeshVertices)
1031 Объявляет — TMap<FVertexInstanceID, FVertexInstanceID> SourceToTargetVertexInstanceID;
1032 Вызывает SourceToTargetVertexInstanceID.Reserve(MaxNumVertexInstances)
1034 Перебор — for (const FMeshDescription* SourceMeshPtr : SourceMeshes)
1036   Объявляет — const FMeshDescription& SourceMesh = *SourceMeshPtr;
1038   Вызывает RemapPolygonGroup.Empty(MaxNumPolygonGroups)
1040   Объявляет — FStaticMeshConstAttributes SourceAttributes(SourceMesh);
1041   Объявляет — TVertexAttributesConstRef<FVector3f> SourceVertexPositions = SourceAttributes.GetVertexPositions();
1042   Объявляет — TEdgeAttributesConstRef<bool> SourceEdgeHardnesses = SourceAttributes.GetEdgeHardnesses();
1043   Объявляет — TPolygonGroupAttributesConstRef<FName> SourceImportedMaterialSlotNames = SourceAttributes.GetPolygonGroupMaterialSlotNames();
1044   Объявляет — TVertexInstanceAttributesConstRef<FVector3f> SourceVertexInstanceNormals = SourceAttributes.GetVertexInstanceNormals();
1045   Объявляет — TVertexInstanceAttributesConstRef<FVector3f> SourceVertexInstanceTangents = SourceAttributes.GetVertexInstanceTangents();
1046   Объявляет — TVertexInstanceAttributesConstRef<float> SourceVertexInstanceBinormalSigns = SourceAttributes.GetVertexInstanceBinormalSigns();
1047   Объявляет — TVertexInstanceAttributesConstRef<FVector4f> SourceVertexInstanceColors = SourceAttributes.GetVertexInstanceColors();
1048   Объявляет — TVertexInstanceAttributesConstRef<FVector2f> SourceVertexInstanceUVs = SourceAttributes.GetVertexInstanceUVs();
1050   Объявляет — TPolygonAttributesConstRef<FName> SourcePolygonObjectNames;
1051   Если (TargetPolygonObjectNames.IsValid())
1053     Записывает в SourcePolygonObjectNames значение SourceAttributes.GetPolygonObjectNames()
1057   Объявляет — const int32 NumUVChannel = FMath::Min(TargetMesh.GetNumUVElementChannels(), SourceMesh.GetNumUVElementChannels());
1058   Цикл — for (int32 UVLayerIndex = 0; UVLayerIndex < NumUVChannel; UVLayerIndex++)
1060     Объявляет — TUVAttributesConstRef<FVector2f> SourceUVCoordinates = SourceMesh.UVAttributes(UVLayerIndex).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
1061     Объявляет — TUVAttributesRef<FVector2f> TargetUVCoordinates = TargetMesh.UVAttributes(UVLayerIndex).GetAttributesRef<FVector2f>(MeshAttribute::UV::UVCoordinate);
1062     Объявляет — int32 UVCount = SourceUVCoordinates.GetNumElements();
1063     Вызывает TargetMesh.ReserveNewUVs(UVCount, UVLayerIndex)
1064     Перебор — for (FUVID SourceUVID : SourceMesh.UVs(UVLayerIndex).GetElementIDs())
1066       Объявляет — FUVID TargetUVID = TargetMesh.CreateUV(UVLayerIndex);
1067       Записывает в TargetUVCoordinates[TargetUVID] значение SourceUVCoordinates[SourceUVID]
1072   Если (AppendSettings.PolygonGroupsDelegate.IsBound())
1074     Вызывает AppendSettings.PolygonGroupsDelegate.Execute(SourceMesh, TargetMesh, RemapPolygonGroup)
1076   Иначе
1078     Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
1080       Объявляет — FPolygonGroupID TargetMatchingID = INDEX_NONE;
1081       Перебор — for (FPolygonGroupID TargetPolygonGroupID : TargetMesh.PolygonGroups().GetElementIDs())
1083         Если (SourceImportedMaterialSlotNames[SourcePolygonGroupID] == TargetImportedMaterialSlotNames[TargetPolygonGroupID])
1085           Записывает в TargetMatchingID значение TargetPolygonGroupID
1086           Выходит из ближайшего цикла или switch — break;
1089       Если (TargetMatchingID == INDEX_NONE)
1091         Записывает в TargetMatchingID значение TargetMesh.CreatePolygonGroup()
1092         Записывает в TargetImportedMaterialSlotNames[TargetMatchingID] значение SourceImportedMaterialSlotNames[SourcePolygonGroupID]
1094       Вызывает RemapPolygonGroup.Add(SourcePolygonGroupID, TargetMatchingID)
1098   Объявляет — FPolygonGroupID SinglePolygonGroup = TargetMesh.PolygonGroups().Num() == 1 ? TargetMesh.PolygonGroups().GetFirstValidID() : INDEX_NONE;
1101   Перебор — for (FVertexID SourceVertexID : SourceMesh.Vertices().GetElementIDs())
1103     Объявляет — FVertexID TargetVertexID = TargetMesh.CreateVertex();
1104     Записывает в TargetVertexPositions[TargetVertexID] значение (SourceVertexPositions[SourceVertexID] - FVector3f(AppendSettings.MergedAssetPivot))
1106     Вызывает SourceToTargetVertexID.Add(SourceVertexID, TargetVertexID)
1110   Если (AppendSettings.MeshTransform)
1112     Объявляет — const FTransform& Transform = AppendSettings.MeshTransform.GetValue();
1113     Перебор — for (const TPair<FVertexID, FVertexID>& VertexIDPair : SourceToTargetVertexID)
1115       Объявляет — FVector3f& Position = TargetVertexPositions[VertexIDPair.Value];
1116       Записывает в Position значение FVector3f(Transform.TransformPosition(FVector(Position)))
1121   Перебор — for (const FEdgeID SourceEdgeID : SourceMesh.Edges().GetElementIDs())
1123     Объявляет — const FVertexID EdgeVertex0 = SourceMesh.GetEdgeVertex(SourceEdgeID, 0);
1124     Объявляет — const FVertexID EdgeVertex1 = SourceMesh.GetEdgeVertex(SourceEdgeID, 1);
1125     Объявляет — FEdgeID TargetEdgeID = TargetMesh.CreateEdge(SourceToTargetVertexID[EdgeVertex0], SourceToTargetVertexID[EdgeVertex1]);
1126     Записывает в TargetEdgeHardnesses[TargetEdgeID] значение SourceEdgeHardnesses[SourceEdgeID]
1130   Перебор — for (const FVertexInstanceID SourceVertexInstanceID : SourceMesh.VertexInstances().GetElementIDs())
1132     Объявляет — const FVertexID SourceVertexID = SourceMesh.GetVertexInstanceVertex(SourceVertexInstanceID);
1133     Объявляет — FVertexInstanceID TargetVertexInstanceID = TargetMesh.CreateVertexInstance(SourceToTargetVertexID[SourceVertexID]);
1135     Записывает в TargetVertexInstanceNormals[TargetVertexInstanceID] значение SourceVertexInstanceNormals[SourceVertexInstanceID]
1136     Записывает в TargetVertexInstanceTangents[TargetVertexInstanceID] значение SourceVertexInstanceTangents[SourceVertexInstanceID]
1137     Записывает в TargetVertexInstanceBinormalSigns[TargetVertexInstanceID] значение SourceVertexInstanceBinormalSigns[SourceVertexInstanceID]
1139     Если (AppendSettings.bMergeVertexColor)
1141       Записывает в TargetVertexInstanceColors[TargetVertexInstanceID] значение SourceVertexInstanceColors[SourceVertexInstanceID]
1144     Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < MaxNumVertexInstanceUVChannels && UVChannelIndex < SourceVertexInstanceUVs.GetNumChannels(); ++UVChannelIndex)
1146       Вызывает TargetVertexInstanceUVs.Set(TargetVertexInstanceID, UVChannelIndex, SourceVertexInstanceUVs.Get(SourceVertexInstanceID, UVChannelIndex))
1149     Вызывает SourceToTargetVertexInstanceID.Add(SourceVertexInstanceID, TargetVertexInstanceID)
1152   Объявляет — bool bReverseCulling = false;
1154   Если (AppendSettings.MeshTransform)
1156     Объявляет — const FTransform& Transform = AppendSettings.MeshTransform.GetValue();
1157     Объявляет — FMatrix TransformInverseTransposeMatrix = Transform.ToMatrixWithScale().Inverse().GetTransposed();
1158     Вызывает TransformInverseTransposeMatrix.RemoveScaling()
1160     Записывает в bReverseCulling значение Transform.GetDeterminant() < 0
1161     Объявляет — float BinormalSignsFactor = bReverseCulling ? -1.f : 1.f;
1162     Перебор — for (const TPair<FVertexInstanceID, FVertexInstanceID>& VertexInstanceIDPair : SourceToTargetVertexInstanceID)
1164       Объявляет — FVertexInstanceID InstanceID = VertexInstanceIDPair.Value;
1166       Объявляет — FVector3f& Normal = TargetVertexInstanceNormals[InstanceID];
1167       Записывает в Normal значение static_cast<FVector3f>(FVector(TransformInverseTransposeMatrix.TransformVector(static_cast<FVector>(Normal)).GetSafeNormal()))
1169       Объявляет — FVector3f& Tangent = TargetVertexInstanceTangents[InstanceID];
1170       Записывает в Tangent значение static_cast<FVector3f>(FVector(TransformInverseTransposeMatrix.TransformVector(static_cast<FVector>(Tangent)).GetSafeNormal()))
1172       Обновляет TargetVertexInstanceBinormalSigns[InstanceID] операцией *= с BinormalSignsFactor
1177   Объявляет — TArray<FVertexInstanceID> PolygonVertexInstanceIDs;
1178   Вызывает PolygonVertexInstanceIDs.Reserve(8)
1180   Перебор — for (const FPolygonID SourcePolygonID: SourceMesh.Polygons().GetElementIDs())
1182     Вызывает SourceMesh.GetPolygonVertexInstances(SourcePolygonID, PolygonVertexInstanceIDs)
1185     Объявляет — FPolygonGroupID TargetPolygonGroupID = SinglePolygonGroup != INDEX_NONE ? SinglePolygonGroup : RemapPolygonGroup[SourceMesh.GetPolygonPolygonGroup(SourcePolygonID)];
1187     Объявляет — TArray<FVertexInstanceID, TInlineAllocator<4>> VertexInstanceIDs;
1188     Вызывает VertexInstanceIDs.Reserve(4)
1189     Если (bReverseCulling)
1191       Цикл — for (int32 ReverseVertexInstanceIdIndex = PolygonVertexInstanceIDs.Num()-1; ReverseVertexInstanceIdIndex >= 0; ReverseVertexInstanceIdIndex--)
1193         Вызывает VertexInstanceIDs.Add(SourceToTargetVertexInstanceID[PolygonVertexInstanceIDs[ReverseVertexInstanceIdIndex]])
1196     Иначе
1198       Перебор — for (const FVertexInstanceID& VertexInstanceID : PolygonVertexInstanceIDs)
1200         Вызывает VertexInstanceIDs.Add(SourceToTargetVertexInstanceID[VertexInstanceID])
1204     Объявляет — FPolygonID TargetPolygonID = TargetMesh.CreatePolygon(TargetPolygonGroupID, VertexInstanceIDs);
1208     Если (SourcePolygonObjectNames.IsValid())
1210       Вызывает TargetPolygonObjectNames.Set(TargetPolygonID, SourcePolygonObjectNames.Get(SourcePolygonID))
1215 Вызывает TargetMesh.ResumeVertexInstanceIndexing()
1216 Вызывает TargetMesh.ResumeEdgeIndexing()
1217 Вызывает TargetMesh.ResumePolygonIndexing()
1218 Вызывает TargetMesh.ResumePolygonGroupIndexing()
1219 Вызывает TargetMesh.ResumeUVIndexing()
```

<a id="sym-1576608"></a>

## FStaticMeshOperations::AppendMeshDescription

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1222 · function

```
void FStaticMeshOperations::AppendMeshDescription(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,const FAppendSettings & AppendSettings)
```

Передаёт управление AppendMeshDescriptions с аргументами { &SourceMesh }, TargetMesh, AppendSettings. Сам вызов записан как отдельная инструкция.

AST · строки 1222–1225

```
1224 Вызывает AppendMeshDescriptions({ &SourceMesh }, TargetMesh, AppendSettings)
```

<a id="sym-1576609"></a>

## FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1229 · function

```
void FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents(const FMeshDescription & MeshDescription,bool & bHasInvalidNormals,bool & bHasInvalidTangents)
```

AST · строки 1229–1247

```
1231 Записывает в bHasInvalidNormals значение false
1232 Записывает в bHasInvalidTangents значение false
1234 Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
1235 Объявляет — TArrayView<const FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
1236 Объявляет — TArrayView<const FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
1238 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
1240   Обновляет bHasInvalidNormals операцией |= с (VertexInstanceNormals[VertexInstanceID].IsNearlyZero() || VertexInstanceNormals[VertexInstanceID].ContainsNaN())
1241   Обновляет bHasInvalidTangents операцией |= с (VertexInstanceTangents[VertexInstanceID].IsNearlyZero() || VertexInstanceTangents[VertexInstanceID].ContainsNaN())
1242   Если (bHasInvalidNormals && bHasInvalidTangents)
1244     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1576610"></a>

## ClearNormalsAndTangentsData

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1249 · function

```
void ClearNormalsAndTangentsData(FMeshDescription & MeshDescription,bool bClearNormals,bool bClearTangents)
```

AST · строки 1249–1275

```
1251 Если (!bClearNormals && !bClearTangents)
1253   Завершает вызов без значения
1256 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
1257 Объявляет — TArrayView<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
1258 Объявляет — TArrayView<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
1259 Объявляет — TArrayView<float> VertexInstanceBinormals = Attributes.GetVertexInstanceBinormalSigns().GetRawArray();
1262 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
1264   Если (bClearNormals)
1266     Записывает в VertexInstanceNormals[VertexInstanceID] значение FVector3f::ZeroVector
1268   Если (bClearTangents)
1271     Записывает в VertexInstanceBinormals[VertexInstanceID] значение 0.0f
1272     Записывает в VertexInstanceTangents[VertexInstanceID] значение FVector3f::ZeroVector
```

<a id="sym-1576611"></a>

## FNTBGroupKeyFuncs::GetKeyHash

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1280 · function

```
uint32 FNTBGroupKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 1280–1286

```
1282 Объявляет — FVector2f TmpKey;
1283 Записывает в TmpKey.X значение FMath::IsNearlyZero(Key.X) ? 0.0f : Key.X
1284 Записывает в TmpKey.Y значение FMath::IsNearlyZero(Key.Y) ? 0.0f : Key.Y
1285 Возвращает FCrc::MemCrc32(&TmpKey, sizeof(TmpKey))
```

<a id="sym-1576612"></a>

## FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1289 · function

```
void FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded(FMeshDescription & MeshDescription,EComputeNTBsFlags ComputeNTBsOptions)
```

AST · строки 1289–1306

```
1291 Если (!EnumHasAllFlags(ComputeNTBsOptions, EComputeNTBsFlags::Normals | EComputeNTBsFlags::Tangents))
1293   Объявляет — bool bRecomputeNormals = false;
1294   Объявляет — bool bRecomputeTangents = false;
1296   Вызывает HasInvalidVertexInstanceNormalsOrTangents(MeshDescription, bRecomputeNormals, bRecomputeTangents)
1298   Обновляет ComputeNTBsOptions операцией |= с (bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None)
1299   Обновляет ComputeNTBsOptions операцией |= с (bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None)
1302 Если (EnumHasAnyFlags(ComputeNTBsOptions, EComputeNTBsFlags::Normals | EComputeNTBsFlags::Tangents))
1304   Вызывает ComputeTangentsAndNormals(MeshDescription, ComputeNTBsOptions)
```

<a id="sym-1576613"></a>

## FStaticMeshOperations::ComputeTangentsAndNormals

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1308 · function

```
void FStaticMeshOperations::ComputeTangentsAndNormals(FMeshDescription & MeshDescription,EComputeNTBsFlags ComputeNTBsOptions)
```

AST · строки 1308–1698

```
1310 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ComputeTangentsAndNormals)
1326 Операция — struct FTriangleCornerData { FVertexInstanceID VertexInstanceID; float CornerAngle; }
1332 Операция — struct FTriangleData { public: //The area of the triangle float Area; //Set the corner angle data for a FVertexInstanceID void SetCornerAngleData(FVertexInstanceID VertexInstanceID, float CornerAngle, int32 CornerIndex) { CornerAngleDatas[CornerIndex].VertexInstanceID = VertexInstanceID; CornerAngleDatas[CornerIndex].CornerAngle = CornerAngle; } //Get the angle for the FVertexInstanceID float GetCornerAngle(FVertexInstanceID VertexInstanceID) { for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex) { if (CornerAngleDatas[CornerIndex].VertexInstanceID == VertexInstanceID) { return CornerAngleDatas[CornerIndex].CornerAngle; } } //We should always found a valid VertexInstanceID check(false); return 0.0f; } private: //The data for each corner FTriangleCornerData CornerAngleDatas[3]; }
1365 Ветка препроцессора — #if 0
1367   Если (MeshDescription.Triangles().Num() < MeshDescription.Polygons().Num())
1370     Вызывает MeshDescription.TriangulateMesh()
1374 Если (MeshDescription.Triangles().Num() == 0)
1376   Завершает вызов без значения
1379 Объявляет — const bool bForceComputeNormals = EnumHasAllFlags(ComputeNTBsOptions, EComputeNTBsFlags::Normals);
1380 Объявляет — const bool bForceComputeTangent = EnumHasAnyFlags(ComputeNTBsOptions, EComputeNTBsFlags::Normals | EComputeNTBsFlags::Tangents);
1381 Объявляет — bool bComputeTangentWithMikkTSpace = bForceComputeTangent && EnumHasAllFlags(ComputeNTBsOptions, EComputeNTBsFlags::UseMikkTSpace);
1382 Объявляет — const bool bComputeWeightedNormals = EnumHasAllFlags(ComputeNTBsOptions, EComputeNTBsFlags::WeightedNTBs);
1385 Объявляет — const bool bHasUVChannels = MeshDescription.VertexInstanceAttributes().GetAttributeChannelCount(MeshAttribute::VertexInstance::TextureCoordinate) > 0;
1386 Если (bComputeTangentWithMikkTSpace && !bHasUVChannels)
1388   Вызывает UE_LOGF(LogStaticMeshOperations, Display, "ComputeTangentsAndNormals: mesh description has no UV channels; MikkTSpace was requested, averaging tangents per vertex instead.")
1390   Записывает в bComputeTangentWithMikkTSpace значение false
1394 Вызывает ClearNormalsAndTangentsData(MeshDescription, bForceComputeNormals, bForceComputeTangent)
1397 Объявляет — const int32 NumTriangles = MeshDescription.Triangles().Num();
1398 Вызывает check(MeshDescription.Triangles().GetArraySize() == NumTriangles)
1401 Объявляет — TArray<FTriangleData> TriangleDatas;
1402 Вызывает TriangleDatas.SetNum(NumTriangles)
1403 Если (bComputeWeightedNormals)
1405   Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
1406   Объявляет — TArrayView<const FVector3f> VertexPositions = Attributes.GetVertexPositions().GetRawArray();
1407   Объявляет — TArrayView<const FVertexID> TriVertexIDs = Attributes.GetTriangleVertexIndices().GetRawArray();
1408   Объявляет — TArrayView<const FVertexInstanceID> TriVertexInstanceIDs = Attributes.GetTriangleVertexInstanceIndices().GetRawArray();
1410   Вызывает TriangleDatas.Reserve(NumTriangles)
1412   Цикл — for (int32 Index = 0, TriIndex = 0; Index < NumTriangles; Index++, TriIndex += 3)
1414     Объявляет — const FVector3f PointA(VertexPositions[TriVertexIDs[TriIndex + 0]]);
1415     Объявляет — const FVector3f PointB(VertexPositions[TriVertexIDs[TriIndex + 1]]);
1416     Объявляет — const FVector3f PointC(VertexPositions[TriVertexIDs[TriIndex + 2]]);
1417     Объявляет — FTriangleData& TriangleData = TriangleDatas[Index];
1418     Записывает в TriangleData.Area значение TriangleUtilities::ComputeTriangleArea(PointA, PointB, PointC)
1419     Вызывает TriangleData.SetCornerAngleData(TriVertexInstanceIDs[TriIndex + 0], TriangleUtilities::ComputeTriangleCornerAngle(PointA, PointB, PointC), 0)
1420     Вызывает TriangleData.SetCornerAngleData(TriVertexInstanceIDs[TriIndex + 1], TriangleUtilities::ComputeTriangleCornerAngle(PointB, PointC, PointA), 1)
1421     Вызывает TriangleData.SetCornerAngleData(TriVertexInstanceIDs[TriIndex + 2], TriangleUtilities::ComputeTriangleCornerAngle(PointC, PointA, PointB), 2)
1426 Вызывает MeshDescription.BuildVertexIndexers()
1427 Вызывает MeshDescription.BuildEdgeIndexers()
1430 Объявляет — const int32 NumVertices = MeshDescription.Vertices().Num();
1431 Вызывает check(MeshDescription.Vertices().GetArraySize() == NumVertices)
1434 Объявляет — const int32 BatchSize = 128 * 1024;
1435 Объявляет — const int32 BatchCount = (NumVertices + BatchSize - 1) / BatchSize;
1438 Вызывает ParallelFor( TEXT("ComputeTangentsAndNormals.PF"), BatchCount,1, [NumVertices, BatchSize, bComputeTangentWithMikkTSpace, bComputeWeightedNormals, &MeshDescription, &TriangleDatas](int32 BatchIndex) { FStaticMeshAttributes Attributes(MeshDescription); TArrayView<const FVector2f> VertexUVs; TArrayView<const FVector3f> TriangleNormals = Attributes.GetTriangleNormals().GetRawArray(); TArrayView<const FVector3f> TriangleTangents = Attributes.GetTriangleTangents().GetRawArray(); TArrayView<const FVector3f> TriangleBinormals = Attributes.GetTriangleBinormals().GetRawArray(); TArrayView<const bool> EdgeHardnesses = Attributes.GetEdgeHardnesses().GetRawArray(); TArrayView<FVector3f> VertexNormals = Attributes.GetVertexInstanceNormals().GetRawArray(); TArrayView<FVector3f> VertexTangents = Attributes.GetVertexInstanceTangents().GetRawArray(); TArrayView<float> VertexBinormalSigns = Attributes.GetVertexInstanceBinormalSigns().GetRawArray(); // If the mesh has no UVs, average all tangents/bi-normals for a given vertex, rather than try to maintain // the UV flow. if (Attributes.GetVertexInstanceUVs().IsValid() && Attributes.GetVertexInstanceUVs().GetNumChannels() > 0) { // Use UV0 as the base. Same as with ComputeTriangleTangentsAndNormals VertexUVs = Attributes.GetVertexInstanceUVs().GetRawArray(0); } check(TriangleNormals.Num() > 0); check(TriangleTangents.Num() > 0); check(TriangleBinormals.Num() > 0); //Reuse containers between iterations to reduce allocations TMap<FVector2f, FVector3f, FDefaultSetAllocator, FNTBGroupKeyFuncs> GroupTangent; TMap<FVector2f, FVector3f, FDefaultSetAllocator, FNTBGroupKeyFuncs> GroupBiNormal; TMap<FTriangleID, FVertexInfo> VertexInfoMap; TArray<TArray<FTriangleID, TInlineAllocator<8>>> Groups; TSet<FTriangleID> ConsumedTriangle; TArray<FTriangleID> PolygonQueue; TArray<FVertexInstanceID> VertexInstanceInGroup; VertexInfoMap.Reserve(20); int32 StartIndex = BatchIndex * BatchSize; int32 LastIndex = FMath::Min(StartIndex + BatchSize, NumVertices); for (int32 Index = StartIndex; Index < LastIndex; ++Index) { VertexInfoMap.Reset(); const FVertexID VertexID(Index); bool bPointHasAllTangents = true; // Fill the VertexInfoMap for (const FEdgeID& EdgeID : MeshDescription.GetVertexConnectedEdgeIDs(VertexID)) { for (const FTriangleID& TriangleID : MeshDescription.GetEdgeConnectedTriangleIDs(EdgeID)) { FVertexInfo& VertexInfo = VertexInfoMap.FindOrAdd(TriangleID); int32 EdgeIndex = VertexInfo.EdgeIDs.AddUnique(EdgeID); if (VertexInfo.TriangleID == INDEX_NONE) { VertexInfo.TriangleID = TriangleID; for (const FVertexInstanceID& VertexInstanceID : MeshDescription.GetTriangleVertexInstances(TriangleID)) { if (MeshDescription.GetVertexInstanceVertex(VertexInstanceID) == VertexID) { VertexInfo.VertexInstanceID = VertexInstanceID; if (!VertexUVs.IsEmpty()) { VertexInfo.UVs = VertexUVs[VertexInstanceID]; // UV0 } bPointHasAllTangents &= !VertexNormals[VertexInstanceID].IsNearlyZero() && !VertexTangents[VertexInstanceID].IsNearlyZero(); if (bPointHasAllTangents) { FVector3f TangentX = VertexTangents[VertexInstanceID].GetSafeNormal(); FVector3f TangentZ = VertexNormals[VertexInstanceID].GetSafeNormal(); FVector3f TangentY = (FVector3f::CrossProduct(TangentZ, TangentX).GetSafeNormal() * VertexBinormalSigns[VertexInstanceID]).GetSafeNormal(); if (TangentX.ContainsNaN() || TangentX.IsNearlyZero(SMALL_NUMBER) || TangentY.ContainsNaN() || TangentY.IsNearlyZero(SMALL_NUMBER) || TangentZ.ContainsNaN() || TangentZ.IsNearlyZero(SMALL_NUMBER)) { bPointHasAllTangents = false; } } break; } } } } } if (bPointHasAllTangents) { continue; } //Build all group by recursively traverse all polygon connected to the vertex Groups.Reset(); ConsumedTriangle.Reset(); TSet<FEdgeID> ConsumedEdges; for (auto Kvp : VertexInfoMap) { if (ConsumedTriangle.Contains(Kvp.Key)) { continue; } int32 CurrentGroupIndex = Groups.AddZeroed(); TArray<FTriangleID, TInlineAllocator<8>>& CurrentGroup = Groups[CurrentGroupIndex]; PolygonQueue.Reset(); PolygonQueue.Add(Kvp.Key); //Use a queue to avoid recursive function while (PolygonQueue.Num() > 0) { FTriangleID CurrentPolygonID = PolygonQueue.Pop(EAllowShrinking::No); FVertexInfo& CurrentVertexInfo = VertexInfoMap.FindOrAdd(CurrentPolygonID); CurrentGroup.AddUnique(CurrentVertexInfo.TriangleID); ConsumedTriangle.Add(CurrentVertexInfo.TriangleID); for (const FEdgeID& EdgeID : CurrentVertexInfo.EdgeIDs) { if (EdgeHardnesses[EdgeID] || ConsumedEdges.Contains(EdgeID)) { //End of the group or non manifold edge continue; } ConsumedEdges.Add(EdgeID); for (const FTriangleID& TriangleID : MeshDescription.GetEdgeConnectedTriangleIDs(EdgeID)) { if (TriangleID == CurrentVertexInfo.TriangleID) { continue; } //Add this polygon to the group FVertexInfo& OtherVertexInfo = VertexInfoMap.FindOrAdd(TriangleID); //Do not repeat polygons if (!ConsumedTriangle.Contains(OtherVertexInfo.TriangleID)) { PolygonQueue.Add(TriangleID); } } } } } for (const TArray<FTriangleID, TInlineAllocator<8>>& Group : Groups) { //Compute tangents data GroupTangent.Reset(); GroupBiNormal.Reset(); VertexInstanceInGroup.Reset(); FVector3f GroupNormal(FVector3f::ZeroVector); for (const FTriangleID& TriangleID : Group) { FVertexInfo& CurrentVertexInfo = VertexInfoMap.FindOrAdd(TriangleID); float CornerWeight = 1.0f; if (bComputeWeightedNormals) { FTriangleData& TriangleData = TriangleDatas[TriangleID]; CornerWeight = TriangleData.Area * TriangleData.GetCornerAngle(CurrentVertexInfo.VertexInstanceID); } const FVector3f TriNormal = CornerWeight * TriangleNormals[TriangleID]; const FVector3f TriTangent = CornerWeight * TriangleTangents[TriangleID]; const FVector3f TriBinormal = CornerWeight * TriangleBinormals[TriangleID]; VertexInstanceInGroup.Add(VertexInfoMap[TriangleID].VertexInstanceID); if (!TriNormal.IsNearlyZero(SMALL_NUMBER) && !TriNormal.ContainsNaN()) { GroupNormal += TriNormal; } if (!bComputeTangentWithMikkTSpace) { const FVector2f& UVs = VertexInfoMap[TriangleID].UVs; bool CreateGroup = (!GroupTangent.Contains(UVs)); FVector3f& GroupTangentValue = GroupTangent.FindOrAdd(UVs); FVector3f& GroupBiNormalValue = GroupBiNormal.FindOrAdd(UVs); if (CreateGroup) { GroupTangentValue = FVector3f(0.0f); GroupBiNormalValue = FVector3f(0.0f); } if (!TriTangent.IsNearlyZero(SMALL_NUMBER) && !TriTangent.ContainsNaN()) { GroupTangentValue += TriTangent; } if (!TriBinormal.IsNearlyZero(SMALL_NUMBER) && !TriBinormal.ContainsNaN()) { GroupBiNormalValue += TriBinormal; } } } ////////////////////////////////////////////////////////////////////////// //Apply the group to the Mesh GroupNormal.Normalize(); if (!bComputeTangentWithMikkTSpace) { for (auto& Kvp : GroupTangent) { Kvp.Value.Normalize(); } for (auto& Kvp : GroupBiNormal) { Kvp.Value.Normalize(); } } //Apply the average NTB on all Vertex instance for (const FVertexInstanceID& VertexInstanceID : VertexInstanceInGroup) { const FVector2f& VertexUV = !VertexUVs.IsEmpty() ? VertexUVs[VertexInstanceID] : FVector2f::ZeroVector; if (VertexNormals[VertexInstanceID].IsNearlyZero(SMALL_NUMBER)) { VertexNormals[VertexInstanceID] = GroupNormal; } //If we are not computing the tangent with MikkTSpace, make sure the tangents are valid. if (!bComputeTangentWithMikkTSpace) { //Avoid changing the original group value FVector3f GroupTangentValue = GroupTangent[VertexUV]; FVector3f GroupBiNormalValue = GroupBiNormal[VertexUV]; if (!VertexTangents[VertexInstanceID].IsNearlyZero(SMALL_NUMBER)) { GroupTangentValue = VertexTangents[VertexInstanceID]; } FVector3f BiNormal(0.0f); const FVector3f& VertexNormal(VertexNormals[VertexInstanceID]); if (!VertexNormal.IsNearlyZero(SMALL_NUMBER) && !VertexTangents[VertexInstanceID].IsNearlyZero(SMALL_NUMBER)) { BiNormal = FVector3f::CrossProduct(VertexNormal, VertexTangents[VertexInstanceID]).GetSafeNormal() * VertexBinormalSigns[VertexInstanceID]; } if (!BiNormal.IsNearlyZero(SMALL_NUMBER)) { GroupBiNormalValue = BiNormal; } // Gram-Schmidt orthogonalization GroupBiNormalValue -= GroupTangentValue * (GroupTangentValue | GroupBiNormalValue); GroupBiNormalValue.Normalize(); GroupTangentValue -= VertexNormal * (VertexNormal | GroupTangentValue); GroupTangentValue.Normalize(); GroupBiNormalValue -= VertexNormal * (VertexNormal | GroupBiNormalValue); GroupBiNormalValue.Normalize(); //Set the value VertexTangents[VertexInstanceID] = GroupTangentValue; //If the BiNormal is zero set the sign to 1.0f, inlining GetBasisDeterminantSign() to avoid depending on RenderCore. VertexBinormalSigns[VertexInstanceID] = FMatrix44f(GroupTangentValue, GroupBiNormalValue, VertexNormal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f; } } } } } )
1694 Если (bForceComputeTangent && bComputeTangentWithMikkTSpace)
1696   Вызывает ComputeMikktTangents(MeshDescription, EnumHasAnyFlags(ComputeNTBsOptions, EComputeNTBsFlags::IgnoreDegenerateTriangles))
```

<a id="sym-1576614"></a>

## FStaticMeshOperations::ComputeTangentsAndNormals::FTriangleData::SetCornerAngleData

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1339 · function

```
void FStaticMeshOperations::ComputeTangentsAndNormals::FTriangleData::SetCornerAngleData(FVertexInstanceID VertexInstanceID,float CornerAngle,int32 CornerIndex)
```

AST · строки 1339–1343

```
1341 Записывает в CornerAngleDatas[CornerIndex].VertexInstanceID значение VertexInstanceID
1342 Записывает в CornerAngleDatas[CornerIndex].CornerAngle значение CornerAngle
```

<a id="sym-1576615"></a>

## FStaticMeshOperations::ComputeTangentsAndNormals::FTriangleData::GetCornerAngle

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1346 · function

```
float FStaticMeshOperations::ComputeTangentsAndNormals::FTriangleData::GetCornerAngle(FVertexInstanceID VertexInstanceID)
```

AST · строки 1346–1359

```
1348 Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1350   Если (CornerAngleDatas[CornerIndex].VertexInstanceID == VertexInstanceID)
1352     Возвращает CornerAngleDatas[CornerIndex].CornerAngle
1357 Вызывает check(false)
1358 Возвращает 0.0f
```

<a id="sym-1576616"></a>

## FStaticMeshOperations::ComputeTangentsAndNormals::__anon2fe41cf40202

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1440 · function

```
FStaticMeshOperations::ComputeTangentsAndNormals::__anon2fe41cf40202(int32 BatchIndex)
```

Лямбда AST · строки 1440–1691

```
1439 Захват лямбды — [NumVertices, BatchSize, bComputeTangentWithMikkTSpace, bComputeWeightedNormals, &MeshDescription, &TriangleDatas]
1441 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
1443 Объявляет — TArrayView<const FVector2f> VertexUVs;
1444 Объявляет — TArrayView<const FVector3f> TriangleNormals = Attributes.GetTriangleNormals().GetRawArray();
1445 Объявляет — TArrayView<const FVector3f> TriangleTangents = Attributes.GetTriangleTangents().GetRawArray();
1446 Объявляет — TArrayView<const FVector3f> TriangleBinormals = Attributes.GetTriangleBinormals().GetRawArray();
1447 Объявляет — TArrayView<const bool> EdgeHardnesses = Attributes.GetEdgeHardnesses().GetRawArray();
1449 Объявляет — TArrayView<FVector3f> VertexNormals = Attributes.GetVertexInstanceNormals().GetRawArray();
1450 Объявляет — TArrayView<FVector3f> VertexTangents = Attributes.GetVertexInstanceTangents().GetRawArray();
1451 Объявляет — TArrayView<float> VertexBinormalSigns = Attributes.GetVertexInstanceBinormalSigns().GetRawArray();
1455 Если (Attributes.GetVertexInstanceUVs().IsValid() && Attributes.GetVertexInstanceUVs().GetNumChannels() > 0)
1458   Записывает в VertexUVs значение Attributes.GetVertexInstanceUVs().GetRawArray(0)
1461 Вызывает check(TriangleNormals.Num() > 0)
1462 Вызывает check(TriangleTangents.Num() > 0)
1463 Вызывает check(TriangleBinormals.Num() > 0)
1466 Объявляет — TMap<FVector2f, FVector3f, FDefaultSetAllocator, FNTBGroupKeyFuncs> GroupTangent;
1467 Объявляет — TMap<FVector2f, FVector3f, FDefaultSetAllocator, FNTBGroupKeyFuncs> GroupBiNormal;
1468 Объявляет — TMap<FTriangleID, FVertexInfo> VertexInfoMap;
1469 Объявляет — TArray<TArray<FTriangleID, TInlineAllocator<8>>> Groups;
1470 Объявляет — TSet<FTriangleID> ConsumedTriangle;
1471 Объявляет — TArray<FTriangleID> PolygonQueue;
1472 Объявляет — TArray<FVertexInstanceID> VertexInstanceInGroup;
1474 Вызывает VertexInfoMap.Reserve(20)
1476 Объявляет — int32 StartIndex = BatchIndex * BatchSize;
1477 Объявляет — int32 LastIndex = FMath::Min(StartIndex + BatchSize, NumVertices);
1478 Цикл — for (int32 Index = StartIndex; Index < LastIndex; ++Index)
1480   Вызывает VertexInfoMap.Reset()
1482   Объявляет — const FVertexID VertexID(Index);
1484   Объявляет — bool bPointHasAllTangents = true;
1486   Перебор — for (const FEdgeID& EdgeID : MeshDescription.GetVertexConnectedEdgeIDs(VertexID))
1488     Перебор — for (const FTriangleID& TriangleID : MeshDescription.GetEdgeConnectedTriangleIDs(EdgeID))
1490       Объявляет — FVertexInfo& VertexInfo = VertexInfoMap.FindOrAdd(TriangleID);
1491       Объявляет — int32 EdgeIndex = VertexInfo.EdgeIDs.AddUnique(EdgeID);
1492       Если (VertexInfo.TriangleID == INDEX_NONE)
1494         Записывает в VertexInfo.TriangleID значение TriangleID
1495         Перебор — for (const FVertexInstanceID& VertexInstanceID : MeshDescription.GetTriangleVertexInstances(TriangleID))
1497           Если (MeshDescription.GetVertexInstanceVertex(VertexInstanceID) == VertexID)
1499             Записывает в VertexInfo.VertexInstanceID значение VertexInstanceID
1500             Если (!VertexUVs.IsEmpty())
1502               Записывает в VertexInfo.UVs значение VertexUVs[VertexInstanceID]
1504             Обновляет bPointHasAllTangents операцией &= с !VertexNormals[VertexInstanceID].IsNearlyZero() && !VertexTangents[VertexInstanceID].IsNearlyZero()
1505             Если (bPointHasAllTangents)
1507               Объявляет — FVector3f TangentX = VertexTangents[VertexInstanceID].GetSafeNormal();
1508               Объявляет — FVector3f TangentZ = VertexNormals[VertexInstanceID].GetSafeNormal();
1509               Объявляет — FVector3f TangentY = (FVector3f::CrossProduct(TangentZ, TangentX).GetSafeNormal() * VertexBinormalSigns[VertexInstanceID]).GetSafeNormal();
1510               Если (TangentX.ContainsNaN() || TangentX.IsNearlyZero(SMALL_NUMBER) || TangentY.ContainsNaN() || TangentY.IsNearlyZero(SMALL_NUMBER) || TangentZ.ContainsNaN() || TangentZ.IsNearlyZero(SMALL_NUMBER))
1514                 Записывает в bPointHasAllTangents значение false
1517             Выходит из ближайшего цикла или switch — break;
1524   Если (bPointHasAllTangents)
1526     Переходит к следующей итерации — continue;
1530   Вызывает Groups.Reset()
1531   Вызывает ConsumedTriangle.Reset()
1532   Объявляет — TSet<FEdgeID> ConsumedEdges;
1533   Перебор — for (auto Kvp : VertexInfoMap)
1535     Если (ConsumedTriangle.Contains(Kvp.Key))
1537       Переходит к следующей итерации — continue;
1540     Объявляет — int32 CurrentGroupIndex = Groups.AddZeroed();
1541     Объявляет — TArray<FTriangleID, TInlineAllocator<8>>& CurrentGroup = Groups[CurrentGroupIndex];
1542     Вызывает PolygonQueue.Reset()
1543     Вызывает PolygonQueue.Add(Kvp.Key)
1544     Цикл с условием — while (PolygonQueue.Num() > 0)
1546       Объявляет — FTriangleID CurrentPolygonID = PolygonQueue.Pop(EAllowShrinking::No);
1547       Объявляет — FVertexInfo& CurrentVertexInfo = VertexInfoMap.FindOrAdd(CurrentPolygonID);
1548       Вызывает CurrentGroup.AddUnique(CurrentVertexInfo.TriangleID)
1549       Вызывает ConsumedTriangle.Add(CurrentVertexInfo.TriangleID)
1550       Перебор — for (const FEdgeID& EdgeID : CurrentVertexInfo.EdgeIDs)
1552         Если (EdgeHardnesses[EdgeID] || ConsumedEdges.Contains(EdgeID))
1555           Переходит к следующей итерации — continue;
1558         Вызывает ConsumedEdges.Add(EdgeID)
1560         Перебор — for (const FTriangleID& TriangleID : MeshDescription.GetEdgeConnectedTriangleIDs(EdgeID))
1562           Если (TriangleID == CurrentVertexInfo.TriangleID)
1564             Переходит к следующей итерации — continue;
1567           Объявляет — FVertexInfo& OtherVertexInfo = VertexInfoMap.FindOrAdd(TriangleID);
1569           Если (!ConsumedTriangle.Contains(OtherVertexInfo.TriangleID))
1571             Вызывает PolygonQueue.Add(TriangleID)
1578   Перебор — for (const TArray<FTriangleID, TInlineAllocator<8>>& Group : Groups)
1581     Вызывает GroupTangent.Reset()
1582     Вызывает GroupBiNormal.Reset()
1583     Вызывает VertexInstanceInGroup.Reset()
1585     Объявляет — FVector3f GroupNormal(FVector3f::ZeroVector);
1587     Перебор — for (const FTriangleID& TriangleID : Group)
1589       Объявляет — FVertexInfo& CurrentVertexInfo = VertexInfoMap.FindOrAdd(TriangleID);
1590       Объявляет — float CornerWeight = 1.0f;
1592       Если (bComputeWeightedNormals)
1594         Объявляет — FTriangleData& TriangleData = TriangleDatas[TriangleID];
1595         Записывает в CornerWeight значение TriangleData.Area * TriangleData.GetCornerAngle(CurrentVertexInfo.VertexInstanceID)
1598       Объявляет — const FVector3f TriNormal = CornerWeight * TriangleNormals[TriangleID];
1599       Объявляет — const FVector3f TriTangent = CornerWeight * TriangleTangents[TriangleID];
1600       Объявляет — const FVector3f TriBinormal = CornerWeight * TriangleBinormals[TriangleID];
1602       Вызывает VertexInstanceInGroup.Add(VertexInfoMap[TriangleID].VertexInstanceID)
1603       Если (!TriNormal.IsNearlyZero(SMALL_NUMBER) && !TriNormal.ContainsNaN())
1605         Обновляет GroupNormal операцией += с TriNormal
1607       Если (!bComputeTangentWithMikkTSpace)
1609         Объявляет — const FVector2f& UVs = VertexInfoMap[TriangleID].UVs;
1610         Объявляет — bool CreateGroup = (!GroupTangent.Contains(UVs));
1611         Объявляет — FVector3f& GroupTangentValue = GroupTangent.FindOrAdd(UVs);
1612         Объявляет — FVector3f& GroupBiNormalValue = GroupBiNormal.FindOrAdd(UVs);
1613         Если (CreateGroup)
1615           Записывает в GroupTangentValue значение FVector3f(0.0f)
1616           Записывает в GroupBiNormalValue значение FVector3f(0.0f)
1618         Если (!TriTangent.IsNearlyZero(SMALL_NUMBER) && !TriTangent.ContainsNaN())
1620           Обновляет GroupTangentValue операцией += с TriTangent
1622         Если (!TriBinormal.IsNearlyZero(SMALL_NUMBER) && !TriBinormal.ContainsNaN())
1624           Обновляет GroupBiNormalValue операцией += с TriBinormal
1631     Вызывает GroupNormal.Normalize()
1632     Если (!bComputeTangentWithMikkTSpace)
1634       Перебор — for (auto& Kvp : GroupTangent)
1636         Вызывает Kvp.Value.Normalize()
1638       Перебор — for (auto& Kvp : GroupBiNormal)
1640         Вызывает Kvp.Value.Normalize()
1644     Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexInstanceInGroup)
1646       Объявляет — const FVector2f& VertexUV = !VertexUVs.IsEmpty() ? VertexUVs[VertexInstanceID] : FVector2f::ZeroVector;
1648       Если (VertexNormals[VertexInstanceID].IsNearlyZero(SMALL_NUMBER))
1650         Записывает в VertexNormals[VertexInstanceID] значение GroupNormal
1654       Если (!bComputeTangentWithMikkTSpace)
1657         Объявляет — FVector3f GroupTangentValue = GroupTangent[VertexUV];
1658         Объявляет — FVector3f GroupBiNormalValue = GroupBiNormal[VertexUV];
1660         Если (!VertexTangents[VertexInstanceID].IsNearlyZero(SMALL_NUMBER))
1662           Записывает в GroupTangentValue значение VertexTangents[VertexInstanceID]
1664         Объявляет — FVector3f BiNormal(0.0f);
1665         Объявляет — const FVector3f& VertexNormal(VertexNormals[VertexInstanceID]);
1666         Если (!VertexNormal.IsNearlyZero(SMALL_NUMBER) && !VertexTangents[VertexInstanceID].IsNearlyZero(SMALL_NUMBER))
1668           Записывает в BiNormal значение FVector3f::CrossProduct(VertexNormal, VertexTangents[VertexInstanceID]).GetSafeNormal() * VertexBinormalSigns[VertexInstanceID]
1670         Если (!BiNormal.IsNearlyZero(SMALL_NUMBER))
1672           Записывает в GroupBiNormalValue значение BiNormal
1675         Обновляет GroupBiNormalValue операцией -= с GroupTangentValue * (GroupTangentValue | GroupBiNormalValue)
1676         Вызывает GroupBiNormalValue.Normalize()
1678         Обновляет GroupTangentValue операцией -= с VertexNormal * (VertexNormal | GroupTangentValue)
1679         Вызывает GroupTangentValue.Normalize()
1681         Обновляет GroupBiNormalValue операцией -= с VertexNormal * (VertexNormal | GroupBiNormalValue)
1682         Вызывает GroupBiNormalValue.Normalize()
1684         Записывает в VertexTangents[VertexInstanceID] значение GroupTangentValue
1686         Записывает в VertexBinormalSigns[VertexInstanceID] значение FMatrix44f(GroupTangentValue, GroupBiNormalValue, VertexNormal, FVector3f::ZeroVector).Determinant() < 0 ? -1.0f : +1.0f
```

<a id="sym-1576617"></a>

## MeshDescriptionMikktSpaceInterface::MikkGetNumFaces

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1715 · function

```
int MeshDescriptionMikktSpaceInterface::MikkGetNumFaces(const SMikkTSpaceContext * Context)
```

AST · строки 1715–1719

```
1717 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1718 Возвращает UserData->NumTriangles
```

<a id="sym-1576618"></a>

## MeshDescriptionMikktSpaceInterface::MikkGetNumVertsOfFace

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1721 · function

```
int MeshDescriptionMikktSpaceInterface::MikkGetNumVertsOfFace(const SMikkTSpaceContext * Context,const int FaceIdx)
```

AST · строки 1721–1725

```
1723 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1724 Возвращает 3
```

<a id="sym-1576619"></a>

## MeshDescriptionMikktSpaceInterface::MikkGetPosition

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1727 · function

```
void MeshDescriptionMikktSpaceInterface::MikkGetPosition(const SMikkTSpaceContext * Context,float Position[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1727–1734

```
1729 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1730 Объявляет — const FVector3f& VertexPosition = UserData->VertexPositions[UserData->TriangleVertexIDs[FaceIdx * 3 + VertIdx]];
1731 Записывает в Position[0] значение VertexPosition.X
1732 Записывает в Position[1] значение VertexPosition.Y
1733 Записывает в Position[2] значение VertexPosition.Z
```

<a id="sym-1576620"></a>

## MeshDescriptionMikktSpaceInterface::MikkGetNormal

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1736 · function

```
void MeshDescriptionMikktSpaceInterface::MikkGetNormal(const SMikkTSpaceContext * Context,float Normal[3],const int FaceIdx,const int VertIdx)
```

AST · строки 1736–1743

```
1738 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1739 Объявляет — const FVector3f& VertexNormal = UserData->VertexInstanceNormals[UserData->TriangleVertexInstanceIDs[FaceIdx * 3 + VertIdx]];
1740 Записывает в Normal[0] значение VertexNormal.X
1741 Записывает в Normal[1] значение VertexNormal.Y
1742 Записывает в Normal[2] значение VertexNormal.Z
```

<a id="sym-1576621"></a>

## MeshDescriptionMikktSpaceInterface::MikkSetTSpaceBasic

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1745 · function

```
void MeshDescriptionMikktSpaceInterface::MikkSetTSpaceBasic(const SMikkTSpaceContext * Context,const float Tangent[3],const float BitangentSign,const int FaceIdx,const int VertIdx)
```

AST · строки 1745–1751

```
1747 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1748 Объявляет — const FVertexInstanceID VertexInstanceID = UserData->TriangleVertexInstanceIDs[FaceIdx * 3 + VertIdx];
1749 Записывает в UserData->VertexInstanceTangents[VertexInstanceID] значение FVector3f(Tangent[0], Tangent[1], Tangent[2])
1750 Записывает в UserData->VertexInstanceBinormalSigns[VertexInstanceID] значение -BitangentSign
```

<a id="sym-1576622"></a>

## MeshDescriptionMikktSpaceInterface::MikkGetTexCoord

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1753 · function

```
void MeshDescriptionMikktSpaceInterface::MikkGetTexCoord(const SMikkTSpaceContext * Context,float UV[2],const int FaceIdx,const int VertIdx)
```

AST · строки 1753–1759

```
1755 Объявляет — FMeshDescriptionCachedData* UserData = (FMeshDescriptionCachedData*)(Context->m_pUserData);
1756 Объявляет — const FVector2f& TexCoord = UserData->VertexInstanceUVs[UserData->TriangleVertexInstanceIDs[FaceIdx * 3 + VertIdx]];
1757 Записывает в UV[0] значение TexCoord.X
1758 Записывает в UV[1] значение TexCoord.Y
```

<a id="sym-1576623"></a>

## FStaticMeshOperations::ComputeMikktTangents

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1763 · function

```
void FStaticMeshOperations::ComputeMikktTangents(FMeshDescription & MeshDescription,bool bIgnoreDegenerateTriangles)
```

AST · строки 1763–1819

```
1765 Ветка препроцессора — #if WITH_MIKKTSPACE
1766   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ComputeMikktTangents)
1770   Если (MeshDescription.NeedsCompact())
1772     Объявляет — FElementIDRemappings Remappings;
1773     Вызывает MeshDescription.Compact(Remappings)
1776   Объявляет — int32 NumTriangles = MeshDescription.Triangles().Num();
1777   Если (NumTriangles == 0)
1779     Завершает вызов без значения
1783   Если (MeshDescription.VertexInstanceAttributes().GetAttributeChannelCount(MeshAttribute::VertexInstance::TextureCoordinate) == 0)
1785     Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "ComputeMikktTangents: mesh description has no UV channels; MikkTSpace needs UV0, tangents left unchanged.")
1786     Завершает вызов без значения
1790   Объявляет — SMikkTSpaceInterface MikkTInterface;
1791   Записывает в MikkTInterface.m_getNormal значение MeshDescriptionMikktSpaceInterface::MikkGetNormal
1792   Записывает в MikkTInterface.m_getNumFaces значение MeshDescriptionMikktSpaceInterface::MikkGetNumFaces
1793   Записывает в MikkTInterface.m_getNumVerticesOfFace значение MeshDescriptionMikktSpaceInterface::MikkGetNumVertsOfFace
1794   Записывает в MikkTInterface.m_getPosition значение MeshDescriptionMikktSpaceInterface::MikkGetPosition
1795   Записывает в MikkTInterface.m_getTexCoord значение MeshDescriptionMikktSpaceInterface::MikkGetTexCoord
1796   Записывает в MikkTInterface.m_setTSpaceBasic значение MeshDescriptionMikktSpaceInterface::MikkSetTSpaceBasic
1797   Записывает в MikkTInterface.m_setTSpace значение nullptr
1799   Объявляет — MeshDescriptionMikktSpaceInterface::FMeshDescriptionCachedData UserData;
1800   Записывает в UserData.NumTriangles значение MeshDescription.Triangles().Num()
1802   Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
1803   Записывает в UserData.TriangleVertexIDs значение Attributes.GetTriangleVertexIndices().GetRawArray()
1804   Записывает в UserData.TriangleVertexInstanceIDs значение Attributes.GetTriangleVertexInstanceIndices().GetRawArray()
1805   Записывает в UserData.VertexPositions значение Attributes.GetVertexPositions().GetRawArray()
1806   Записывает в UserData.VertexInstanceUVs значение Attributes.GetVertexInstanceUVs().GetRawArray(0)
1807   Записывает в UserData.VertexInstanceNormals значение Attributes.GetVertexInstanceNormals().GetRawArray()
1808   Записывает в UserData.VertexInstanceTangents значение Attributes.GetVertexInstanceTangents().GetRawArray()
1809   Записывает в UserData.VertexInstanceBinormalSigns значение Attributes.GetVertexInstanceBinormalSigns().GetRawArray()
1811   Объявляет — SMikkTSpaceContext MikkTContext;
1812   Записывает в MikkTContext.m_pInterface значение &MikkTInterface
1813   Записывает в MikkTContext.m_pUserData значение (void*)(&UserData)
1814   Записывает в MikkTContext.m_bIgnoreDegenerates значение bIgnoreDegenerateTriangles
1815   Вызывает genTangSpaceDefault(&MikkTContext)
1816   Ветка препроцессора — #else
1817     Вызывает ensureMsgf(false, TEXT("MikkTSpace tangent generation is not supported on this platform."))
```

<a id="sym-1576624"></a>

## FStaticMeshOperations::FindOverlappingCorners

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1821 · function

```
void FStaticMeshOperations::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

AST · строки 1821–1880

```
1823 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::FindOverlappingCorners)
1827 Объявляет — const FVertexInstanceArray& VertexInstanceArray = MeshDescription.VertexInstances();
1828 Объявляет — const FVertexArray& VertexArray = MeshDescription.Vertices();
1830 Объявляет — int32 NumWedges = 3 * MeshDescription.Triangles().Num();
1833 Вызывает OutOverlappingCorners.Init(NumWedges)
1836 Объявляет — TArray<MeshDescriptionOperationNamespace::FIndexAndZ> VertIndexAndZ;
1837 Вызывает VertIndexAndZ.Reserve(NumWedges)
1839 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
1841 Объявляет — int32 WedgeIndex = 0;
1842 Перебор — for (const FPolygonID PolygonID : MeshDescription.Polygons().GetElementIDs())
1844   Объявляет — TArrayView<const FTriangleID> TriangleIDs = MeshDescription.GetPolygonTriangles(PolygonID);
1845   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
1847     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1849       Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription.GetTriangleVertexInstance(TriangleID, Corner);
1850       Вызывает VertIndexAndZ.Emplace(WedgeIndex, VertexPositions[MeshDescription.GetVertexInstanceVertex(VertexInstanceID)])
1851       Операция — ++WedgeIndex
1857 Вызывает VertIndexAndZ.Sort(MeshDescriptionOperationNamespace::FCompareIndexAndZ())
1860 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
1863   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
1865     Если (FMath::Abs(VertIndexAndZ[j].Z - VertIndexAndZ[i].Z) > ComparisonThreshold)
1866       Выходит из ближайшего цикла или switch — break;
1868     Объявляет — const FVector3f& PositionA = *(VertIndexAndZ[i].OriginalVector);
1869     Объявляет — const FVector3f& PositionB = *(VertIndexAndZ[j].OriginalVector);
1871     Если (PositionA.Equals(PositionB, ComparisonThreshold))
1873       Вызывает OutOverlappingCorners.Add(VertIndexAndZ[i].Index, VertIndexAndZ[j].Index)
1874       Вызывает OutOverlappingCorners.Add(VertIndexAndZ[j].Index, VertIndexAndZ[i].Index)
1879 Вызывает OutOverlappingCorners.FinishAdding()
```

<a id="sym-1576625"></a>

## FLayoutUVMeshDescriptionView::FLayoutUVMeshDescriptionView

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1896 · function

```
FLayoutUVMeshDescriptionView::FLayoutUVMeshDescriptionView(FMeshDescription & InMeshDescription,uint32 InSrcChannel,uint32 InDstChannel)
```

AST · строки 1896–1930

```
1897 Инициализирует — : MeshDescription(InMeshDescription) , SrcChannel(InSrcChannel) , DstChannel(InDstChannel)
1901 Объявляет — FStaticMeshAttributes Attributes(InMeshDescription);
1902 Записывает в Positions значение Attributes.GetVertexPositions()
1903 Записывает в Normals значение Attributes.GetVertexInstanceNormals()
1904 Записывает в TexCoords значение Attributes.GetVertexInstanceUVs()
1906 Объявляет — uint32 NumTris = MeshDescription.Triangles().Num();
1908 Записывает в NumIndices значение NumTris * 3
1910 Вызывает FlattenedTexCoords.SetNumUninitialized(NumIndices)
1911 Вызывает RemapVerts.SetNumUninitialized(NumIndices)
1913 Объявляет — int32 WedgeIndex = 0;
1915 Перебор — for (const FPolygonID PolygonID : MeshDescription.Polygons().GetElementIDs())
1917   Объявляет — TArrayView<const FTriangleID> TriangleIDs = MeshDescription.GetPolygonTriangles(PolygonID);
1918   Перебор — for (const FTriangleID& TriangleID : TriangleIDs)
1920     Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
1922       Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription.GetTriangleVertexInstance(TriangleID, Corner);
1924       Записывает в FlattenedTexCoords[WedgeIndex] значение TexCoords.Get(VertexInstanceID, SrcChannel)
1925       Записывает в RemapVerts[WedgeIndex] значение VertexInstanceID.GetValue()
1926       Операция — ++WedgeIndex
```

<a id="sym-1576626"></a>

## FLayoutUVMeshDescriptionView::GetNumIndices

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1932 · function

```
uint32 FLayoutUVMeshDescriptionView::GetNumIndices() const
```

AST · строки 1932–1932

```
1932 Возвращает NumIndices
```

<a id="sym-1576627"></a>

## FLayoutUVMeshDescriptionView::GetPosition

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1934 · function

```
FVector3f FLayoutUVMeshDescriptionView::GetPosition(uint32 Index) const
```

AST · строки 1934–1939

```
1936 Объявляет — FVertexInstanceID VertexInstanceID(RemapVerts[Index]);
1937 Объявляет — FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(VertexInstanceID);
1938 Возвращает Positions[VertexID]
```

<a id="sym-1576628"></a>

## FLayoutUVMeshDescriptionView::GetNormal

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1941 · function

```
FVector3f FLayoutUVMeshDescriptionView::GetNormal(uint32 Index) const
```

AST · строки 1941–1945

```
1943 Объявляет — FVertexInstanceID VertexInstanceID(RemapVerts[Index]);
1944 Возвращает Normals[VertexInstanceID]
```

<a id="sym-1576629"></a>

## FLayoutUVMeshDescriptionView::GetInputTexcoord

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1947 · function

```
FVector2f FLayoutUVMeshDescriptionView::GetInputTexcoord(uint32 Index) const
```

Возвращает результат индексирования FlattenedTexCoords значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа FlattenedTexCoords.

AST · строки 1947–1950

```
1949 Возвращает FlattenedTexCoords[Index]
```

<a id="sym-1576630"></a>

## FLayoutUVMeshDescriptionView::InitOutputTexcoords

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1952 · function

```
void FLayoutUVMeshDescriptionView::InitOutputTexcoords(uint32 Num)
```

AST · строки 1952–1961

```
1955 Объявляет — const uint32 NumUVs = TexCoords.GetNumChannels();
1956 Если (DstChannel >= NumUVs)
1958   Вызывает TexCoords.SetNumChannels(DstChannel + 1)
1959   Вызывает ensure(false)
```

<a id="sym-1576631"></a>

## FLayoutUVMeshDescriptionView::SetOutputTexcoord

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1963 · function

```
void FLayoutUVMeshDescriptionView::SetOutputTexcoord(uint32 Index,const FVector2f & Value)
```

AST · строки 1963–1967

```
1965 Объявляет — const FVertexInstanceID VertexInstanceID(RemapVerts[Index]);
1966 Вызывает TexCoords.Set(VertexInstanceID, DstChannel, Value)
```

<a id="sym-1576632"></a>

## FStaticMeshOperations::GetUVChartCount

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1970 · function

```
int32 FStaticMeshOperations::GetUVChartCount(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

AST · строки 1970–1977

```
1972 Объявляет — uint32 UnusedDstIndex = -1;
1973 Объявляет — FLayoutUVMeshDescriptionView MeshDescriptionView(MeshDescription, SrcLightmapIndex, UnusedDstIndex);
1974 Объявляет — FLayoutUV Packer(MeshDescriptionView);
1975 Вызывает Packer.SetVersion(LightmapUVVersion)
1976 Возвращает Packer.FindCharts(OverlappingCorners)
```

<a id="sym-1576633"></a>

## FStaticMeshOperations::CreateLightMapUVLayout

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 1979 · function

```
bool FStaticMeshOperations::CreateLightMapUVLayout(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,int32 DstLightmapIndex,int32 MinLightmapResolution,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

AST с фрагментами · строки 1979–2004

```
1986 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::CreateLightMapUVLayout)
1988 Объявляет — FLayoutUVMeshDescriptionView MeshDescriptionView(MeshDescription, SrcLightmapIndex, DstLightmapIndex);
1989 Объявляет — FLayoutUV Packer(MeshDescriptionView);
1990 Вызывает Packer.SetVersion(LightmapUVVersion)
1992 Если (LightmapUVVersion >= ELightmapUVVersion::ForceLightmapPadding)
1994   Обновляет MinLightmapResolution операцией -= с 2
1997 Вызывает Packer.FindCharts(OverlappingCorners)
1998 Объявляет — bool bPackSuccess = Packer.FindBestPacking(MinLightmapResolution);
1999 Если (bPackSuccess)
2001   Вызывает Packer.CommitPackedUVs()
2003 Возвращает bPackSuccess
```

<a id="sym-1576634"></a>

## GatherUniqueTriangles

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2006 · function

```
bool GatherUniqueTriangles(const FMeshDescription & InMeshDescription,bool bMergeIdenticalMaterials,TArray<FTriangleID> & OutRemappedTriangles,TArray<FVertexInstanceID> * OutUniqueVerts,TArray<FTriangleID> * OutDuplicateTriangles)
```

AST · строки 2006–2092

```
2008 Объявляет — FStaticMeshConstAttributes Attributes(InMeshDescription);
2009 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> TexCoords = Attributes.GetVertexInstanceUVs();
2010 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexColors = Attributes.GetVertexInstanceColors();
2012 Объявляет — int32 NumVertexInstances = InMeshDescription.VertexInstances().Num();
2013 Объявляет — int32 NumTriangles = InMeshDescription.Triangles().Num();
2015 Вызывает OutRemappedTriangles.Reserve(NumTriangles)
2017 Объявляет — TMap<uint32, FTriangleID> UniqueTriangles;
2018 Если (bMergeIdenticalMaterials)
2020   Вызывает UniqueTriangles.Reserve(NumTriangles)
2023 Если (OutUniqueVerts)
2025   Вызывает OutUniqueVerts->Reserve(NumVertexInstances)
2028 Если (OutDuplicateTriangles)
2030   Вызывает OutDuplicateTriangles->Reserve(NumTriangles)
2034 Объявляет — auto HashAttribute = [](FVertexInstanceID InVertexInstanceID, auto InAttributeArrayRef, int32& TriangleHash) { for (int32 Channel = 0; Channel < InAttributeArrayRef.GetNumChannels(); ++Channel) { for (const auto& Element : InAttributeArrayRef.GetArrayView(InVertexInstanceID, Channel)) { TriangleHash = HashCombine(TriangleHash, GetTypeHash(Element)); } } };
2045 Перебор — for (const FTriangleID TriangleID : InMeshDescription.Triangles().GetElementIDs())
2047   Объявляет — const FPolygonGroupID RefPolygonGroupID = InMeshDescription.GetTrianglePolygonGroup(TriangleID);
2048   Объявляет — TConstArrayView<const FVertexInstanceID> VertexInstancesIDs = InMeshDescription.GetTriangleVertexInstances(TriangleID);
2049   Объявляет — TConstArrayView<const FVertexID> VertexIDs = InMeshDescription.GetTriangleVertices(TriangleID);
2051   Объявляет — FTriangleID RemapTriangleID = TriangleID;
2053   Объявляет — bool bUnique = true;
2055   Если (bMergeIdenticalMaterials)
2057     Объявляет — int32 TriangleHash = GetTypeHash(RefPolygonGroupID);
2058     Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexInstancesIDs)
2061       Вызывает HashAttribute(VertexInstanceID, TexCoords, TriangleHash)
2062       Вызывает HashAttribute(VertexInstanceID, VertexColors, TriangleHash)
2065     Объявляет — FTriangleID* UniqueTriangleIDPtr = UniqueTriangles.Find(TriangleHash);
2066     Если (UniqueTriangleIDPtr != nullptr)
2068       Записывает в RemapTriangleID значение *UniqueTriangleIDPtr
2069       Записывает в bUnique значение false
2071       Если (OutDuplicateTriangles)
2073         Вызывает OutDuplicateTriangles->Add(TriangleID)
2076     Иначе
2078       Вызывает UniqueTriangles.Add(TriangleHash, TriangleID)
2082   Если (bUnique && OutUniqueVerts)
2084     Вызывает OutUniqueVerts->Append(VertexInstancesIDs)
2087   Вызывает OutRemappedTriangles.Add(RemapTriangleID)
2090 Объявляет — const bool bPerformedRemapping = bMergeIdenticalMaterials && UniqueTriangles.Num() != OutRemappedTriangles.Num();
2091 Возвращает bPerformedRemapping
```

<a id="sym-1576635"></a>

## GatherUniqueTriangles::__anon2fe41cf40302

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2035 · function

```
GatherUniqueTriangles::__anon2fe41cf40302(FVertexInstanceID InVertexInstanceID, auto InAttributeArrayRef, int32& TriangleHash)
```

Лямбда AST · строки 2035–2043

```
2034 Захват лямбды — []
2036 Цикл — for (int32 Channel = 0; Channel < InAttributeArrayRef.GetNumChannels(); ++Channel)
2038   Перебор — for (const auto& Element : InAttributeArrayRef.GetArrayView(InVertexInstanceID, Channel))
2040     Записывает в TriangleHash значение HashCombine(TriangleHash, GetTypeHash(Element))
```

<a id="sym-1576636"></a>

## CopyRemappedUVs

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2095 · function

```
void CopyRemappedUVs(const FMeshDescription & InMeshDescription,const TArray<FTriangleID> & RemappedTriangles,const FElementIDRemappings * SrcElementIDRemappings,bool bCopyOnlyRemappedTrianglesUVs,const TSrcUVs & SrcUVs,TDstUVs & DstUVs)
```

AST · строки 2095–2120

```
2097 Объявляет — int32 RemappedTrianglesIdx = 0;
2098 Перебор — for (const FTriangleID TriangleID : InMeshDescription.Triangles().GetElementIDs())
2100   Объявляет — FTriangleID RemappedTriangleID = RemappedTriangles[RemappedTrianglesIdx];
2102   Если (!bCopyOnlyRemappedTrianglesUVs || RemappedTriangleID != TriangleID)
2104     Если (SrcElementIDRemappings)
2106       Записывает в RemappedTriangleID значение SrcElementIDRemappings->GetRemappedTriangleID(RemappedTriangleID)
2109     Объявляет — TConstArrayView<const FVertexInstanceID> SrcVertexInstancesIDs = InMeshDescription.GetTriangleVertexInstances(RemappedTriangleID);
2110     Объявляет — TConstArrayView<const FVertexInstanceID> DstVertexInstancesIDs = InMeshDescription.GetTriangleVertexInstances(TriangleID);
2112     Цикл — for (int32 i = 0; i < 3; i++)
2114       Записывает в DstUVs[DstVertexInstancesIDs[i]] значение FVector2D(SrcUVs[SrcVertexInstancesIDs[i]])
2118   Операция — RemappedTrianglesIdx++
```

<a id="sym-1576637"></a>

## FUniqueUVMeshDescriptionView::FUniqueUVMeshDescriptionView

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2136 · function

```
FUniqueUVMeshDescriptionView::FUniqueUVMeshDescriptionView(const FMeshDescription & InMeshDescription,bool bMergeIdenticalMaterials,TArray<FVector2D> & InOutTexCoords)
```

AST · строки 2136–2148

```
2137 Инициализирует — : MeshDescription(InMeshDescription) , OutputTexCoords(InOutTexCoords)
2140 Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
2141 Записывает в Positions значение Attributes.GetVertexPositions()
2142 Записывает в Normals значение Attributes.GetVertexInstanceNormals()
2143 Записывает в TexCoords значение Attributes.GetVertexInstanceUVs()
2145 Вызывает OutputTexCoords.SetNumZeroed(MeshDescription.VertexInstances().Num())
2147 Записывает в bMustRemap значение GatherUniqueTriangles(MeshDescription, bMergeIdenticalMaterials, RemapTriangles, &UniqueVerts, nullptr)
```

<a id="sym-1576638"></a>

## FUniqueUVMeshDescriptionView::GetNumIndices

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2150 · function

```
uint32 FUniqueUVMeshDescriptionView::GetNumIndices() const
```

Возвращает результат UniqueVerts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2150–2153

```
2152 Возвращает UniqueVerts.Num()
```

<a id="sym-1576639"></a>

## FUniqueUVMeshDescriptionView::GetPosition

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2155 · function

```
FVector3f FUniqueUVMeshDescriptionView::GetPosition(uint32 Index) const
```

AST · строки 2155–2159

```
2157 Объявляет — FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(UniqueVerts[Index]);
2158 Возвращает Positions[VertexID]
```

<a id="sym-1576640"></a>

## FUniqueUVMeshDescriptionView::GetNormal

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2161 · function

```
FVector3f FUniqueUVMeshDescriptionView::GetNormal(uint32 Index) const
```

AST · строки 2161–2164

```
2163 Возвращает Normals[UniqueVerts[Index]]
```

<a id="sym-1576641"></a>

## FUniqueUVMeshDescriptionView::GetInputTexcoord

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2166 · function

```
FVector2f FUniqueUVMeshDescriptionView::GetInputTexcoord(uint32 Index) const
```

Возвращает результат TexCoords.Get с аргументами UniqueVerts[Index], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2166–2169

```
2168 Возвращает TexCoords.Get(UniqueVerts[Index], 0)
```

<a id="sym-1576642"></a>

## FUniqueUVMeshDescriptionView::InitOutputTexcoords

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2171 · function

```
void FUniqueUVMeshDescriptionView::InitOutputTexcoords(uint32 Num)
```

AST · строки 2171–2174

```
2173 Вызывает check(Num == UniqueVerts.Num())
```

<a id="sym-1576643"></a>

## FUniqueUVMeshDescriptionView::SetOutputTexcoord

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2176 · function

```
void FUniqueUVMeshDescriptionView::SetOutputTexcoord(uint32 Index,const FVector2f & Value)
```

AST · строки 2176–2179

```
2178 Записывает в OutputTexCoords[UniqueVerts[Index]] значение FVector2D(Value)
```

<a id="sym-1576644"></a>

## FUniqueUVMeshDescriptionView::ResolvePackedUVs

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2181 · function

```
void FUniqueUVMeshDescriptionView::ResolvePackedUVs()
```

AST · строки 2181–2187

```
2183 Если (bMustRemap)
2185   Вызывает CopyRemappedUVs(MeshDescription, RemapTriangles, nullptr, true, OutputTexCoords, OutputTexCoords)
```

<a id="sym-1576645"></a>

## FStaticMeshOperations::GenerateUniqueUVsForStaticMesh

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2190 · function

```
bool FStaticMeshOperations::GenerateUniqueUVsForStaticMesh(const FMeshDescription & MeshDescription,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2D> & OutTexCoords)
```

AST · строки 2190–2198

```
2192 Объявляет — FGenerateUVOptions GenerateUVOptions;
2193 Записывает в GenerateUVOptions.TextureResolution значение TextureResolution
2194 Записывает в GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes значение bMergeIdenticalMaterials
2195 Записывает в GenerateUVOptions.UVMethod значение EGenerateUVMethod::Legacy
2197 Возвращает GenerateUV(MeshDescription, GenerateUVOptions, OutTexCoords)
```

<a id="sym-1576646"></a>

## FStaticMeshOperations::GenerateUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2200 · function

```
bool FStaticMeshOperations::GenerateUV(const FMeshDescription & MeshDescription,const FGenerateUVOptions & GenerateUVOptions,TArray<FVector2D> & OutTexCoords)
```

AST с фрагментами · строки 2200–2318

```
2202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::GenerateUniqueUVsForStaticMesh)
2204 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(MeshDescription).GetVertexInstanceUVs();
2206 Вызывает OutTexCoords.Reset()
2208 Объявляет — const bool bHasUVs = VertexInstanceUVs.GetNumElements() > 0;
2209 Ветка препроцессора — #if WITH_EDITOR
2210   Если (bHasUVs && GenerateUVOptions.UVMethod == EGenerateUVMethod::Legacy)
2212     Если (bHasUVs)
2215       Объявляет — FUniqueUVMeshDescriptionView MeshDescriptionView(MeshDescription, GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes, OutTexCoords);
2219       Объявляет — FOverlappingCorners OverlappingCorners(MeshDescriptionView, THRESH_POINTS_ARE_SAME);
2222       Объявляет — FLayoutUV Packer(MeshDescriptionView);
2223       Объявляет — int32 NumCharts = Packer.FindCharts(OverlappingCorners);
2227       Объявляет — const int32 PackingResolution = FMath::Clamp(GenerateUVOptions.TextureResolution / 4, 32, 512);
2228       Объявляет — const int32 AbsoluteMinResolution = 1 << FMath::CeilLogTwo(FMath::Sqrt((float)NumCharts));
2229       Объявляет — const int32 FinalPackingResolution = FMath::Max(PackingResolution, AbsoluteMinResolution);
2231       Объявляет — bool bPackSuccess = Packer.FindBestPacking(FinalPackingResolution);
2232       Если (bPackSuccess)
2234         Вызывает Packer.CommitPackedUVs()
2235         Вызывает MeshDescriptionView.ResolvePackedUVs()
2237       Иначе
2239         Вызывает OutTexCoords.Reset()
2243   Ветка препроцессора — #if WITH_EDITOR
2245     Если (OutTexCoords.IsEmpty())
2247       Объявляет — IGeometryProcessingInterfacesModule* GeomProcInterfaces = FModuleManager::Get().GetModulePtr<IGeometryProcessingInterfacesModule>("GeometryProcessingInterfaces");
2248       Объявляет — IGeometryProcessing_MeshAutoUV* MeshAutoUV = GeomProcInterfaces ? GeomProcInterfaces->GetMeshAutoUVImplementation() : nullptr;
2249       Если (MeshAutoUV)
2251         Объявляет — FMeshDescription MeshCopy = MeshDescription;
2252         Объявляет — TArray<FTriangleID> RemapTriangles;
2253         Объявляет — FElementIDRemappings ElementIDRemappings;
2255         Объявляет — bool bMustRemap = false;
2258         Объявляет — int32 UVChannelCount = MeshCopy.VertexInstanceAttributes().GetAttributeChannelCount(MeshAttribute::VertexInstance::TextureCoordinate);
2259         Вызывает MeshCopy.SetNumUVChannels(UVChannelCount)
2261         Если (GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes)
2263           Объявляет — TArray<FTriangleID> DuplicateTriangles;
2265           Записывает в bMustRemap значение GatherUniqueTriangles(MeshDescription, true, RemapTriangles, nullptr, &DuplicateTriangles)
2266           Если (bMustRemap)
2268             Вызывает MeshCopy.DeleteTriangles(DuplicateTriangles)
2269             Вызывает MeshCopy.Compact(ElementIDRemappings)
2273         Объявляет — auto GetAutoUVMethod = [](EGenerateUVMethod GenerateUVMethod) -> IGeometryProcessing_MeshAutoUV::EAutoUVMethod { switch (GenerateUVMethod) { case EGenerateUVMethod::UVAtlas: return IGeometryProcessing_MeshAutoUV::EAutoUVMethod::UVAtlas; case EGenerateUVMethod::XAtlas: return IGeometryProcessing_MeshAutoUV::EAutoUVMethod::XAtlas; default: return IGeometryProcessing_MeshAutoUV::EAutoUVMethod::PatchBuilder; } };
2283         Объявляет — IGeometryProcessing_MeshAutoUV::FOptions Options = MeshAutoUV->ConstructDefaultOptions();
2284         Записывает в Options.Method значение GetAutoUVMethod(GenerateUVOptions.UVMethod)
2286         Объявляет — IGeometryProcessing_MeshAutoUV::FResults Results;
2287         Вызывает MeshAutoUV->GenerateUVs(MeshCopy, Options, Results)
2289         Если (Results.ResultCode == IGeometryProcessing_MeshAutoUV::EResultCode::Success)
2291           Объявляет — TVertexInstanceAttributesConstRef<FVector2f> TexCoords;
2292           Объявляет — FStaticMeshConstAttributes AttributesCopy(MeshCopy);
2293           Записывает в TexCoords значение AttributesCopy.GetVertexInstanceUVs()
2295           Вызывает OutTexCoords.SetNumUninitialized(MeshDescription.VertexInstances().Num())
2297           Если (bMustRemap)
2299             Вызывает CopyRemappedUVs(MeshDescription, RemapTriangles, &ElementIDRemappings, false, TexCoords, OutTexCoords)
2301           Иначе
2303             Объявляет — int32 VertexInstanceIndex = 0;
2304             Перебор — for (const FVertexInstanceID VertexInstanceID : MeshCopy.VertexInstances().GetElementIDs())
2306               Записывает в OutTexCoords[VertexInstanceIndex] значение FVector2D(TexCoords.Get(VertexInstanceID, 0))
2307               Операция — VertexInstanceIndex++
2315   Вызывает check(OutTexCoords.IsEmpty() || OutTexCoords.Num() == MeshDescription.VertexInstances().Num())
2317   Возвращает !OutTexCoords.IsEmpty()
```

<a id="sym-1576647"></a>

## FStaticMeshOperations::GenerateUV::__anon2fe41cf40402

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2274 · function

```
IGeometryProcessing_MeshAutoUV::EAutoUVMethod FStaticMeshOperations::GenerateUV::__anon2fe41cf40402(EGenerateUVMethod GenerateUVMethod)
```

Лямбда AST · строки 2274–2281

```
2273 Захват лямбды — []
2275 Выбор ветви — switch (GenerateUVMethod)
2277   Ветка EGenerateUVMethod::UVAtlas
2277     Возвращает IGeometryProcessing_MeshAutoUV::EAutoUVMethod::UVAtlas
2278   Ветка EGenerateUVMethod::XAtlas
2278     Возвращает IGeometryProcessing_MeshAutoUV::EAutoUVMethod::XAtlas
2279   Ветка default
2279     Возвращает IGeometryProcessing_MeshAutoUV::EAutoUVMethod::PatchBuilder
```

<a id="sym-1576648"></a>

## FStaticMeshOperations::AddUVChannel

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2320 · function

```
bool FStaticMeshOperations::AddUVChannel(FMeshDescription & MeshDescription)
```

AST · строки 2320–2331

```
2322 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
2323 Если (VertexInstanceUVs.GetNumChannels() >= MAX_MESH_TEXTURE_COORDS)
2325   Вызывает UE_LOGF(LogStaticMeshOperations, Error, "AddUVChannel: Cannot add UV channel. Maximum number of UV channels reached (%d).", MAX_MESH_TEXTURE_COORDS)
2326   Возвращает false
2329 Вызывает VertexInstanceUVs.SetNumChannels(VertexInstanceUVs.GetNumChannels() + 1)
2330 Возвращает true
```

<a id="sym-1576649"></a>

## FStaticMeshOperations::InsertUVChannel

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2333 · function

```
bool FStaticMeshOperations::InsertUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

AST · строки 2333–2350

```
2335 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
2336 Если (UVChannelIndex < 0 || UVChannelIndex > VertexInstanceUVs.GetNumChannels())
2338   Вызывает UE_LOGF(LogStaticMeshOperations, Error, "InsertUVChannel: Cannot insert UV channel. Given UV channel index %d is out of bounds.", UVChannelIndex)
2339   Возвращает false
2342 Если (VertexInstanceUVs.GetNumChannels() >= MAX_MESH_TEXTURE_COORDS)
2344   Вызывает UE_LOGF(LogStaticMeshOperations, Error, "InsertUVChannel: Cannot insert UV channel. Maximum number of UV channels reached (%d).", MAX_MESH_TEXTURE_COORDS)
2345   Возвращает false
2348 Вызывает VertexInstanceUVs.InsertChannel(UVChannelIndex)
2349 Возвращает true
```

<a id="sym-1576650"></a>

## FStaticMeshOperations::RemoveUVChannel

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2352 · function

```
bool FStaticMeshOperations::RemoveUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

AST · строки 2352–2369

```
2354 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
2355 Если (VertexInstanceUVs.GetNumChannels() == 1)
2357   Вызывает UE_LOGF(LogStaticMeshOperations, Error, "RemoveUVChannel: Cannot remove UV channel. There must be at least one channel.")
2358   Возвращает false
2361 Если (UVChannelIndex < 0 || UVChannelIndex >= VertexInstanceUVs.GetNumChannels())
2363   Вызывает UE_LOGF(LogStaticMeshOperations, Error, "RemoveUVChannel: Cannot remove UV channel. Given UV channel index %d is out of bounds.", UVChannelIndex)
2364   Возвращает false
2367 Вызывает VertexInstanceUVs.RemoveChannel(UVChannelIndex)
2368 Возвращает true
```

<a id="sym-1576651"></a>

## FStaticMeshOperations::GeneratePlanarUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2371 · function

```
void FStaticMeshOperations::GeneratePlanarUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

AST · строки 2371–2398

```
2374 Объявляет — FVector U = FVector::UpVector;
2375 Объявляет — FVector V = FVector::RightVector;
2377 Объявляет — TMeshAttributesConstRef<FVertexID, FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
2379 Вызывает OutTexCoords.Reserve(MeshDescription.VertexInstances().Num())
2381 Объявляет — FVector Size(Params.Size * Params.Scale);
2382 Объявляет — FVector Offset = Params.Position - Size / 2.f;
2384 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
2386   Объявляет — const FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(VertexInstanceID);
2387   Объявляет — FVector Vertex(VertexPositions[VertexID]);
2390   Записывает в Vertex значение Params.Rotation.RotateVector(Vertex)
2391   Обновляет Vertex операцией -= с Offset
2392   Обновляет Vertex операцией /= с Size
2394   Объявляет — float UCoord = FVector::DotProduct(Vertex, U) * Params.UVTile.X;
2395   Объявляет — float VCoord = FVector::DotProduct(Vertex, V) * Params.UVTile.Y;
2396   Вызывает OutTexCoords.Add(VertexInstanceID, FVector2D(UCoord, VCoord))
```

<a id="sym-1576652"></a>

## FStaticMeshOperations::GenerateCylindricalUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2400 · function

```
void FStaticMeshOperations::GenerateCylindricalUV(FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

AST · строки 2400–2477

```
2402 Объявляет — FVector3f Size(Params.Size * Params.Scale);
2403 Объявляет — FVector3f Offset(Params.Position);
2406 Объявляет — FVector3f V = FVector3f::ForwardVector;
2407 Обновляет Offset.X операцией -= с Size.X / 2.f
2409 Объявляет — TMeshAttributesConstRef<FVertexID, FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
2411 Вызывает OutTexCoords.Reserve(MeshDescription.VertexInstances().Num())
2413 Объявляет — const float AngleOffset = PI;
2415 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
2417   Объявляет — const FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(VertexInstanceID);
2418   Объявляет — FVector3f Vertex = VertexPositions[VertexID];
2421   Записывает в Vertex значение FVector3f(Params.Rotation.RotateVector(FVector3d(Vertex)))
2422   Обновляет Vertex операцией -= с Offset
2423   Обновляет Vertex операцией /= с Size
2425   Объявляет — float Angle = FMath::Atan2(Vertex.Z, Vertex.Y);
2427   Обновляет Angle операцией += с AngleOffset
2428   Обновляет Angle операцией *= с Params.UVTile.X
2430   Объявляет — float UCoord = Angle / (2 * PI);
2431   Объявляет — float VCoord = FVector3f::DotProduct(Vertex, V) * Params.UVTile.Y;
2433   Вызывает OutTexCoords.Add(VertexInstanceID, FVector2D(UCoord, VCoord))
2437 Перебор — for (const FPolygonID PolygonID : MeshDescription.Polygons().GetElementIDs())
2439   Объявляет — TArray<FVertexInstanceID, TInlineAllocator<4>> VertexInstances = MeshDescription.GetPolygonVertexInstances<TInlineAllocator<4>>(PolygonID);
2440   Объявляет — int32 NumInstances = VertexInstances.Num();
2441   Если (NumInstances >= 2)
2443     Цикл — for (int32 StartIndex = 0; StartIndex < NumInstances; ++StartIndex)
2445       Объявляет — int32 EndIndex = StartIndex + 1;
2446       Если (EndIndex >= NumInstances)
2448         Записывает в EndIndex значение EndIndex % NumInstances
2451       Объявляет — const FVector2D& StartUV = OutTexCoords[VertexInstances[StartIndex]];
2452       Объявляет — FVector2D& EndUV = OutTexCoords[VertexInstances[EndIndex]];
2455       Объявляет — float Threshold = 0.5f / Params.UVTile.X;
2456       Если (FMath::Abs(EndUV.X - StartUV.X) > Threshold)
2459         Если (EndUV.X > Threshold)
2461           Если (EndUV.X >= 1.f)
2463             Обновляет EndUV.X операцией -= с 1.f
2466         Иначе
2468           Если (EndUV.X <= 0)
2470             Обновляет EndUV.X операцией += с 1.f
```

<a id="sym-1576653"></a>

## FStaticMeshOperations::GenerateBoxUV

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2479 · function

```
void FStaticMeshOperations::GenerateBoxUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

AST · строки 2479–2557

```
2481 Объявляет — FVector3f Size(Params.Size * Params.Scale);
2482 Объявляет — FVector3f HalfSize = Size / 2.0f;
2484 Объявляет — TMeshAttributesConstRef<FVertexID, FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
2486 Вызывает OutTexCoords.Reserve(MeshDescription.VertexInstances().Num())
2489 Объявляет — TArray<TPair<FVector3f, FVector3f>> PlaneUVs;
2490 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::ForwardVector, FVector3f::RightVector))
2491 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::BackwardVector, FVector3f::RightVector))
2492 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::ForwardVector, FVector3f::DownVector))
2493 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::BackwardVector, FVector3f::DownVector))
2494 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::LeftVector, FVector3f::DownVector))
2495 Вызывает PlaneUVs.Add(TPair<FVector3f, FVector3f>(FVector3f::RightVector, FVector3f::DownVector))
2497 Объявляет — TArray<FPlane4f> BoxPlanes;
2498 Объявляет — const FVector3f Center(Params.Position);
2500 Вызывает BoxPlanes.Add(FPlane4f(Center + FVector3f(0, 0, HalfSize.Z), FVector3f::UpVector))
2501 Вызывает BoxPlanes.Add(FPlane4f(Center - FVector3f(0, 0, HalfSize.Z), FVector3f::DownVector))
2502 Вызывает BoxPlanes.Add(FPlane4f(Center + FVector3f(0, HalfSize.Y, 0), FVector3f::RightVector))
2503 Вызывает BoxPlanes.Add(FPlane4f(Center - FVector3f(0, HalfSize.Y, 0), FVector3f::LeftVector))
2504 Вызывает BoxPlanes.Add(FPlane4f(Center + FVector3f(HalfSize.X, 0, 0), FVector3f::ForwardVector))
2505 Вызывает BoxPlanes.Add(FPlane4f(Center - FVector3f(HalfSize.X, 0, 0), FVector3f::BackwardVector))
2508 Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
2510   Объявляет — TArrayView<const FVertexID> Vertices = MeshDescription.GetTriangleVertices(TriangleID);
2511   Объявляет — TArrayView<const FVertexInstanceID> VertexInstances = MeshDescription.GetTriangleVertexInstances(TriangleID);
2513   Объявляет — FVector3f Vertex0 = VertexPositions[Vertices[0]];
2514   Объявляет — FVector3f Vertex1 = VertexPositions[Vertices[1]];
2515   Объявляет — FVector3f Vertex2 = VertexPositions[Vertices[2]];
2517   Объявляет — FPlane4f PolygonPlane(Vertex0, Vertex2, Vertex1);
2521   Объявляет — float MaxProj = 0.f;
2522   Объявляет — int32 BestPlaneIndex = 0;
2523   Цикл — for (int32 Index = 0; Index < BoxPlanes.Num(); ++Index)
2525     Объявляет — float Proj = FVector3f::DotProduct(BoxPlanes[Index], PolygonPlane);
2526     Если (Proj > MaxProj)
2528       Записывает в MaxProj значение Proj
2529       Записывает в BestPlaneIndex значение Index
2533   Объявляет — FVector3f U = PlaneUVs[BestPlaneIndex].Key;
2534   Объявляет — FVector3f V = PlaneUVs[BestPlaneIndex].Value;
2535   Объявляет — FVector3f Offset = FVector3f(Params.Position) - HalfSize * (U + V);
2537   Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexInstances)
2539     Объявляет — const FVertexID VertexID = MeshDescription.GetVertexInstanceVertex(VertexInstanceID);
2540     Объявляет — FVector3f Vertex = VertexPositions[VertexID];
2543     Записывает в Vertex значение FVector3f(Params.Rotation.RotateVector(FVector3d(Vertex)))
2544     Обновляет Vertex операцией -= с Offset
2547     Записывает в Vertex.X значение FMath::IsNearlyZero(Size.X) ? 0.0f : Vertex.X / Size.X
2548     Записывает в Vertex.Y значение FMath::IsNearlyZero(Size.Y) ? 0.0f : Vertex.Y / Size.Y
2549     Записывает в Vertex.Z значение FMath::IsNearlyZero(Size.Z) ? 0.0f : Vertex.Z / Size.Z
2551     Объявляет — float UCoord = FVector3f::DotProduct(Vertex, U) * Params.UVTile.X;
2552     Объявляет — float VCoord = FVector3f::DotProduct(Vertex, V) * Params.UVTile.Y;
2554     Вызывает OutTexCoords.Add(VertexInstanceID, FVector2D(UCoord, VCoord))
```

<a id="sym-1576654"></a>

## FStaticMeshOperations::SwapPolygonPolygonGroup

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2559 · function

```
void FStaticMeshOperations::SwapPolygonPolygonGroup(FMeshDescription & MeshDescription,int32 SectionIndex,int32 TriangleIndexStart,int32 TriangleIndexEnd,bool bRemoveEmptyPolygonGroup)
```

AST · строки 2559–2602

```
2561 Объявляет — int32 TriangleIndex = 0;
2562 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupNames = MeshDescription.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
2564 Объявляет — FPolygonGroupID TargetPolygonGroupID(SectionIndex);
2565 Если (!bRemoveEmptyPolygonGroup)
2567   Цикл с условием — while (!MeshDescription.PolygonGroups().IsValid(TargetPolygonGroupID))
2569     Записывает в TargetPolygonGroupID значение MeshDescription.CreatePolygonGroup()
2570     Записывает в PolygonGroupNames[TargetPolygonGroupID] значение FName(*(TEXT("SwapPolygonMaterialSlotName_") + FString::FromInt(TargetPolygonGroupID.GetValue())))
2571     Записывает в TargetPolygonGroupID значение FPolygonGroupID(SectionIndex)
2574 Иначе
2577   Если (!MeshDescription.PolygonGroups().IsValid(TargetPolygonGroupID))
2579     Записывает в TargetPolygonGroupID значение MeshDescription.CreatePolygonGroup()
2580     Записывает в PolygonGroupNames[TargetPolygonGroupID] значение FName(*(TEXT("SwapPolygonMaterialSlotName_") + FString::FromInt(TargetPolygonGroupID.GetValue())))
2584 Перебор — for (const FPolygonID PolygonID : MeshDescription.Polygons().GetElementIDs())
2586   Объявляет — int32 TriangleCount = MeshDescription.GetPolygonTriangles(PolygonID).Num();
2587   Если (TriangleIndex >= TriangleIndexStart && TriangleIndex < TriangleIndexEnd)
2589     Вызывает check(TriangleIndex + (TriangleCount - 1) < TriangleIndexEnd)
2590     Объявляет — FPolygonGroupID OldpolygonGroupID = MeshDescription.GetPolygonPolygonGroup(PolygonID);
2591     Если (OldpolygonGroupID != TargetPolygonGroupID)
2593       Вызывает MeshDescription.SetPolygonPolygonGroup(PolygonID, TargetPolygonGroupID)
2594       Если (bRemoveEmptyPolygonGroup && MeshDescription.GetPolygonGroupPolygonIDs(OldpolygonGroupID).Num() < 1)
2596         Вызывает MeshDescription.DeletePolygonGroup(OldpolygonGroupID)
2600   Обновляет TriangleIndex операцией += с TriangleCount
```

<a id="sym-1576655"></a>

## FStaticMeshOperations::HasVertexColor

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2604 · function

```
bool FStaticMeshOperations::HasVertexColor(const FMeshDescription & MeshDescription)
```

AST · строки 2604–2618

```
2606 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color);
2607 Объявляет — bool bHasVertexColor = false;
2608 Объявляет — FVector4f WhiteColor(FLinearColor::White);
2609 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
2611   Если (VertexInstanceColors[VertexInstanceID] != WhiteColor)
2613     Записывает в bHasVertexColor значение true
2614     Выходит из ближайшего цикла или switch — break;
2617 Возвращает bHasVertexColor
```

<a id="sym-1576656"></a>

## FStaticMeshOperations::BuildWeldedVertexIDRemap

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2620 · function

```
void FStaticMeshOperations::BuildWeldedVertexIDRemap(const FMeshDescription & MeshDescription,const float WeldingThreshold,TMap<FVertexID,FVertexID> & OutVertexIDRemap)
```

AST · строки 2620–2663

```
2622 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription.GetVertexPositions();
2624 Объявляет — int32 NumVertex = MeshDescription.Vertices().Num();
2625 Вызывает OutVertexIDRemap.Reserve(NumVertex)
2628 Объявляет — TArray<MeshDescriptionOperationNamespace::FIndexAndZ> VertIndexAndZ;
2629 Вызывает VertIndexAndZ.Reserve(NumVertex)
2631 Перебор — for (const FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
2633   Вызывает VertIndexAndZ.Emplace(VertexID.GetValue(), VertexPositions[VertexID])
2637 Вызывает VertIndexAndZ.Sort(MeshDescriptionOperationNamespace::FCompareIndexAndZ())
2640 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
2642   Объявляет — FVertexID Index_i = FVertexID(VertIndexAndZ[i].Index);
2643   Если (OutVertexIDRemap.Contains(Index_i))
2645     Переходит к следующей итерации — continue;
2647   Записывает в OutVertexIDRemap.FindOrAdd(Index_i) значение Index_i
2649   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
2651     Если (FMath::Abs(VertIndexAndZ[j].Z - VertIndexAndZ[i].Z) > WeldingThreshold)
2652       Выходит из ближайшего цикла или switch — break;
2654     Объявляет — const FVector3f& PositionA = *(VertIndexAndZ[i].OriginalVector);
2655     Объявляет — const FVector3f& PositionB = *(VertIndexAndZ[j].OriginalVector);
2657     Если (PositionA.Equals(PositionB, WeldingThreshold))
2659       Записывает в OutVertexIDRemap.FindOrAdd(FVertexID(VertIndexAndZ[j].Index)) значение Index_i
```

<a id="sym-1576657"></a>

## FStaticMeshOperations::ComputeSHAHash

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2665 · function

```
FSHAHash FStaticMeshOperations::ComputeSHAHash(const FMeshDescription & MeshDescription,bool bSkipTransientAttributes)
```

AST · строки 2665–2711

```
2667 Объявляет — FSHA1 HashState;
2668 Объявляет — TArray< FName > AttributesNames;
2670 Объявляет — auto HashAttributeSet = [&AttributesNames, &HashState, bSkipTransientAttributes](const auto& AttributeSet) { AttributesNames.Reset(); if (!bSkipTransientAttributes) { AttributeSet.GetAttributeNames(AttributesNames); } else { AttributeSet.ForEach([&AttributesNames](const FName AttributeName, auto AttributesRef) { bool bIsTransient = (AttributesRef.GetFlags() & EMeshAttributeFlags::Transient) != EMeshAttributeFlags::None; if (!bIsTransient) { AttributesNames.Add(AttributeName); } }); } AttributesNames.Sort(FNameLexicalLess()); for (FName AttributeName : AttributesNames) { uint32 AttributeHash = AttributeSet.GetHash(AttributeName); HashState.Update((uint8*)&AttributeHash, sizeof(AttributeHash)); } };
2699 Вызывает HashAttributeSet(MeshDescription.VertexAttributes())
2700 Вызывает HashAttributeSet(MeshDescription.VertexInstanceAttributes())
2701 Вызывает HashAttributeSet(MeshDescription.EdgeAttributes())
2702 Вызывает HashAttributeSet(MeshDescription.PolygonAttributes())
2703 Вызывает HashAttributeSet(MeshDescription.PolygonGroupAttributes())
2705 Объявляет — FSHAHash OutHash;
2707 Вызывает HashState.Final()
2708 Вызывает HashState.GetHash(&OutHash.Hash[0])
2710 Возвращает OutHash
```

<a id="sym-1576658"></a>

## FStaticMeshOperations::ComputeSHAHash::__anon2fe41cf40502

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2671 · function

```
FStaticMeshOperations::ComputeSHAHash::__anon2fe41cf40502(const auto& AttributeSet)
```

Лямбда AST · строки 2671–2697

```
2670 Захват лямбды — [&AttributesNames, &HashState, bSkipTransientAttributes]
2672 Вызывает AttributesNames.Reset()
2674 Если (!bSkipTransientAttributes)
2676   Вызывает AttributeSet.GetAttributeNames(AttributesNames)
2678 Иначе
2680   Вызывает AttributeSet.ForEach([&AttributesNames](const FName AttributeName, auto AttributesRef) { bool bIsTransient = (AttributesRef.GetFlags() & EMeshAttributeFlags::Transient) != EMeshAttributeFlags::None; if (!bIsTransient) { AttributesNames.Add(AttributeName); } })
2690 Вызывает AttributesNames.Sort(FNameLexicalLess())
2692 Перебор — for (FName AttributeName : AttributesNames)
2694   Объявляет — uint32 AttributeHash = AttributeSet.GetHash(AttributeName);
2695   Вызывает HashState.Update((uint8*)&AttributeHash, sizeof(AttributeHash))
```

<a id="sym-1576659"></a>

## FStaticMeshOperations::ComputeSHAHash::__anon2fe41cf40502::__anon2fe41cf40602

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2681 · function

```
FStaticMeshOperations::ComputeSHAHash::__anon2fe41cf40502::__anon2fe41cf40602(const FName AttributeName, auto AttributesRef)
```

Лямбда AST · строки 2681–2687

```
2680 Захват лямбды — [&AttributesNames]
2682 Объявляет — bool bIsTransient = (AttributesRef.GetFlags() & EMeshAttributeFlags::Transient) != EMeshAttributeFlags::None;
2683 Если (!bIsTransient)
2685   Вызывает AttributesNames.Add(AttributeName)
```

<a id="sym-1576660"></a>

## FStaticMeshOperations::FlipPolygons

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2713 · function

```
void FStaticMeshOperations::FlipPolygons(FMeshDescription & MeshDescription)
```

AST · строки 2713–2736

```
2715 Объявляет — TSet<FVertexInstanceID> VertexInstanceIDs;
2716 Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
2718   Объявляет — TArrayView<const FVertexInstanceID> TriVertInstances = MeshDescription.GetTriangleVertexInstances(TriangleID);
2719   Перебор — for (const FVertexInstanceID TriVertInstance : TriVertInstances)
2721     Вызывает VertexInstanceIDs.Add(TriVertInstance)
2723   Вызывает MeshDescription.ReverseTriangleFacing(TriangleID)
2727 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexNormals = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
2728 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexTangents = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
2730 Перебор — for (const FVertexInstanceID VertexInstanceID : VertexInstanceIDs)
2733   Обновляет VertexNormals[VertexInstanceID] операцией *= с -1.0f
2734   Обновляет VertexTangents[VertexInstanceID] операцией *= с -1.0f
```

<a id="sym-1576661"></a>

## FStaticMeshOperations::ApplyTransform

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2738 · function

```
void FStaticMeshOperations::ApplyTransform(FMeshDescription & MeshDescription,const FTransform & Transform,bool bApplyCorrectNormalTransform)
```

AST · строки 2738–2741

```
2740 Вызывает ApplyTransform(MeshDescription, Transform.ToMatrixWithScale(), bApplyCorrectNormalTransform)
```

<a id="sym-1576662"></a>

## FStaticMeshOperations::ApplyTransform

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2743 · function

```
void FStaticMeshOperations::ApplyTransform(FMeshDescription & MeshDescription,const FMatrix & Transform,bool bApplyCorrectNormalTransform)
```

AST с фрагментами · строки 2743–2793

```
2745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::ApplyTransform)
2747 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshDescription.VertexAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Vertex::Position);
2748 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal);
2749 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent);
2750 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = MeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign);
2752 Перебор — for (const FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
2754   Записывает в VertexPositions[VertexID] значение FVector4f(Transform.TransformPosition(FVector3d(VertexPositions[VertexID])))
2757 Объявляет — const bool bIsMirrored = Transform.Determinant() < 0.f;
2758 Объявляет — const float MulBy = bIsMirrored ? -1.f : 1.f;
2760 Объявляет — FMatrix NormalsTransform, TangentsTransform;
2761 Если (bApplyCorrectNormalTransform)
2765   Записывает в NormalsTransform значение Transform.TransposeAdjoint() * (double)MulBy
2767   Записывает в TangentsTransform значение Transform
2769 Иначе
2772   Записывает в NormalsTransform значение Transform
2773   Вызывает NormalsTransform.RemoveScaling()
2774   Записывает в TangentsTransform значение NormalsTransform
2777 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
2779   Объявляет — FVector3f Tangent = VertexInstanceTangents[VertexInstanceID];
2780   Объявляет — FVector3f Normal = VertexInstanceNormals[VertexInstanceID];
2782   Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)FVector(TangentsTransform.TransformVector((FVector)Tangent).GetSafeNormal())
2783   Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)FVector(NormalsTransform.TransformVector((FVector)Normal).GetSafeNormal())
2785   Объявляет — float BinormalSign = VertexInstanceBinormalSigns[VertexInstanceID];
2786   Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение BinormalSign * MulBy
2789 Если (bIsMirrored)
2791   Вызывает MeshDescription.ReverseAllPolygonFacing()
```

<a id="sym-1576663"></a>

## UE::Private::FPrivateVertexInfo::Validate

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2806 · function

```
void UE::Private::FPrivateVertexInfo::Validate()
```

AST · строки 2806–2815

```
2808 Вызывает Normal.Normalize()
2809 Обновляет Tangents[0] операцией -= с (Tangents[0] | Normal) * Normal
2810 Вызывает Tangents[0].Normalize()
2811 Обновляет Tangents[1] операцией -= с (Tangents[1] | Normal) * Normal
2812 Обновляет Tangents[1] операцией -= с (Tangents[1] | Tangents[0]) * Tangents[0]
2813 Вызывает Tangents[1].Normalize()
2814 Записывает в Color значение Color.GetClamped()
```

<a id="sym-1576664"></a>

## UE::Private::FPrivateVertexInfo::Equals

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2817 · function

```
bool UE::Private::FPrivateVertexInfo::Equals(const FPrivateVertexInfo & Other) const
```

AST · строки 2817–2839

```
2819 Объявляет — constexpr float UVEpsilon = 1.0f / 1024.0f;
2820 Если (!Position.Equals(Other.Position, UE_THRESH_POINTS_ARE_SAME) || !Tangents[0].Equals(Other.Tangents[0], UE_THRESH_NORMALS_ARE_SAME) || !Tangents[1].Equals(Other.Tangents[1], UE_THRESH_NORMALS_ARE_SAME) || !Normal.Equals(Other.Normal, UE_THRESH_NORMALS_ARE_SAME) || !Color.Equals(Other.Color))
2826   Возвращает false
2830 Цикл — for (int32 UVIndex = 0; UVIndex < MAX_MESH_TEXTURE_COORDS_MD; UVIndex++)
2832   Если (!TexCoords[UVIndex].Equals(Other.TexCoords[UVIndex], UVEpsilon))
2834     Возвращает false
2838 Возвращает true
```

<a id="sym-1576665"></a>

## FStaticMeshOperations::GetUniqueVertexCount

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2843 · function

```
int32 FStaticMeshOperations::GetUniqueVertexCount(const FMeshDescription & MeshDescription)
```

AST · строки 2843–2848

```
2845 Объявляет — FOverlappingCorners OverlappingCorners;
2846 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, MeshDescription, UE_THRESH_POINTS_ARE_SAME)
2847 Возвращает GetUniqueVertexCount(MeshDescription, OverlappingCorners)
```

<a id="sym-1576666"></a>

## FStaticMeshOperations::GetUniqueVertexCount

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2850 · function

```
int32 FStaticMeshOperations::GetUniqueVertexCount(const FMeshDescription & MeshDescription,const FOverlappingCorners & OverlappingCorners)
```

AST · строки 2850–2957

```
2852 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshOperations::GetUniqueVertexCount)
2854 Объявляет — constexpr uint32 NumTexCoords = MAX_MESH_TEXTURE_COORDS_MD;
2855 Объявляет — TArray< UE::Private::FPrivateVertexInfo > Verts;
2856 Вызывает Verts.Reserve(MeshDescription.Vertices().Num())
2857 Объявляет — TMap< int32, int32 > VertsMap;
2858 Объявляет — int32 NumFaces = MeshDescription.Triangles().Num();
2859 Объявляет — int32 NumWedges = NumFaces * 3;
2860 Объявляет — const FStaticMeshConstAttributes MeshAttribute(MeshDescription);
2861 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshAttribute.GetVertexPositions();
2862 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexNormals = MeshAttribute.GetVertexInstanceNormals();
2863 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexTangents = MeshAttribute.GetVertexInstanceTangents();
2864 Объявляет — TVertexInstanceAttributesConstRef<float> VertexBinormalSigns = MeshAttribute.GetVertexInstanceBinormalSigns();
2865 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexColors = MeshAttribute.GetVertexInstanceColors();
2866 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexUVs = MeshAttribute.GetVertexInstanceUVs();
2868 Объявляет — int32 WedgeIndex = 0;
2869 Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
2871   Объявляет — TArrayView<const FVertexID> VertexIDs = MeshDescription.GetTriangleVertices(TriangleID);
2873   Объявляет — FVector3f CornerPositions[3];
2874   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert)
2876     Объявляет — const FVertexID VertexID = VertexIDs[TriVert];
2877     Записывает в CornerPositions[TriVert] значение VertexPositions[VertexID]
2881   Если (CornerPositions[0].Equals(CornerPositions[1], UE_THRESH_POINTS_ARE_SAME) || CornerPositions[0].Equals(CornerPositions[2], UE_THRESH_POINTS_ARE_SAME) || CornerPositions[1].Equals(CornerPositions[2], UE_THRESH_POINTS_ARE_SAME))
2885     Обновляет WedgeIndex операцией += с 3
2886     Переходит к следующей итерации — continue;
2889   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert, ++WedgeIndex)
2891     Объявляет — const FVertexInstanceID VertexInstanceID = MeshDescription.GetTriangleVertexInstance(TriangleID, TriVert);
2892     Объявляет — const FVector3f& VertexPosition = CornerPositions[TriVert];
2893     Объявляет — UE::Private::FPrivateVertexInfo NewVert;
2894     Записывает в NewVert.Position значение CornerPositions[TriVert]
2895     Записывает в NewVert.Tangents[0] значение VertexTangents[VertexInstanceID]
2896     Записывает в NewVert.Normal значение VertexNormals[VertexInstanceID]
2897     Записывает в NewVert.Tangents[1] значение FVector3f(0.0f)
2898     Если (!NewVert.Normal.IsNearlyZero(SMALL_NUMBER) && !NewVert.Tangents[0].IsNearlyZero(SMALL_NUMBER))
2900       Записывает в NewVert.Tangents[1] значение FVector3f::CrossProduct(NewVert.Normal, NewVert.Tangents[0]).GetSafeNormal() * VertexBinormalSigns[VertexInstanceID]
2904     Записывает в NewVert.Tangents[0] значение NewVert.Tangents[0].ContainsNaN() ? FVector3f::ZeroVector : NewVert.Tangents[0]
2905     Записывает в NewVert.Tangents[1] значение NewVert.Tangents[1].ContainsNaN() ? FVector3f::ZeroVector : NewVert.Tangents[1]
2906     Записывает в NewVert.Normal значение NewVert.Normal.ContainsNaN() ? FVector3f::ZeroVector : NewVert.Normal
2907     Записывает в NewVert.Color значение FLinearColor(VertexColors[VertexInstanceID])
2909     Цикл — for (int32 UVIndex = 0; UVIndex < NumTexCoords; UVIndex++)
2911       Если (UVIndex < VertexUVs.GetNumChannels())
2913         Записывает в NewVert.TexCoords[UVIndex] значение VertexUVs.Get(VertexInstanceID, UVIndex)
2915       Иначе
2917         Записывает в NewVert.TexCoords[UVIndex] значение FVector2f::ZeroVector
2922     Вызывает NewVert.Validate()
2926     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(WedgeIndex);
2928     Объявляет — int32 Index = INDEX_NONE;
2929     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
2931       Если (DupVerts[k] >= WedgeIndex)
2934         Выходит из ближайшего цикла или switch — break;
2937       Объявляет — int32* Location = VertsMap.Find(DupVerts[k]);
2938       Если (Location)
2940         Объявляет — UE::Private::FPrivateVertexInfo& FoundVert = Verts[*Location];
2942         Если (NewVert.Equals(FoundVert))
2944           Записывает в Index значение *Location
2945           Выходит из ближайшего цикла или switch — break;
2949     Если (Index == INDEX_NONE)
2951       Записывает в Index значение Verts.Add(NewVert)
2952       Вызывает VertsMap.Add(WedgeIndex, Index)
2956 Возвращает Verts.Num()
```

<a id="sym-1576667"></a>

## FStaticMeshOperations::ReorderMeshDescriptionPolygonGroups

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 2959 · function

```
void FStaticMeshOperations::ReorderMeshDescriptionPolygonGroups(const FMeshDescription & SourceMeshDescription,FMeshDescription & DestinationMeshDescription,TOptional<const FString> DestinationUnmatchMaterialName_Msg,TOptional<const FString> DestinationPolygonGroupCountDifferFromSource_Msg)
```

AST · строки 2959–3060

```
2964 Если (SourceMeshDescription.IsEmpty() || DestinationMeshDescription.IsEmpty() || DestinationMeshDescription.PolygonGroups().Num() <= 1)
2967   Завершает вызов без значения
2971 Если (DestinationMeshDescription.PolygonGroups().Num() != SourceMeshDescription.PolygonGroups().Num())
2973   Если (DestinationPolygonGroupCountDifferFromSource_Msg.IsSet())
2975     Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "%ls", *DestinationPolygonGroupCountDifferFromSource_Msg.GetValue())
2977   Завершает вызов без значения
2980 Объявляет — FStaticMeshConstAttributes SourceAttribute(SourceMeshDescription);
2981 Объявляет — TPolygonGroupAttributesConstRef<FName> SourceMaterialSlotNameAttribute = SourceAttribute.GetPolygonGroupMaterialSlotNames();
2982 Объявляет — FStaticMeshAttributes DestinationAttribute(DestinationMeshDescription);
2983 Объявляет — TPolygonGroupAttributesConstRef<FName> DestinationMaterialSlotNameAttribute = DestinationAttribute.GetPolygonGroupMaterialSlotNames();
2984 Объявляет — TMap<FPolygonGroupID, FPolygonGroupID> MatchPolygonGroupsDestSource;
2985 Объявляет — TMap<FPolygonGroupID, bool> SourceMaterialMatched;
2986 Вызывает SourceMaterialMatched.Reserve(SourceMaterialSlotNameAttribute.GetNumElements())
2987 Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMeshDescription.PolygonGroups().GetElementIDs())
2989   Вызывает SourceMaterialMatched.Add(SourcePolygonGroupID, false)
2991 Объявляет — TMap<FPolygonGroupID, bool> DestinationMaterialMatched;
2992 Вызывает DestinationMaterialMatched.Reserve(DestinationMaterialSlotNameAttribute.GetNumElements())
2993 Перебор — for (FPolygonGroupID DestinationPolygonGroupID : DestinationMeshDescription.PolygonGroups().GetElementIDs())
2995   Вызывает DestinationMaterialMatched.Add(DestinationPolygonGroupID, false)
2999 Перебор — for (TPair<FPolygonGroupID, bool>& DestinationMatched : DestinationMaterialMatched)
3001   Объявляет — const FName MaterialNameToMatch = DestinationMaterialSlotNameAttribute[DestinationMatched.Key];
3002   Объявляет — FPolygonGroupID MatchPolygonGroupID = INDEX_NONE;
3003   Перебор — for (TPair<FPolygonGroupID, bool>& SourceMatched : SourceMaterialMatched)
3005     Если (SourceMatched.Value)
3007       Переходит к следующей итерации — continue;
3009     Если (SourceMaterialSlotNameAttribute[SourceMatched.Key] == MaterialNameToMatch)
3012       Записывает в MatchPolygonGroupID значение SourceMatched.Key
3013       Записывает в SourceMatched.Value значение true
3014       Записывает в DestinationMatched.Value значение true
3015       Выходит из ближайшего цикла или switch — break;
3018   Если (MatchPolygonGroupID != INDEX_NONE)
3020     Записывает в MatchPolygonGroupsDestSource.FindOrAdd(DestinationMatched.Key) значение MatchPolygonGroupID
3024 Если (MatchPolygonGroupsDestSource.Num() < DestinationMaterialMatched.Num() && DestinationUnmatchMaterialName_Msg.IsSet())
3026   Вызывает UE_LOGF(LogStaticMeshOperations, Warning, "%ls", *DestinationUnmatchMaterialName_Msg.GetValue())
3030 Перебор — for (TPair<FPolygonGroupID, bool>& DestinationMatched : DestinationMaterialMatched)
3032   Если (DestinationMatched.Value)
3035     Переходит к следующей итерации — continue;
3039   Перебор — for (TPair<FPolygonGroupID, bool>& SourceMatched : SourceMaterialMatched)
3041     Если (SourceMatched.Value)
3044       Переходит к следующей итерации — continue;
3047     Записывает в MatchPolygonGroupsDestSource.FindOrAdd(DestinationMatched.Key) значение SourceMatched.Key
3048     Записывает в DestinationMatched.Value значение true
3049     Записывает в SourceMatched.Value значение true
3050     Выходит из ближайшего цикла или switch — break;
3055 Если (ensure(MatchPolygonGroupsDestSource.Num() == DestinationMaterialMatched.Num()))
3058   Вызывает DestinationMeshDescription.RemapPolygonGroups(MatchPolygonGroupsDestSource)
```

<a id="sym-1576668"></a>

## FStaticMeshOperations::ValidateAndFixData

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 3062 · function

```
bool FStaticMeshOperations::ValidateAndFixData(FMeshDescription & MeshDescription,const FString & DebugName)
```

AST · строки 3062–3140

```
3064 Объявляет — bool bHasInvalidPositions = false;
3065 Объявляет — bool bHasInvalidTangentSpaces = false;
3066 Объявляет — bool bHasInvalidUVs = false;
3067 Объявляет — bool bHasInvalidVertexColors = false;
3069 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
3071 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
3072 Перебор — for (const FVertexID VertexID : MeshDescription.Vertices().GetElementIDs())
3074   Если (VertexPositions[VertexID].ContainsNaN())
3076     Записывает в bHasInvalidPositions значение true
3077     Записывает в VertexPositions[VertexID] значение FVector3f::ZeroVector
3080 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
3081 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
3082 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
3083 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
3084 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
3085 Объявляет — const int32 NumUVs = VertexInstanceUVs.GetNumChannels();
3086 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
3088   Если (VertexInstanceNormals[VertexInstanceID].ContainsNaN())
3090     Записывает в bHasInvalidTangentSpaces значение true
3091     Записывает в VertexInstanceNormals[VertexInstanceID] значение FVector3f::Zero()
3093   Если (VertexInstanceTangents[VertexInstanceID].ContainsNaN())
3095     Записывает в bHasInvalidTangentSpaces значение true
3096     Записывает в VertexInstanceTangents[VertexInstanceID] значение FVector3f::Zero()
3098   Если (FMath::IsNaN(VertexInstanceBinormalSigns[VertexInstanceID]))
3100     Записывает в bHasInvalidTangentSpaces значение true
3101     Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение 0.0f
3104   Цикл — for (int32 UVIndex = 0; UVIndex < NumUVs; UVIndex++)
3106     Если (VertexInstanceUVs.Get(VertexInstanceID, UVIndex).ContainsNaN())
3108       Записывает в bHasInvalidUVs значение true
3109       Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVIndex, FVector2f::Zero())
3112   Если (VertexInstanceColors[VertexInstanceID].ContainsNaN())
3114     Записывает в bHasInvalidVertexColors значение true
3115     Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f::One()
3119 Если (!DebugName.IsEmpty())
3121   Если (bHasInvalidPositions)
3123     Вызывает UE_LOGF(LogStaticMeshOperations, Display, "Mesh %ls has NaNs in it's vertex positions! Offending positions are set to zero.", *DebugName)
3125   Если (bHasInvalidTangentSpaces)
3127     Вызывает UE_LOGF(LogStaticMeshOperations, Display, "Mesh %ls has NaNs in it's vertex instance tangent space! Offending tangents are set to zero.", *DebugName)
3129   Если (bHasInvalidUVs)
3131     Вызывает UE_LOGF(LogStaticMeshOperations, Display, "Mesh %ls has NaNs in it's vertex instance uvs! Offending uvs are set to zero.", *DebugName)
3133   Если (bHasInvalidVertexColors)
3135     Вызывает UE_LOGF(LogStaticMeshOperations, Display, "Mesh %ls has NaNs in it's vertex instance colors! Offending colors are set to white.", *DebugName)
3139 Возвращает !bHasInvalidPositions && !bHasInvalidTangentSpaces && !bHasInvalidUVs && !bHasInvalidVertexColors
```

<a id="sym-1576669"></a>

## FStaticMeshOperations::ComputeMeshArea

Source/Runtime/StaticMeshDescription/Private/StaticMeshOperations.cpp, строка 3142 · function

```
float FStaticMeshOperations::ComputeMeshArea(const FMeshDescription & InMeshDescription)
```

AST · строки 3142–3157

```
3144 Объявляет — float AreaSum = 0.0f;
3146 Перебор — for (FTriangleID TriangleID: InMeshDescription.Triangles().GetElementIDs())
3148   Объявляет — TArrayView<const FVertexID> TriangleVertices = InMeshDescription.GetTriangleVertices(TriangleID);
3149   Объявляет — const FVector3f& PointA = InMeshDescription.GetVertexPosition(TriangleVertices[0]);
3150   Объявляет — const FVector3f& PointB = InMeshDescription.GetVertexPosition(TriangleVertices[1]);
3151   Объявляет — const FVector3f& PointC = InMeshDescription.GetVertexPosition(TriangleVertices[2]);
3153   Обновляет AreaSum операцией += с TriangleUtilities::ComputeTriangleArea(PointA, PointB, PointC)
3156 Возвращает AreaSum
```

<a id="sym-1576670"></a>

## FStaticMeshAttributes::FStaticMeshAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 57 · function

```
FStaticMeshAttributes::FStaticMeshAttributes(FMeshDescription & InMeshDescription)
```

AST · строки 57–59

```
58 Инициализирует — : FMeshAttributes(InMeshDescription)
59 Пустое тело функции.
```

<a id="sym-1576671"></a>

## FStaticMeshAttributes::Register

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 61 · prototype

```
void FStaticMeshAttributes::Register(bool bKeepExistingAttribute=false)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576577)

<a id="sym-1576672"></a>

## FStaticMeshAttributes::IsReservedAttributeName

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 63 · function

```
bool FStaticMeshAttributes::IsReservedAttributeName(const FName InAttributeName)
```

AST · строки 63–78

```
65 Возвращает FMeshAttributes::IsReservedAttributeName(InAttributeName) || InAttributeName == MeshAttribute::VertexInstance::TextureCoordinate || InAttributeName == MeshAttribute::VertexInstance::Normal || InAttributeName == MeshAttribute::VertexInstance::Tangent || InAttributeName == MeshAttribute::VertexInstance::BinormalSign || InAttributeName == MeshAttribute::VertexInstance::Color || InAttributeName == MeshAttribute::Edge::IsHard || InAttributeName == MeshAttribute::Triangle::Normal || InAttributeName == MeshAttribute::Triangle::Tangent || InAttributeName == MeshAttribute::Triangle::Binormal || InAttributeName == MeshAttribute::Polygon::ObjectName || InAttributeName == MeshAttribute::PolygonGroup::ImportedMaterialSlotName
```

<a id="sym-1576673"></a>

## FStaticMeshAttributes::RegisterTriangleNormalAndTangentAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 80 · prototype

```
void FStaticMeshAttributes::RegisterTriangleNormalAndTangentAttributes()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576578)

<a id="sym-1576674"></a>

## FStaticMeshAttributes::UnregisterTriangleNormalAndTangentAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 81 · prototype

```
void FStaticMeshAttributes::UnregisterTriangleNormalAndTangentAttributes()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576579)

<a id="sym-1576675"></a>

## FStaticMeshAttributes::RegisterPolygonObjectNameAttribute

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 87 · prototype

```
void FStaticMeshAttributes::RegisterPolygonObjectNameAttribute()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576580)

Комментарий исходника

```
Registers a mesh attribute that is used to store the name of the object that contributed to each polygon. Used to partition the mesh
 into sub-objects, if needed.
 See GetPolygonObjectNames.
```

<a id="sym-1576676"></a>

## FStaticMeshAttributes::GetVertexInstanceUVs

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 89 · function

```
TVertexInstanceAttributesRef<FVector2f> FStaticMeshAttributes::GetVertexInstanceUVs()
```

AST · строки 89–89

```
89 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate)
```

<a id="sym-1576677"></a>

## FStaticMeshAttributes::GetVertexInstanceUVs

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 90 · function

```
TVertexInstanceAttributesConstRef<FVector2f> FStaticMeshAttributes::GetVertexInstanceUVs() const
```

AST · строки 90–90

```
90 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate)
```

<a id="sym-1576678"></a>

## FStaticMeshAttributes::GetVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 92 · function

```
TVertexInstanceAttributesRef<FVector3f> FStaticMeshAttributes::GetVertexInstanceNormals()
```

AST · строки 92–92

```
92 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal)
```

<a id="sym-1576679"></a>

## FStaticMeshAttributes::GetVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 93 · function

```
TVertexInstanceAttributesConstRef<FVector3f> FStaticMeshAttributes::GetVertexInstanceNormals() const
```

AST · строки 93–93

```
93 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal)
```

<a id="sym-1576680"></a>

## FStaticMeshAttributes::GetVertexInstanceTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 95 · function

```
TVertexInstanceAttributesRef<FVector3f> FStaticMeshAttributes::GetVertexInstanceTangents()
```

AST · строки 95–95

```
95 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent)
```

<a id="sym-1576681"></a>

## FStaticMeshAttributes::GetVertexInstanceTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 96 · function

```
TVertexInstanceAttributesConstRef<FVector3f> FStaticMeshAttributes::GetVertexInstanceTangents() const
```

AST · строки 96–96

```
96 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent)
```

<a id="sym-1576682"></a>

## FStaticMeshAttributes::GetVertexInstanceBinormalSigns

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 98 · function

```
TVertexInstanceAttributesRef<float> FStaticMeshAttributes::GetVertexInstanceBinormalSigns()
```

AST · строки 98–98

```
98 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign)
```

<a id="sym-1576683"></a>

## FStaticMeshAttributes::GetVertexInstanceBinormalSigns

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 99 · function

```
TVertexInstanceAttributesConstRef<float> FStaticMeshAttributes::GetVertexInstanceBinormalSigns() const
```

AST · строки 99–99

```
99 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign)
```

<a id="sym-1576684"></a>

## FStaticMeshAttributes::GetVertexInstanceColors

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 101 · function

```
TVertexInstanceAttributesRef<FVector4f> FStaticMeshAttributes::GetVertexInstanceColors()
```

AST · строки 101–101

```
101 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color)
```

<a id="sym-1576685"></a>

## FStaticMeshAttributes::GetVertexInstanceColors

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 102 · function

```
TVertexInstanceAttributesConstRef<FVector4f> FStaticMeshAttributes::GetVertexInstanceColors() const
```

AST · строки 102–102

```
102 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color)
```

<a id="sym-1576686"></a>

## FStaticMeshAttributes::GetEdgeHardnesses

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 104 · function

```
TEdgeAttributesRef<bool> FStaticMeshAttributes::GetEdgeHardnesses()
```

AST · строки 104–104

```
104 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard)
```

<a id="sym-1576687"></a>

## FStaticMeshAttributes::GetEdgeHardnesses

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 105 · function

```
TEdgeAttributesConstRef<bool> FStaticMeshAttributes::GetEdgeHardnesses() const
```

AST · строки 105–105

```
105 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard)
```

<a id="sym-1576688"></a>

## FStaticMeshAttributes::GetTriangleNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 107 · function

```
TTriangleAttributesRef<FVector3f> FStaticMeshAttributes::GetTriangleNormals()
```

AST · строки 107–107

```
107 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Normal)
```

<a id="sym-1576689"></a>

## FStaticMeshAttributes::GetTriangleNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 108 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshAttributes::GetTriangleNormals() const
```

AST · строки 108–108

```
108 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Normal)
```

<a id="sym-1576690"></a>

## FStaticMeshAttributes::GetTriangleTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 110 · function

```
TTriangleAttributesRef<FVector3f> FStaticMeshAttributes::GetTriangleTangents()
```

AST · строки 110–110

```
110 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Tangent)
```

<a id="sym-1576691"></a>

## FStaticMeshAttributes::GetTriangleTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 111 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshAttributes::GetTriangleTangents() const
```

AST · строки 111–111

```
111 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Tangent)
```

<a id="sym-1576692"></a>

## FStaticMeshAttributes::GetTriangleBinormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 113 · function

```
TTriangleAttributesRef<FVector3f> FStaticMeshAttributes::GetTriangleBinormals()
```

AST · строки 113–113

```
113 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Binormal)
```

<a id="sym-1576693"></a>

## FStaticMeshAttributes::GetTriangleBinormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 114 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshAttributes::GetTriangleBinormals() const
```

AST · строки 114–114

```
114 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Binormal)
```

<a id="sym-1576694"></a>

## FStaticMeshAttributes::GetPolygonObjectNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 117 · function

```
TPolygonAttributesRef<FName> FStaticMeshAttributes::GetPolygonObjectNames()
```

AST · строки 117–117

```
117 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FName>(MeshAttribute::Polygon::ObjectName)
```

<a id="sym-1576695"></a>

## FStaticMeshAttributes::GetPolygonObjectNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 118 · function

```
TPolygonAttributesConstRef<FName> FStaticMeshAttributes::GetPolygonObjectNames() const
```

AST · строки 118–118

```
118 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FName>(MeshAttribute::Polygon::ObjectName)
```

<a id="sym-1576696"></a>

## FStaticMeshAttributes::GetPolygonGroupMaterialSlotNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 120 · function

```
TPolygonGroupAttributesRef<FName> FStaticMeshAttributes::GetPolygonGroupMaterialSlotNames()
```

AST · строки 120–120

```
120 Возвращает MeshDescription.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName)
```

<a id="sym-1576697"></a>

## FStaticMeshAttributes::GetPolygonGroupMaterialSlotNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 121 · function

```
TPolygonGroupAttributesConstRef<FName> FStaticMeshAttributes::GetPolygonGroupMaterialSlotNames() const
```

AST · строки 121–121

```
121 Возвращает MeshDescription.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName)
```

<a id="sym-1576698"></a>

## FStaticMeshConstAttributes::FStaticMeshConstAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 129 · function

```
FStaticMeshConstAttributes::FStaticMeshConstAttributes(const FMeshDescription & InMeshDescription)
```

AST · строки 129–131

```
130 Инициализирует — : FMeshConstAttributes(InMeshDescription)
131 Пустое тело функции.
```

<a id="sym-1576699"></a>

## FStaticMeshConstAttributes::GetVertexInstanceUVs

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 133 · function

```
TVertexInstanceAttributesConstRef<FVector2f> FStaticMeshConstAttributes::GetVertexInstanceUVs() const
```

AST · строки 133–133

```
133 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate)
```

<a id="sym-1576700"></a>

## FStaticMeshConstAttributes::GetVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 134 · function

```
TVertexInstanceAttributesConstRef<FVector3f> FStaticMeshConstAttributes::GetVertexInstanceNormals() const
```

AST · строки 134–134

```
134 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Normal)
```

<a id="sym-1576701"></a>

## FStaticMeshConstAttributes::GetVertexInstanceTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 135 · function

```
TVertexInstanceAttributesConstRef<FVector3f> FStaticMeshConstAttributes::GetVertexInstanceTangents() const
```

AST · строки 135–135

```
135 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector3f>(MeshAttribute::VertexInstance::Tangent)
```

<a id="sym-1576702"></a>

## FStaticMeshConstAttributes::GetVertexInstanceBinormalSigns

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 136 · function

```
TVertexInstanceAttributesConstRef<float> FStaticMeshConstAttributes::GetVertexInstanceBinormalSigns() const
```

AST · строки 136–136

```
136 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<float>(MeshAttribute::VertexInstance::BinormalSign)
```

<a id="sym-1576703"></a>

## FStaticMeshConstAttributes::GetVertexInstanceColors

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 137 · function

```
TVertexInstanceAttributesConstRef<FVector4f> FStaticMeshConstAttributes::GetVertexInstanceColors() const
```

AST · строки 137–137

```
137 Возвращает MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector4f>(MeshAttribute::VertexInstance::Color)
```

<a id="sym-1576704"></a>

## FStaticMeshConstAttributes::GetEdgeHardnesses

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 138 · function

```
TEdgeAttributesConstRef<bool> FStaticMeshConstAttributes::GetEdgeHardnesses() const
```

AST · строки 138–138

```
138 Возвращает MeshDescription.EdgeAttributes().GetAttributesRef<bool>(MeshAttribute::Edge::IsHard)
```

<a id="sym-1576705"></a>

## FStaticMeshConstAttributes::GetTriangleNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 139 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshConstAttributes::GetTriangleNormals() const
```

AST · строки 139–139

```
139 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Normal)
```

<a id="sym-1576706"></a>

## FStaticMeshConstAttributes::GetTriangleTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 140 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshConstAttributes::GetTriangleTangents() const
```

AST · строки 140–140

```
140 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Tangent)
```

<a id="sym-1576707"></a>

## FStaticMeshConstAttributes::GetTriangleBinormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 141 · function

```
TTriangleAttributesConstRef<FVector3f> FStaticMeshConstAttributes::GetTriangleBinormals() const
```

AST · строки 141–141

```
141 Возвращает MeshDescription.TriangleAttributes().GetAttributesRef<FVector3f>(MeshAttribute::Triangle::Binormal)
```

<a id="sym-1576708"></a>

## FStaticMeshConstAttributes::GetPolygonObjectNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 142 · function

```
TPolygonAttributesConstRef<FName> FStaticMeshConstAttributes::GetPolygonObjectNames() const
```

AST · строки 142–142

```
142 Возвращает MeshDescription.PolygonAttributes().GetAttributesRef<FName>(MeshAttribute::Polygon::ObjectName)
```

<a id="sym-1576709"></a>

## FStaticMeshConstAttributes::GetPolygonGroupMaterialSlotNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshAttributes.h, строка 143 · function

```
TPolygonGroupAttributesConstRef<FName> FStaticMeshConstAttributes::GetPolygonGroupMaterialSlotNames() const
```

AST · строки 143–143

```
143 Возвращает MeshDescription.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName)
```

<a id="sym-1576710"></a>

## UStaticMeshDescription::RegisterAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 33 · prototype

```
void UStaticMeshDescription::RegisterAttributes()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576581)

Комментарий исходника

```
Register attributes required by static mesh description
```

<a id="sym-1576711"></a>

## UStaticMeshDescription::GetRequiredAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 35 · function

```
FStaticMeshAttributes & UStaticMeshDescription::GetRequiredAttributes()
```

Границы Ctags · строки 35–38

```
37 Возвращает static_cast<FStaticMeshAttributes&>(*RequiredAttributes)
```

<a id="sym-1576712"></a>

## UStaticMeshDescription::GetRequiredAttributes

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 40 · function

```
const FStaticMeshAttributes & UStaticMeshDescription::GetRequiredAttributes() const
```

Границы Ctags · строки 40–43

```
42 Возвращает static_cast<const FStaticMeshAttributes&>(*RequiredAttributes)
```

<a id="sym-1576713"></a>

## UStaticMeshDescription::GetVertexInstanceUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 46 · prototype

```
FVector2D UStaticMeshDescription::GetVertexInstanceUV(FVertexInstanceID VertexInstanceID,int32 UVIndex=0) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576582)

<a id="sym-1576714"></a>

## UStaticMeshDescription::SetVertexInstanceUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 49 · prototype

```
void UStaticMeshDescription::SetVertexInstanceUV(FVertexInstanceID VertexInstanceID,FVector2D UV,int32 UVIndex=0)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576583)

<a id="sym-1576715"></a>

## UStaticMeshDescription::CreateCube

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 52 · prototype

```
void UStaticMeshDescription::CreateCube(FVector Center,FVector HalfExtents,FPolygonGroupID PolygonGroup,FPolygonID & PolygonID_PlusX,FPolygonID & PolygonID_MinusX,FPolygonID & PolygonID_PlusY,FPolygonID & PolygonID_MinusY,FPolygonID & PolygonID_PlusZ,FPolygonID & PolygonID_MinusZ)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576585)

<a id="sym-1576716"></a>

## UStaticMeshDescription::SetPolygonGroupMaterialSlotName

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 61 · prototype

```
void UStaticMeshDescription::SetPolygonGroupMaterialSlotName(FPolygonGroupID PolygonGroupID,const FName & SlotName)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576584)

<a id="sym-1576717"></a>

## UStaticMeshDescription::GetVertexInstanceUVs

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 65 · function

```
TVertexInstanceAttributesRef<FVector2f> UStaticMeshDescription::GetVertexInstanceUVs()
```

AST · строки 65–65

```
65 Возвращает GetRequiredAttributes().GetVertexInstanceUVs()
```

<a id="sym-1576718"></a>

## UStaticMeshDescription::GetVertexInstanceUVs

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 66 · function

```
TVertexInstanceAttributesConstRef<FVector2f> UStaticMeshDescription::GetVertexInstanceUVs() const
```

AST · строки 66–66

```
66 Возвращает GetRequiredAttributes().GetVertexInstanceUVs()
```

<a id="sym-1576719"></a>

## UStaticMeshDescription::GetVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 68 · function

```
TVertexInstanceAttributesRef<FVector3f> UStaticMeshDescription::GetVertexInstanceNormals()
```

AST · строки 68–68

```
68 Возвращает GetRequiredAttributes().GetVertexInstanceNormals()
```

<a id="sym-1576720"></a>

## UStaticMeshDescription::GetVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 69 · function

```
TVertexInstanceAttributesConstRef<FVector3f> UStaticMeshDescription::GetVertexInstanceNormals() const
```

AST · строки 69–69

```
69 Возвращает GetRequiredAttributes().GetVertexInstanceNormals()
```

<a id="sym-1576721"></a>

## UStaticMeshDescription::GetVertexInstanceTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 71 · function

```
TVertexInstanceAttributesRef<FVector3f> UStaticMeshDescription::GetVertexInstanceTangents()
```

AST · строки 71–71

```
71 Возвращает GetRequiredAttributes().GetVertexInstanceTangents()
```

<a id="sym-1576722"></a>

## UStaticMeshDescription::GetVertexInstanceTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 72 · function

```
TVertexInstanceAttributesConstRef<FVector3f> UStaticMeshDescription::GetVertexInstanceTangents() const
```

AST · строки 72–72

```
72 Возвращает GetRequiredAttributes().GetVertexInstanceTangents()
```

<a id="sym-1576723"></a>

## UStaticMeshDescription::GetVertexInstanceBinormalSigns

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 74 · function

```
TVertexInstanceAttributesRef<float> UStaticMeshDescription::GetVertexInstanceBinormalSigns()
```

AST · строки 74–74

```
74 Возвращает GetRequiredAttributes().GetVertexInstanceBinormalSigns()
```

<a id="sym-1576724"></a>

## UStaticMeshDescription::GetVertexInstanceBinormalSigns

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 75 · function

```
TVertexInstanceAttributesConstRef<float> UStaticMeshDescription::GetVertexInstanceBinormalSigns() const
```

AST · строки 75–75

```
75 Возвращает GetRequiredAttributes().GetVertexInstanceBinormalSigns()
```

<a id="sym-1576725"></a>

## UStaticMeshDescription::GetVertexInstanceColors

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 77 · function

```
TVertexInstanceAttributesRef<FVector4f> UStaticMeshDescription::GetVertexInstanceColors()
```

AST · строки 77–77

```
77 Возвращает GetRequiredAttributes().GetVertexInstanceColors()
```

<a id="sym-1576726"></a>

## UStaticMeshDescription::GetVertexInstanceColors

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 78 · function

```
TVertexInstanceAttributesConstRef<FVector4f> UStaticMeshDescription::GetVertexInstanceColors() const
```

AST · строки 78–78

```
78 Возвращает GetRequiredAttributes().GetVertexInstanceColors()
```

<a id="sym-1576727"></a>

## UStaticMeshDescription::GetEdgeHardnesses

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 80 · function

```
TEdgeAttributesRef<bool> UStaticMeshDescription::GetEdgeHardnesses()
```

AST · строки 80–80

```
80 Возвращает GetRequiredAttributes().GetEdgeHardnesses()
```

<a id="sym-1576728"></a>

## UStaticMeshDescription::GetEdgeHardnesses

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 81 · function

```
TEdgeAttributesConstRef<bool> UStaticMeshDescription::GetEdgeHardnesses() const
```

AST · строки 81–81

```
81 Возвращает GetRequiredAttributes().GetEdgeHardnesses()
```

<a id="sym-1576729"></a>

## UStaticMeshDescription::GetPolygonGroupMaterialSlotNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 83 · function

```
TPolygonGroupAttributesRef<FName> UStaticMeshDescription::GetPolygonGroupMaterialSlotNames()
```

AST · строки 83–83

```
83 Возвращает GetRequiredAttributes().GetPolygonGroupMaterialSlotNames()
```

<a id="sym-1576730"></a>

## UStaticMeshDescription::GetPolygonGroupMaterialSlotNames

Source/Runtime/StaticMeshDescription/Public/StaticMeshDescription.h, строка 84 · function

```
TPolygonGroupAttributesConstRef<FName> UStaticMeshDescription::GetPolygonGroupMaterialSlotNames() const
```

AST · строки 84–84

```
84 Возвращает GetRequiredAttributes().GetPolygonGroupMaterialSlotNames()
```

<a id="sym-1576731"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 30 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStaticMeshOperations,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1576732"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 44 · prototype

```
ENUM_CLASS_FLAGS(EComputeNTBsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1576733"></a>

## FStaticMeshOperations::ComputeTriangleTangentsAndNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 65 · prototype

```
void FStaticMeshOperations::ComputeTriangleTangentsAndNormals(FMeshDescription & MeshDescription,float ComparisonThreshold=0.0f,const TCHAR * DebugName=nullptr)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576594)

Комментарий исходника

```
Set the triangle tangent, normal, binormal and triangleCenter for all triangles in the mesh description.
```

<a id="sym-1576734"></a>

## FStaticMeshOperations::ComputeTangentsAndNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 71 · prototype

```
void FStaticMeshOperations::ComputeTangentsAndNormals(FMeshDescription & MeshDescription,EComputeNTBsFlags ComputeNTBsOptions)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576613)

Комментарий исходника

```
Recompute any invalid normal, tangent or Bi-Normal for every vertex in the mesh description with the given options.
If the EComputeNTBsFlags Normals or Tangents are set, the corresponding data will be force-recomputed.
```

<a id="sym-1576735"></a>

## FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 76 · prototype

```
void FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded(FMeshDescription & MeshDescription,EComputeNTBsFlags ComputeNTBsOptions)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576612)

Комментарий исходника

```
Make sure all normals and tangents are valid. If not, recompute them.
```

<a id="sym-1576736"></a>

## FStaticMeshOperations::ComputeMikktTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 79 · prototype

```
void FStaticMeshOperations::ComputeMikktTangents(FMeshDescription & MeshDescription,bool bIgnoreDegenerateTriangles)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576623)

Комментарий исходника

```
Compute tangent and Bi-Normal using mikkt space for every vertex in the mesh description.
```

<a id="sym-1576737"></a>

## FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 82 · prototype

```
void FStaticMeshOperations::DetermineEdgeHardnessesFromVertexInstanceNormals(FMeshDescription & MeshDescription,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576596)

Комментарий исходника

```
Determine the edge hardnesses from existing normals
```

<a id="sym-1576738"></a>

## FStaticMeshOperations::ConvertToRawMesh

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 85 · prototype

```
void FStaticMeshOperations::ConvertToRawMesh(const FMeshDescription & SourceMeshDescription,FRawMesh & DestinationRawMesh,const TMap<FName,int32> & MaterialMap)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576603)

Комментарий исходника

```
Convert this mesh description into the old FRawMesh format.
```

<a id="sym-1576739"></a>

## FStaticMeshOperations::ConvertFromRawMesh

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 88 · prototype

```
void FStaticMeshOperations::ConvertFromRawMesh(const FRawMesh & SourceRawMesh,FMeshDescription & DestinationMeshDescription,const TMap<int32,FName> & MaterialMap,bool bSkipNormalsAndTangents=false,const TCHAR * DebugName=nullptr)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576606)

Комментарий исходника

```
Convert old FRawMesh format to MeshDescription.
```

<a id="sym-1576740"></a>

## FStaticMeshOperations::AppendMeshDescription

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 90 · prototype

```
void FStaticMeshOperations::AppendMeshDescription(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,const FAppendSettings & AppendSettings)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576608)

<a id="sym-1576741"></a>

## FStaticMeshOperations::AppendMeshDescriptions

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 91 · prototype

```
void FStaticMeshOperations::AppendMeshDescriptions(const TArray<const FMeshDescription * > & SourceMeshes,FMeshDescription & TargetMesh,const FAppendSettings & AppendSettings)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576607)

<a id="sym-1576742"></a>

## FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 99 · prototype

```
void FStaticMeshOperations::HasInvalidVertexInstanceNormalsOrTangents(const FMeshDescription & MeshDescription,bool & bHasInvalidNormals,bool & bHasInvalidTangents)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576609)

Комментарий исходника

```
Check the mesh description's vertex instance normals and tangents to see if any of the values are invalid (e.g. nearly zero or they contain a NaN).
 \note This does not check if the vectors are normalized (which they should for correct normals and tangents).
 \param MeshDescription The mesh description object to check.
 \param bHasInvalidNormals The vertex instance normal attribute contains a near zero-length vector or a NaN component value.
 \param bHasInvalidTangents The vertex instance tangent attribute contains a near zero-length vector or a NaN component value.
```

<a id="sym-1576743"></a>

## FStaticMeshOperations::AreNormalsAndTangentsValid

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 102 · function

```
void FStaticMeshOperations::AreNormalsAndTangentsValid(const FMeshDescription & MeshDescription,bool & bHasInvalidNormals,bool & bHasInvalidTangents)
```

Передаёт управление HasInvalidVertexInstanceNormalsOrTangents с аргументами MeshDescription, bHasInvalidNormals, bHasInvalidTangents. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает HasInvalidVertexInstanceNormalsOrTangents(MeshDescription, bHasInvalidNormals, bHasInvalidTangents)
```

<a id="sym-1576744"></a>

## FStaticMeshOperations::FindOverlappingCorners

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 109 · prototype

```
void FStaticMeshOperations::FindOverlappingCorners(FOverlappingCorners & OverlappingCorners,const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576624)

Комментарий исходника

```
Find all overlapping vertex using the threshold in the mesh description.
```

<a id="sym-1576745"></a>

## FStaticMeshOperations::GetUVChartCount

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 112 · prototype

```
int32 FStaticMeshOperations::GetUVChartCount(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576632)

Комментарий исходника

```
Find all charts in the mesh description.
```

<a id="sym-1576746"></a>

## FStaticMeshOperations::CreateLightMapUVLayout

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 128 · prototype

```
bool FStaticMeshOperations::CreateLightMapUVLayout(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,int32 DstLightmapIndex,int32 MinLightmapResolution,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576633)

Комментарий исходника

```
Find and pack UV charts for lightmap.
The packing algorithm uses a rasterization method, hence the resolution parameter.

If the given minimum resolution is not enough to handle all the charts, generation will fail.

@param MeshDescription        Edited mesh
@param SrcLightmapIndex       index of the source UV channel
@param DstLightmapIndex       index of the destination UV channel
@param MinLightmapResolution  Minimum resolution used for the packing
@param LightmapUVVersion      Algorithm version
@param OverlappingCorners     Overlapping corners of the given mesh
@return                       UV layout correctly generated
```

<a id="sym-1576747"></a>

## FStaticMeshOperations::GenerateUniqueUVsForStaticMesh

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 137 · prototype

```
bool FStaticMeshOperations::GenerateUniqueUVsForStaticMesh(const FMeshDescription & MeshDescription,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576645)

Комментарий исходника

```
Create some UVs from the specified mesh description data.
```

<a id="sym-1576748"></a>

## FStaticMeshOperations::GenerateUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 161 · prototype

```
bool FStaticMeshOperations::GenerateUV(const FMeshDescription & MeshDescription,const FGenerateUVOptions & Options,TArray<FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576646)

Комментарий исходника

```
Generate UV coordinates from the specified mesh description data.
```

<a id="sym-1576749"></a>

## FStaticMeshOperations::AddUVChannel

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 164 · prototype

```
bool FStaticMeshOperations::AddUVChannel(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576648)

Комментарий исходника

```
Add a UV channel to the MeshDescription.
```

<a id="sym-1576750"></a>

## FStaticMeshOperations::InsertUVChannel

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 167 · prototype

```
bool FStaticMeshOperations::InsertUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576649)

Комментарий исходника

```
Insert a UV channel at the given index to the MeshDescription.
```

<a id="sym-1576751"></a>

## FStaticMeshOperations::RemoveUVChannel

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 170 · prototype

```
bool FStaticMeshOperations::RemoveUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576650)

Комментарий исходника

```
Remove the UV channel at the given index from the MeshDescription.
```

<a id="sym-1576752"></a>

## FStaticMeshOperations::GeneratePlanarUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 173 · prototype

```
void FStaticMeshOperations::GeneratePlanarUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576651)

Комментарий исходника

```
Generate planar UV mapping for the MeshDescription
```

<a id="sym-1576753"></a>

## FStaticMeshOperations::GenerateCylindricalUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 176 · prototype

```
void FStaticMeshOperations::GenerateCylindricalUV(FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576652)

Комментарий исходника

```
Generate cylindrical UV mapping for the MeshDescription
```

<a id="sym-1576754"></a>

## FStaticMeshOperations::GenerateBoxUV

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 179 · prototype

```
void FStaticMeshOperations::GenerateBoxUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576653)

Комментарий исходника

```
Generate box UV mapping for the MeshDescription
```

<a id="sym-1576755"></a>

## FStaticMeshOperations::SwapPolygonPolygonGroup

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 193 · prototype

```
void FStaticMeshOperations::SwapPolygonPolygonGroup(FMeshDescription & MeshDescription,int32 SectionIndex,int32 TriangleIndexStart,int32 TriangleIndexEnd,bool bRemoveEmptyPolygonGroup)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576654)

Комментарий исходника

```
Move some polygon to a new PolygonGroup(section)
SectionIndex: The target section we want to assign the polygon. See bRemoveEmptyPolygonGroup to know how its used
TriangleIndexStart: The triangle index is compute as follow: foreach polygon {TriangleIndex += Polygon->NumberTriangles}
TriangleIndexEnd: The triangle index is compute as follow: foreach polygon {TriangleIndex += Polygon->NumberTriangles}
bRemoveEmptyPolygonGroup: If true, any polygonGroup that is empty after moving a polygon will be delete.
                          This parameter impact how SectionIndex is use
                          If param is true  : PolygonGroupTargetID.GetValue() do not necessary equal SectionIndex in case there is less sections then SectionIndex
                          If param is false : PolygonGroupTargetID.GetValue() equal SectionIndex, we will add all necessary missing PolygonGroupID (this can generate empty PolygonGroupID)
```

<a id="sym-1576756"></a>

## FStaticMeshOperations::ConvertHardEdgesToSmoothGroup

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 195 · prototype

```
void FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(const FMeshDescription & SourceMeshDescription,TArray<uint32> & FaceSmoothingMasks)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576601)

<a id="sym-1576757"></a>

## FStaticMeshOperations::ConvertSmoothGroupToHardEdges

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 197 · prototype

```
void FStaticMeshOperations::ConvertSmoothGroupToHardEdges(const TArray<uint32> & FaceSmoothingMasks,FMeshDescription & DestinationMeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576602)

<a id="sym-1576758"></a>

## FStaticMeshOperations::HasVertexColor

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 199 · prototype

```
bool FStaticMeshOperations::HasVertexColor(const FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576655)

<a id="sym-1576759"></a>

## FStaticMeshOperations::BuildWeldedVertexIDRemap

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 201 · prototype

```
void FStaticMeshOperations::BuildWeldedVertexIDRemap(const FMeshDescription & MeshDescription,const float WeldingThreshold,TMap<FVertexID,FVertexID> & OutVertexIDRemap)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576656)

<a id="sym-1576760"></a>

## FStaticMeshOperations::ComputeSHAHash

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 206 · prototype

```
FSHAHash FStaticMeshOperations::ComputeSHAHash(const FMeshDescription & MeshDescription,bool bSkipTransientAttributes=false)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576657)

Комментарий исходника

```
Computes the SHA hash of all the attributes values in the MeshDescription.
@param bSkipTransientAttributes     If param is true, do not include transient attributes in the hash computation.
```

<a id="sym-1576761"></a>

## FStaticMeshOperations::FlipPolygons

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 209 · prototype

```
void FStaticMeshOperations::FlipPolygons(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576660)

Комментарий исходника

```
Flip the facing for a set of input polygons.
```

<a id="sym-1576762"></a>

## FStaticMeshOperations::ApplyTransform

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 215 · prototype

```
void FStaticMeshOperations::ApplyTransform(FMeshDescription & MeshDescription,const FTransform & Transform,bool bApplyCorrectNormalTransform=false)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576661)

Комментарий исходника

```
Transforms the MeshDescription data using the provided transform.
@param bApplyCorrectNormalTransform Whether to correctly transform normals and tangents. Otherwise, will match the UE renderer and transform them without scale.
```

<a id="sym-1576763"></a>

## FStaticMeshOperations::ApplyTransform

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 216 · prototype

```
void FStaticMeshOperations::ApplyTransform(FMeshDescription & MeshDescription,const FMatrix & Transform,bool bApplyCorrectNormalTransform=false)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576662)

<a id="sym-1576764"></a>

## FStaticMeshOperations::GetUniqueVertexCount

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 222 · prototype

```
int32 FStaticMeshOperations::GetUniqueVertexCount(const FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576665)

Комментарий исходника

```
Return the number of unique vertices, unique vertices are the result of welding all similar vertex instances (position, UV, tangent space, color,...)
```

<a id="sym-1576765"></a>

## FStaticMeshOperations::GetUniqueVertexCount

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 223 · prototype

```
int32 FStaticMeshOperations::GetUniqueVertexCount(const FMeshDescription & MeshDescription,const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576666)

<a id="sym-1576766"></a>

## FStaticMeshOperations::ReorderMeshDescriptionPolygonGroups

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 231 · prototype

```
void FStaticMeshOperations::ReorderMeshDescriptionPolygonGroups(const FMeshDescription & SourceMeshDescription,FMeshDescription & DestinationMeshDescription,TOptional<const FString> UnmatchMaterialNameWarning,TOptional<const FString> DestinationPolygonGroupCountDifferFromSource_Msg)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576667)

Комментарий исходника

```
Reorder the destination mesh description polygon groups in the same order has the source mesh description polygon groups.
This function use the imported material name to reorder the section.

Note: The material count MUST be the same for both the source and the destination. It will not reorder anything if the count is different.
```

<a id="sym-1576767"></a>

## FStaticMeshOperations::ValidateAndFixData

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 237 · prototype

```
bool FStaticMeshOperations::ValidateAndFixData(FMeshDescription & MeshDescription,const FString & DebugName)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576668)

Комментарий исходника

```
Verify the mesh data does not contain any NAN or INF float value, if such a case happen the value are set to zero or identity for matrix or quat.
```

<a id="sym-1576768"></a>

## FStaticMeshOperations::ComputeMeshArea

Source/Runtime/StaticMeshDescription/Public/StaticMeshOperations.h, строка 240 · prototype

```
float FStaticMeshOperations::ComputeMeshArea(const FMeshDescription & InMeshDescription)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576669)

Комментарий исходника

```
Compute the surface area of the mesh by iterating over each triangle.
```

<a id="sym-1576769"></a>

## FUVMapSettings::FUVMapSettings

Source/Runtime/StaticMeshDescription/Public/UVMapSettings.h, строка 38 · function

```
FUVMapSettings::FUVMapSettings()
```

AST · строки 38–45

```
39 Инициализирует — : Size(1.0f) , UVTile(1.0f, 1.0f) , Position(0.0f) , Rotation(0) , Scale(1.0f)
44 Пустое тело функции.
```

<a id="sym-1576770"></a>

## FUVMapParameters::FUVMapParameters

Source/Runtime/StaticMeshDescription/Public/UVMapSettings.h, строка 66 · function

```
FUVMapParameters::FUVMapParameters()
```

AST · строки 66–73

```
67 Инициализирует — : Size(1.0f) , UVTile(1.0f, 1.0f) , Position(0.0f) , Rotation(ForceInit) , Scale(1.0f)
72 Пустое тело функции.
```

<a id="sym-1576771"></a>

## FUVMapParameters::FUVMapParameters

Source/Runtime/StaticMeshDescription/Public/UVMapSettings.h, строка 75 · function

```
FUVMapParameters::FUVMapParameters(const FVector & InPosition,const FQuat & InRotation,const FVector & InSize,const FVector & InScale,const FVector2D & InUVTile)
```

AST · строки 75–82

```
76 Инициализирует — : Size(InSize) , UVTile(InUVTile) , Position(InPosition) , Rotation(InRotation) , Scale(InScale)
81 Пустое тело функции.
```

<a id="sym-1576772"></a>

## IStorageServerPlatformFile::GetHostAddr

Source/Runtime/StorageServerClient/Internal/IStorageServerPlatformFile.h, строка 20 · prototype

```
FStringView IStorageServerPlatformFile::GetHostAddr() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576773"></a>

## IStorageServerPlatformFile::GetAndResetConnectionStats

Source/Runtime/StorageServerClient/Internal/IStorageServerPlatformFile.h, строка 22 · prototype

```
void IStorageServerPlatformFile::GetAndResetConnectionStats(FConnectionStats & OutStats)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576774"></a>

## IStorageServerPlatformFile::UpdateFileList

Source/Runtime/StorageServerClient/Internal/IStorageServerPlatformFile.h, строка 23 · prototype

```
void IStorageServerPlatformFile::UpdateFileList()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576775"></a>

## IStorageServerClientModule::Get

Source/Runtime/StorageServerClient/Internal/StorageServerClientModule.h, строка 19 · function

```
IStorageServerClientModule & IStorageServerClientModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<IStorageServerClientModule>("StorageServerClient")
```

<a id="sym-1576776"></a>

## IStorageServerClientModule::FindStorageServerPlatformFile

Source/Runtime/StorageServerClient/Internal/StorageServerClientModule.h, строка 23 · function

```
IStorageServerPlatformFile * IStorageServerClientModule::FindStorageServerPlatformFile()
```

Границы Ctags · строки 23–26

```
25 Возвращает static_cast<IStorageServerPlatformFile*>(FPlatformFileManager::Get().FindPlatformFile(TEXT("StorageServer")))
```

<a id="sym-1576777"></a>

## IStorageServerClientModule::TryCreateCustomPlatformFile

Source/Runtime/StorageServerClient/Internal/StorageServerClientModule.h, строка 28 · prototype

```
IStorageServerPlatformFile * IStorageServerClientModule::TryCreateCustomPlatformFile(FStringView StoreDirectory,IPlatformFile * Inner)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576778"></a>

## IStorageServerClientModule::CreateDetachedPlatformFile

Source/Runtime/StorageServerClient/Internal/StorageServerClientModule.h, строка 38 · prototype

```
bool IStorageServerClientModule::CreateDetachedPlatformFile(FString Host,uint16 Port,FString Project,FString Platform,FDetachedPlatformFileResult & OutResult)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576779"></a>

## GetMimeTypeString

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 10 · function

```
FAnsiStringView GetMimeTypeString(EStorageServerContentType ContentType)
```

AST · строки 10–23

```
12 Выбор ветви — switch (ContentType)
14   Ветка EStorageServerContentType::CbObject
15     Возвращает ANSITEXTVIEW("application/x-ue-cb")
16   Ветка EStorageServerContentType::Binary
17     Возвращает ANSITEXTVIEW("application/octet-stream")
18   Ветка EStorageServerContentType::CompressedBinary
19     Возвращает ANSITEXTVIEW("application/x-ue-comp")
20   Ветка default
21     Возвращает ANSITEXTVIEW("unknown")
22 Операция — ;
```

<a id="sym-1576780"></a>

## GetMimeType

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 25 · function

```
EStorageServerContentType GetMimeType(const FAnsiStringView & ContentType)
```

AST · строки 25–43

```
27 Если (ContentType == ANSITEXTVIEW("application/octet-stream"))
29   Возвращает EStorageServerContentType::Binary
31 Иначе
31   Если (ContentType == ANSITEXTVIEW("application/x-ue-comp"))
33     Возвращает EStorageServerContentType::CompressedBinary
35   Иначе
35     Если (ContentType == ANSITEXTVIEW("application/x-ue-cb"))
37       Возвращает EStorageServerContentType::CbObject
39     Иначе
41       Возвращает EStorageServerContentType::Unknown
```

<a id="sym-1576781"></a>

## FBuiltInHttpClient::FBuiltInHttpClient

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 45 · function

```
FBuiltInHttpClient::FBuiltInHttpClient(TUniquePtr<IBuiltInHttpClientSocketPool> InSocketPool,FString InHostname)
```

AST · строки 45–49

```
46 Инициализирует — : SocketPool(MoveTemp(InSocketPool)) , Hostname(InHostname)
48 Пустое тело функции.
```

<a id="sym-1576782"></a>

## FBuiltInHttpClient::SetPersistentHeaders

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 51 · function

```
void FBuiltInHttpClient::SetPersistentHeaders(TArrayView<const FAnsiString> InHeaders)
```

Выполняет присваивание PersistentHeaders из InHeaders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в PersistentHeaders значение InHeaders
```

<a id="sym-1576783"></a>

## FBuiltInHttpClient::RequestSync

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 56 · function

```
IStorageServerHttpClient::FResult FBuiltInHttpClient::RequestSync(FAnsiStringView Url,EStorageServerContentType Accept,FAnsiStringView Verb,TOptional<FIoBuffer> OptPayload,EStorageServerContentType PayloadContentType,TOptional<FIoBuffer> OptDestination,float TimeoutSeconds,const bool bReportErrors)
```

AST · строки 56–253

```
67 Объявляет — const bool bHasPayload = OptPayload.IsSet() && OptPayload->GetSize() > 0;
69 Объявляет — TAnsiStringBuilder<1024> HeaderBuffer;
71 Операция — HeaderBuffer << Verb << " " << Url << " HTTP/1.1\r\n" << "Host: " << TCHAR_TO_ANSI(*Hostname) << "\r\n" << "Connection: Keep-Alive\r\n"
75 Если (Accept != EStorageServerContentType::Unknown)
77   Операция — HeaderBuffer << "Accept: " << GetMimeTypeString(Accept) << "\r\n"
80 Если (bHasPayload)
82   Операция — HeaderBuffer << "Content-Length: " << OptPayload->GetSize() << "\r\n"
85 Если (PayloadContentType != EStorageServerContentType::Unknown)
87   Операция — HeaderBuffer << "Content-Type: " << GetMimeTypeString(PayloadContentType) << "\r\n"
90 Перебор — for (const FAnsiString& Header : PersistentHeaders)
92   Операция — HeaderBuffer << Header << "\r\n"
94 Операция — HeaderBuffer << "\r\n"
96 Объявляет — IBuiltInHttpClientSocket* Socket = nullptr;
98 Объявляет — bool bSendOk = false;
100 Объявляет — const int32 AttemptCount = TimeoutSeconds <= 0.0f ? 10 : 1;
101 Цикл — for (int32 Attempt = 0; Attempt < AttemptCount; Attempt++)
103   Если (Attempt > 0)
107     Объявляет — const int32 Shift = FMath::Min(Attempt - 1, 6);
108     Объявляет — const float BackoffSeconds = FMath::Min(0.5f, 0.01f * (float)(1 << Shift));
109     Вызывает FPlatformProcess::Sleep(BackoffSeconds)
112   Если ((Socket = SocketPool->AcquireSocket(TimeoutSeconds)) == nullptr)
114     Переходит к следующей итерации — continue;
117   Если (Socket->Send(reinterpret_cast<const uint8*>(HeaderBuffer.GetData()), HeaderBuffer.Len()) && (!bHasPayload || Socket->Send(OptPayload->GetData(), OptPayload->GetSize())))
120     Записывает в bSendOk значение true
121     Выходит из ближайшего цикла или switch — break;
124   Вызывает SocketPool->ReleaseSocket(Socket, false)
127 Если (!bSendOk)
129   Если (bReportErrors)
131     Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Failed sending request to storage server.")
133   Иначе
139     Вызывает UE_LOGF(LogStorageServerConnection, Display, "Send to storage server failed (peer likely closed the connection): %.*hs %.*hs", Verb.Len(), Verb.GetData(), Url.Len(), Url.GetData())
142   Возвращает IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(FIoStatus(EIoErrorCode::WriteError)), .ContentType = EStorageServerContentType::Unknown, .HttpStatusCode = 0 }
149 Объявляет — bool bRecvOk = true;
151 Объявляет — uint8 ReadResponseLineBuffer[1024];
152 Объявляет — auto ReadResponseLine = [&ReadResponseLineBuffer, &Socket, &bRecvOk]() -> FAnsiStringView { for (;;) { uint64 BytesRead = 0; Socket->Recv(ReadResponseLineBuffer, 1024, BytesRead, ESocketReceiveFlags::Peek); FAnsiStringView ResponseView(reinterpret_cast<const ANSICHAR*>(ReadResponseLineBuffer), BytesRead); int32 LineEndIndex = 0; if (ResponseView.FindChar('\r', LineEndIndex) && BytesRead >= LineEndIndex + 2) { check(ResponseView[LineEndIndex + 1] == '\n'); if (!Socket->Recv(ReadResponseLineBuffer, LineEndIndex + 2, BytesRead, ESocketReceiveFlags::None)) { bRecvOk = false; } check(BytesRead == LineEndIndex + 2); return ResponseView.Left(LineEndIndex); } } };
173 Объявляет — int64 ContentLength = 0;
174 Объявляет — int32 StatusCode = 500;
175 Объявляет — EStorageServerContentType ContentType = EStorageServerContentType::Unknown;
176 Цикл с условием — while (true)
178   Объявляет — FAnsiStringView ResponseLine = ReadResponseLine();
180   Если (ResponseLine.IsEmpty())
182     Выходит из ближайшего цикла или switch — break;
184   Иначе
184     Если (ResponseLine.StartsWith("HTTP/1.1 "))
186       Записывает в StatusCode значение TCString<ANSICHAR>::Atoi64(ResponseLine.GetData() + 9)
188     Иначе
188       Если (ResponseLine.StartsWith("Content-Length: "))
190         Записывает в ContentLength значение FMath::Max(0, TCString<ANSICHAR>::Atoi64(ResponseLine.GetData() + 16))
192       Иначе
192         Если (ResponseLine.StartsWith("Content-Type: "))
194           Записывает в ContentType значение GetMimeType(ResponseLine.RightChop(14))
198 Объявляет — const bool bIsOk = StatusCode < 300;
199 Объявляет — const EIoErrorCode ErrorCode = bIsOk ? EIoErrorCode::Ok : (StatusCode == 404 ? EIoErrorCode::NotFound : EIoErrorCode::Unknown);
201 Объявляет — TOptional<FIoBuffer> ResponsePayload = ContentLength > 0 ? (OptDestination.IsSet() && ((int64)OptDestination->GetSize() >= ContentLength) ? OptDestination.GetValue() : FIoBuffer(ContentLength)) : FIoBuffer(0);
205 Если (ContentLength)
207   Объявляет — int64 TotalBytesRead = 0;
208   Цикл с условием — while (TotalBytesRead < ContentLength)
210     Объявляет — uint64 BytesRead = 0;
211     Если (!Socket->Recv(ResponsePayload->GetData() + TotalBytesRead, ContentLength - TotalBytesRead, BytesRead, ESocketReceiveFlags::WaitAll))
213       Записывает в bRecvOk значение false
214       Выходит из ближайшего цикла или switch — break;
217     Обновляет TotalBytesRead операцией += с (int64)BytesRead
220   Вызывает ResponsePayload->SetSize(TotalBytesRead)
223 Объявляет — const bool bHasResponsePayload = ResponsePayload.IsSet() && ResponsePayload->GetSize() > 0;
225 Объявляет — const bool bKeepAlive = bSendOk && bRecvOk;
226 Вызывает SocketPool->ReleaseSocket(Socket, bKeepAlive)
228 Если (bIsOk)
230   Возвращает IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(MoveTemp(ResponsePayload.GetValue())), .ContentType = ContentType, .HttpStatusCode = StatusCode }
236 Иначе
238   Объявляет — FString ErrorMessage = bHasResponsePayload ? FString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(ResponsePayload->GetData()), ResponsePayload->GetSize()) : TEXT("Unknown error");
245   Вызывает UE_LOGF(LogStorageServerConnection, Display, "Storage server returned HTTP %d for %.*hs: %ls", StatusCode, Url.Len(), Url.GetData(), *ErrorMessage)
247   Возвращает IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(FIoStatus(ErrorCode, ErrorMessage)), .ContentType = ContentType, .HttpStatusCode = StatusCode }
```

<a id="sym-1576784"></a>

## FBuiltInHttpClient::RequestSync::__anon133e3d880102

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.cpp, строка 153 · function

```
FAnsiStringView FBuiltInHttpClient::RequestSync::__anon133e3d880102()
```

Лямбда AST · строки 153–171

```
152 Захват лямбды — [&ReadResponseLineBuffer, &Socket, &bRecvOk]
154 Цикл — for (;;)
156   Объявляет — uint64 BytesRead = 0;
157   Вызывает Socket->Recv(ReadResponseLineBuffer, 1024, BytesRead, ESocketReceiveFlags::Peek)
158   Объявляет — FAnsiStringView ResponseView(reinterpret_cast<const ANSICHAR*>(ReadResponseLineBuffer), BytesRead);
159   Объявляет — int32 LineEndIndex = 0;
160   Если (ResponseView.FindChar('\r', LineEndIndex) && BytesRead >= LineEndIndex + 2)
162     Вызывает check(ResponseView[LineEndIndex + 1] == '\n')
163     Если (!Socket->Recv(ReadResponseLineBuffer, LineEndIndex + 2, BytesRead, ESocketReceiveFlags::None))
165       Записывает в bRecvOk значение false
167     Вызывает check(BytesRead == LineEndIndex + 2)
168     Возвращает ResponseView.Left(LineEndIndex)
```

<a id="sym-1576785"></a>

## IBuiltInHttpClientSocket::~IBuiltInHttpClientSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 13 · prototype

```
IBuiltInHttpClientSocket::~IBuiltInHttpClientSocket()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576786"></a>

## IBuiltInHttpClientSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 15 · prototype

```
bool IBuiltInHttpClientSocket::Send(const uint8 * Data,const uint64 DataSize)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576787"></a>

## IBuiltInHttpClientSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 16 · prototype

```
bool IBuiltInHttpClientSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576788"></a>

## IBuiltInHttpClientSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 17 · prototype

```
bool IBuiltInHttpClientSocket::HasPendingData(uint64 & PendingDataSize) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576789"></a>

## IBuiltInHttpClientSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 18 · prototype

```
void IBuiltInHttpClientSocket::Close()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576790"></a>

## IBuiltInHttpClientSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 23 · prototype

```
bool IBuiltInHttpClientSocket::IsAlive() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576791"></a>

## IBuiltInHttpClientSocketPool::~IBuiltInHttpClientSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 29 · prototype

```
IBuiltInHttpClientSocketPool::~IBuiltInHttpClientSocketPool()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576792"></a>

## IBuiltInHttpClientSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 31 · prototype

```
IBuiltInHttpClientSocket * IBuiltInHttpClientSocketPool::AcquireSocket(float TimeoutSeconds=-1.f)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576793"></a>

## IBuiltInHttpClientSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 32 · prototype

```
void IBuiltInHttpClientSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576794"></a>

## FBuiltInHttpClient::FBuiltInHttpClient

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 38 · prototype

```
FBuiltInHttpClient::FBuiltInHttpClient(TUniquePtr<IBuiltInHttpClientSocketPool> InSocketPool,FString InHostname)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576781)

<a id="sym-1576795"></a>

## FBuiltInHttpClient::~FBuiltInHttpClient

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 39 · prototype

```
FBuiltInHttpClient::~FBuiltInHttpClient()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576796"></a>

## FBuiltInHttpClient::SetPersistentHeaders

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 41 · prototype

```
void FBuiltInHttpClient::SetPersistentHeaders(TArrayView<const FAnsiString> InHeaders)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576782)

<a id="sym-1576797"></a>

## FBuiltInHttpClient::RequestSync

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 43 · prototype

```
FResult FBuiltInHttpClient::RequestSync(FAnsiStringView Url,EStorageServerContentType Accept,FAnsiStringView Verb,TOptional<FIoBuffer> OptPayload,EStorageServerContentType PayloadContentType,TOptional<FIoBuffer> OptDestination,float TimeoutSeconds,const bool bReportErrors)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576783)

<a id="sym-1576798"></a>

## FBuiltInHttpClient::RequestAsync

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClient.h, строка 54 · function

```
void FBuiltInHttpClient::RequestAsync(FResultCallback && Callback,FAnsiStringView Url,EStorageServerContentType Accept,FAnsiStringView Verb,TOptional<FIoBuffer> OptPayload,EStorageServerContentType PayloadContentType,TOptional<FIoBuffer> OptDestination,float TimeoutSeconds,const bool bReportErrors)
```

AST · строки 54–68

```
67 Вызывает Callback(RequestSync(Url, Accept, Verb, OptPayload, PayloadContentType, OptDestination, TimeoutSeconds, bReportErrors))
```

<a id="sym-1576799"></a>

## FBuiltInHttpClientFSocket::FBuiltInHttpClientFSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 11 · function

```
FBuiltInHttpClientFSocket::FBuiltInHttpClientFSocket(FSocket * InSocket)
```

AST · строки 11–14

```
12 Инициализирует — : Socket(InSocket)
13 Пустое тело функции.
```

<a id="sym-1576800"></a>

## FBuiltInHttpClientFSocket::~FBuiltInHttpClientFSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 16 · function

```
FBuiltInHttpClientFSocket::~FBuiltInHttpClientFSocket()
```

AST · строки 16–24

```
18 Если (Socket)
20   Вызывает Socket->Close()
21   Операция — delete Socket
22   Записывает в Socket значение nullptr
```

<a id="sym-1576801"></a>

## FBuiltInHttpClientFSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 26 · function

```
bool FBuiltInHttpClientFSocket::Send(const uint8 * Data,const uint64 DataSize)
```

AST · строки 26–53

```
28 Если (!Socket)
30   Возвращает false
33 Объявляет — uint64 TotalBytesSent = 0;
34 Цикл с условием — while (TotalBytesSent < DataSize)
36   Объявляет — const uint64 BytesRemaining = DataSize - TotalBytesSent;
37   Объявляет — const int32 BytesToSend = (int32)FMath::Min<uint64>(BytesRemaining, (uint64)INT32_MAX);
38   Объявляет — int32 BytesSent = 0;
39   Если (!Socket->Send(Data + TotalBytesSent, BytesToSend, BytesSent))
41     Возвращает false
43   Если (BytesSent <= 0)
47     Возвращает false
49   Обновляет TotalBytesSent операцией += с (uint64)BytesSent
52 Возвращает true
```

<a id="sym-1576802"></a>

## FBuiltInHttpClientFSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 55 · function

```
bool FBuiltInHttpClientFSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

AST · строки 55–70

```
57 Если (!Socket)
59   Возвращает false
62 Объявляет — int32 ReadBytes = 0;
63 Если (!Socket->Recv(Data, DataSize, ReadBytes, ReceiveFlags))
65   Возвращает false
68 Записывает в BytesRead значение ReadBytes
69 Возвращает true
```

<a id="sym-1576803"></a>

## FBuiltInHttpClientFSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 72 · function

```
bool FBuiltInHttpClientFSocket::HasPendingData(uint64 & PendingDataSize) const
```

AST · строки 72–79

```
74 Объявляет — uint32 PendingData;
75 Объявляет — bool bRes = Socket->HasPendingData(PendingData);
77 Записывает в PendingDataSize значение PendingData
78 Возвращает bRes
```

<a id="sym-1576804"></a>

## FBuiltInHttpClientFSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 81 · function

```
void FBuiltInHttpClientFSocket::Close()
```

Передаёт управление Socket->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает Socket->Close()
```

<a id="sym-1576805"></a>

## FBuiltInHttpClientFSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 86 · function

```
bool FBuiltInHttpClientFSocket::IsAlive() const
```

AST · строки 86–107

```
88 Если (!Socket)
90   Возвращает false
93 Если (Socket->GetConnectionState() != SCS_Connected)
95   Возвращает false
101 Если (Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::Zero()))
103   Возвращает false
106 Возвращает true
```

<a id="sym-1576806"></a>

## FBuiltInHttpClientFSocketPool::FBuiltInHttpClientFSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 109 · function

```
FBuiltInHttpClientFSocketPool::FBuiltInHttpClientFSocketPool(TSharedPtr<FInternetAddr> InServerAddr,ISocketSubsystem & InSocketSubsystem)
```

AST · строки 109–113

```
110 Инициализирует — : ServerAddr(InServerAddr) , SocketSubsystem(InSocketSubsystem)
112 Пустое тело функции.
```

<a id="sym-1576807"></a>

## FBuiltInHttpClientFSocketPool::~FBuiltInHttpClientFSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 115 · function

```
FBuiltInHttpClientFSocketPool::~FBuiltInHttpClientFSocketPool()
```

AST · строки 115–122

```
117 Объявляет — IBuiltInHttpClientSocket* Socket = nullptr;
118 Цикл с условием — while ((Socket = SocketPool.Pop()) != nullptr)
120   Операция — delete Socket
```

<a id="sym-1576808"></a>

## FBuiltInHttpClientFSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 124 · function

```
IBuiltInHttpClientSocket * FBuiltInHttpClientFSocketPool::AcquireSocket(float TimeoutSeconds)
```

AST с фрагментами · строки 124–170

```
129 Цикл с условием — while (IBuiltInHttpClientSocket* Pooled = SocketPool.Pop())
131   Если (Pooled->IsAlive())
133     Возвращает Pooled
135   Вызывает UE_LOGF(LogStorageServerConnection, Verbose, "Discarded stale pooled FSocket")
136   Операция — delete Pooled
139 Если (ServerAddr.IsValid())
141   Объявляет — FSocket* Socket = SocketSubsystem.CreateSocket(NAME_Stream, TEXT("StorageServer"), ServerAddr->GetProtocolType());
143   Вызывает Socket->SetNoDelay(true)
145   Если (TimeoutSeconds > 0.0f)
147     Вызывает Socket->SetNonBlocking(true)
149     Операция — ON_SCOPE_EXIT { Socket->SetNonBlocking(false); }
154     Если (Socket->Connect(*ServerAddr) && Socket->Wait(ESocketWaitConditions::WaitForWrite, FTimespan::FromSeconds(TimeoutSeconds)))
156       Возвращает new FBuiltInHttpClientFSocket(Socket)
159   Иначе
161     Если (Socket->Connect(*ServerAddr))
163       Возвращает new FBuiltInHttpClientFSocket(Socket)
167   Операция — delete Socket
169 Возвращает nullptr
```

<a id="sym-1576809"></a>

## FBuiltInHttpClientFSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.cpp, строка 172 · function

```
void FBuiltInHttpClientFSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

AST · строки 172–188

```
174 Объявляет — uint64 PendingDataSize = 0;
175 Если (bKeepAlive && !Socket->HasPendingData(PendingDataSize))
177   Вызывает SocketPool.Push(Socket)
179 Иначе
181   Если (PendingDataSize > 0)
183     Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Socket was not fully drained")
186   Операция — delete Socket
```

<a id="sym-1576810"></a>

## FBuiltInHttpClientFSocket::FBuiltInHttpClientFSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 15 · prototype

```
FBuiltInHttpClientFSocket::FBuiltInHttpClientFSocket(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576799)

<a id="sym-1576811"></a>

## FBuiltInHttpClientFSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 18 · prototype

```
bool FBuiltInHttpClientFSocket::Send(const uint8 * Data,const uint64 DataSize)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576801)

<a id="sym-1576812"></a>

## FBuiltInHttpClientFSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 19 · prototype

```
bool FBuiltInHttpClientFSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576802)

<a id="sym-1576813"></a>

## FBuiltInHttpClientFSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 20 · prototype

```
bool FBuiltInHttpClientFSocket::HasPendingData(uint64 & PendingDataSize) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576803)

<a id="sym-1576814"></a>

## FBuiltInHttpClientFSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 21 · prototype

```
void FBuiltInHttpClientFSocket::Close()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576804)

<a id="sym-1576815"></a>

## FBuiltInHttpClientFSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 22 · prototype

```
bool FBuiltInHttpClientFSocket::IsAlive() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576805)

<a id="sym-1576816"></a>

## FBuiltInHttpClientFSocketPool::FBuiltInHttpClientFSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 31 · prototype

```
FBuiltInHttpClientFSocketPool::FBuiltInHttpClientFSocketPool(TSharedPtr<FInternetAddr> InServerAddr,ISocketSubsystem & InSocketSubsystem)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576806)

<a id="sym-1576817"></a>

## FBuiltInHttpClientFSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 34 · prototype

```
IBuiltInHttpClientSocket * FBuiltInHttpClientFSocketPool::AcquireSocket(float TimeoutSeconds=-1.f)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576808)

<a id="sym-1576818"></a>

## FBuiltInHttpClientFSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientFSocket.h, строка 35 · prototype

```
void FBuiltInHttpClientFSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576809)

<a id="sym-1576819"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStorageServerPlatformBackend,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1576820"></a>

## FBuiltInHttpClientPlatformSocket::FBuiltInHttpClientPlatformSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 10 · function

```
FBuiltInHttpClientPlatformSocket::FBuiltInHttpClientPlatformSocket(IPlatformHostCommunication * InCommunication,IPlatformHostSocketPtr InSocket,int32 InProtocolNumber)
```

AST · строки 10–16

```
11 Инициализирует — : Communication(InCommunication) , Socket(InSocket) , ConnectionBuffer(1024 * 64) , ProtocolNumber(InProtocolNumber)
15 Пустое тело функции.
```

<a id="sym-1576821"></a>

## FBuiltInHttpClientPlatformSocket::~FBuiltInHttpClientPlatformSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 18 · function

```
FBuiltInHttpClientPlatformSocket::~FBuiltInHttpClientPlatformSocket()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Close()
```

<a id="sym-1576822"></a>

## FBuiltInHttpClientPlatformSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 23 · function

```
bool FBuiltInHttpClientPlatformSocket::Send(const uint8 * Data,const uint64 DataSize)
```

AST · строки 23–32

```
25 Если (!Socket || Socket->GetState() != IPlatformHostSocket::EConnectionState::Connected)
27   Возвращает false
30 Объявляет — const bool bSuccess = Socket->Send(Data, DataSize) == IPlatformHostSocket::EResultNet::Ok;
31 Возвращает bSuccess
```

<a id="sym-1576823"></a>

## FBuiltInHttpClientPlatformSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 34 · function

```
bool FBuiltInHttpClientPlatformSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

AST с фрагментами · строки 34–94

```
36 Если (!Socket || Socket->GetState() != IPlatformHostSocket::EConnectionState::Connected)
38   Возвращает false
41 Если (ConnectionBuffer.GetCapacity() < DataSize)
43   Вызывает UE_LOG(LogStorageServerPlatformBackend, Display, TEXT("ConnectionBuffer capacity is lower than requested data read (%" UINT64_FMT " vs %" UINT64_FMT ")"), ConnectionBuffer.GetCapacity(), DataSize)
46 Записывает в BytesRead значение 0
47 Если (ConnectionBuffer.IsEmpty())
49   Объявляет — uint8 Buffer[1024];
50   Если (Socket->Receive(Buffer, sizeof(Buffer), BytesRead, IPlatformHostSocket::EReceiveFlags::DontWait) != IPlatformHostSocket::EResultNet::Ok)
52     Возвращает false
55   Если (!ConnectionBuffer.Put(Buffer, BytesRead))
57     Вызывает UE_LOGF(LogStorageServerPlatformBackend, Display, "Couldn't fit the received data in the connection buffer")
61 Если (ReceiveFlags == ESocketReceiveFlags::Peek)
63   Вызывает ConnectionBuffer.Peek(Data, DataSize, BytesRead)
65 Иначе
65   Если (ReceiveFlags == ESocketReceiveFlags::WaitAll)
67     Вызывает ConnectionBuffer.Consume(Data, DataSize, BytesRead)
68     Объявляет — uint64 TotalBytesRead = BytesRead;
70     Цикл с условием — while (TotalBytesRead < DataSize)
72       Объявляет — const uint64 BytesToRead = DataSize - TotalBytesRead;
73       Если (Socket->Receive(Data + TotalBytesRead, BytesToRead, BytesRead, IPlatformHostSocket::EReceiveFlags::WaitAll) != IPlatformHostSocket::EResultNet::Ok)
75         Возвращает false
78       Обновляет TotalBytesRead операцией += с BytesRead
80       Если (TotalBytesRead > DataSize)
82         Вызывает UE_LOGF(LogStorageServerPlatformBackend, Display, "Exceeded what was supposed to be downloaded")
86     Записывает в BytesRead значение TotalBytesRead
88   Иначе
88     Если (ReceiveFlags == ESocketReceiveFlags::None)
90       Вызывает ConnectionBuffer.Consume(Data, DataSize, BytesRead)
93 Возвращает true
```

<a id="sym-1576824"></a>

## FBuiltInHttpClientPlatformSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 96 · function

```
bool FBuiltInHttpClientPlatformSocket::HasPendingData(uint64 & PendingDataSize) const
```

AST · строки 96–100

```
98 Записывает в PendingDataSize значение ConnectionBuffer.GetSize()
99 Возвращает PendingDataSize > 0
```

<a id="sym-1576825"></a>

## FBuiltInHttpClientPlatformSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 102 · function

```
void FBuiltInHttpClientPlatformSocket::Close()
```

Передаёт управление Communication->CloseConnection с аргументами Socket. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Communication->CloseConnection(Socket)
```

<a id="sym-1576826"></a>

## FBuiltInHttpClientPlatformSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 107 · function

```
bool FBuiltInHttpClientPlatformSocket::IsAlive() const
```

AST · строки 107–145

```
109 Если (!Socket || Socket->GetState() != IPlatformHostSocket::EConnectionState::Connected)
111   Возвращает false
116 Если (!ConnectionBuffer.IsEmpty())
118   Возвращает false
129 Объявляет — uint8 ProbeByte = 0;
130 Объявляет — uint64 BytesReceived = 0;
131 Объявляет — const IPlatformHostSocket::EResultNet ProbeResult = Socket->Receive(&ProbeByte, sizeof(ProbeByte), BytesReceived, IPlatformHostSocket::EReceiveFlags::DontWait);
134 Если (ProbeResult != IPlatformHostSocket::EResultNet::Ok)
136   Возвращает false
139 Если (BytesReceived > 0)
141   Возвращает false
144 Возвращает true
```

<a id="sym-1576827"></a>

## FBuiltInHttpClientPlatformSocketPool::FBuiltInHttpClientPlatformSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 147 · function

```
FBuiltInHttpClientPlatformSocketPool::FBuiltInHttpClientPlatformSocketPool(const FString InAddress)
```

AST · строки 147–153

```
148 Инициализирует — : Address(InAddress)
150 Записывает в Communication значение &FPlatformMisc::GetPlatformHostCommunication()
152 Вызывает UsedSockets.Init(false, 10)
```

<a id="sym-1576828"></a>

## FBuiltInHttpClientPlatformSocketPool::~FBuiltInHttpClientPlatformSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 155 · function

```
FBuiltInHttpClientPlatformSocketPool::~FBuiltInHttpClientPlatformSocketPool()
```

AST · строки 155–162

```
157 Объявляет — IBuiltInHttpClientSocket* Socket = nullptr;
158 Цикл с условием — while ((Socket = SocketPool.Pop()) != nullptr)
160   Операция — delete Socket
```

<a id="sym-1576829"></a>

## FBuiltInHttpClientPlatformSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 164 · function

```
IBuiltInHttpClientSocket * FBuiltInHttpClientPlatformSocketPool::AcquireSocket(float TimeoutSeconds)
```

AST · строки 164–234

```
168 Цикл с условием — while (IBuiltInHttpClientSocket* Pooled = SocketPool.Pop())
170   Если (Pooled->IsAlive())
172     Возвращает Pooled
174   Вызывает UE_LOGF(LogStorageServerPlatformBackend, Verbose, "Discarded stale pooled platform socket")
175   Операция — delete Pooled
178 Объявляет — int32 ProtocolNumber = -1;
179 Цикл с условием — while (ProtocolNumber == -1)
181   Объявляет — FScopeLock Lock(&UsedSocketsCS);
182   Записывает в ProtocolNumber значение UsedSockets.Find(false)
184   Если (ProtocolNumber == -1)
187     Вызывает UsedSocketsCV.Wait(UsedSocketsCS)
189   Иначе
191     Записывает в UsedSockets[ProtocolNumber] значение true
192     Выходит из ближайшего цикла или switch — break;
196 Объявляет — IPlatformHostSocket::EConnectionState ConnectionState = IPlatformHostSocket::EConnectionState::Unknown;
199 Объявляет — IPlatformHostSocketPtr PlatformSocket = Communication->OpenConnection(ProtocolNumber, *FString::Printf(TEXT("PlatformSocket %d"), ProtocolNumber));
200 Если (PlatformSocket)
202   Объявляет — float WaitingFor = 0.f;
203   Объявляет — const float SleepTime = 0.01f;
204   Записывает в ConnectionState значение PlatformSocket->GetState()
205   Цикл с условием — while (ConnectionState == IPlatformHostSocket::EConnectionState::Created)
207     Если ((TimeoutSeconds != -1.f) && (WaitingFor > TimeoutSeconds))
209       Вызывает UE_LOGF(LogStorageServerPlatformBackend, Error, "Platform connection timed out")
210       Выходит из ближайшего цикла или switch — break;
213     Вызывает FPlatformProcess::Sleep(SleepTime)
214     Обновляет WaitingFor операцией += с SleepTime
215     Записывает в ConnectionState значение PlatformSocket->GetState()
219 Если (ConnectionState == IPlatformHostSocket::EConnectionState::Connected)
221   Возвращает new FBuiltInHttpClientPlatformSocket(Communication, PlatformSocket, ProtocolNumber)
223 Иначе
225   Если (PlatformSocket)
227     Вызывает Communication->CloseConnection(PlatformSocket)
230   Объявляет — FScopeLock Lock(&UsedSocketsCS);
231   Записывает в UsedSockets[ProtocolNumber] значение false
232   Возвращает nullptr
```

<a id="sym-1576830"></a>

## FBuiltInHttpClientPlatformSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.cpp, строка 236 · function

```
void FBuiltInHttpClientPlatformSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

AST · строки 236–260

```
238 Объявляет — uint64 PendingDataSize = 0;
239 Если (bKeepAlive && !Socket->HasPendingData(PendingDataSize))
241   Вызывает SocketPool.Push(Socket)
243 Иначе
245   Объявляет — const int32 ProtocolNumber = static_cast<FBuiltInHttpClientPlatformSocket*>(Socket)->GetProtocolNumber();
247   Если (PendingDataSize > 0)
249     Вызывает UE_LOGF(LogStorageServerPlatformBackend, Fatal, "Socket was not fully drained")
252   Операция — delete Socket
255   Объявляет — FScopeLock Lock(&UsedSocketsCS);
256   Записывает в UsedSockets[ProtocolNumber] значение false
257   Вызывает UsedSocketsCV.NotifyOne()
```

<a id="sym-1576831"></a>

## FConnectionCircularBuffer::FConnectionCircularBuffer

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 16 · function

```
FConnectionCircularBuffer::FConnectionCircularBuffer(uint64 InCapacity)
```

AST · строки 16–20

```
17 Инициализирует — : CapacityMask(FMath::RoundUpToPowerOfTwo(InCapacity) - 1)
19 Записывает в Allocation значение new uint8[GetCapacity()]
```

<a id="sym-1576832"></a>

## FConnectionCircularBuffer::~FConnectionCircularBuffer

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 22 · function

```
FConnectionCircularBuffer::~FConnectionCircularBuffer()
```

AST · строки 22–25

```
24 Операция — delete[] Allocation
```

<a id="sym-1576833"></a>

## FConnectionCircularBuffer::operator []

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 27 · function

```
uint8 FConnectionCircularBuffer::operator [](uint64 Index) const
```

AST с фрагментами · строки 27–30

```
29 Возвращает const_cast<FConnectionCircularBuffer*>(this)->operator[](Index)
```

<a id="sym-1576834"></a>

## FConnectionCircularBuffer::operator []

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 32 · function

```
uint8 & FConnectionCircularBuffer::operator [](uint64 Index)
```

Границы Ctags · строки 32–37

```
34 Вызывает check(Index < GetSize())
35 Объявляет — uint64 DataOffset = (Index + Tail) & (CapacityMask);
36 Возвращает Allocation[DataOffset]
```

<a id="sym-1576835"></a>

## FConnectionCircularBuffer::GetSize

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 39 · function

```
uint64 FConnectionCircularBuffer::GetSize() const
```

AST · строки 39–42

```
41 Возвращает Size
```

<a id="sym-1576836"></a>

## FConnectionCircularBuffer::GetCapacity

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 44 · function

```
uint64 FConnectionCircularBuffer::GetCapacity() const
```

AST · строки 44–47

```
46 Возвращает CapacityMask + 1
```

<a id="sym-1576837"></a>

## FConnectionCircularBuffer::IsEmpty

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 49 · function

```
bool FConnectionCircularBuffer::IsEmpty() const
```

Результат определяет оператор == для левого операнда Size и правого операнда 0.

AST · строки 49–52

```
51 Возвращает Size == 0
```

<a id="sym-1576838"></a>

## FConnectionCircularBuffer::Clear

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 54 · function

```
void FConnectionCircularBuffer::Clear()
```

AST · строки 54–59

```
56 Записывает в Tail значение 0
57 Записывает в Head значение 0
58 Записывает в Size значение 0
```

<a id="sym-1576839"></a>

## FConnectionCircularBuffer::SpaceLeft

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 61 · function

```
uint64 FConnectionCircularBuffer::SpaceLeft() const
```

AST · строки 61–64

```
63 Возвращает GetCapacity() - Size
```

<a id="sym-1576840"></a>

## FConnectionCircularBuffer::Peek

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 66 · function

```
void FConnectionCircularBuffer::Peek(uint8 * Data,const uint64 DataSize,uint64 & OutSize)
```

AST · строки 66–81

```
68 Записывает в OutSize значение FMath::Min(DataSize, Size)
70 Если (OutSize + Tail > GetCapacity())
72   Объявляет — uint64 LenToEnd = GetCapacity() - Tail;
73   Объявляет — uint64 LenFromBegin = OutSize - LenToEnd;
74   Вызывает FMemory::Memcpy(Data, Allocation + Tail, LenToEnd)
75   Вызывает FMemory::Memcpy(Data + LenToEnd, Allocation, LenFromBegin)
77 Иначе
79   Вызывает FMemory::Memcpy(Data, Allocation + Tail, OutSize)
```

<a id="sym-1576841"></a>

## FConnectionCircularBuffer::Consume

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 83 · function

```
void FConnectionCircularBuffer::Consume(uint8 * Data,const uint64 DataSize,uint64 & OutSize)
```

AST · строки 83–95

```
85 Вызывает Peek(Data, DataSize, OutSize)
86 Записывает в Tail значение (Tail + OutSize) & CapacityMask
88 Обновляет Size операцией -= с OutSize
90 Если (Size == 0)
92   Записывает в Head значение 0
93   Записывает в Tail значение 0
```

<a id="sym-1576842"></a>

## FConnectionCircularBuffer::Put

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 97 · function

```
bool FConnectionCircularBuffer::Put(uint8 * Data,uint64 DataSize)
```

AST · строки 97–121

```
99 Если (DataSize > SpaceLeft())
101   Возвращает false
104 Если (DataSize + Head > GetCapacity())
106   Объявляет — uint64 LenToEnd = GetCapacity() - Head;
107   Объявляет — uint64 LenFromBegin = DataSize - LenToEnd;
108   Вызывает FMemory::Memcpy(Allocation + Head, Data, LenToEnd)
109   Вызывает FMemory::Memcpy(Allocation, Data + LenToEnd, LenFromBegin)
111 Иначе
113   Вызывает FMemory::Memcpy(Allocation + Head, Data, DataSize)
116 Записывает в Head значение (Head + DataSize) & (CapacityMask)
118 Обновляет Size операцией += с DataSize
120 Возвращает true
```

<a id="sym-1576843"></a>

## FBuiltInHttpClientPlatformSocket::FBuiltInHttpClientPlatformSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 134 · prototype

```
FBuiltInHttpClientPlatformSocket::FBuiltInHttpClientPlatformSocket(IPlatformHostCommunication * InCommunication,IPlatformHostSocketPtr InSocket,int32 InProtocolNumber)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576820)

<a id="sym-1576844"></a>

## FBuiltInHttpClientPlatformSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 137 · prototype

```
bool FBuiltInHttpClientPlatformSocket::Send(const uint8 * Data,const uint64 DataSize)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576822)

<a id="sym-1576845"></a>

## FBuiltInHttpClientPlatformSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 138 · prototype

```
bool FBuiltInHttpClientPlatformSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576823)

<a id="sym-1576846"></a>

## FBuiltInHttpClientPlatformSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 139 · prototype

```
bool FBuiltInHttpClientPlatformSocket::HasPendingData(uint64 & PendingDataSize) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576824)

<a id="sym-1576847"></a>

## FBuiltInHttpClientPlatformSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 140 · prototype

```
void FBuiltInHttpClientPlatformSocket::Close()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576825)

<a id="sym-1576848"></a>

## FBuiltInHttpClientPlatformSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 141 · prototype

```
bool FBuiltInHttpClientPlatformSocket::IsAlive() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576826)

<a id="sym-1576849"></a>

## FBuiltInHttpClientPlatformSocket::GetProtocolNumber

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 143 · function

```
int32 FBuiltInHttpClientPlatformSocket::GetProtocolNumber() const
```

AST · строки 143–143

```
143 Возвращает ProtocolNumber
```

<a id="sym-1576850"></a>

## FBuiltInHttpClientPlatformSocketPool::FBuiltInHttpClientPlatformSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 155 · prototype

```
FBuiltInHttpClientPlatformSocketPool::FBuiltInHttpClientPlatformSocketPool(const FString InAddress)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576827)

<a id="sym-1576851"></a>

## FBuiltInHttpClientPlatformSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 158 · prototype

```
IBuiltInHttpClientSocket * FBuiltInHttpClientPlatformSocketPool::AcquireSocket(float TimeoutSeconds=-1.f)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576829)

<a id="sym-1576852"></a>

## FBuiltInHttpClientPlatformSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientPlatformSocket.h, строка 159 · prototype

```
void FBuiltInHttpClientPlatformSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576830)

<a id="sym-1576853"></a>

## TranslateFlags

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 14 · function

```
int TranslateFlags(ESocketReceiveFlags::Type Flags)
```

AST · строки 14–32

```
16 Объявляет — int TranslatedFlags = 0;
18 Если (Flags & ESocketReceiveFlags::Peek)
20   Обновляет TranslatedFlags операцией |= с MSG_PEEK
21   Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_MSG_DONTWAIT
22     Обновляет TranslatedFlags операцией |= с MSG_DONTWAIT
26 Если (Flags & ESocketReceiveFlags::WaitAll)
28   Обновляет TranslatedFlags операцией |= с MSG_WAITALL
31 Возвращает TranslatedFlags
```

<a id="sym-1576854"></a>

## FBuiltInHttpClientUDSSocket::FBuiltInHttpClientUDSSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 34 · function

```
FBuiltInHttpClientUDSSocket::FBuiltInHttpClientUDSSocket(uint64 InSocket)
```

AST · строки 34–37

```
35 Инициализирует — : Socket(InSocket)
36 Пустое тело функции.
```

<a id="sym-1576855"></a>

## FBuiltInHttpClientUDSSocket::~FBuiltInHttpClientUDSSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 39 · function

```
FBuiltInHttpClientUDSSocket::~FBuiltInHttpClientUDSSocket()
```

AST · строки 39–45

```
41 Если (Socket != INVALID_SOCKET)
43   Вызывает closesocket(Socket)
```

<a id="sym-1576856"></a>

## FBuiltInHttpClientUDSSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 46 · function

```
bool FBuiltInHttpClientUDSSocket::Send(const uint8 * Data,const uint64 DataSize)
```

AST · строки 46–72

```
50 Если (Socket == INVALID_SOCKET)
52   Возвращает false
55 Объявляет — uint64 TotalBytesSent = 0;
56 Цикл с условием — while (TotalBytesSent < DataSize)
58   Объявляет — const uint64 BytesRemaining = DataSize - TotalBytesSent;
59   Объявляет — const int32 BytesToSend = (int32)FMath::Min<uint64>(BytesRemaining, (uint64)INT32_MAX);
60   Объявляет — int32 BytesSent = send(Socket, (const char*)(Data + TotalBytesSent), BytesToSend, 0);
61   Если (BytesSent <= 0)
66     Возвращает false
68   Обновляет TotalBytesSent операцией += с (uint64)BytesSent
71 Возвращает true
```

<a id="sym-1576857"></a>

## FBuiltInHttpClientUDSSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 74 · function

```
bool FBuiltInHttpClientUDSSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

AST · строки 74–108

```
80 Записывает в BytesRead значение 0
82 Если (Socket == INVALID_SOCKET)
84   Возвращает false
87 Если (DataSize > INT_MAX)
89   Возвращает false
92 Объявляет — int ReadBytes = recv(Socket, (char*)Data, (int)DataSize, TranslateFlags(ReceiveFlags));
95 Если (ReadBytes >= 0)
97   Записывает в BytesRead значение (uint64)ReadBytes
98   Возвращает true
101 Записывает в ReadBytes значение 0
103 Объявляет — int Code = WSAGetLastError();
104 Если (Code == WSAEWOULDBLOCK)
105   Возвращает true
107 Возвращает false
```

<a id="sym-1576858"></a>

## FBuiltInHttpClientUDSSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 110 · function

```
bool FBuiltInHttpClientUDSSocket::HasPendingData(uint64 & PendingDataSize) const
```

AST · строки 110–134

```
113 Записывает в PendingDataSize значение 0
114 Если (Socket == INVALID_SOCKET)
116   Возвращает false
119 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_IOCTL
121   Объявляет — uint32 DataAvailable = 0;
122   Если (ioctlsocket(Socket, FIONREAD, (u_long*)(&DataAvailable)) == 0)
124     Записывает в PendingDataSize значение DataAvailable
125     Возвращает (PendingDataSize > 0)
127   Иначе
129     Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Call to obtain the pending data on socket failed")
133 Возвращает false
```

<a id="sym-1576859"></a>

## FBuiltInHttpClientUDSSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 136 · function

```
void FBuiltInHttpClientUDSSocket::Close()
```

AST · строки 136–143

```
138 Если (Socket != INVALID_SOCKET)
140   Вызывает closesocket(Socket)
141   Записывает в Socket значение INVALID_SOCKET
```

<a id="sym-1576860"></a>

## FBuiltInHttpClientUDSSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 145 · function

```
bool FBuiltInHttpClientUDSSocket::IsAlive() const
```

AST · строки 145–177

```
147 Если (Socket == INVALID_SOCKET)
149   Возвращает false
161 Объявляет — fd_set ReadSet;
162 Вызывает FD_ZERO(&ReadSet)
163 Вызывает FD_SET(Socket, &ReadSet)
165 Объявляет — timeval ZeroTimeout = { 0, 0 };
166 Объявляет — const int SelectResult = select(0, &ReadSet, nullptr, nullptr, &ZeroTimeout);
168 Если (SelectResult == 0)
171   Возвращает true
176 Возвращает false
```

<a id="sym-1576861"></a>

## FBuiltInHttpClientUDSSocketPool::FBuiltInHttpClientUDSSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 179 · function

```
FBuiltInHttpClientUDSSocketPool::FBuiltInHttpClientUDSSocketPool(FString InServerAddr)
```

AST · строки 179–183

```
181 Инициализирует — : Address(InServerAddr)
182 Пустое тело функции.
```

<a id="sym-1576862"></a>

## FBuiltInHttpClientUDSSocketPool::~FBuiltInHttpClientUDSSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 185 · function

```
FBuiltInHttpClientUDSSocketPool::~FBuiltInHttpClientUDSSocketPool()
```

AST · строки 185–192

```
187 Объявляет — IBuiltInHttpClientSocket* Socket = nullptr;
188 Цикл с условием — while ((Socket = SocketPool.Pop()) != nullptr)
190   Операция — delete Socket
```

<a id="sym-1576863"></a>

## FBuiltInHttpClientUDSSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 194 · function

```
IBuiltInHttpClientSocket * FBuiltInHttpClientUDSSocketPool::AcquireSocket(float TimeoutSeconds)
```

AST · строки 194–319

```
200 Цикл с условием — while (IBuiltInHttpClientSocket* Pooled = SocketPool.Pop())
202   Если (Pooled->IsAlive())
204     Возвращает Pooled
206   Вызывает UE_LOGF(LogStorageServerConnection, Verbose, "Discarded stale pooled UDS socket")
207   Операция — delete Pooled
210 Объявляет — SOCKET ListenSocket = socket(AF_UNIX, SOCK_STREAM, 0);
211 Если (ListenSocket == INVALID_SOCKET)
213   Вызывает UE_LOGF(LogStorageServerConnection, Error, "failed to create AF_UNIX socket")
214   Возвращает nullptr
217 Объявляет — SOCKADDR_UN SocketAddress = { 0 };
218 Записывает в SocketAddress.sun_family значение AF_UNIX
219 Объявляет — TExternalStringBuilder<char> Builder(SocketAddress.sun_path, UNIX_PATH_MAX);
220 Вызывает Builder.Append(*Address, Address.Len())
222 Объявляет — bool bConnected = false;
223 Объявляет — int ConnectError = 0;
225 Если (TimeoutSeconds > 0.0f)
229   Объявляет — uint32 NonBlocking = 1;
230   Если (ioctlsocket(ListenSocket, FIONBIO, (u_long*)(&NonBlocking)) == 0)
232     Объявляет — const int InitialResult = connect(ListenSocket, (struct sockaddr*)&SocketAddress, sizeof(SOCKADDR_UN));
233     Если (InitialResult == 0)
235       Записывает в bConnected значение true
237     Иначе
239       Записывает в ConnectError значение WSAGetLastError()
240       Если (ConnectError == WSAEWOULDBLOCK || ConnectError == WSAEINPROGRESS)
242         Объявляет — fd_set WriteSet;
243         Вызывает FD_ZERO(&WriteSet)
244         Вызывает FD_SET(ListenSocket, &WriteSet)
246         Объявляет — fd_set ErrorSet;
247         Вызывает FD_ZERO(&ErrorSet)
248         Вызывает FD_SET(ListenSocket, &ErrorSet)
250         Объявляет — timeval Timeout;
251         Записывает в Timeout.tv_sec значение (long)TimeoutSeconds
252         Записывает в Timeout.tv_usec значение (long)((TimeoutSeconds - (float)Timeout.tv_sec) * 1000000.0f)
254         Объявляет — const int SelectResult = select(0, nullptr, &WriteSet, &ErrorSet, &Timeout);
255         Если (SelectResult > 0 && FD_ISSET(ListenSocket, &WriteSet))
257           Объявляет — int SockError = 0;
258           Объявляет — int SockErrorLen = sizeof(SockError);
259           Если (getsockopt(ListenSocket, SOL_SOCKET, SO_ERROR, (char*)&SockError, &SockErrorLen) == 0 && SockError == 0)
261             Записывает в bConnected значение true
263           Иначе
265             Записывает в ConnectError значение SockError
268         Иначе
268           Если (SelectResult == 0)
270             Записывает в ConnectError значение WSAETIMEDOUT
272           Иначе
274             Записывает в ConnectError значение WSAGetLastError()
284     Объявляет — uint32 Blocking = 0;
285     Если (ioctlsocket(ListenSocket, FIONBIO, (u_long*)(&Blocking)) != 0)
287       Если (bConnected)
289         Записывает в ConnectError значение WSAGetLastError()
290         Записывает в bConnected значение false
294   Иначе
296     Записывает в ConnectError значение WSAGetLastError()
299 Иначе
301   Если (connect(ListenSocket, (struct sockaddr*)&SocketAddress, sizeof(SOCKADDR_UN)) == 0)
303     Записывает в bConnected значение true
305   Иначе
307     Записывает в ConnectError значение WSAGetLastError()
311 Если (!bConnected)
313   Вызывает UE_LOGF(LogStorageServerConnection, Error, "connect failed: %ls (WSA error %d)", *Address, ConnectError)
314   Вызывает closesocket(ListenSocket)
315   Возвращает nullptr
318 Возвращает new FBuiltInHttpClientUDSSocket(ListenSocket)
```

<a id="sym-1576864"></a>

## FBuiltInHttpClientUDSSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.cpp, строка 321 · function

```
void FBuiltInHttpClientUDSSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

AST · строки 321–339

```
325 Объявляет — uint64 PendingDataSize = 0;
326 Если (bKeepAlive && !Socket->HasPendingData(PendingDataSize))
328   Вызывает SocketPool.Push(Socket)
330 Иначе
332   Если (PendingDataSize > 0)
334     Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Socket was not fully drained")
337   Операция — delete Socket
```

<a id="sym-1576865"></a>

## FBuiltInHttpClientUDSSocket::FBuiltInHttpClientUDSSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 13 · prototype

```
FBuiltInHttpClientUDSSocket::FBuiltInHttpClientUDSSocket(uint64 InSocket)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576854)

<a id="sym-1576866"></a>

## FBuiltInHttpClientUDSSocket::Send

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 16 · prototype

```
bool FBuiltInHttpClientUDSSocket::Send(const uint8 * Data,const uint64 DataSize)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576856)

<a id="sym-1576867"></a>

## FBuiltInHttpClientUDSSocket::Recv

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 20 · prototype

```
bool FBuiltInHttpClientUDSSocket::Recv(uint8 * Data,const uint64 DataSize,uint64 & BytesRead,ESocketReceiveFlags::Type ReceiveFlags)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576857)

<a id="sym-1576868"></a>

## FBuiltInHttpClientUDSSocket::HasPendingData

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 26 · prototype

```
bool FBuiltInHttpClientUDSSocket::HasPendingData(uint64 & PendingDataSize) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576858)

<a id="sym-1576869"></a>

## FBuiltInHttpClientUDSSocket::Close

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 29 · prototype

```
void FBuiltInHttpClientUDSSocket::Close()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576859)

<a id="sym-1576870"></a>

## FBuiltInHttpClientUDSSocket::IsAlive

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 31 · prototype

```
bool FBuiltInHttpClientUDSSocket::IsAlive() const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576860)

<a id="sym-1576871"></a>

## FBuiltInHttpClientUDSSocketPool::FBuiltInHttpClientUDSSocketPool

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 40 · prototype

```
FBuiltInHttpClientUDSSocketPool::FBuiltInHttpClientUDSSocketPool(FString InServerAddr)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576861)

<a id="sym-1576872"></a>

## FBuiltInHttpClientUDSSocketPool::AcquireSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 43 · prototype

```
IBuiltInHttpClientSocket * FBuiltInHttpClientUDSSocketPool::AcquireSocket(float TimeoutSeconds=-1.f)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576863)

<a id="sym-1576873"></a>

## FBuiltInHttpClientUDSSocketPool::ReleaseSocket

Source/Runtime/StorageServerClient/Private/BuiltInHttpClient/BuiltInHttpClientUDSSocket.h, строка 46 · prototype

```
void FBuiltInHttpClientUDSSocketPool::ReleaseSocket(IBuiltInHttpClientSocket * Socket,bool bKeepAlive)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576864)

<a id="sym-1576874"></a>

## StorageServer::FCacheChunkInfo::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 22 · function

```
bool StorageServer::FCacheChunkInfo::SetChunkInfo(const TOptional<uint64> & OptModTag,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

AST · строки 22–43

```
28 Объявляет — bool bResult = true;
29 Если (OptModTag)
31   Записывает в bResult значение ModTag.IsSet() ? *ModTag == *OptModTag : true
32   Записывает в ModTag значение *OptModTag
34 Если (OptRawSize)
36   Записывает в RawSize значение *OptRawSize
38 Если (OptRawBlockSize)
40   Записывает в RawBlockSize значение *OptRawBlockSize
42 Возвращает bResult
```

<a id="sym-1576875"></a>

## StorageServer::FCacheChunkInfo::operator =

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 45 · function

```
FCacheChunkInfo & StorageServer::FCacheChunkInfo::operator =(const FCacheChunkInfo & Other)
```

Границы Ctags · строки 45–51

```
47 Записывает в ModTag значение Other.ModTag
48 Записывает в RawSize значение Other.RawSize
49 Записывает в RawBlockSize значение Other.RawBlockSize
50 Возвращает *this
```

<a id="sym-1576876"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 53 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FCacheChunkInfo & Info)
```

Границы Ctags · строки 53–59

```
55 Операция — Ar << Info.ModTag
56 Операция — Ar << Info.RawSize
57 Операция — Ar << Info.RawBlockSize
58 Возвращает Ar
```

<a id="sym-1576877"></a>

## StorageServer::FCacheEntry::GetChunkInterval

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 71 · function

```
TInterval<uint64> StorageServer::FCacheEntry::GetChunkInterval() const
```

Возвращает результат TInterval с аргументами ChunkOffset, ChunkSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает TInterval(ChunkOffset, ChunkSize)
```

<a id="sym-1576878"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 76 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FCacheEntry & Entry)
```

Границы Ctags · строки 76–85

```
78 Операция — Ar << Entry.ChunkOffset
79 Операция — Ar << Entry.ChunkSize
80 Операция — Ar << Entry.StorageOffset
81 Операция — Ar << Entry.StorageSize
82 Операция — Ar << Entry.StorageHash
83 Операция — Ar << Entry.StorageContentType
84 Возвращает Ar
```

<a id="sym-1576879"></a>

## StorageServer::ICacheJournal::~ICacheJournal

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 93 · prototype

```
StorageServer::ICacheJournal::~ICacheJournal()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576880"></a>

## StorageServer::ICacheJournal::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 96 · prototype

```
void StorageServer::ICacheJournal::Flush(bool bImmediate)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576881"></a>

## StorageServer::ICacheJournal::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 99 · prototype

```
void StorageServer::ICacheJournal::InvalidateAll()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576882"></a>

## StorageServer::ICacheJournal::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 102 · prototype

```
void StorageServer::ICacheJournal::Invalidate(const FIoChunkId & ChunkId)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576883"></a>

## StorageServer::ICacheJournal::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 109 · prototype

```
bool StorageServer::ICacheJournal::SetChunkInfo(const FIoChunkId & ChunkId,const TOptional<uint64> & OptModTag,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576884"></a>

## StorageServer::ICacheJournal::TryGetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 117 · prototype

```
bool StorageServer::ICacheJournal::TryGetChunkInfo(const FIoChunkId & ChunkId,FCacheChunkInfo & OutChunkInfo)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576885"></a>

## StorageServer::ICacheJournal::AddEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 124 · prototype

```
bool StorageServer::ICacheJournal::AddEntry(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576886"></a>

## StorageServer::ICacheJournal::TryGetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 130 · prototype

```
bool StorageServer::ICacheJournal::TryGetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576887"></a>

## StorageServer::ICacheJournal::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 139 · prototype

```
void StorageServer::ICacheJournal::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576888"></a>

## StorageServer::ICacheJournal::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 145 · prototype

```
void StorageServer::ICacheJournal::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576889"></a>

## StorageServer::ICacheJournal::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournal.h, строка 152 · prototype

```
void StorageServer::ICacheJournal::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576890"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCacheJournal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1576891"></a>

## StorageServer::FCacheJournalSectioned::FCacheJournalSectioned

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 28 · function

```
StorageServer::FCacheJournalSectioned::FCacheJournalSectioned(FStringView InJournalPath)
```

AST · строки 28–43

```
29 Инициализирует — : JournalFilePath(InJournalPath)
31 Вызывает JournalFileHandle.Reset(IPlatformFile::GetPlatformPhysical().OpenWrite(*JournalFilePath, true, true))
34 Если (!LoadCacheJournal())
36   Вызывает InvalidateAll()
38 Иначе
41   Вызывает ValidateJournal()
```

<a id="sym-1576892"></a>

## StorageServer::FCacheJournalSectioned::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 45 · function

```
void StorageServer::FCacheJournalSectioned::Flush(bool bImmediate)
```

AST · строки 45–62

```
47 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSectioned::Flush)
49 Если (bImmediate)
51   Вызывает FlushImmediate()
53 Иначе
55   Объявляет — UE::TScopeLock _(CriticalSection);
57   Если (FlushTask.IsCompleted())
59     Записывает в FlushTask значение UE::Tasks::Launch(TEXT("CacheJournalFlush"), [this]() {FlushImmediate();})
```

<a id="sym-1576893"></a>

## StorageServer::FCacheJournalSectioned::Flush::__anon2cc746fd0102

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 59 · function

```
StorageServer::FCacheJournalSectioned::Flush::__anon2cc746fd0102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [this]
59 Вызывает FlushImmediate()
```

<a id="sym-1576894"></a>

## StorageServer::FCacheJournalSectioned::FlushImmediate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 64 · function

```
void StorageServer::FCacheJournalSectioned::FlushImmediate()
```

AST · строки 64–118

```
66 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSectioned::FlushImmediate)
68 Объявляет — UE::TScopeLock _(CriticalSection);
70 Объявляет — TArray<uint8> SerializationBuffer;
72 Объявляет — bool bNeedsFlush = false;
74 Если (bPagesModified)
76   Объявляет — FJournalHeader Header;
77   Записывает в Header.Magic значение FILE_MAGIC
78   Записывает в Header.Version значение JOURNAL_VERSION
79   Записывает в Header.PageCount значение ChunkPages.Num() + ChunkInfoPages.Num()
81   Вызывает SerializationBuffer.SetNum(0, EAllowShrinking::No)
82   Объявляет — FMemoryWriter Ar(SerializationBuffer);
83   Операция — Ar << Header
85   Если (!ensure(SerializationBuffer.Num() <= FJournalHeader::SerializedSize))
87     Завершает вызов без значения
90   Если (!JournalFileHandle->Seek(0))
92     Завершает вызов без значения
95   Если (!JournalFileHandle->Write(SerializationBuffer.GetData(), SerializationBuffer.Num()))
97     Завершает вызов без значения
100   Записывает в bPagesModified значение false
101   Записывает в bNeedsFlush значение true
104 Перебор — for (FJournalChunkPage& Page : ChunkPages)
106   Обновляет bNeedsFlush операцией |= с Page.Flush(JournalFileHandle.Get(), SerializationBuffer)
109 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
111   Обновляет bNeedsFlush операцией |= с Page.Flush(JournalFileHandle.Get(), SerializationBuffer)
114 Если (bNeedsFlush)
116   Вызывает JournalFileHandle->Flush(true)
```

<a id="sym-1576895"></a>

## StorageServer::FCacheJournalSectioned::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 120 · function

```
void StorageServer::FCacheJournalSectioned::InvalidateAll()
```

AST · строки 120–132

```
122 Объявляет — UE::TScopeLock _(CriticalSection);
124 Вызывает ChunkPages.Empty()
125 Вызывает ChunkInfoPages.Empty()
126 Вызывает ResetJournalFilePos()
128 Вызывает TRACE_COUNTER_SET(ZenJournalSectionedChunks, 0)
129 Вызывает TRACE_COUNTER_SET(ZenJournalSectionedEntries, 0)
131 Записывает в bPagesModified значение true
```

<a id="sym-1576896"></a>

## StorageServer::FCacheJournalSectioned::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 134 · function

```
void StorageServer::FCacheJournalSectioned::Invalidate(const FIoChunkId & ChunkId)
```

AST · строки 134–147

```
136 Объявляет — UE::TScopeLock _(CriticalSection);
138 Перебор — for (FJournalChunkPage& Page : ChunkPages)
140   Вызывает Page.Invalidate(ChunkId)
143 Перебор — for (FJournalChunkInfoPage& InfoPage : ChunkInfoPages)
145   Вызывает InfoPage.Invalidate(ChunkId)
```

<a id="sym-1576897"></a>

## StorageServer::FCacheJournalSectioned::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 149 · function

```
bool StorageServer::FCacheJournalSectioned::SetChunkInfo(const FIoChunkId & ChunkId,const TOptional<uint64> & OptModHash,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

AST · строки 149–171

```
151 Объявляет — UE::TScopeLock _(CriticalSection);
153 Объявляет — FCacheChunkInfo ChunkInfo;
154 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
156   Если (Page.GetEntry(ChunkId, ChunkInfo))
158     Объявляет — const bool bHashesMatch = ChunkInfo.SetChunkInfo(OptModHash, OptRawSize, OptRawBlockSize);
159     Вызывает Page.Add(ChunkId, ChunkInfo)
160     Возвращает bHashesMatch
164 Объявляет — FJournalChunkInfoPage* Page = FindOrAddChunkInfoPage(ChunkId);
165 Вызывает check(Page != nullptr && !Page->IsFull())
167 Вызывает ChunkInfo.SetChunkInfo(OptModHash, OptRawSize, OptRawBlockSize)
168 Вызывает Page->Add(ChunkId, ChunkInfo)
169 Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSectionedEntries)
170 Возвращает true
```

<a id="sym-1576898"></a>

## StorageServer::FCacheJournalSectioned::TryGetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 173 · function

```
bool StorageServer::FCacheJournalSectioned::TryGetChunkInfo(const FIoChunkId & ChunkId,FCacheChunkInfo & OutChunkInfo)
```

AST · строки 173–186

```
175 Объявляет — UE::TScopeLock _(CriticalSection);
177 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
179   Если (Page.GetEntry(ChunkId, OutChunkInfo))
181     Возвращает true
185 Возвращает false
```

<a id="sym-1576899"></a>

## StorageServer::FCacheJournalSectioned::AddEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 188 · function

```
bool StorageServer::FCacheJournalSectioned::AddEntry(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

AST · строки 188–203

```
190 Объявляет — UE::TScopeLock _(CriticalSection);
192 Объявляет — FCacheEntry OutEntry;
193 Если (TryGetEntry(ChunkId, Entry.ChunkOffset, Entry.ChunkSize, OutEntry))
195   Возвращает false
198 Объявляет — FJournalChunkPage* Page = FindOrAddChunkPage(ChunkId);
199 Вызывает check(Page != nullptr && !Page->IsFull())
201 Объявляет — EJournalPageResult Res = Page->Add(ChunkId, Entry);
202 Возвращает Res == EJournalPageResult::Ok
```

<a id="sym-1576900"></a>

## StorageServer::FCacheJournalSectioned::TryGetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 205 · function

```
bool StorageServer::FCacheJournalSectioned::TryGetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

AST · строки 205–218

```
207 Объявляет — UE::TScopeLock _(CriticalSection);
209 Перебор — for (FJournalChunkPage& Page : ChunkPages)
211   Если (Page.GetEntry(ChunkId, ChunkOffset, ChunkSize, OutEntry))
213     Возвращает true
217 Возвращает false
```

<a id="sym-1576901"></a>

## StorageServer::FCacheJournalSectioned::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 220 · function

```
void StorageServer::FCacheJournalSectioned::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

AST · строки 220–228

```
222 Объявляет — UE::TScopeLock _(CriticalSection);
224 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
226   Вызывает Page.IterateChunkIds(MoveTemp(Callback))
```

<a id="sym-1576902"></a>

## StorageServer::FCacheJournalSectioned::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 230 · function

```
void StorageServer::FCacheJournalSectioned::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

AST · строки 230–238

```
232 Объявляет — UE::TScopeLock _(CriticalSection);
234 Перебор — for (FJournalChunkPage& Page : ChunkPages)
236   Вызывает Page.IterateCacheEntriesForChunkId(ChunkId, MoveTemp(Callback))
```

<a id="sym-1576903"></a>

## StorageServer::FCacheJournalSectioned::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 240 · function

```
void StorageServer::FCacheJournalSectioned::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

AST · строки 240–248

```
242 Объявляет — UE::TScopeLock _(CriticalSection);
244 Перебор — for (FJournalChunkPage& Page : ChunkPages)
246   Вызывает Page.IterateCacheEntries(MoveTemp(Callback))
```

<a id="sym-1576904"></a>

## StorageServer::FCacheJournalSectioned::LoadCacheJournal

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 250 · function

```
bool StorageServer::FCacheJournalSectioned::LoadCacheJournal()
```

AST с фрагментами · строки 250–388

```
252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSectioned::LoadCacheJournal)
254 Объявляет — UE::TScopeLock _(CriticalSection);
256 Если (!JournalFileHandle.IsValid() || JournalFileHandle->Size() < FJournalHeader::SerializedSize)
258   Возвращает false
261 Объявляет — TArray<uint8> SerializationBuffer;
262 Вызывает SerializationBuffer.Reserve(JOURNAL_PAGE_SIZE)
264 Объявляет — FJournalHeader Header;
267 Вызывает SerializationBuffer.SetNum(FJournalHeader::SerializedSize, EAllowShrinking::No)
269 Если (!JournalFileHandle->ReadAt(SerializationBuffer.GetData(), SerializationBuffer.Num(), 0))
271   Возвращает false
274 Объявляет — FMemoryReader HeaderAr(SerializationBuffer);
275 Операция — HeaderAr << Header
277 Если (Header.Magic != FILE_MAGIC)
279   Вызывает UE_LOGF(LogCacheJournal, Warning, "Journal file has wrong magic number, the journal is corrupt")
280   Вызывает InvalidateAll()
281   Возвращает false
284 Если (Header.Version != JOURNAL_VERSION)
286   Вызывает UE_LOGF(LogCacheJournal, Warning, "Journal file is of different version %d, supported %d", Header.Version, JOURNAL_VERSION)
287   Вызывает InvalidateAll()
288   Возвращает false
292 Объявляет — int64 ReadCursor = FJournalHeader::SerializedSize;
293 Объявляет — uint64 PageCount = 0;
295 Объявляет — uint64 ChunkInfoEntryCount = 0;
296 Объявляет — uint64 ChunkEntryCount = 0;
298 Цикл с условием — while ((ReadCursor + FJournalPageHeader::SerializedSize < JournalFileHandle->Size()) && (PageCount < Header.PageCount))
300   Объявляет — const int64 PageOffset = ReadCursor;
302   Объявляет — FJournalPageHeader PageHeader;
303   Вызывает SerializationBuffer.SetNum(FJournalPageHeader::SerializedSize, EAllowShrinking::No)
305   Если (!JournalFileHandle->ReadAt(SerializationBuffer.GetData(), SerializationBuffer.Num(), PageOffset))
307     Вызывает UE_LOGF(LogCacheJournal, Warning, "Failed to read page header from section in journal file")
308     Возвращает false
311   Объявляет — FMemoryReader HeaderAr(SerializationBuffer);
312   Операция — HeaderAr << PageHeader
314   Если (PageHeader.Magic != PAGE_MAGIC)
316     Вызывает UE_LOGF(LogCacheJournal, Warning, "Section has wrong magic number, the journal is corrupt")
317     Вызывает InvalidateAll()
318     Возвращает false
321   Если (PageHeader.PageSize > JOURNAL_PAGE_SIZE || PageHeader.DataSize >= PageHeader.PageSize)
323     Вызывает UE_LOGF(LogCacheJournal, Warning, "Section has wrong size, the journal is corrupt")
324     Вызывает InvalidateAll()
325     Возвращает false
328   Вызывает SerializationBuffer.SetNum(PageHeader.DataSize, EAllowShrinking::No)
330   Если (!JournalFileHandle->ReadAt(SerializationBuffer.GetData(), SerializationBuffer.Num(), PageOffset + FJournalPageHeader::SerializedSize))
332     Вызывает UE_LOGF(LogCacheJournal, Warning, "Failed to read page from section in journal file.")
333     Вызывает InvalidateAll()
334     Возвращает false
337   Объявляет — const FIoHash DataHash = FIoHash::HashBuffer(SerializationBuffer.GetData(), SerializationBuffer.Num());
339   Если (DataHash != PageHeader.DataHash)
341     Вызывает UE_LOGF(LogCacheJournal, Warning, "Page has invalid data hash, the journal is corrupt.")
342     Вызывает InvalidateAll()
343     Возвращает false
346   Объявляет — FJournalPageBase* Page = nullptr;
347   Выбор ветви — switch (PageHeader.Type)
349     Ветка EPageType::Chunk
350       Записывает в Page значение &ChunkPages.Add_GetRef({ PageHeader.PageSize, GMaxChunkEntries })
351       Выходит из ближайшего цикла или switch — break;
352     Ветка EPageType::ChunkInfo
353       Записывает в Page значение &ChunkInfoPages.Add_GetRef({ PageHeader.PageSize, GMaxChunkInfoEntries })
354       Выходит из ближайшего цикла или switch — break;
355     Ветка default
356       Вызывает UE_LOGF(LogCacheJournal, Warning, "Unknown page type in journal file.")
357       Вызывает InvalidateAll()
358       Возвращает false
361   Вызывает Page->SetFilePos(PageOffset)
363   Объявляет — FMemoryReader BodyAr(SerializationBuffer);
364   Операция — BodyAr << *Page
366   Обновляет ReadCursor операцией += с PageHeader.PageSize
367   Операция — PageCount++
369   Выбор ветви — switch (PageHeader.Type)
371     Ветка EPageType::Chunk
372       Обновляет ChunkEntryCount операцией += с ((FJournalChunkPage*)Page)->GetEntryCount()
373       Выходит из ближайшего цикла или switch — break;
374     Ветка EPageType::ChunkInfo
375       Обновляет ChunkInfoEntryCount операцией += с ((FJournalChunkInfoPage*)Page)->GetEntryCount()
376       Выходит из ближайшего цикла или switch — break;
377     Ветка default
378       Выходит из ближайшего цикла или switch — break;
382 Вызывает TRACE_COUNTER_SET(ZenJournalSectionedChunks, ChunkEntryCount)
383 Вызывает TRACE_COUNTER_SET(ZenJournalSectionedEntries, ChunkInfoEntryCount)
385 Вызывает UE_LOG(LogCacheJournal, Display, TEXT("Cache journal loaded. Imported %d chunk pages with %" UINT64_FMT " entries and %d chunk info pages with %" UINT64_FMT " info entries."), ChunkPages.Num(), ChunkEntryCount, ChunkInfoPages.Num(), ChunkInfoEntryCount)
387 Возвращает true
```

<a id="sym-1576905"></a>

## StorageServer::FCacheJournalSectioned::ValidateJournal

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 390 · function

```
void StorageServer::FCacheJournalSectioned::ValidateJournal()
```

AST · строки 390–449

```
392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSectioned::ValidateJournal)
394 Объявляет — UE::TScopeLock _(CriticalSection);
396 Объявляет — TArray<FIoChunkId> InvalidChunkIds;
397 Объявляет — auto ValidateEntryInfo = [&InvalidChunkIds, this](const FIoChunkId& ChunkId, const FCacheEntry& CacheEntry) { FCacheChunkInfo ChunkInfo; if (!TryGetChunkInfo(ChunkId, ChunkInfo)) { InvalidChunkIds.Add(ChunkId); } };
406 Объявляет — TSet<FIoChunkId> ChunkIdSet;
407 Объявляет — TArray<FIoChunkId> DuplicateChunkIds;
408 Объявляет — auto ValidateChunkId = [&](const FIoChunkId& ChunkId, const FCacheChunkInfo& ChunkInfo) { const uint8* ChunkdIdBytes = ChunkId.GetData(); const int32 IdByteCount = ChunkId.GetSize() - sizeof(decltype(ChunkId.GetChunkType())); if (!FMemory::Memcmp(ChunkdIdBytes, FIoChunkId::InvalidChunkId.GetData(), IdByteCount)) { InvalidChunkIds.Add(ChunkId); } if (ChunkIdSet.Contains(ChunkId)) { DuplicateChunkIds.Add(ChunkId); } else { ChunkIdSet.Add(ChunkId); } };
428 Вызывает IterateChunkIds(ValidateChunkId)
429 Вызывает IterateCacheEntries(ValidateEntryInfo)
430 Перебор — for (const FIoChunkId& ChunkId : InvalidChunkIds)
432   Вызывает Invalidate(ChunkId)
435 Перебор — for (const FIoChunkId& ChunkId : DuplicateChunkIds)
437   Вызывает Invalidate(ChunkId)
440 Если (InvalidChunkIds.Num() > 0)
442   Вызывает UE_LOGF(LogCacheJournal, Warning, "There were %d invalid zen cache journal entries.", InvalidChunkIds.Num())
445 Если (DuplicateChunkIds.Num() > 0)
447   Вызывает UE_LOGF(LogCacheJournal, Warning, "There were %d duplicate chunk id entries.", DuplicateChunkIds.Num())
```

<a id="sym-1576906"></a>

## StorageServer::FCacheJournalSectioned::ValidateJournal::__anon2cc746fd0202

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 398 · function

```
StorageServer::FCacheJournalSectioned::ValidateJournal::__anon2cc746fd0202(const FIoChunkId& ChunkId, const FCacheEntry& CacheEntry)
```

Лямбда AST · строки 398–404

```
397 Захват лямбды — [&InvalidChunkIds, this]
399 Объявляет — FCacheChunkInfo ChunkInfo;
400 Если (!TryGetChunkInfo(ChunkId, ChunkInfo))
402   Вызывает InvalidChunkIds.Add(ChunkId)
```

<a id="sym-1576907"></a>

## StorageServer::FCacheJournalSectioned::ValidateJournal::__anon2cc746fd0302

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 409 · function

```
StorageServer::FCacheJournalSectioned::ValidateJournal::__anon2cc746fd0302(const FIoChunkId& ChunkId, const FCacheChunkInfo& ChunkInfo)
```

Лямбда AST · строки 409–426

```
408 Захват лямбды — [&]
410 Объявляет — const uint8* ChunkdIdBytes = ChunkId.GetData();
411 Объявляет — const int32 IdByteCount = ChunkId.GetSize() - sizeof(decltype(ChunkId.GetChunkType()));
413 Если (!FMemory::Memcmp(ChunkdIdBytes, FIoChunkId::InvalidChunkId.GetData(), IdByteCount))
415   Вызывает InvalidChunkIds.Add(ChunkId)
418 Если (ChunkIdSet.Contains(ChunkId))
420   Вызывает DuplicateChunkIds.Add(ChunkId)
422 Иначе
424   Вызывает ChunkIdSet.Add(ChunkId)
```

<a id="sym-1576908"></a>

## StorageServer::FCacheJournalSectioned::FindOrAddChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 451 · function

```
FJournalChunkInfoPage * StorageServer::FCacheJournalSectioned::FindOrAddChunkInfoPage(const FIoChunkId & ChunkId)
```

AST · строки 451–467

```
453 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
455   Вызывает check(!Page.Contains(ChunkId))
458 Перебор — for (FJournalChunkInfoPage& Page : ChunkInfoPages)
460   Если (!Page.IsFull())
462     Возвращает &Page
466 Возвращает AddChunkInfoPage()
```

<a id="sym-1576909"></a>

## StorageServer::FCacheJournalSectioned::FindOrAddChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 469 · function

```
FJournalChunkPage * StorageServer::FCacheJournalSectioned::FindOrAddChunkPage(const FIoChunkId & ChunkId)
```

AST · строки 469–486

```
471 Объявляет — FJournalChunkPage* LastPage = nullptr;
472 Перебор — for (FJournalChunkPage& Page : ChunkPages)
474   Если (!Page.IsFull())
476     Записывает в LastPage значение &Page
478     Если (Page.Contains(ChunkId))
480       Возвращает &Page
485 Возвращает LastPage ? LastPage : AddChunkPage()
```

<a id="sym-1576910"></a>

## StorageServer::FCacheJournalSectioned::AddChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 488 · function

```
FJournalChunkInfoPage * StorageServer::FCacheJournalSectioned::AddChunkInfoPage()
```

AST · строки 488–494

```
490 Объявляет — FJournalChunkInfoPage* Page = &ChunkInfoPages.Add_GetRef({ JOURNAL_PAGE_SIZE, GMaxChunkInfoEntries });
491 Вызывает Page->SetFilePos(AllocateJournalFilePos(Page->GetPageSize()))
492 Записывает в bPagesModified значение true
493 Возвращает Page
```

<a id="sym-1576911"></a>

## StorageServer::FCacheJournalSectioned::AddChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 496 · function

```
FJournalChunkPage * StorageServer::FCacheJournalSectioned::AddChunkPage()
```

AST · строки 496–502

```
498 Объявляет — FJournalChunkPage* Page = &ChunkPages.Add_GetRef({ JOURNAL_PAGE_SIZE, GMaxChunkEntries });
499 Вызывает Page->SetFilePos(AllocateJournalFilePos(Page->GetPageSize()))
500 Записывает в bPagesModified значение true
501 Возвращает Page
```

<a id="sym-1576912"></a>

## StorageServer::FJournalPageBase::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 504 · function

```
bool StorageServer::FJournalPageBase::Flush(IFileHandle * JournalFile,TArray<uint8> & SerializationBuffer)
```

AST с фрагментами · строки 504–560

```
506 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FJournalPageBase::Flush)
508 Если (!bDirty)
510   Возвращает false
513 Вызывает SerializationBuffer.SetNum(0, EAllowShrinking::No)
514 Объявляет — FMemoryWriter BodyAr(SerializationBuffer);
515 Операция — BodyAr << *this
517 Если (!ensureMsgf(SerializationBuffer.Num() + FJournalPageHeader::SerializedSize <= PageSize, TEXT("Page %u serialized to %i bytes > max size of %" INT64_FMT), EnumToUnderlyingType(PageType), SerializationBuffer.Num() + FJournalPageHeader::SerializedSize, PageSize))
519   Возвращает false
522 Объявляет — FJournalPageHeader Descriptor;
523 Записывает в Descriptor.Magic значение PAGE_MAGIC
524 Записывает в Descriptor.Type значение PageType
525 Записывает в Descriptor.PageSize значение PageSize
526 Записывает в Descriptor.DataSize значение SerializationBuffer.Num()
527 Записывает в Descriptor.DataHash значение FIoHash::HashBuffer(SerializationBuffer.GetData(), SerializationBuffer.Num())
529 Объявляет — TArray<uint8, TInlineAllocator<128>> HeaderBuffer;
530 Объявляет — TMemoryWriterBase HeaderAr(HeaderBuffer);
531 Операция — HeaderAr << Descriptor
533 Если (!ensure(HeaderBuffer.Num() <= FJournalPageHeader::SerializedSize))
535   Возвращает false
538 Если (!JournalFile->Seek(FilePos))
540   Возвращает false
543 Если (!JournalFile->Write(HeaderBuffer.GetData(), HeaderBuffer.Num()))
545   Возвращает false
548 Если (!JournalFile->Seek(FilePos + FJournalPageHeader::SerializedSize))
550   Возвращает false
553 Если (!JournalFile->Write(SerializationBuffer.GetData(), SerializationBuffer.Num()))
555   Возвращает false
558 Записывает в bDirty значение false
559 Возвращает true
```

<a id="sym-1576913"></a>

## StorageServer::FJournalChunkInfoPage::FJournalChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 562 · function

```
StorageServer::FJournalChunkInfoPage::FJournalChunkInfoPage(int64 InPageSize,int32 InMaxEntries)
```

AST · строки 562–566

```
563 Инициализирует — : FJournalPageBase(EPageType::ChunkInfo, InPageSize) , MaxEntryCount(InMaxEntries)
565 Пустое тело функции.
```

<a id="sym-1576914"></a>

## StorageServer::FJournalChunkInfoPage::Add

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 568 · function

```
EJournalPageResult StorageServer::FJournalChunkInfoPage::Add(const FIoChunkId & ChunkId,const FCacheChunkInfo & Entry)
```

AST · строки 568–585

```
570 Объявляет — FCacheChunkInfo* ChunkInfo = Entries.Find(ChunkId);
571 Если (ChunkInfo)
573   Записывает в *ChunkInfo значение Entry
574   Возвращает EJournalPageResult::EntryAlreadyExists
577 Если (Entries.Num() >= MaxEntryCount)
579   Возвращает EJournalPageResult::PageFull
582 Вызывает Entries.Add(ChunkId, Entry)
583 Записывает в bDirty значение true
584 Возвращает EJournalPageResult::Ok
```

<a id="sym-1576915"></a>

## StorageServer::FJournalChunkInfoPage::GetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 587 · function

```
bool StorageServer::FJournalChunkInfoPage::GetEntry(const FIoChunkId & ChunkId,FCacheChunkInfo & Info)
```

AST · строки 587–597

```
589 Объявляет — FCacheChunkInfo* ChunkInfo = Entries.Find(ChunkId);
590 Если (!ChunkInfo)
592   Возвращает false
595 Записывает в Info значение *ChunkInfo
596 Возвращает true
```

<a id="sym-1576916"></a>

## StorageServer::FJournalChunkInfoPage::Contains

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 599 · function

```
bool StorageServer::FJournalChunkInfoPage::Contains(const FIoChunkId & ChunkId) const
```

Возвращает результат Entries.Contains с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает Entries.Contains(ChunkId)
```

<a id="sym-1576917"></a>

## StorageServer::FJournalChunkInfoPage::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 604 · function

```
void StorageServer::FJournalChunkInfoPage::Invalidate(const FIoChunkId & ChunkId)
```

AST · строки 604–612

```
606 Объявляет — const bool bRemoved = Entries.Remove(ChunkId) > 0;
607 Если (bRemoved)
609   Вызывает TRACE_COUNTER_DECREMENT(ZenJournalSectionedEntries)
610   Записывает в bDirty значение true
```

<a id="sym-1576918"></a>

## StorageServer::FJournalChunkInfoPage::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 614 · function

```
void StorageServer::FJournalChunkInfoPage::InvalidateAll()
```

AST · строки 614–618

```
616 Записывает в bDirty значение Entries.Num() > 0
617 Вызывает Entries.Empty()
```

<a id="sym-1576919"></a>

## StorageServer::FJournalChunkInfoPage::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 620 · function

```
void StorageServer::FJournalChunkInfoPage::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

AST · строки 620–626

```
622 Перебор — for (const TTuple<FIoChunkId, FCacheChunkInfo>& Entry : Entries)
624   Вызывает Callback(Entry.Key, Entry.Value)
```

<a id="sym-1576920"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 628 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalChunkInfoPage & Page)
```

Границы Ctags · строки 628–632

```
630 Операция — Ar << Page.Entries
631 Возвращает Ar
```

<a id="sym-1576921"></a>

## StorageServer::FJournalChunkPage::FJournalChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 634 · function

```
StorageServer::FJournalChunkPage::FJournalChunkPage(int64 InPageSize,int32 InMaxEntries)
```

AST · строки 634–638

```
635 Инициализирует — : FJournalPageBase(EPageType::Chunk, InPageSize) , MaxEntryCount(InMaxEntries)
637 Пустое тело функции.
```

<a id="sym-1576922"></a>

## StorageServer::FJournalChunkPage::Add

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 640 · function

```
EJournalPageResult StorageServer::FJournalChunkPage::Add(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

AST · строки 640–664

```
642 Если (Entries.Num() >= MaxEntryCount)
644   Возвращает EJournalPageResult::PageFull
647 Объявляет — FCacheEntry Out;
648 Если (GetEntry(ChunkId, Entry.ChunkOffset, Entry.ChunkSize, Out))
650   Возвращает EJournalPageResult::EntryAlreadyExists
653 Объявляет — FJournalStoreEntry StoreEntry;
654 Записывает в StoreEntry.ChunkId значение ChunkId
655 Записывает в StoreEntry.Entry значение Entry
656 Записывает в StoreEntry.bValid значение true
657 Объявляет — int32 Idx = Entries.Add(StoreEntry);
658 Объявляет — FIntervalMap& IntervalMap = ChunkMap.FindOrAdd(ChunkId);
659 Вызывает IntervalMap.Add(Entry.GetChunkInterval(), Idx)
661 Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSectionedChunks)
662 Записывает в bDirty значение true
663 Возвращает EJournalPageResult::Ok
```

<a id="sym-1576923"></a>

## StorageServer::FJournalChunkPage::GetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 666 · function

```
bool StorageServer::FJournalChunkPage::GetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

AST · строки 666–680

```
668 Объявляет — FIntervalMap* IntervalMap = ChunkMap.Find(ChunkId);
669 Если (IntervalMap)
671   Объявляет — int32* EntryIdx = IntervalMap->Find(TInterval<uint64>(ChunkOffset, ChunkSize));
672   Если (EntryIdx)
674     Записывает в OutEntry значение Entries[*EntryIdx].Entry
675     Возвращает true
679 Возвращает false
```

<a id="sym-1576924"></a>

## StorageServer::FJournalChunkPage::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 682 · function

```
void StorageServer::FJournalChunkPage::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

AST · строки 682–692

```
684 Объявляет — FIntervalMap* IntervalMap = ChunkMap.Find(ChunkId);
685 Если (IntervalMap)
687   Цикл — for (auto It = IntervalMap->CreateConstIterator(); It; ++It)
689     Вызывает Callback(Entries[It.Value()].Entry)
```

<a id="sym-1576925"></a>

## StorageServer::FJournalChunkPage::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 694 · function

```
void StorageServer::FJournalChunkPage::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

AST · строки 694–700

```
696 Перебор — for (FJournalStoreEntry& Entry : Entries)
698   Вызывает Callback(Entry.ChunkId, Entry.Entry)
```

<a id="sym-1576926"></a>

## StorageServer::FJournalChunkPage::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 702 · function

```
void StorageServer::FJournalChunkPage::Invalidate(const FIoChunkId & ChunkId)
```

AST · строки 702–719

```
704 Объявляет — FIntervalMap* IntervalMap = ChunkMap.Find(ChunkId);
705 Если (!IntervalMap)
707   Завершает вызов без значения
710 Цикл — for (auto It = IntervalMap->CreateIterator(); It; ++It)
712   Записывает в Entries[It.Value()].bValid значение false
715 Вызывает TRACE_COUNTER_DECREMENT(ZenJournalSectionedChunks)
716 Вызывает ChunkMap.Remove(ChunkId)
717 Записывает в bDirty значение true
718 Записывает в bContainsInvalidEntries значение true
```

<a id="sym-1576927"></a>

## StorageServer::FJournalChunkPage::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 721 · function

```
void StorageServer::FJournalChunkPage::InvalidateAll()
```

AST · строки 721–726

```
723 Вызывает Entries.Empty()
724 Вызывает ChunkMap.Empty()
725 Записывает в bDirty значение true
```

<a id="sym-1576928"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.cpp, строка 728 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalChunkPage & Page)
```

Границы Ctags · строки 728–773

```
730 Объявляет — bool bNeedsMapRebuild = Ar.IsLoading();
731 Если (Page.bContainsInvalidEntries)
733   Объявляет — TArray<FJournalStoreEntry> ValidEntries;
734   Вызывает ValidEntries.Reserve(Page.Entries.Num())
736   Объявляет — const int32 EntriesCount = Page.Entries.Num();
737   Цикл — for (int32 Idx = 0; Idx < EntriesCount; ++Idx)
739     Если (Page.Entries[Idx].bValid)
741       Вызывает ValidEntries.Add(Page.Entries[Idx])
745   Записывает в Page.Entries значение MoveTemp(ValidEntries)
746   Записывает в Page.bContainsInvalidEntries значение false
748   Записывает в bNeedsMapRebuild значение true
751 Операция — Ar << Page.Entries
753 Если (bNeedsMapRebuild)
755   Вызывает Page.ChunkMap.Empty()
757   Объявляет — const int32 EntryCount = Page.Entries.Num();
758   Цикл — for (int32 Idx = 0; Idx < EntryCount; ++Idx)
760     Объявляет — FJournalStoreEntry& StoreEntry = Page.Entries[Idx];
761     Если (!StoreEntry.bValid)
763       Записывает в Page.bContainsInvalidEntries значение true
764       Переходит к следующей итерации — continue;
767     Объявляет — FJournalChunkPage::FIntervalMap& IntervalMap = Page.ChunkMap.FindOrAdd(StoreEntry.ChunkId);
768     Вызывает IntervalMap.Add(StoreEntry.Entry.GetChunkInterval(), Idx)
772 Возвращает Ar
```

<a id="sym-1576929"></a>

## StorageServer::FJournalStoreEntry::operator <

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 27 · function

```
bool StorageServer::FJournalStoreEntry::operator <(const FJournalStoreEntry & Other) const
```

Результат определяет оператор < для левого операнда ChunkId и правого операнда Other.ChunkId.

AST · строки 27–30

```
29 Возвращает ChunkId < Other.ChunkId
```

<a id="sym-1576930"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 32 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalStoreEntry & StoreEntry)
```

Границы Ctags · строки 32–38

```
34 Операция — Ar << StoreEntry.ChunkId
35 Операция — Ar << StoreEntry.Entry
36 Операция — Ar << StoreEntry.bValid
37 Возвращает Ar
```

<a id="sym-1576931"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 57 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalHeader & Header)
```

Границы Ctags · строки 57–63

```
59 Операция — Ar << Header.Magic
60 Операция — Ar << Header.Version
61 Операция — Ar << Header.PageCount
62 Возвращает Ar
```

<a id="sym-1576932"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 76 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalPageHeader & Desc)
```

Границы Ctags · строки 76–84

```
78 Операция — Ar << Desc.Magic
79 Операция — Ar << Desc.PageSize
80 Операция — Ar << Desc.DataSize
81 Операция — Ar << Desc.DataHash
82 Операция — Ar << Desc.Type
83 Возвращает Ar
```

<a id="sym-1576933"></a>

## StorageServer::FJournalPageBase::FJournalPageBase

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 90 · function

```
StorageServer::FJournalPageBase::FJournalPageBase(EPageType InPageType,int64 InPageSize)
```

AST · строки 90–95

```
91 Инициализирует — : FilePos(-1) , PageSize(InPageSize) , PageType(InPageType)
94 Пустое тело функции.
```

<a id="sym-1576934"></a>

## StorageServer::FJournalPageBase::~FJournalPageBase

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 97 · prototype

```
StorageServer::FJournalPageBase::~FJournalPageBase()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576935"></a>

## StorageServer::FJournalPageBase::Contains

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 99 · prototype

```
bool StorageServer::FJournalPageBase::Contains(const FIoChunkId &) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576936"></a>

## StorageServer::FJournalPageBase::IsFull

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 100 · prototype

```
bool StorageServer::FJournalPageBase::IsFull() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576937"></a>

## StorageServer::FJournalPageBase::SetFilePos

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 102 · function

```
void StorageServer::FJournalPageBase::SetFilePos(int64 FileCursor)
```

Выполняет присваивание FilePos из FileCursor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в FilePos значение FileCursor
```

<a id="sym-1576938"></a>

## StorageServer::FJournalPageBase::GetFilePos

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 107 · function

```
int64 StorageServer::FJournalPageBase::GetFilePos() const
```

AST · строки 107–110

```
109 Возвращает FilePos
```

<a id="sym-1576939"></a>

## StorageServer::FJournalPageBase::GetPageSize

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 112 · function

```
int64 StorageServer::FJournalPageBase::GetPageSize() const
```

AST · строки 112–115

```
114 Возвращает PageSize
```

<a id="sym-1576940"></a>

## StorageServer::FJournalPageBase::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 117 · prototype

```
bool StorageServer::FJournalPageBase::Flush(IFileHandle * JournalFile,TArray<uint8> & SerializationBuffer)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576912)

<a id="sym-1576941"></a>

## StorageServer::operator <<

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 119 · function

```
FArchive & StorageServer::operator <<(FArchive & Ar,FJournalPageBase & Page)
```

Границы Ctags · строки 119–123

```
121 Вызывает Page.Serialize(Ar)
122 Возвращает Ar
```

<a id="sym-1576942"></a>

## StorageServer::FJournalPageBase::Serialize

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 131 · prototype

```
void StorageServer::FJournalPageBase::Serialize(FArchive & Ar)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1576943"></a>

## StorageServer::FJournalChunkInfoPage::FJournalChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 137 · prototype

```
StorageServer::FJournalChunkInfoPage::FJournalChunkInfoPage(int64 InPageSize,int32 InMaxEntries)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576913)

<a id="sym-1576944"></a>

## StorageServer::FJournalChunkInfoPage::Add

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 139 · prototype

```
EJournalPageResult StorageServer::FJournalChunkInfoPage::Add(const FIoChunkId & ChunkId,const FCacheChunkInfo & Entry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576914)

<a id="sym-1576945"></a>

## StorageServer::FJournalChunkInfoPage::GetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 140 · prototype

```
bool StorageServer::FJournalChunkInfoPage::GetEntry(const FIoChunkId & ChunkId,FCacheChunkInfo & Info)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576915)

<a id="sym-1576946"></a>

## StorageServer::FJournalChunkInfoPage::Contains

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 141 · prototype

```
bool StorageServer::FJournalChunkInfoPage::Contains(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1577.md#sym-1576916)

<a id="sym-1576947"></a>

## StorageServer::FJournalChunkInfoPage::IsFull

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 142 · function

```
bool StorageServer::FJournalChunkInfoPage::IsFull() const
```

AST · строки 142–145

```
144 Возвращает Entries.Num() >= MaxEntryCount
```

<a id="sym-1576948"></a>

## StorageServer::FJournalChunkInfoPage::GetEntryCount

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 146 · function

```
int32 StorageServer::FJournalChunkInfoPage::GetEntryCount() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Entries.Num()
```

<a id="sym-1576949"></a>

## StorageServer::FJournalChunkInfoPage::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 151 · prototype

```
void StorageServer::FJournalChunkInfoPage::Invalidate(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576917)

<a id="sym-1576950"></a>

## StorageServer::FJournalChunkInfoPage::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 152 · prototype

```
void StorageServer::FJournalChunkInfoPage::InvalidateAll()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576918)

<a id="sym-1576951"></a>

## StorageServer::FJournalChunkInfoPage::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 154 · prototype

```
void StorageServer::FJournalChunkInfoPage::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576919)

<a id="sym-1576952"></a>

## StorageServer::FJournalChunkInfoPage::Serialize

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 162 · function

```
void StorageServer::FJournalChunkInfoPage::Serialize(FArchive & Ar)
```

AST · строки 162–165

```
164 Операция — Ar << *this
```

<a id="sym-1576953"></a>

## StorageServer::FJournalChunkPage::FJournalChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 171 · prototype

```
StorageServer::FJournalChunkPage::FJournalChunkPage(int64 InPageSize,int32 InMaxEntries)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576921)

<a id="sym-1576954"></a>

## StorageServer::FJournalChunkPage::Add

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 173 · prototype

```
EJournalPageResult StorageServer::FJournalChunkPage::Add(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576922)

<a id="sym-1576955"></a>

## StorageServer::FJournalChunkPage::GetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 174 · prototype

```
bool StorageServer::FJournalChunkPage::GetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576923)

<a id="sym-1576956"></a>

## StorageServer::FJournalChunkPage::Contains

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 175 · function

```
bool StorageServer::FJournalChunkPage::Contains(const FIoChunkId & ChunkId) const
```

Возвращает результат ChunkMap.Contains с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает ChunkMap.Contains(ChunkId)
```

<a id="sym-1576957"></a>

## StorageServer::FJournalChunkPage::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 180 · prototype

```
void StorageServer::FJournalChunkPage::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576924)

<a id="sym-1576958"></a>

## StorageServer::FJournalChunkPage::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 181 · prototype

```
void StorageServer::FJournalChunkPage::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576925)

<a id="sym-1576959"></a>

## StorageServer::FJournalChunkPage::IsFull

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 182 · function

```
bool StorageServer::FJournalChunkPage::IsFull() const
```

AST · строки 182–185

```
184 Возвращает Entries.Num() == MaxEntryCount
```

<a id="sym-1576960"></a>

## StorageServer::FJournalChunkPage::GetEntryCount

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 186 · function

```
int32 StorageServer::FJournalChunkPage::GetEntryCount() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает Entries.Num()
```

<a id="sym-1576961"></a>

## StorageServer::FJournalChunkPage::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 191 · prototype

```
void StorageServer::FJournalChunkPage::Invalidate(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576926)

<a id="sym-1576962"></a>

## StorageServer::FJournalChunkPage::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 192 · prototype

```
void StorageServer::FJournalChunkPage::InvalidateAll()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576927)

<a id="sym-1576963"></a>

## StorageServer::FJournalChunkPage::Serialize

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 203 · function

```
void StorageServer::FJournalChunkPage::Serialize(FArchive & Ar)
```

AST · строки 203–206

```
205 Операция — Ar << *this
```

<a id="sym-1576964"></a>

## StorageServer::FCacheJournalSectioned::FCacheJournalSectioned

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 213 · prototype

```
StorageServer::FCacheJournalSectioned::FCacheJournalSectioned(FStringView JournalPath)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576891)

<a id="sym-1576965"></a>

## StorageServer::FCacheJournalSectioned::~FCacheJournalSectioned

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 214 · prototype

```
StorageServer::FCacheJournalSectioned::~FCacheJournalSectioned()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1576966"></a>

## StorageServer::FCacheJournalSectioned::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 216 · prototype

```
void StorageServer::FCacheJournalSectioned::Flush(bool bImmediate)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576892)

<a id="sym-1576967"></a>

## StorageServer::FCacheJournalSectioned::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 217 · prototype

```
void StorageServer::FCacheJournalSectioned::InvalidateAll()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576895)

<a id="sym-1576968"></a>

## StorageServer::FCacheJournalSectioned::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 218 · prototype

```
void StorageServer::FCacheJournalSectioned::Invalidate(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576896)

<a id="sym-1576969"></a>

## StorageServer::FCacheJournalSectioned::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 220 · prototype

```
bool StorageServer::FCacheJournalSectioned::SetChunkInfo(const FIoChunkId & ChunkId,const TOptional<uint64> & OptModHash,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576897)

<a id="sym-1576970"></a>

## StorageServer::FCacheJournalSectioned::TryGetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 221 · prototype

```
bool StorageServer::FCacheJournalSectioned::TryGetChunkInfo(const FIoChunkId & ChunkId,FCacheChunkInfo & OutChunkInfo)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576898)

<a id="sym-1576971"></a>

## StorageServer::FCacheJournalSectioned::AddEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 223 · prototype

```
bool StorageServer::FCacheJournalSectioned::AddEntry(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576899)

<a id="sym-1576972"></a>

## StorageServer::FCacheJournalSectioned::TryGetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 224 · prototype

```
bool StorageServer::FCacheJournalSectioned::TryGetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576900)

<a id="sym-1576973"></a>

## StorageServer::FCacheJournalSectioned::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 226 · prototype

```
void StorageServer::FCacheJournalSectioned::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576901)

<a id="sym-1576974"></a>

## StorageServer::FCacheJournalSectioned::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 227 · prototype

```
void StorageServer::FCacheJournalSectioned::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576902)

<a id="sym-1576975"></a>

## StorageServer::FCacheJournalSectioned::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 228 · prototype

```
void StorageServer::FCacheJournalSectioned::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576903)

<a id="sym-1576976"></a>

## StorageServer::FCacheJournalSectioned::LoadCacheJournal

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 231 · prototype

```
bool StorageServer::FCacheJournalSectioned::LoadCacheJournal()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576904)

<a id="sym-1576977"></a>

## StorageServer::FCacheJournalSectioned::ValidateJournal

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 232 · prototype

```
void StorageServer::FCacheJournalSectioned::ValidateJournal()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576905)

<a id="sym-1576978"></a>

## StorageServer::FCacheJournalSectioned::FindOrAddChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 234 · prototype

```
FJournalChunkInfoPage * StorageServer::FCacheJournalSectioned::FindOrAddChunkInfoPage(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576908)

<a id="sym-1576979"></a>

## StorageServer::FCacheJournalSectioned::FindOrAddChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 235 · prototype

```
FJournalChunkPage * StorageServer::FCacheJournalSectioned::FindOrAddChunkPage(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576909)

<a id="sym-1576980"></a>

## StorageServer::FCacheJournalSectioned::AddChunkInfoPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 237 · prototype

```
FJournalChunkInfoPage * StorageServer::FCacheJournalSectioned::AddChunkInfoPage()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576910)

<a id="sym-1576981"></a>

## StorageServer::FCacheJournalSectioned::AddChunkPage

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 238 · prototype

```
FJournalChunkPage * StorageServer::FCacheJournalSectioned::AddChunkPage()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576911)

<a id="sym-1576982"></a>

## StorageServer::FCacheJournalSectioned::AllocateJournalFilePos

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 240 · function

```
int32 StorageServer::FCacheJournalSectioned::AllocateJournalFilePos(int32 PageSize)
```

AST · строки 240–245

```
242 Объявляет — int32 CurrentJournalPos = NextAvailableJournalPos;
243 Обновляет NextAvailableJournalPos операцией += с PageSize
244 Возвращает CurrentJournalPos
```

<a id="sym-1576983"></a>

## StorageServer::FCacheJournalSectioned::ResetJournalFilePos

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 247 · function

```
void StorageServer::FCacheJournalSectioned::ResetJournalFilePos()
```

Выполняет присваивание NextAvailableJournalPos из FJournalHeader::SerializedSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–250

```
249 Записывает в NextAvailableJournalPos значение FJournalHeader::SerializedSize
```

<a id="sym-1576984"></a>

## StorageServer::FCacheJournalSectioned::FlushImmediate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSectioned.h, строка 266 · prototype

```
void StorageServer::FCacheJournalSectioned::FlushImmediate()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576894)

<a id="sym-1576985"></a>

## StorageServer::FCacheJournalSimple::FCacheJournalSimple

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 17 · function

```
StorageServer::FCacheJournalSimple::FCacheJournalSimple(const TCHAR * InFileName,const uint64 InFlushAtWriteCount)
```

AST · строки 17–40

```
19 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSimple::Initialize)
21 Записывает в FileName значение InFileName
22 Записывает в FlushAtWriteCount значение InFlushAtWriteCount
23 Записывает в CurrentWriteCount значение 0
24 Записывает в bDirty значение false
25 Объявляет — FArchive* Reader = IFileManager::Get().CreateFileReader(*FileName);
26 Если (Reader)
28   Объявляет — FArchive& Ar = *Reader;
30   Операция — Ar << ChunkInfos
31   Операция — Ar << ChunkCacheEntries
32   Операция — delete Reader
35 Перебор — for (const TTuple<FIoChunkId, FPerChunkCacheEntries>& ChunkEntriesPair : ChunkCacheEntries)
37   Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSimpleChunks)
38   Вызывает TRACE_COUNTER_ADD(ZenJournalSimpleEntries, ChunkEntriesPair.Value.Num())
```

<a id="sym-1576986"></a>

## StorageServer::FCacheJournalSimple::~FCacheJournalSimple

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 42 · function

```
StorageServer::FCacheJournalSimple::~FCacheJournalSimple()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1576987"></a>

## StorageServer::FCacheJournalSimple::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 46 · function

```
void StorageServer::FCacheJournalSimple::Flush(bool bImmediate)
```

AST · строки 46–68

```
48 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSimple::Flush)
50 Если (bImmediate)
52   Вызывает FlushImmediate()
54 Иначе
56   Если (!bDirty)
58     Завершает вызов без значения
61   Объявляет — FScopeLock Lock(&FlushTaskLock);
63   Если (FlushTask.IsCompleted())
65     Записывает в FlushTask значение UE::Tasks::Launch(TEXT("CacheJournalFlush"), [this]() {FlushImmediate();})
```

<a id="sym-1576988"></a>

## StorageServer::FCacheJournalSimple::Flush::__anonaeb66ce90102

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 65 · function

```
StorageServer::FCacheJournalSimple::Flush::__anonaeb66ce90102()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — [this]
65 Вызывает FlushImmediate()
```

<a id="sym-1576989"></a>

## StorageServer::FCacheJournalSimple::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 70 · function

```
void StorageServer::FCacheJournalSimple::InvalidateAll()
```

AST · строки 70–78

```
72 Объявляет — FScopeLock Lock(&DataLock);
73 Вызывает ChunkInfos.Empty()
74 Вызывает ChunkCacheEntries.Empty()
75 Вызывает TRACE_COUNTER_SET(ZenJournalSimpleChunks, 0)
76 Вызывает TRACE_COUNTER_SET(ZenJournalSimpleEntries, 0)
77 Записывает в bDirty значение true
```

<a id="sym-1576990"></a>

## StorageServer::FCacheJournalSimple::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 80 · function

```
void StorageServer::FCacheJournalSimple::Invalidate(const FIoChunkId & ChunkId)
```

AST · строки 80–96

```
82 Объявляет — FScopeLock Lock(&DataLock);
84 Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSimpleInvalidated)
86 Объявляет — FPerChunkCacheEntries* CacheEntries = ChunkCacheEntries.Find(ChunkId);
87 Если (CacheEntries)
89   Вызывает TRACE_COUNTER_DECREMENT(ZenJournalSimpleChunks)
90   Вызывает TRACE_COUNTER_SUBTRACT(ZenJournalSimpleEntries, CacheEntries->Num())
93 Вызывает ChunkInfos.Remove(ChunkId)
94 Вызывает ChunkCacheEntries.Remove(ChunkId)
95 Записывает в bDirty значение true
```

<a id="sym-1576991"></a>

## StorageServer::FCacheJournalSimple::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 98 · function

```
bool StorageServer::FCacheJournalSimple::SetChunkInfo(const FIoChunkId & ChunkId,const TOptional<uint64> & OptModTag,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

AST · строки 98–113

```
100 Объявляет — FScopeLock Lock(&DataLock);
101 Объявляет — FCacheChunkInfo* ChunkInfo = ChunkInfos.Find(ChunkId);
102 Если (ChunkInfo)
104   Записывает в bDirty значение true
105   Возвращает ChunkInfo->SetChunkInfo(OptModTag, OptRawSize, OptRawBlockSize)
108 Объявляет — FCacheChunkInfo NewChunkInfo = {};
109 Вызывает NewChunkInfo.SetChunkInfo(OptModTag, OptRawSize, OptRawBlockSize)
110 Вызывает ChunkInfos.Add(ChunkId, NewChunkInfo)
111 Записывает в bDirty значение true
112 Возвращает true
```

<a id="sym-1576992"></a>

## StorageServer::FCacheJournalSimple::TryGetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 115 · function

```
bool StorageServer::FCacheJournalSimple::TryGetChunkInfo(const FIoChunkId & ChunkId,FCacheChunkInfo & OutChunkInfo)
```

AST · строки 115–125

```
117 Объявляет — FScopeLock Lock(&DataLock);
118 Объявляет — FCacheChunkInfo* ChunkInfo = ChunkInfos.Find(ChunkId);
119 Если (!ChunkInfo)
121   Возвращает false
123 Записывает в OutChunkInfo значение *ChunkInfo
124 Возвращает true
```

<a id="sym-1576993"></a>

## StorageServer::FCacheJournalSimple::AddEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 127 · function

```
bool StorageServer::FCacheJournalSimple::AddEntry(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

AST · строки 127–164

```
129 Объявляет — bool bNeedsFlush = false;
132 Объявляет — FScopeLock Lock(&DataLock);
134 Объявляет — FPerChunkCacheEntries* CacheEntries = ChunkCacheEntries.Find(ChunkId);
135 Если (!CacheEntries)
137   Записывает в CacheEntries значение &ChunkCacheEntries.Add(ChunkId)
138   Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSimpleChunks)
141 Объявляет — const TInterval<uint64> ChunkInterval = Entry.GetChunkInterval();
142 Если (CacheEntries->Contains(ChunkInterval))
144   Возвращает false
147 Вызывает CacheEntries->Add(ChunkInterval, Entry)
148 Вызывает TRACE_COUNTER_INCREMENT(ZenJournalSimpleEntries)
149 Записывает в bDirty значение true
151 Если (CurrentWriteCount++ > FlushAtWriteCount && FlushAtWriteCount > 0)
153   Записывает в bNeedsFlush значение true
154   Записывает в CurrentWriteCount значение 0
158 Если (bNeedsFlush)
160   Вызывает Flush(false)
163 Возвращает true
```

<a id="sym-1576994"></a>

## StorageServer::FCacheJournalSimple::TryGetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 166 · function

```
bool StorageServer::FCacheJournalSimple::TryGetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

AST · строки 166–186

```
168 Объявляет — FScopeLock Lock(&DataLock);
170 Объявляет — FPerChunkCacheEntries* CacheEntries = ChunkCacheEntries.Find(ChunkId);
171 Если (!CacheEntries)
173   Возвращает false
176 Объявляет — const TInterval<uint64> ChunkInterval(ChunkOffset, ChunkSize);
177 Объявляет — FCacheEntry* Entry = CacheEntries->Find(ChunkInterval);
179 Если (!Entry)
181   Возвращает false
184 Записывает в OutEntry значение *Entry
185 Возвращает true
```

<a id="sym-1576995"></a>

## StorageServer::FCacheJournalSimple::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 188 · function

```
void StorageServer::FCacheJournalSimple::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

AST · строки 188–199

```
190 Объявляет — FScopeLock Lock(&DataLock);
192 Объявляет — const FCacheChunkInfo EmptyChunkInfo = {};
194 Перебор — for (const TTuple<FIoChunkId, FPerChunkCacheEntries>& Pair : ChunkCacheEntries)
196   Объявляет — const FCacheChunkInfo* ChunkInfo = ChunkInfos.Find(Pair.Key);
197   Вызывает Callback(Pair.Key, ChunkInfo ? *ChunkInfo : EmptyChunkInfo)
```

<a id="sym-1576996"></a>

## StorageServer::FCacheJournalSimple::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 201 · function

```
void StorageServer::FCacheJournalSimple::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

AST · строки 201–215

```
203 Объявляет — FScopeLock Lock(&DataLock);
205 Объявляет — FPerChunkCacheEntries* CacheEntries = ChunkCacheEntries.Find(ChunkId);
206 Если (!CacheEntries)
208   Завершает вызов без значения
211 Перебор — for (const TTuple<TInterval<uint64>, FCacheEntry>& EntryPair : *CacheEntries)
213   Вызывает Callback(EntryPair.Value)
```

<a id="sym-1576997"></a>

## StorageServer::FCacheJournalSimple::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 217 · function

```
void StorageServer::FCacheJournalSimple::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

AST · строки 217–228

```
219 Объявляет — FScopeLock Lock(&DataLock);
221 Перебор — for (const TTuple<FIoChunkId, FPerChunkCacheEntries>& ChunkEntriesPair : ChunkCacheEntries)
223   Перебор — for (const TTuple<TInterval<uint64>, FCacheEntry>& EntryPair : ChunkEntriesPair.Value)
225     Вызывает Callback(ChunkEntriesPair.Key, EntryPair.Value)
```

<a id="sym-1576998"></a>

## StorageServer::FCacheJournalSimple::FlushImmediate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.cpp, строка 230 · function

```
void StorageServer::FCacheJournalSimple::FlushImmediate()
```

AST · строки 230–268

```
232 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheJournalSimple::FlushImmediate)
234 Объявляет — FScopeLock Lock(&DataLock);
236 Если (!bDirty)
238   Завершает вызов без значения
242 Объявляет — FArchive* Writer = IFileManager::Get().CreateFileWriter(*FileName);
243 Если (!Writer)
245   Завершает вызов без значения
248 Объявляет — FArchive& Ar = *Writer;
251 Объявляет — decltype(ChunkInfos) OnlyCachedChunksInfo;
253 Перебор — for (const TTuple<FIoChunkId, FPerChunkCacheEntries>& Pair : ChunkCacheEntries)
255   Объявляет — FCacheChunkInfo* Info = nullptr;
256   Если ((Info = ChunkInfos.Find(Pair.Key)) != nullptr)
258     Вызывает OnlyCachedChunksInfo.Add(Pair.Key, *Info)
262 Операция — Ar << OnlyCachedChunksInfo
263 Операция — Ar << ChunkCacheEntries
265 Вызывает Writer->Flush()
266 Операция — delete Writer
267 Записывает в bDirty значение false
```

<a id="sym-1576999"></a>

## StorageServer::FCacheJournalSimple::FCacheJournalSimple

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 19 · prototype

```
StorageServer::FCacheJournalSimple::FCacheJournalSimple(const TCHAR * FileName,const uint64 FlushAtWriteCount)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576985)

<a id="sym-1577000"></a>

## StorageServer::FCacheJournalSimple::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 22 · prototype

```
void StorageServer::FCacheJournalSimple::Flush(bool bImmediate)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576987)

