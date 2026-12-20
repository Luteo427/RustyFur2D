# Записи 1786001–1787000

[По модулям](README.md) · [Предыдущий том](symbols-1786.md) · [Следующий том](symbols-1788.md)

<a id="sym-1786001"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1014 · prototype

```
REQUIRE_THAT (1,!!) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786002"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1016 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(!!!MatcherA ()) ,Catch::Matchers::Detail::MatchNotOfGeneric<MatcherA>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1786003"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1021 · prototype

```
REQUIRE_THAT (0,!!!) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786004"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1023 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(!!!!MatcherA ()) ,MatcherA const &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1786005"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1026 · prototype

```
REQUIRE_THAT (1,!!!!) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786006"></a>

## EvilAddressOfOperatorUsed::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1030 · function

```
const char * EvilAddressOfOperatorUsed::what() const
```

AST · строки 1030–1033

```
1031 Возвращает "overloaded address-of operator of matcher was used instead of " "std::addressof"
```

<a id="sym-1786007"></a>

## EvilCommaOperatorUsed::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1037 · function

```
const char * EvilCommaOperatorUsed::what() const
```

AST · строки 1037–1039

```
1038 Возвращает "overloaded comma operator of matcher was used"
```

<a id="sym-1786008"></a>

## EvilMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1043 · function

```
std::string EvilMatcher::describe() const
```

AST · строки 1043–1043

```
1043 Возвращает "equals: 45"
```

<a id="sym-1786009"></a>

## EvilMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1045 · function

```
bool EvilMatcher::match(int i) const
```

Результат определяет оператор == для левого операнда i и правого операнда 45.

AST · строки 1045–1045

```
1045 Возвращает i == 45
```

<a id="sym-1786010"></a>

## EvilMatcher::operator &

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1047 · function

```
EvilMatcher const * EvilMatcher::operator &() const
```

AST · строки 1047–1047

```
1047 Выбрасывает исключение — throw EvilAddressOfOperatorUsed();
```

<a id="sym-1786011"></a>

## EvilMatcher::operator ,

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1049 · function

```
int EvilMatcher::operator ,(EvilMatcher const &) const
```

AST · строки 1049–1049

```
1049 Выбрасывает исключение — throw EvilCommaOperatorUsed();
```

<a id="sym-1786012"></a>

## EvilMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1054 · prototype

```
REQUIRE_THROWS_AS ((,EvilMatcher ()),EvilCommaOperatorUsed) EvilMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786013"></a>

## EvilMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1056 · prototype

```
REQUIRE_THROWS_AS (&,EvilAddressOfOperatorUsed) EvilMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786014"></a>

## EvilMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1057 · prototype

```
REQUIRE_NOTHROW (||(EvilMatcher ()&&!EvilMatcher ())) EvilMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786015"></a>

## EvilMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1058 · prototype

```
REQUIRE_NOTHROW ((&& EvilMatcher ())||!EvilMatcher ()) EvilMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786016"></a>

## ImmovableMatcher::ImmovableMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1062 · prototype

```
ImmovableMatcher::ImmovableMatcher()
```

Явное объявление · строки 1062–1062

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786017"></a>

## ImmovableMatcher::ImmovableMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1063 · prototype

```
ImmovableMatcher::ImmovableMatcher(ImmovableMatcher const &)
```

Явное объявление · строки 1063–1063

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786018"></a>

## ImmovableMatcher::ImmovableMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1064 · prototype

```
ImmovableMatcher::ImmovableMatcher(ImmovableMatcher &&)
```

Явное объявление · строки 1064–1064

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786019"></a>

## ImmovableMatcher::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1065 · prototype

```
ImmovableMatcher & ImmovableMatcher::operator =(ImmovableMatcher const &)
```

Явное объявление · строки 1065–1065

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1786020"></a>

## ImmovableMatcher::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1066 · prototype

```
ImmovableMatcher & ImmovableMatcher::operator =(ImmovableMatcher &&)
```

Явное объявление · строки 1066–1066

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1786021"></a>

## ImmovableMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1068 · function

```
std::string ImmovableMatcher::describe() const
```

AST · строки 1068–1068

```
1068 Возвращает "always false"
```

<a id="sym-1786022"></a>

## ImmovableMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1070 · function

```
bool ImmovableMatcher::match(T &&) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1070–1070

```
1070 Возвращает false
```

<a id="sym-1786023"></a>

## MatcherWasMovedOrCopied::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1074 · function

```
const char * MatcherWasMovedOrCopied::what() const
```

AST · строки 1074–1076

```
1075 Возвращает "attempted to copy or move a matcher"
```

<a id="sym-1786024"></a>

## ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1080 · prototype

```
ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher()
```

Явное объявление · строки 1080–1080

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786025"></a>

## ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1082 · function

```
ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher(ThrowOnCopyOrMoveMatcher const & other)
```

AST · строки 1082–1085

```
1082 Инициализирует — : Catch::Matchers::MatcherGenericBase( other )
1084 Выбрасывает исключение — throw MatcherWasMovedOrCopied();
```

<a id="sym-1786026"></a>

## ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1087 · function

```
ThrowOnCopyOrMoveMatcher::ThrowOnCopyOrMoveMatcher(ThrowOnCopyOrMoveMatcher && other)
```

AST · строки 1087–1090

```
1087 Инициализирует — : Catch::Matchers::MatcherGenericBase( CATCH_MOVE(other) )
1089 Выбрасывает исключение — throw MatcherWasMovedOrCopied();
```

<a id="sym-1786027"></a>

## ThrowOnCopyOrMoveMatcher::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1091 · function

```
ThrowOnCopyOrMoveMatcher & ThrowOnCopyOrMoveMatcher::operator =(ThrowOnCopyOrMoveMatcher const &)
```

Границы Ctags · строки 1091–1093

```
1092 Выбрасывает исключение — throw MatcherWasMovedOrCopied();
```

<a id="sym-1786028"></a>

## ThrowOnCopyOrMoveMatcher::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1095 · function

```
ThrowOnCopyOrMoveMatcher & ThrowOnCopyOrMoveMatcher::operator =(ThrowOnCopyOrMoveMatcher &&)
```

Границы Ctags · строки 1095–1097

```
1096 Выбрасывает исключение — throw MatcherWasMovedOrCopied();
```

<a id="sym-1786029"></a>

## ThrowOnCopyOrMoveMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1099 · function

```
std::string ThrowOnCopyOrMoveMatcher::describe() const
```

AST · строки 1099–1099

```
1099 Возвращает "always false"
```

<a id="sym-1786030"></a>

## ThrowOnCopyOrMoveMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1101 · function

```
bool ThrowOnCopyOrMoveMatcher::match(T &&) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1101–1101

```
1101 Возвращает false
```

<a id="sym-1786031"></a>

## ThrowOnCopyOrMoveMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1107 · prototype

```
REQUIRE_NOTHROW ((&& ThrowOnCopyOrMoveMatcher ())||!ThrowOnCopyOrMoveMatcher ()) ThrowOnCopyOrMoveMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786032"></a>

## ImmovableMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1114 · prototype

```
REQUIRE_THAT (123,(&& ImmovableMatcher ())||!ImmovableMatcher ()) ImmovableMatcher()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786033"></a>

## ReferencingMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1119 · function

```
std::string ReferencingMatcher::describe() const
```

AST · строки 1119–1119

```
1119 Возвращает "takes reference"
```

<a id="sym-1786034"></a>

## ReferencingMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1120 · function

```
bool ReferencingMatcher::match(int & i) const
```

Результат определяет оператор == для левого операнда i и правого операнда 22.

AST · строки 1120–1120

```
1120 Возвращает i == 22
```

<a id="sym-1786035"></a>

## MoveOnlyTestElement::MoveOnlyTestElement

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 29 · function

```
MoveOnlyTestElement::MoveOnlyTestElement(int n)
```

AST · строки 29–29

```
29 Инициализирует — :num(n)
29 Пустое тело функции.
```

<a id="sym-1786036"></a>

## MoveOnlyTestElement::MoveOnlyTestElement

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 31 · prototype

```
MoveOnlyTestElement::MoveOnlyTestElement(MoveOnlyTestElement && rhs)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786037"></a>

## MoveOnlyTestElement::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 32 · prototype

```
MoveOnlyTestElement & MoveOnlyTestElement::operator =(MoveOnlyTestElement && rhs)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1786038"></a>

## operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 34 · function

```
bool operator ==(MoveOnlyTestElement const & lhs,MoveOnlyTestElement const & rhs)
```

Результат определяет оператор == для левого операнда lhs.num и правого операнда rhs.num.

AST · строки 34–36

```
35 Возвращает lhs.num == rhs.num
```

<a id="sym-1786039"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 38 · function

```
std::ostream & operator <<(std::ostream & out,MoveOnlyTestElement const & elem)
```

Границы Ctags · строки 38–41

```
39 Операция — out << elem.num
40 Возвращает out
```

<a id="sym-1786040"></a>

## __anon7e5d1fa40102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 65 · function

```
__anon7e5d1fa40102(int lhs, int rhs)
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает std::abs(lhs - rhs) <= 1
```

<a id="sym-1786041"></a>

## __anon7e5d1fa40202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 78 · function

```
__anon7e5d1fa40202(auto&& lhs, size_t sz)
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — []
79 Возвращает lhs.size() == sz
```

<a id="sym-1786042"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 93 · prototype

```
REQUIRE_THAT(in,Contains (MoveOnlyTestElement{ 2 }))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786043"></a>

## __anon7e5d1fa40311::has_empty::empty

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 107 · function

```
bool __anon7e5d1fa40311::has_empty::empty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-1786044"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 117 · prototype

```
REQUIRE_THAT(empty_array,IsEmpty ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786045"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 122 · prototype

```
REQUIRE_THAT(empty_vec,IsEmpty ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786046"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 134 · prototype

```
REQUIRE_THAT(unrelated::ADL_empty{},IsEmpty ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786047"></a>

## __anon7e5d1fa40411::LessThanMatcher::LessThanMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 142 · function

```
__anon7e5d1fa40411::LessThanMatcher::LessThanMatcher(size_t target)
```

AST · строки 142–144

```
142 Инициализирует — : m_target(target)
144 Пустое тело функции.
```

<a id="sym-1786048"></a>

## __anon7e5d1fa40411::LessThanMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 146 · function

```
bool __anon7e5d1fa40411::LessThanMatcher::match(size_t const & size) const
```

Результат определяет оператор < для левого операнда size и правого операнда m_target.

AST · строки 146–148

```
147 Возвращает size < m_target
```

<a id="sym-1786049"></a>

## __anon7e5d1fa40411::LessThanMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 150 · function

```
std::string __anon7e5d1fa40411::LessThanMatcher::describe() const
```

AST · строки 150–152

```
151 Возвращает "is less than " + std::to_string(m_target)
```

<a id="sym-1786050"></a>

## __anon7e5d1fa40411::Lt

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 155 · function

```
LessThanMatcher __anon7e5d1fa40411::Lt(size_t sz)
```

AST · строки 155–157

```
156 Возвращает LessThanMatcher{ sz }
```

<a id="sym-1786051"></a>

## __anon7e5d1fa40411::has_size::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 160 · function

```
size_t __anon7e5d1fa40411::has_size::size() const
```

AST · строки 160–162

```
161 Возвращает 13
```

<a id="sym-1786052"></a>

## __anon7e5d1fa40502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 214 · function

```
__anon7e5d1fa40502( int elem )
```

Лямбда AST · строки 214–216

```
214 Захват лямбды — []
215 Возвращает elem < 6
```

<a id="sym-1786053"></a>

## __anon7e5d1fa40602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 222 · function

```
__anon7e5d1fa40602(int elem)
```

Лямбда AST · строки 222–224

```
222 Захват лямбды — []
223 Возвращает elem < 10
```

<a id="sym-1786054"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 225 · prototype

```
REQUIRE_THAT(mocked,allMatch)
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786055"></a>

## __anon7e5d1fa40702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 233 · function

```
__anon7e5d1fa40702(int elem)
```

Лямбда AST · строки 233–235

```
233 Захват лямбды — []
234 Возвращает elem < 3
```

<a id="sym-1786056"></a>

## __anon7e5d1fa40802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 268 · function

```
__anon7e5d1fa40802( int elem )
```

Лямбда AST · строки 268–270

```
268 Захват лямбды — []
269 Возвращает elem < 3
```

<a id="sym-1786057"></a>

## __anon7e5d1fa40902

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 277 · function

```
__anon7e5d1fa40902( int elem )
```

Лямбда AST · строки 277–277

```
277 Захват лямбды — []
277 Возвращает elem > 10
```

<a id="sym-1786058"></a>

## __anon7e5d1fa40a02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 287 · function

```
__anon7e5d1fa40a02( int elem )
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — []
287 Возвращает elem < 3
```

<a id="sym-1786059"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 288 · prototype

```
REQUIRE_THAT(mocked,anyMatch)
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786060"></a>

## __anon7e5d1fa40b02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 320 · function

```
__anon7e5d1fa40b02( int elem )
```

Лямбда AST · строки 320–322

```
320 Захват лямбды — []
321 Возвращает elem > 6
```

<a id="sym-1786061"></a>

## __anon7e5d1fa40c02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 329 · function

```
__anon7e5d1fa40c02(int elem)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — []
329 Возвращает elem > 10
```

<a id="sym-1786062"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 330 · prototype

```
REQUIRE_THAT(mocked,noneMatch)
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786063"></a>

## __anon7e5d1fa40d02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 339 · function

```
__anon7e5d1fa40d02(int elem)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — []
339 Возвращает elem < 3
```

<a id="sym-1786064"></a>

## __anon7e5d1fa40e11::ConvertibleToBool::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 355 · function

```
__anon7e5d1fa40e11::ConvertibleToBool::operator bool() const
```

Границы Ctags · строки 355–358

```
357 Возвращает v
```

<a id="sym-1786065"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 366 · function

```
std::string Catch::StringMaker::convert(ConvertibleToBool const & convertible_to_bool)
```

AST · строки 366–368

```
367 Возвращает ::Catch::Detail::stringify( convertible_to_bool.v )
```

<a id="sym-1786066"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 378 · prototype

```
REQUIRE_THAT(data,AllTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786067"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 382 · prototype

```
REQUIRE_THAT(data,AllTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786068"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 399 · prototype

```
REQUIRE_THAT(data,AllTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786069"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 417 · prototype

```
REQUIRE_THAT(mocked,AllTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786070"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 447 · prototype

```
REQUIRE_THAT(data,NoneTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786071"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 457 · prototype

```
REQUIRE_THAT(data,NoneTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786072"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 475 · prototype

```
REQUIRE_THAT(data,NoneTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786073"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 483 · prototype

```
REQUIRE_THAT(mocked,NoneTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786074"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 509 · prototype

```
REQUIRE_THAT(data,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786075"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 518 · prototype

```
REQUIRE_THAT(data,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786076"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 531 · prototype

```
REQUIRE_THAT(data,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786077"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 536 · prototype

```
REQUIRE_THAT(data,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786078"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 549 · prototype

```
REQUIRE_THAT(mocked,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786079"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 559 · prototype

```
REQUIRE_THAT(mocked,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786080"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 579 · prototype

```
REQUIRE_THAT(needs_adl,AllTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786081"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 585 · prototype

```
REQUIRE_THAT(needs_adl,NoneTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786082"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 591 · prototype

```
REQUIRE_THAT(needs_adl,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786083"></a>

## __anon7e5d1fa40f02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 613 · function

```
__anon7e5d1fa40f02( int elem )
```

Лямбда AST · строки 613–615

```
613 Захват лямбды — []
614 Возвращает elem < 3
```

<a id="sym-1786084"></a>

## __anon7e5d1fa41002

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 617 · function

```
__anon7e5d1fa41002( int elem )
```

Лямбда AST · строки 617–619

```
617 Захват лямбды — []
618 Возвращает elem < 2
```

<a id="sym-1786085"></a>

## __anon7e5d1fa41102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 621 · function

```
__anon7e5d1fa41102( int elem )
```

Лямбда AST · строки 621–623

```
621 Захват лямбды — []
622 Возвращает elem < 3
```

<a id="sym-1786086"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 629 · prototype

```
REQUIRE_THAT(diff_types,AnyTrue ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786087"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 642 · prototype

```
REQUIRE_THAT(diff_types,RangeEquals (arr1))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786088"></a>

## __anon7e5d1fa41202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 643 · function

```
__anon7e5d1fa41202( int l, int r )
```

Лямбда AST · строки 643–645

```
643 Захват лямбды — []
644 Возвращает l + 1 == r
```

<a id="sym-1786089"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 646 · prototype

```
REQUIRE_THAT(diff_types,UnorderedRangeEquals (diff_types))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786090"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 668 · prototype

```
CHECK_THAT(empty_vector,RangeEquals (empty_vector))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786091"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 679 · prototype

```
CHECK_THAT(non_empty_array,RangeEquals (non_empty_array))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786092"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 683 · prototype

```
CHECK_THAT(array_a,RangeEquals (array_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786093"></a>

## __anon7e5d1fa41302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 702 · function

```
__anon7e5d1fa41302( int lhs, int rhs )
```

Лямбда AST · строки 702–704

```
702 Захват лямбды — []
703 Возвращает std::abs( lhs - rhs ) <= 1
```

<a id="sym-1786094"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 709 · prototype

```
CHECK_THAT(vector_a,RangeEquals (vector_a_plus_1,close_enough))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786095"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 724 · prototype

```
REQUIRE_THAT(needs_adl1,RangeEquals (needs_adl2))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786096"></a>

## __anon7e5d1fa41402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 725 · function

```
__anon7e5d1fa41402( int l, int r )
```

Лямбда AST · строки 725–727

```
725 Захват лямбды — []
726 Возвращает l + 1 == r
```

<a id="sym-1786097"></a>

## __anon7e5d1fa41502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 734 · function

```
__anon7e5d1fa41502( int l, int r )
```

Лямбда AST · строки 734–736

```
734 Захват лямбды — []
735 Возвращает l * 2 == r
```

<a id="sym-1786098"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 754 · prototype

```
REQUIRE_THAT(mocked1,RangeEquals (arr))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786099"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 772 · prototype

```
CHECK_THAT(empty_vector,UnorderedRangeEquals (empty_vector))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786100"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 785 · prototype

```
CHECK_THAT(non_empty_array,UnorderedRangeEquals (non_empty_array))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786101"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 790 · prototype

```
CHECK_THAT(array_a,UnorderedRangeEquals (array_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786102"></a>

## __anon7e5d1fa41602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 806 · function

```
__anon7e5d1fa41602( int lhs, int rhs )
```

Лямбда AST · строки 806–808

```
806 Захват лямбды — []
807 Возвращает std::abs( lhs - rhs ) <= 1
```

<a id="sym-1786103"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 813 · prototype

```
CHECK_THAT(vector_a,UnorderedRangeEquals (vector_a_plus_1,close_enough))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786104"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 830 · prototype

```
REQUIRE_THAT(needs_adl1,UnorderedRangeEquals (needs_adl2))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786105"></a>

## __anon7e5d1fa41702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 838 · function

```
__anon7e5d1fa41702( int l, int r )
```

Лямбда AST · строки 838–840

```
838 Захват лямбды — []
839 Возвращает std::abs( l - r ) <= 1
```

<a id="sym-1786106"></a>

## ContainerIsRandomAccess

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 848 · function

```
bool ContainerIsRandomAccess(const Container &)
```

AST · строки 848–854

```
849 Операция — using array_iter_category = typename std::iterator_traits< typename Container::iterator>::iterator_category;
852 Возвращает std::is_base_of<std::random_access_iterator_tag, array_iter_category>::value
```

<a id="sym-1786107"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 870 · prototype

```
CHECK_THAT(array_int_a,RangeEquals (c_array))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786108"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 871 · prototype

```
CHECK_THAT(array_int_a,UnorderedRangeEquals (c_array))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786109"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 884 · prototype

```
CHECK_THAT(array_int_a,RangeEquals (vector_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786110"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 885 · prototype

```
CHECK_THAT(array_int_a,UnorderedRangeEquals (vector_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786111"></a>

## ContainerIsRandomAccess

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 892 · prototype

```
STATIC_REQUIRE (!=ContainerIsRandomAccess (list_char_a)) ContainerIsRandomAccess(array_int_a)
```

Комментарий исходника

```
Verify these types really are different in random access nature
```

<a id="sym-1786112"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 895 · prototype

```
CHECK_THAT(array_int_a,RangeEquals (list_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786113"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 896 · prototype

```
CHECK_THAT(array_int_a,UnorderedRangeEquals (list_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786114"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 904 · prototype

```
CHECK_THAT(vector_int_a,RangeEquals (vector_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786115"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 905 · prototype

```
CHECK_THAT(vector_int_a,UnorderedRangeEquals (vector_char_a))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786116"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 918 · prototype

```
REQUIRE_THAT(a,UnorderedRangeEquals (b))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1786117"></a>

## __anon7e5d1fa41802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 923 · function

```
__anon7e5d1fa41802( int lhs, int rhs )
```

Лямбда AST · строки 923–925

```
923 Захват лямбды — []
924 Возвращает std::abs( lhs - rhs ) <= 1
```

<a id="sym-1786118"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 930 · prototype

```
CHECK_THAT(vector_a,RangeEquals (array_a_plus_1,close_enough))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786119"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/MatchersRanges.tests.cpp, строка 932 · prototype

```
CHECK_THAT(vector_a,UnorderedRangeEquals (array_a_plus_1,close_enough))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1786120"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 64 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1786121"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 68 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786122"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 112 · prototype

```
CAPTURE(i)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786123"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 132 · prototype

```
CAPTURE(i)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786124"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 133 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786125"></a>

## unscoped_info

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 143 · function

```
void unscoped_info(T msg)
```

Передаёт управление UNSCOPED_INFO с аргументами  msg . Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает UNSCOPED_INFO( msg )
```

<a id="sym-1786126"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 158 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786127"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 164 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786128"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 170 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786129"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 172 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786130"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 174 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786131"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 179 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786132"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 180 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786133"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 182 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786134"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 183 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786135"></a>

## unscoped_info

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 189 · prototype

```
unscoped_info(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786136"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 191 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786137"></a>

## unscoped_info

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 195 · prototype

```
unscoped_info(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786138"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 197 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786139"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 212 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786140"></a>

## helper_1436::helper_1436

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 230 · function

```
helper_1436::helper_1436(T1 t1_,T2 t2_)
```

AST · строки 230–233

```
230 Инициализирует — : t1{ t1_ }, t2{ t2_ }
233 Пустое тело функции.
```

<a id="sym-1786141"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 239 · function

```
std::ostream & operator <<(std::ostream & out,helper_1436<T1,T2> const & helper)
```

Границы Ctags · строки 239–242

```
240 Операция — out << "{ " << helper.t1 << ", " << helper.t2 << " }"
241 Возвращает out
```

<a id="sym-1786142"></a>

## __anoncc4a48120111::custom_index_op::custom_index_op

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 261 · function

```
__anoncc4a48120111::custom_index_op::custom_index_op(std::initializer_list<T>)
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-1786143"></a>

## __anoncc4a48120111::custom_index_op::operator []

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 262 · function

```
T __anoncc4a48120111::custom_index_op::operator [](size_t)
```

AST · строки 262–262

```
262 Возвращает T{}
```

<a id="sym-1786144"></a>

## __anoncc4a48120111::custom_index_op::operator []

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 265 · function

```
T __anoncc4a48120111::custom_index_op::operator [](size_t,size_t,size_t) const
```

AST · строки 265–267

```
266 Возвращает T{}
```

<a id="sym-1786145"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 273 · prototype

```
CAPTURE(custom_index_op<int>{1, 2, 3}[0,1,2],custom_index_op<int>{1, 2, 3}[(0,1)],custom_index_op<int>{1, 2, 3}[0])
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786146"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 279 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786147"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 290 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786148"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 323 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786149"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 330 · prototype

```
CAPTURE(a)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786150"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 331 · prototype

```
CAPTURE(b)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786151"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 334 · prototype

```
CAPTURE(c)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786152"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 338 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786153"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 344 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786154"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 346 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786155"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 351 · prototype

```
CAPTURE(a)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786156"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 352 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786157"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 354 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786158"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 360 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786159"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Message.tests.cpp, строка 361 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786160"></a>

## __anon36e8b4590111::makeString

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 23 · function

```
const char * __anon36e8b4590111::makeString(bool makeNull)
```

AST · строки 23–25

```
24 Возвращает makeNull ? nullptr : "valid string"
```

<a id="sym-1786161"></a>

## __anon36e8b4590111::testCheckedIf

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 26 · function

```
bool __anon36e8b4590111::testCheckedIf(bool flag)
```

AST с фрагментами · строки 26–31

```
27 Вызывает CHECKED_IF(flag)
28 Возвращает true
29 Объявляет — else return false;
```

<a id="sym-1786162"></a>

## __anon36e8b4590111::testCheckedElse

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 32 · function

```
bool __anon36e8b4590111::testCheckedElse(bool flag)
```

AST с фрагментами · строки 32–37

```
33 Вызывает CHECKED_ELSE(flag)
34 Возвращает false
36 Возвращает true
```

<a id="sym-1786163"></a>

## __anon36e8b4590111::Factorial

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 39 · function

```
unsigned int __anon36e8b4590111::Factorial(unsigned int number)
```

AST · строки 39–41

```
40 Возвращает number > 1 ? Factorial(number - 1) * number : 1
```

<a id="sym-1786164"></a>

## __anon36e8b4590111::f

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 43 · function

```
int __anon36e8b4590111::f()
```

AST · строки 43–45

```
44 Возвращает 1
```

<a id="sym-1786165"></a>

## __anon36e8b4590111::manuallyRegisteredTestFunction

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 47 · function

```
void __anon36e8b4590111::manuallyRegisteredTestFunction()
```

Передаёт управление SUCCEED с аргументами "was called". Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает SUCCEED("was called")
```

<a id="sym-1786166"></a>

## __anon36e8b4590111::AutoTestReg::AutoTestReg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 52 · function

```
__anon36e8b4590111::AutoTestReg::AutoTestReg()
```

Передаёт управление REGISTER_TEST_CASE с аргументами manuallyRegisteredTestFunction, "ManuallyRegistered". Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает REGISTER_TEST_CASE(manuallyRegisteredTestFunction, "ManuallyRegistered")
```

<a id="sym-1786167"></a>

## __anon36e8b4590111::Foo::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 64 · function

```
size_t __anon36e8b4590111::Foo::size()
```

AST · строки 64–64

```
64 Возвращает 0
```

<a id="sym-1786168"></a>

## __anon36e8b4590111::Bar::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 69 · function

```
size_t __anon36e8b4590111::Bar::size()
```

AST · строки 69–69

```
69 Возвращает S
```

<a id="sym-1786169"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 123 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786170"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 127 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786171"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 132 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786172"></a>

## makeString

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 162 · prototype

```
REQUIRE (!=static_cast<char * > (nullptr)) makeString(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786173"></a>

## makeString

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 163 · prototype

```
REQUIRE (==static_cast<char * > (nullptr)) makeString(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786174"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 167 · prototype

```
REQUIRE(testCheckedIf (true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786175"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 171 · prototype

```
REQUIRE(testCheckedIf (false))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786176"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 175 · prototype

```
REQUIRE(testCheckedElse (true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786177"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 179 · prototype

```
REQUIRE(testCheckedElse (false))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786178"></a>

## CHECKED_IF

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 183 · function

```
CHECKED_IF(true)
```

Передаёт управление SUCCEED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–185

```
184 Вызывает SUCCEED()
```

<a id="sym-1786179"></a>

## CHECKED_IF

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 186 · function

```
CHECKED_IF(false)
```

Передаёт управление FAIL без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает FAIL()
```

<a id="sym-1786180"></a>

## CHECKED_ELSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 189 · function

```
CHECKED_ELSE(true)
```

Передаёт управление FAIL без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–191

```
190 Вызывает FAIL()
```

<a id="sym-1786181"></a>

## CHECKED_ELSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 192 · function

```
CHECKED_ELSE(false)
```

Передаёт управление SUCCEED без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–194

```
193 Вызывает SUCCEED()
```

<a id="sym-1786182"></a>

## CHECKED_IF

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 198 · function

```
CHECKED_IF(true)
```

Передаёт управление FAIL без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–200

```
199 Вызывает FAIL()
```

<a id="sym-1786183"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 203 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

Комментарий исходника

```
If the checked if is not entered, this passes and the test
fails, because of the [!shouldfail] tag.
```

<a id="sym-1786184"></a>

## CHECKED_ELSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 207 · function

```
CHECKED_ELSE(false)
```

Передаёт управление FAIL без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–209

```
208 Вызывает FAIL()
```

<a id="sym-1786185"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 212 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

Комментарий исходника

```
If the checked false is not entered, this passes and the test
fails, because of the [!shouldfail] tag.
```

<a id="sym-1786186"></a>

## CHECKED_ELSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 217 · function

```
CHECKED_ELSE(true)
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-1786187"></a>

## CHECKED_ELSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 223 · function

```
CHECKED_ELSE(false)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1786188"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 229 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786189"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 232 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786190"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 238 · prototype

```
REQUIRE(false)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786191"></a>

## swap

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 278 · prototype

```
empty. swap(v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786192"></a>

## swap

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 318 · prototype

```
empty. swap(v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786193"></a>

## v

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 343 · prototype

```
std::vector<TestType> v(V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786194"></a>

## swap

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 362 · prototype

```
empty. swap(v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786195"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 398 · prototype

```
REQUIRE(std::is_arithmetic<TestType>::value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786196"></a>

## NonDefaultConstructibleType::NonDefaultConstructibleType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 402 · prototype

```
NonDefaultConstructibleType::NonDefaultConstructibleType()
```

Явное объявление · строки 402–402

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786197"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 408 · prototype

```
REQUIRE(std::is_trivially_copyable<TestType>::value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786198"></a>

## NonCopyableAndNonMovableType::NonCopyableAndNonMovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 412 · prototype

```
NonCopyableAndNonMovableType::NonCopyableAndNonMovableType()
```

Явное объявление · строки 412–412

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786199"></a>

## NonCopyableAndNonMovableType::NonCopyableAndNonMovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 414 · prototype

```
NonCopyableAndNonMovableType::NonCopyableAndNonMovableType(NonCopyableAndNonMovableType const &)
```

Явное объявление · строки 414–414

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786200"></a>

## NonCopyableAndNonMovableType::NonCopyableAndNonMovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 415 · prototype

```
NonCopyableAndNonMovableType::NonCopyableAndNonMovableType(NonCopyableAndNonMovableType &&)
```

Явное объявление · строки 415–415

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786201"></a>

## NonCopyableAndNonMovableType::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 416 · prototype

```
NonCopyableAndNonMovableType &=delete NonCopyableAndNonMovableType::operator =(NonCopyableAndNonMovableType const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786202"></a>

## NonCopyableAndNonMovableType::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 417 · prototype

```
NonCopyableAndNonMovableType &=delete NonCopyableAndNonMovableType::operator =(NonCopyableAndNonMovableType &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786203"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 423 · prototype

```
REQUIRE(std::is_default_constructible<TestType>::value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786204"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 437 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

Комментарий исходника

```
This test case should not be included if you run with -e on the command line
```

<a id="sym-1786205"></a>

## f

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 492 · prototype

```
CHECK (==0) f()
```

Комментарий исходника

```
Check that reporting failed test doesn't change errno.
```

<a id="sym-1786206"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 510 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

Комментарий исходника

```
Just for checking that hidden test is not listed by default
```

<a id="sym-1786207"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 516 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786208"></a>

## throw_and_catch

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 524 · function

```
void throw_and_catch()
```

AST · строки 524–533

```
526 Операция — __try { RaiseException(0xC0000005, 0, 0, NULL); } __except (1) { }
```

<a id="sym-1786209"></a>

## throw_and_catch

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 539 · prototype

```
throw_and_catch()
```

Комментарий исходника

```
Validate that Catch2 framework correctly handles tests raising and handling SEH exceptions.
```

<a id="sym-1786210"></a>

## throw_no_catch

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 542 · function

```
void throw_no_catch()
```

Передаёт управление RaiseException с аргументами 0xC0000005, 0, 0, NULL. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает RaiseException(0xC0000005, 0, 0, NULL)
```

<a id="sym-1786211"></a>

## throw_no_catch

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 550 · prototype

```
throw_no_catch()
```

Комментарий исходника

```
Validate that Catch2 framework correctly handles tests raising and not handling SEH exceptions.
```

<a id="sym-1786212"></a>

## dummyExceptionFilter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 553 · function

```
LONG CALLBACK dummyExceptionFilter(PEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 553–555

```
554 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1786213"></a>

## SetUnhandledExceptionFilter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 560 · prototype

```
SetUnhandledExceptionFilter(dummyExceptionFilter)
```

Комментарий исходника

```
Trigger stack unwinding with SEH top-level filter changed and validate the test fails expectedly with no application crash
```

<a id="sym-1786214"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Misc.tests.cpp, строка 569 · prototype

```
REQUIRE_FALSE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1786215"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 15 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786216"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 26 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786217"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 27 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786218"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 28 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786219"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 36 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786220"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 44 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786221"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 50 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786222"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 55 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786223"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 56 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786224"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 61 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786225"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 62 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1786226"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 69 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786227"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 71 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1786228"></a>

## __anon155bafa40111::test_skip_generator::test_skip_generator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 78 · function

```
__anon155bafa40111::test_skip_generator::test_skip_generator()
```

Передаёт управление SKIP с аргументами  "This generator is empty" . Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает SKIP( "This generator is empty" )
```

<a id="sym-1786229"></a>

## __anon155bafa40111::test_skip_generator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 80 · function

```
int const & override __anon155bafa40111::test_skip_generator::get() const
```

AST · строки 80–83

```
81 Объявляет — static constexpr int value = 1;
82 Возвращает value
```

<a id="sym-1786230"></a>

## __anon155bafa40111::test_skip_generator::next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 85 · function

```
bool override __anon155bafa40111::test_skip_generator::next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-1786231"></a>

## __anon155bafa40111::make_test_skip_generator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Skip.tests.cpp, строка 88 · function

```
Catch::Generators::GeneratorWrapper<int> __anon155bafa40111::make_test_skip_generator()
```

AST · строки 88–91

```
90 Возвращает { new test_skip_generator() }
```

<a id="sym-1786232"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 38 · prototype

```
CAPTURE(i)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1786233"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 39 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786234"></a>

## INFO

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 43 · prototype

```
INFO(i)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1786.md#sym-1785209)

<a id="sym-1786235"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 44 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786236"></a>

## __anon61b071650111::WhatException::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 158 · function

```
char const * __anon61b071650111::WhatException::what() const
```

AST · строки 158–160

```
159 Возвращает "This exception has overridden what() method"
```

<a id="sym-1786237"></a>

## __anon61b071650111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 168 · function

```
std::ostream & __anon61b071650111::operator <<(std::ostream & out,OperatorException const &)
```

Границы Ctags · строки 168–171

```
169 Операция — out << "OperatorException"
170 Возвращает out
```

<a id="sym-1786238"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 182 · function

```
std::string Catch::StringMaker::convert(StringMakerException const &)
```

AST · строки 182–184

```
183 Возвращает "StringMakerException"
```

<a id="sym-1786239"></a>

## WhatException::~WhatException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 189 · prototype

```
WhatException::~WhatException()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786240"></a>

## OperatorException::~OperatorException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 190 · prototype

```
OperatorException::~OperatorException()
```

Явное объявление · строки 190–190

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786241"></a>

## StringMakerException::~StringMakerException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringGeneral.tests.cpp, строка 191 · prototype

```
StringMakerException::~StringMakerException()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786242"></a>

## pair

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringPair.tests.cpp, строка 36 · prototype

```
std::pair<left_t,right_t> pair(left,right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786243"></a>

## MyType1::MyType1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 19 · prototype

```
MyType1::MyType1()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786244"></a>

## MyType1::MyType1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 20 · function

```
MyType1::MyType1(MyType1 const &)
```

AST · строки 20–20

```
20 Выбрасывает исключение — throw 1;
```

<a id="sym-1786245"></a>

## MyType1::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 21 · function

```
MyType1 & MyType1::operator =(MyType1 const &)
```

Границы Ctags · строки 21–21

```
21 Выбрасывает исключение — throw 3;
```

<a id="sym-1786246"></a>

## MyType2::MyType2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 24 · prototype

```
MyType2::MyType2()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786247"></a>

## MyType2::MyType2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 25 · function

```
MyType2::MyType2(MyType2 const &)
```

AST · строки 25–25

```
25 Выбрасывает исключение — throw 2;
```

<a id="sym-1786248"></a>

## MyType2::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 26 · function

```
MyType2 & MyType2::operator =(MyType2 const &)
```

Границы Ctags · строки 26–26

```
26 Выбрасывает исключение — throw 4;
```

<a id="sym-1786249"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 78 · prototype

```
REQUIRE(std::holds_alternative<inner> (value))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786250"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 79 · prototype

```
REQUIRE(std::holds_alternative<float> (std::get<inner> (value)))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786251"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVariant.tests.cpp, строка 84 · prototype

```
REQUIRE(std::holds_alternative<inner> (value))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

Комментарий исходника

```
outer variant is still valid and contains inner
```

<a id="sym-1786252"></a>

## __anon73df9b1a0111::minimal_allocator::minimal_allocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 41 · prototype

```
__anon73df9b1a0111::minimal_allocator::minimal_allocator()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786253"></a>

## __anon73df9b1a0111::minimal_allocator::minimal_allocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 43 · function

```
__anon73df9b1a0111::minimal_allocator::minimal_allocator(const minimal_allocator<U> &)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1786254"></a>

## __anon73df9b1a0111::minimal_allocator::allocate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 46 · function

```
T * __anon73df9b1a0111::minimal_allocator::allocate(size_type n)
```

AST · строки 46–48

```
47 Возвращает static_cast<T *>( ::operator new( n * sizeof(T) ) )
```

<a id="sym-1786255"></a>

## __anon73df9b1a0111::minimal_allocator::deallocate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 49 · function

```
void __anon73df9b1a0111::minimal_allocator::deallocate(T * p,size_type)
```

AST · строки 49–51

```
50 Вызывает ::operator delete( static_cast<void *>(p) )
```

<a id="sym-1786256"></a>

## __anon73df9b1a0111::minimal_allocator::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 53 · function

```
bool __anon73df9b1a0111::minimal_allocator::operator ==(const minimal_allocator<U> &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1786257"></a>

## __anon73df9b1a0111::minimal_allocator::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 55 · function

```
bool __anon73df9b1a0111::minimal_allocator::operator !=(const minimal_allocator<U> &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1786258"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 73 · prototype

```
v. push_back(inner{ "hello" } )
```

Реализация для этой записи пока не установлена.

<a id="sym-1786259"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 74 · prototype

```
v. push_back(inner{ "world" } )
```

Реализация для этой записи пока не установлена.

<a id="sym-1786260"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 82 · prototype

```
bools. push_back(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786261"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringVector.tests.cpp, строка 84 · prototype

```
bools. push_back(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786262"></a>

## __anonf25c68da0111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 28 · function

```
std::ostream & __anonf25c68da0111::operator <<(std::ostream & os,const has_operator &)
```

Границы Ctags · строки 28–31

```
29 Операция — os << "operator<<( has_operator )"
30 Возвращает os
```

<a id="sym-1786263"></a>

## __anonf25c68da0111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 33 · function

```
std::ostream & __anonf25c68da0111::operator <<(std::ostream & os,const has_maker_and_operator &)
```

Границы Ctags · строки 33–36

```
34 Операция — os << "operator<<( has_maker_and_operator )"
35 Возвращает os
```

<a id="sym-1786264"></a>

## __anonf25c68da0111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 39 · function

```
StreamT & __anonf25c68da0111::operator <<(StreamT & os,const has_template_operator &)
```

Границы Ctags · строки 39–42

```
40 Операция — os << "operator<<( has_template_operator )"
41 Возвращает os
```

<a id="sym-1786265"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 49 · function

```
std::string Catch::StringMaker::convert(const has_maker &)
```

AST · строки 49–51

```
50 Возвращает "StringMaker<has_maker>"
```

<a id="sym-1786266"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 55 · function

```
std::string Catch::StringMaker::convert(const has_maker_and_operator &)
```

AST · строки 55–57

```
56 Возвращает "StringMaker<has_maker_and_operator>"
```

<a id="sym-1786267"></a>

## __anonf25c68da0211::int_iterator::int_iterator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 118 · prototype

```
__anonf25c68da0211::int_iterator::int_iterator()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786268"></a>

## __anonf25c68da0211::int_iterator::int_iterator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 119 · function

```
__anonf25c68da0211::int_iterator::int_iterator(int i)
```

AST · строки 119–119

```
119 Инициализирует — :val(i)
119 Пустое тело функции.
```

<a id="sym-1786269"></a>

## __anonf25c68da0211::int_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 121 · function

```
value_type __anonf25c68da0211::int_iterator::operator *() const
```

AST · строки 121–121

```
121 Возвращает val
```

<a id="sym-1786270"></a>

## __anonf25c68da0211::int_iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 122 · function

```
bool __anonf25c68da0211::int_iterator::operator ==(int_iterator rhs) const
```

Результат определяет оператор == для левого операнда val и правого операнда rhs.val.

AST · строки 122–122

```
122 Возвращает val == rhs.val
```

<a id="sym-1786271"></a>

## __anonf25c68da0211::int_iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 123 · function

```
bool __anonf25c68da0211::int_iterator::operator !=(int_iterator rhs) const
```

Результат определяет оператор != для левого операнда val и правого операнда rhs.val.

AST · строки 123–123

```
123 Возвращает val != rhs.val
```

<a id="sym-1786272"></a>

## __anonf25c68da0211::int_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 124 · function

```
int_iterator __anonf25c68da0211::int_iterator::operator ++()
```

AST · строки 124–124

```
124 Операция — ++val
124 Возвращает *this
```

<a id="sym-1786273"></a>

## __anonf25c68da0211::int_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 125 · function

```
int_iterator __anonf25c68da0211::int_iterator::operator ++(int)
```

AST · строки 125–129

```
126 Объявляет — auto temp(*this);
127 Операция — ++val
128 Возвращает temp
```

<a id="sym-1786274"></a>

## __anonf25c68da0211::streamable_range::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 135 · function

```
int_iterator __anonf25c68da0211::streamable_range::begin() const
```

AST · строки 135–135

```
135 Возвращает int_iterator{ 1 }
```

<a id="sym-1786275"></a>

## __anonf25c68da0211::streamable_range::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 136 · function

```
int_iterator __anonf25c68da0211::streamable_range::end() const
```

AST · строки 136–136

```
136 Возвращает {}
```

<a id="sym-1786276"></a>

## __anonf25c68da0211::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 139 · function

```
std::ostream & __anonf25c68da0211::operator <<(std::ostream & os,const streamable_range &)
```

Границы Ctags · строки 139–142

```
140 Операция — os << "op<<(streamable_range)"
141 Возвращает os
```

<a id="sym-1786277"></a>

## __anonf25c68da0211::stringmaker_range::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 145 · function

```
int_iterator __anonf25c68da0211::stringmaker_range::begin() const
```

AST · строки 145–145

```
145 Возвращает int_iterator{ 1 }
```

<a id="sym-1786278"></a>

## __anonf25c68da0211::stringmaker_range::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 146 · function

```
int_iterator __anonf25c68da0211::stringmaker_range::end() const
```

AST · строки 146–146

```
146 Возвращает {}
```

<a id="sym-1786279"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 154 · function

```
std::string Catch::StringMaker::convert(stringmaker_range const &)
```

AST · строки 154–156

```
155 Возвращает "stringmaker(streamable_range)"
```

<a id="sym-1786280"></a>

## __anonf25c68da0311::just_range::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 163 · function

```
int_iterator __anonf25c68da0311::just_range::begin() const
```

AST · строки 163–163

```
163 Возвращает int_iterator{ 1 }
```

<a id="sym-1786281"></a>

## __anonf25c68da0311::just_range::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 164 · function

```
int_iterator __anonf25c68da0311::just_range::end() const
```

AST · строки 164–164

```
164 Возвращает {}
```

<a id="sym-1786282"></a>

## __anonf25c68da0311::disabled_range::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 168 · function

```
int_iterator __anonf25c68da0311::disabled_range::begin() const
```

AST · строки 168–168

```
168 Возвращает int_iterator{ 1 }
```

<a id="sym-1786283"></a>

## __anonf25c68da0311::disabled_range::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/ToStringWhich.tests.cpp, строка 169 · function

```
int_iterator __anonf25c68da0311::disabled_range::end() const
```

AST · строки 169–169

```
169 Возвращает {}
```

<a id="sym-1786284"></a>

## Opaque::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 29 · function

```
bool Opaque::operator ==(const Opaque & o) const
```

Результат определяет оператор == для левого операнда val и правого операнда o.val.

AST · строки 29–32

```
31 Возвращает val == o.val
```

<a id="sym-1786285"></a>

## A::X::X

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 68 · function

```
A::X::X()
```

AST · строки 68–68

```
68 Инициализирует — : a(4), b(2), c(7)
68 Пустое тело функции.
```

<a id="sym-1786286"></a>

## A::X::X

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 69 · function

```
A::X::X(int v)
```

AST · строки 69–69

```
69 Инициализирует — : a(v), b(2), c(7)
69 Пустое тело функции.
```

<a id="sym-1786287"></a>

## B::Y::Y

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 79 · function

```
B::Y::Y()
```

AST · строки 79–79

```
79 Инициализирует — : a(4), b(2), c(7)
79 Пустое тело функции.
```

<a id="sym-1786288"></a>

## B::Y::Y

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 80 · function

```
B::Y::Y(int v)
```

AST · строки 80–80

```
80 Инициализирует — : a(v), b(2), c(7)
80 Пустое тело функции.
```

<a id="sym-1786289"></a>

## operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 87 · function

```
bool operator ==(const A::X & lhs,const B::Y & rhs)
```

AST · строки 87–90

```
89 Возвращает (lhs.a == rhs.a)
```

<a id="sym-1786290"></a>

## operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 92 · function

```
bool operator ==(const B::Y & lhs,const A::X & rhs)
```

AST · строки 92–95

```
94 Возвращает (lhs.a == rhs.a)
```

<a id="sym-1786291"></a>

## ObjectWithConversions::Object::operator unsigned int

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 116 · function

```
ObjectWithConversions::Object::operator unsigned int() const
```

Границы Ctags · строки 116–116

```
116 Возвращает 0xc0000000
```

<a id="sym-1786292"></a>

## Obj::Obj

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 152 · function

```
Obj::Obj()
```

AST · строки 152–152

```
152 Инициализирует — :prop(&p)
152 Пустое тело функции.
```

<a id="sym-1786293"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 202 · prototype

```
REQUIRE(is_true<true>::value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786294"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 203 · prototype

```
REQUIRE_FALSE(is_true<false>::value)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1786295"></a>

## Boolable::Boolable

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 209 · function

```
Boolable::Boolable(bool value)
```

AST · строки 209–209

```
209 Инициализирует — : m_value( value )
209 Пустое тело функции.
```

<a id="sym-1786296"></a>

## Boolable::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 211 · function

```
Boolable::operator bool() const
```

Границы Ctags · строки 211–213

```
212 Возвращает m_value
```

<a id="sym-1786297"></a>

## True

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 220 · prototype

```
Boolable True(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786298"></a>

## False

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 221 · prototype

```
Boolable False(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786299"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 223 · prototype

```
CHECK(True)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786300"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 225 · prototype

```
CHECK_FALSE(False)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1786301"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 233 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786302"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 237 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786303"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 241 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786304"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 245 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786305"></a>

## Awkward::operator int

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 252 · function

```
Awkward::operator int() const
```

Границы Ctags · строки 252–252

```
252 Возвращает 7
```

<a id="sym-1786306"></a>

## foo

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 262 · function

```
void foo()
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1786307"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 272 · prototype

```
REQUIRE(a)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786308"></a>

## S::f

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 278 · function

```
void S::f()
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1786309"></a>

## __anonfdcab2030111::constructor_throws::constructor_throws

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 319 · function

```
__anonfdcab2030111::constructor_throws::constructor_throws()
```

AST · строки 319–321

```
320 Выбрасывает исключение — throw 1;
```

<a id="sym-1786310"></a>

## REQUIRE_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 326 · prototype

```
REQUIRE_THROWS(std::vector<constructor_throws>{constructor_throws{}, constructor_throws{}} )
```

[Одноимённые определения макроса](macros.md#macro-1737)

Употребления имени в той же области · [строка 60](symbols-1786.md#sym-1785209) · [строка 67](symbols-1786.md#sym-1785725)

<a id="sym-1786311"></a>

## CHECK_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 327 · prototype

```
CHECK_THROWS(std::vector<constructor_throws>{constructor_throws{}, constructor_throws{}} )
```

[Одноимённые определения макроса](macros.md#macro-180)

<a id="sym-1786312"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 338 · prototype

```
REQUIRE(true)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1786313"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 340 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1786314"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Tricky.tests.cpp, строка 374 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1786315"></a>

## TEST_CASE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/VariadicMacros.tests.cpp, строка 12 · function

```
TEST_CASE()
```

Передаёт управление SUCCEED с аргументами  "anonymous test case" . Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает SUCCEED( "anonymous test case" )
```

<a id="sym-1786316"></a>

## Catch::parseTestSpec

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/parse_test_spec.cpp, строка 16 · function

```
TestSpec Catch::parseTestSpec(std::string const & arg)
```

AST · строки 16–20

```
17 Возвращает TestSpecParser( ITagAliasRegistry::get() ) .parse( arg ) .testSpec()
```

<a id="sym-1786317"></a>

## Catch::parseTestSpec

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/parse_test_spec.hpp, строка 17 · prototype

```
TestSpec Catch::parseTestSpec(std::string const & arg)
```

[Разбор связанной реализации](symbols-1787.md#sym-1786316)

<a id="sym-1786318"></a>

## unrelated::needs_ADL_begin::needs_ADL_begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 28 · function

```
unrelated::needs_ADL_begin::needs_ADL_begin(std::initializer_list<T> init)
```

AST · строки 28–28

```
28 Инициализирует — : m_elements( init )
28 Пустое тело функции.
```

<a id="sym-1786319"></a>

## unrelated::needs_ADL_begin::Begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 30 · function

```
const_iterator unrelated::needs_ADL_begin::Begin() const
```

Возвращает результат m_elements.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает m_elements.begin()
```

<a id="sym-1786320"></a>

## unrelated::needs_ADL_begin::End

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 31 · function

```
const_iterator unrelated::needs_ADL_begin::End() const
```

Возвращает результат m_elements.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает m_elements.end()
```

<a id="sym-1786321"></a>

## unrelated::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 33 · function

```
const_iterator unrelated::begin(needs_ADL_begin const & lhs)
```

Возвращает результат lhs.Begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–35

```
34 Возвращает lhs.Begin()
```

<a id="sym-1786322"></a>

## unrelated::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 36 · function

```
const_iterator unrelated::end(needs_ADL_begin const & rhs)
```

Возвращает результат rhs.End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает rhs.End()
```

<a id="sym-1786323"></a>

## unrelated::ADL_empty::Empty

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 42 · function

```
bool unrelated::ADL_empty::Empty() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-1786324"></a>

## unrelated::empty

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 44 · function

```
bool unrelated::empty(ADL_empty e)
```

Возвращает результат e.Empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает e.Empty()
```

<a id="sym-1786325"></a>

## unrelated::ADL_size::sz

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 48 · function

```
size_t unrelated::ADL_size::sz() const
```

AST · строки 48–48

```
48 Возвращает 12
```

<a id="sym-1786326"></a>

## unrelated::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 49 · function

```
size_t unrelated::size(ADL_size s)
```

Возвращает результат s.sz без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает s.sz()
```

<a id="sym-1786327"></a>

## has_different_begin_end_types::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 74 · function

```
has_different_begin_end_types::iterator::iterator(underlying_iter start,underlying_iter end)
```

AST · строки 74–75

```
74 Инициализирует — : m_start( start ), m_end( end )
75 Пустое тело функции.
```

<a id="sym-1786328"></a>

## has_different_begin_end_types::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 83 · function

```
bool has_different_begin_end_types::operator ==(iterator iter,iterator_end)
```

Результат определяет оператор == для левого операнда iter.m_start и правого операнда iter.m_end.

AST · строки 83–85

```
84 Возвращает iter.m_start == iter.m_end
```

<a id="sym-1786329"></a>

## has_different_begin_end_types::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 86 · function

```
bool has_different_begin_end_types::operator ==(iterator lhs,iterator rhs)
```

AST · строки 86–88

```
87 Возвращает lhs.m_start == rhs.m_start && lhs.m_end == rhs.m_end
```

<a id="sym-1786330"></a>

## has_different_begin_end_types::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 89 · function

```
bool has_different_begin_end_types::operator !=(iterator iter,iterator_end)
```

Результат определяет оператор != для левого операнда iter.m_start и правого операнда iter.m_end.

AST · строки 89–91

```
90 Возвращает iter.m_start != iter.m_end
```

<a id="sym-1786331"></a>

## has_different_begin_end_types::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 92 · function

```
bool has_different_begin_end_types::operator !=(iterator lhs,iterator rhs)
```

AST · строки 92–94

```
93 Возвращает !( lhs == rhs )
```

<a id="sym-1786332"></a>

## has_different_begin_end_types::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 95 · function

```
iterator & has_different_begin_end_types::iterator::operator ++()
```

Границы Ctags · строки 95–98

```
96 Операция — ++m_start
97 Возвращает *this
```

<a id="sym-1786333"></a>

## has_different_begin_end_types::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 99 · function

```
iterator has_different_begin_end_types::iterator::operator ++(int)
```

AST · строки 99–103

```
100 Объявляет — auto tmp( *this );
101 Операция — ++m_start
102 Возвращает tmp
```

<a id="sym-1786334"></a>

## has_different_begin_end_types::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 104 · function

```
const_reference has_different_begin_end_types::iterator::operator *() const
```

AST · строки 104–104

```
104 Возвращает *m_start
```

<a id="sym-1786335"></a>

## has_different_begin_end_types::iterator::operator ->

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 105 · function

```
pointer has_different_begin_end_types::iterator::operator ->() const
```

AST · строки 105–105

```
105 Возвращает m_start
```

<a id="sym-1786336"></a>

## has_different_begin_end_types::has_different_begin_end_types

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 109 · function

```
has_different_begin_end_types::has_different_begin_end_types(std::initializer_list<T> init)
```

AST · строки 109–110

```
109 Инициализирует — : m_elements( init )
110 Пустое тело функции.
```

<a id="sym-1786337"></a>

## has_different_begin_end_types::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 112 · function

```
iterator has_different_begin_end_types::begin() const
```

AST · строки 112–112

```
112 Возвращает { m_elements.begin(), m_elements.end() }
```

<a id="sym-1786338"></a>

## has_different_begin_end_types::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 114 · function

```
iterator_end has_different_begin_end_types::end() const
```

AST · строки 114–114

```
114 Возвращает {}
```

<a id="sym-1786339"></a>

## with_mocked_iterator_access::basic_iterator::basic_iterator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 146 · function

```
with_mocked_iterator_access::basic_iterator::basic_iterator(constify_t<with_mocked_iterator_access> * origin,std::size_t origin_idx)
```

AST · строки 146–148

```
147 Инициализирует — : m_origin{ origin }, m_origin_idx{ origin_idx }
148 Пустое тело функции.
```

<a id="sym-1786340"></a>

## with_mocked_iterator_access::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 150 · function

```
bool with_mocked_iterator_access::operator ==(basic_iterator lhs,basic_iterator rhs)
```

AST · строки 150–153

```
151 Возвращает lhs.m_origin == rhs.m_origin && lhs.m_origin_idx == rhs.m_origin_idx
```

<a id="sym-1786341"></a>

## with_mocked_iterator_access::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 154 · function

```
bool with_mocked_iterator_access::operator !=(basic_iterator lhs,basic_iterator rhs)
```

AST · строки 154–156

```
155 Возвращает !( lhs == rhs )
```

<a id="sym-1786342"></a>

## with_mocked_iterator_access::basic_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 157 · function

```
basic_iterator & with_mocked_iterator_access::basic_iterator::operator ++()
```

Границы Ctags · строки 157–160

```
158 Операция — ++m_origin_idx
159 Возвращает *this
```

<a id="sym-1786343"></a>

## with_mocked_iterator_access::basic_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 161 · function

```
basic_iterator with_mocked_iterator_access::basic_iterator::operator ++(int)
```

AST · строки 161–165

```
162 Объявляет — auto tmp( *this );
163 Операция — ++( *this )
164 Возвращает tmp
```

<a id="sym-1786344"></a>

## with_mocked_iterator_access::basic_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 166 · function

```
const_reference with_mocked_iterator_access::basic_iterator::operator *() const
```

AST · строки 166–171

```
167 Вызывает assert( m_origin_idx < m_origin->m_elements.size() && "Attempted to deref invalid position" )
169 Записывает в m_origin->m_derefed[m_origin_idx] значение true
170 Возвращает m_origin->m_elements[m_origin_idx]
```

<a id="sym-1786345"></a>

## with_mocked_iterator_access::basic_iterator::operator ->

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 172 · function

```
pointer with_mocked_iterator_access::basic_iterator::operator ->() const
```

AST · строки 172–176

```
173 Вызывает assert( m_origin_idx < m_origin->m_elements.size() && "Attempted to deref invalid position" )
175 Возвращает &m_origin->m_elements[m_origin_idx]
```

<a id="sym-1786346"></a>

## with_mocked_iterator_access::with_mocked_iterator_access

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 182 · function

```
with_mocked_iterator_access::with_mocked_iterator_access(std::initializer_list<T> init)
```

AST · строки 182–184

```
182 Инициализирует — : m_elements( init ), m_derefed( std::make_unique<bool[]>( m_elements.size() ) )
184 Пустое тело функции.
```

<a id="sym-1786347"></a>

## with_mocked_iterator_access::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 186 · function

```
const_iterator with_mocked_iterator_access::begin() const
```

AST · строки 186–186

```
186 Возвращает { this, 0 }
```

<a id="sym-1786348"></a>

## with_mocked_iterator_access::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 187 · function

```
const_iterator with_mocked_iterator_access::end() const
```

AST · строки 187–187

```
187 Возвращает { this, m_elements.size() }
```

<a id="sym-1786349"></a>

## with_mocked_iterator_access::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 188 · function

```
iterator with_mocked_iterator_access::begin()
```

AST · строки 188–188

```
188 Возвращает { this, 0 }
```

<a id="sym-1786350"></a>

## with_mocked_iterator_access::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 189 · function

```
iterator with_mocked_iterator_access::end()
```

AST · строки 189–189

```
189 Возвращает { this, m_elements.size() }
```

<a id="sym-1786351"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/range_test_helpers.hpp, строка 202 · function

```
std::string Catch::StringMaker::convert(with_mocked_iterator_access<T> const & access)
```

AST · строки 202–206

```
205 Возвращает ::Catch::Detail::stringify( access.m_elements )
```

<a id="sym-1786352"></a>

## ZeroLiteralAsPointer::ZeroLiteralAsPointer

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/type_with_lit_0_comparisons.hpp, строка 20 · function

```
ZeroLiteralAsPointer::ZeroLiteralAsPointer(ZeroLiteralAsPointer *)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1786353"></a>

## ZeroLiteralAsPointer::ZeroLiteralAsPointer

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/helpers/type_with_lit_0_comparisons.hpp, строка 24 · prototype

```
ZeroLiteralAsPointer::ZeroLiteralAsPointer(T)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786354"></a>

## clara::TextFlow::isWhitespace

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 57 · function

```
bool clara::TextFlow::isWhitespace(char c)
```

AST · строки 57–60

```
58 Объявляет — static std::string chars = " \t\n\r";
59 Возвращает chars.find( c ) != std::string::npos
```

<a id="sym-1786355"></a>

## clara::TextFlow::isBreakableBefore

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 61 · function

```
bool clara::TextFlow::isBreakableBefore(char c)
```

AST · строки 61–64

```
62 Объявляет — static std::string chars = "[({<|";
63 Возвращает chars.find( c ) != std::string::npos
```

<a id="sym-1786356"></a>

## clara::TextFlow::isBreakableAfter

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 65 · function

```
bool clara::TextFlow::isBreakableAfter(char c)
```

AST · строки 65–68

```
66 Объявляет — static std::string chars = "])}>.,:;*+-=&/\\";
67 Возвращает chars.find( c ) != std::string::npos
```

<a id="sym-1786357"></a>

## clara::TextFlow::Column::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 90 · function

```
clara::TextFlow::Column::iterator::iterator(Column const & column,size_t stringIndex)
```

AST · строки 90–93

```
91 Инициализирует — : m_column( column ), m_stringIndex( stringIndex )
93 Пустое тело функции.
```

<a id="sym-1786358"></a>

## clara::TextFlow::Column::iterator::line

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 95 · function

```
std::string const & clara::TextFlow::Column::iterator::line() const
```

Возвращает результат индексирования m_column.m_strings значением m_stringIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m_column.m_strings.

AST · строки 95–95

```
95 Возвращает m_column.m_strings[m_stringIndex]
```

<a id="sym-1786359"></a>

## clara::TextFlow::Column::iterator::isBoundary

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 97 · function

```
bool clara::TextFlow::Column::iterator::isBoundary(size_t at) const
```

AST · строки 97–105

```
98 Вызывает assert( at > 0 )
99 Вызывает assert( at <= line().size() )
101 Возвращает at == line().size() || ( isWhitespace( line()[at] ) && !isWhitespace( line()[at-1] ) ) || isBreakableBefore( line()[at] ) || isBreakableAfter( line()[at-1] )
```

<a id="sym-1786360"></a>

## clara::TextFlow::Column::iterator::calcLength

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 107 · function

```
void clara::TextFlow::Column::iterator::calcLength()
```

AST · строки 107–136

```
108 Вызывает assert( m_stringIndex < m_column.m_strings.size() )
110 Записывает в m_suffix значение false
111 Объявляет — auto width = m_column.m_width-indent();
112 Записывает в m_end значение m_pos
113 Если (line()[m_pos] == '\n')
114   Операция — ++m_end
116 Цикл с условием — while( m_end < line().size() && line()[m_end] != '\n' )
117   Операция — ++m_end
119 Если ( m_end < m_pos + width )
120   Записывает в m_len значение m_end - m_pos
122 Иначе
123   Объявляет — size_t len = width;
124   Цикл с условием — while (len > 0 && !isBoundary(m_pos + len))
125     Операция — --len
126   Цикл с условием — while (len > 0 && isWhitespace( line()[m_pos + len - 1] ))
127     Операция — --len
129   Если (len > 0)
130     Записывает в m_len значение len
131   Иначе
132     Записывает в m_suffix значение true
133     Записывает в m_len значение width - 1
```

<a id="sym-1786361"></a>

## clara::TextFlow::Column::iterator::indent

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 138 · function

```
size_t clara::TextFlow::Column::iterator::indent() const
```

AST · строки 138–141

```
139 Объявляет — auto initial = m_pos == 0 && m_stringIndex == 0 ? m_column.m_initialIndent : std::string::npos;
140 Возвращает initial == std::string::npos ? m_column.m_indent : initial
```

<a id="sym-1786362"></a>

## clara::TextFlow::Column::iterator::addIndentAndSuffix

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 143 · function

```
std::string clara::TextFlow::Column::iterator::addIndentAndSuffix(std::string const & plain) const
```

AST · строки 143–145

```
144 Возвращает std::string( indent(), ' ' ) + (m_suffix ? plain + "-" : plain)
```

<a id="sym-1786363"></a>

## clara::TextFlow::Column::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 154 · function

```
clara::TextFlow::Column::iterator::iterator(Column const & column)
```

AST · строки 154–160

```
154 Инициализирует — : m_column( column )
155 Вызывает assert( m_column.m_width > m_column.m_indent )
156 Вызывает assert( m_column.m_initialIndent == std::string::npos || m_column.m_width > m_column.m_initialIndent )
157 Вызывает calcLength()
158 Если ( m_len == 0 )
159   Операция — m_stringIndex++
```

<a id="sym-1786364"></a>

## clara::TextFlow::Column::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 162 · function

```
std::string clara::TextFlow::Column::iterator::operator *() const
```

AST · строки 162–166

```
163 Вызывает assert( m_stringIndex < m_column.m_strings.size() )
164 Вызывает assert( m_pos <= m_end )
165 Возвращает addIndentAndSuffix(line().substr(m_pos, m_len))
```

<a id="sym-1786365"></a>

## clara::TextFlow::Column::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 168 · function

```
iterator & clara::TextFlow::Column::iterator::operator ++()
```

AST · строки 168–183

```
169 Обновляет m_pos операцией += с m_len
170 Если ( m_pos < line().size() && line()[m_pos] == '\n' )
171   Обновляет m_pos операцией += с 1
172 Иначе
173   Цикл с условием — while( m_pos < line().size() && isWhitespace( line()[m_pos] ) )
174     Операция — ++m_pos
176 Если ( m_pos == line().size() )
177   Записывает в m_pos значение 0
178   Операция — ++m_stringIndex
180 Если ( m_stringIndex < m_column.m_strings.size() )
181   Вызывает calcLength()
182 Возвращает *this
```

<a id="sym-1786366"></a>

## clara::TextFlow::Column::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 184 · function

```
iterator clara::TextFlow::Column::iterator::operator ++(int)
```

AST с фрагментами · строки 184–188

```
185 Объявляет — iterator prev( *this );
186 Фрагмент с неоднозначным синтаксисом — operator++()
186 Операция — ;
187 Возвращает prev
```

<a id="sym-1786367"></a>

## clara::TextFlow::Column::iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 190 · function

```
bool clara::TextFlow::Column::iterator::operator ==(iterator const & other) const
```

AST · строки 190–195

```
191 Возвращает m_pos == other.m_pos && m_stringIndex == other.m_stringIndex && &m_column == &other.m_column
```

<a id="sym-1786368"></a>

## clara::TextFlow::Column::iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 196 · function

```
bool clara::TextFlow::Column::iterator::operator !=(iterator const & other) const
```

AST · строки 196–198

```
197 Возвращает !operator==( other )
```

<a id="sym-1786369"></a>

## clara::TextFlow::Column::Column

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 202 · function

```
clara::TextFlow::Column::Column(std::string const & text)
```

Передаёт управление m_strings.push_back с аргументами  text . Сам вызов записан как отдельная инструкция.

AST · строки 202–202

```
202 Вызывает m_strings.push_back( text )
```

<a id="sym-1786370"></a>

## clara::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 204 · function

```
Column & clara::TextFlow::Column::width(size_t newWidth)
```

AST · строки 204–208

```
205 Вызывает assert( newWidth > 0 )
206 Записывает в m_width значение newWidth
207 Возвращает *this
```

<a id="sym-1786371"></a>

## clara::TextFlow::Column::indent

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 209 · function

```
Column & clara::TextFlow::Column::indent(size_t newIndent)
```

AST · строки 209–212

```
210 Записывает в m_indent значение newIndent
211 Возвращает *this
```

<a id="sym-1786372"></a>

## clara::TextFlow::Column::initialIndent

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 213 · function

```
Column & clara::TextFlow::Column::initialIndent(size_t newIndent)
```

AST · строки 213–216

```
214 Записывает в m_initialIndent значение newIndent
215 Возвращает *this
```

<a id="sym-1786373"></a>

## clara::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 218 · function

```
size_t clara::TextFlow::Column::width() const
```

AST · строки 218–218

```
218 Возвращает m_width
```

<a id="sym-1786374"></a>

## clara::TextFlow::Column::begin

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 219 · function

```
iterator clara::TextFlow::Column::begin() const
```

Возвращает результат iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает iterator( *this )
```

<a id="sym-1786375"></a>

## clara::TextFlow::Column::end

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 220 · function

```
iterator clara::TextFlow::Column::end() const
```

AST · строки 220–220

```
220 Возвращает { *this, m_strings.size() }
```

<a id="sym-1786376"></a>

## clara::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 222 · function

```
std::ostream & clara::TextFlow::operator <<(std::ostream & os,Column const & col)
```

Границы Ctags · строки 222–232

```
223 Объявляет — bool first = true;
224 Перебор — for( auto line : col )
225   Если ( first )
226     Записывает в first значение false
227   Иначе
228     Операция — os << "\n"
229   Операция — os << line
231 Возвращает os
```

<a id="sym-1786377"></a>

## clara::TextFlow::Column::operator +

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 234 · prototype

```
Columns clara::TextFlow::Column::operator +(Column const & other)
```

[Разбор связанной реализации](symbols-1787.md#sym-1786393)

<a id="sym-1786378"></a>

## clara::TextFlow::Column::toString

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 236 · function

```
std::string clara::TextFlow::Column::toString() const
```

AST · строки 236–240

```
237 Объявляет — std::ostringstream oss;
238 Операция — oss << *this
239 Возвращает oss.str()
```

<a id="sym-1786379"></a>

## clara::TextFlow::Spacer::Spacer

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 246 · function

```
clara::TextFlow::Spacer::Spacer(size_t spaceWidth)
```

AST · строки 246–248

```
246 Инициализирует — : Column( "" )
247 Вызывает width( spaceWidth )
```

<a id="sym-1786380"></a>

## clara::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 264 · function

```
clara::TextFlow::Columns::iterator::iterator(Columns const & columns,EndTag)
```

AST · строки 264–272

```
265 Инициализирует — : m_columns( columns.m_columns ), m_activeIterators( 0 )
268 Вызывает m_iterators.reserve( m_columns.size() )
270 Перебор — for( auto const& col : m_columns )
271   Вызывает m_iterators.push_back( col.end() )
```

<a id="sym-1786381"></a>

## clara::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 281 · function

```
clara::TextFlow::Columns::iterator::iterator(Columns const & columns)
```

AST · строки 281–289

```
282 Инициализирует — : m_columns( columns.m_columns ), m_activeIterators( m_columns.size() )
285 Вызывает m_iterators.reserve( m_columns.size() )
287 Перебор — for( auto const& col : m_columns )
288   Вызывает m_iterators.push_back( col.begin() )
```

<a id="sym-1786382"></a>

## clara::TextFlow::Columns::iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 291 · function

```
bool clara::TextFlow::Columns::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 291–293

```
292 Возвращает m_iterators == other.m_iterators
```

<a id="sym-1786383"></a>

## clara::TextFlow::Columns::iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 294 · function

```
bool clara::TextFlow::Columns::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 294–296

```
295 Возвращает m_iterators != other.m_iterators
```

<a id="sym-1786384"></a>

## clara::TextFlow::Columns::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 297 · function

```
std::string clara::TextFlow::Columns::iterator::operator *() const
```

AST · строки 297–315

```
298 Объявляет — std::string row, padding;
300 Цикл — for( size_t i = 0; i < m_columns.size(); ++i )
301   Объявляет — auto width = m_columns[i].width();
302   Если ( m_iterators[i] != m_columns[i].end() )
303     Объявляет — std::string col = *m_iterators[i];
304     Обновляет row операцией += с padding + col
305     Если ( col.size() < width )
306       Записывает в padding значение std::string( width - col.size(), ' ' )
307     Иначе
308       Записывает в padding значение ""
310   Иначе
311     Обновляет padding операцией += с std::string( width, ' ' )
314 Возвращает row
```

<a id="sym-1786385"></a>

## clara::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 316 · function

```
iterator & clara::TextFlow::Columns::iterator::operator ++()
```

AST · строки 316–322

```
317 Цикл — for( size_t i = 0; i < m_columns.size(); ++i )
318   Если (m_iterators[i] != m_columns[i].end())
319     Операция — ++m_iterators[i]
321 Возвращает *this
```

<a id="sym-1786386"></a>

## clara::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 323 · function

```
iterator clara::TextFlow::Columns::iterator::operator ++(int)
```

AST с фрагментами · строки 323–327

```
324 Объявляет — iterator prev( *this );
325 Фрагмент с неоднозначным синтаксисом — operator++()
325 Операция — ;
326 Возвращает prev
```

<a id="sym-1786387"></a>

## clara::TextFlow::Columns::begin

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 331 · function

```
iterator clara::TextFlow::Columns::begin() const
```

Возвращает результат iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает iterator( *this )
```

<a id="sym-1786388"></a>

## clara::TextFlow::Columns::end

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 332 · function

```
iterator clara::TextFlow::Columns::end() const
```

AST · строки 332–332

```
332 Возвращает { *this, iterator::EndTag() }
```

<a id="sym-1786389"></a>

## clara::TextFlow::Columns::operator +=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 334 · function

```
Columns & clara::TextFlow::Columns::operator +=(Column const & col)
```

AST · строки 334–337

```
335 Вызывает m_columns.push_back( col )
336 Возвращает *this
```

<a id="sym-1786390"></a>

## clara::TextFlow::Columns::operator +

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 338 · function

```
Columns clara::TextFlow::Columns::operator +(Column const & col)
```

AST · строки 338–342

```
339 Объявляет — Columns combined = *this;
340 Обновляет combined операцией += с col
341 Возвращает combined
```

<a id="sym-1786391"></a>

## clara::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 344 · function

```
std::ostream & clara::TextFlow::operator <<(std::ostream & os,Columns const & cols)
```

Границы Ctags · строки 344–355

```
346 Объявляет — bool first = true;
347 Перебор — for( auto line : cols )
348   Если ( first )
349     Записывает в first значение false
350   Иначе
351     Операция — os << "\n"
352   Операция — os << line
354 Возвращает os
```

<a id="sym-1786392"></a>

## clara::TextFlow::Columns::toString

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 357 · function

```
std::string clara::TextFlow::Columns::toString() const
```

AST · строки 357–361

```
358 Объявляет — std::ostringstream oss;
359 Операция — oss << *this
360 Возвращает oss.str()
```

<a id="sym-1786393"></a>

## clara::TextFlow::Column::operator +

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 364 · function

```
Columns clara::TextFlow::Column::operator +(Column const & other)
```

AST · строки 364–369

```
365 Объявляет — Columns cols;
366 Обновляет cols операцией += с *this
367 Обновляет cols операцией += с other
368 Возвращает cols
```

<a id="sym-1786394"></a>

## clara::detail::Args::Args

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 414 · function

```
clara::detail::Args::Args(int argc,char const * const * argv)
```

AST · строки 414–416

```
415 Инициализирует — : m_exeName(argv[0]), m_args(argv + 1, argv + argc)
416 Пустое тело функции.
```

<a id="sym-1786395"></a>

## clara::detail::Args::Args

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 418 · function

```
clara::detail::Args::Args(std::initializer_list<std::string> args)
```

AST · строки 418–421

```
419 Инициализирует — : m_exeName( *args.begin() ), m_args( args.begin()+1, args.end() )
421 Пустое тело функции.
```

<a id="sym-1786396"></a>

## clara::detail::Args::exeName

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 423 · function

```
std::string clara::detail::Args::exeName() const
```

AST · строки 423–425

```
424 Возвращает m_exeName
```

<a id="sym-1786397"></a>

## clara::detail::isOptPrefix

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 438 · function

```
bool clara::detail::isOptPrefix(char c)
```

AST с фрагментами · строки 438–444

```
439 Возвращает c == '-' #ifdef CLARA_PLATFORM_WINDOWS || c == '/' #endif
```

<a id="sym-1786398"></a>

## clara::detail::TokenStream::loadBuffer

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 453 · function

```
void clara::detail::TokenStream::loadBuffer()
```

AST · строки 453–482

```
454 Вызывает m_tokenBuffer.resize( 0 )
457 Цикл с условием — while( it != itEnd && it->empty() )
458   Операция — ++it
460 Если ( it != itEnd )
461   Объявляет — auto const &next = *it;
462   Если ( isOptPrefix( next[0] ) )
463     Объявляет — auto delimiterPos = next.find_first_of( " :=" );
464     Если ( delimiterPos != std::string::npos )
465       Вызывает m_tokenBuffer.push_back( { TokenType::Option, next.substr( 0, delimiterPos ) } )
466       Вызывает m_tokenBuffer.push_back( { TokenType::Argument, next.substr( delimiterPos + 1 ) } )
467     Иначе
468       Если ( next[1] != '-' && next.size() > 2 )
469         Объявляет — std::string opt = "- ";
470         Цикл — for( size_t i = 1; i < next.size(); ++i )
471           Записывает в opt[1] значение next[i]
472           Вызывает m_tokenBuffer.push_back( { TokenType::Option, opt } )
474       Иначе
475         Вызывает m_tokenBuffer.push_back( { TokenType::Option, next } )
478   Иначе
479     Вызывает m_tokenBuffer.push_back( { TokenType::Argument, next } )
```

<a id="sym-1786399"></a>

## clara::detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 485 · function

```
clara::detail::TokenStream::TokenStream(Args const & args)
```

AST · строки 485–485

```
485 Инициализирует — : TokenStream( args.m_args.begin(), args.m_args.end() )
485 Пустое тело функции.
```

<a id="sym-1786400"></a>

## clara::detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 487 · function

```
clara::detail::TokenStream::TokenStream(Iterator it,Iterator itEnd)
```

AST · строки 487–489

```
487 Инициализирует — : it( it ), itEnd( itEnd )
488 Вызывает loadBuffer()
```

<a id="sym-1786401"></a>

## clara::detail::TokenStream::operator bool

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 491 · function

```
clara::detail::TokenStream::operator bool() const
```

Границы Ctags · строки 491–493

```
492 Возвращает !m_tokenBuffer.empty() || it != itEnd
```

<a id="sym-1786402"></a>

## clara::detail::TokenStream::count

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 495 · function

```
size_t clara::detail::TokenStream::count() const
```

AST · строки 495–495

```
495 Возвращает m_tokenBuffer.size() + (itEnd - it)
```

<a id="sym-1786403"></a>

## clara::detail::TokenStream::operator *

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 497 · function

```
Token clara::detail::TokenStream::operator *() const
```

AST · строки 497–500

```
498 Вызывает assert( !m_tokenBuffer.empty() )
499 Возвращает m_tokenBuffer.front()
```

<a id="sym-1786404"></a>

## clara::detail::TokenStream::operator ->

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 502 · function

```
Token const * clara::detail::TokenStream::operator ->() const
```

AST · строки 502–505

```
503 Вызывает assert( !m_tokenBuffer.empty() )
504 Возвращает &m_tokenBuffer.front()
```

<a id="sym-1786405"></a>

## clara::detail::TokenStream::operator ++

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 507 · function

```
TokenStream & clara::detail::TokenStream::operator ++()
```

AST · строки 507–516

```
508 Если ( m_tokenBuffer.size() >= 2 )
509   Вызывает m_tokenBuffer.erase( m_tokenBuffer.begin() )
510 Иначе
511   Если ( it != itEnd )
512     Операция — ++it
513   Вызывает loadBuffer()
515 Возвращает *this
```

<a id="sym-1786406"></a>

## clara::detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 527 · function

```
clara::detail::ResultBase::ResultBase(Type type)
```

AST · строки 527–527

```
527 Инициализирует — : m_type( type )
527 Пустое тело функции.
```

<a id="sym-1786407"></a>

## clara::detail::ResultBase::~ResultBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 528 · prototype

```
clara::detail::ResultBase::~ResultBase()
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786408"></a>

## clara::detail::ResultBase::enforceOk

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 530 · prototype

```
void clara::detail::ResultBase::enforceOk() const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1786409"></a>

## clara::detail::ResultValueBase::value

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 538 · function

```
T const & clara::detail::ResultValueBase::value() const
```

AST · строки 538–541

```
539 Вызывает enforceOk()
540 Возвращает m_value
```

<a id="sym-1786410"></a>

## clara::detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 544 · function

```
clara::detail::ResultValueBase::ResultValueBase(Type type)
```

AST · строки 544–544

```
544 Инициализирует — : ResultBase( type )
544 Пустое тело функции.
```

<a id="sym-1786411"></a>

## clara::detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 546 · function

```
clara::detail::ResultValueBase::ResultValueBase(ResultValueBase const & other)
```

AST · строки 546–549

```
546 Инициализирует — : ResultBase( other )
547 Если ( m_type == ResultBase::Ok )
548   Операция — new( &m_value ) T( other.m_value )
```

<a id="sym-1786412"></a>

## clara::detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 551 · function

```
clara::detail::ResultValueBase::ResultValueBase(Type,T const & value)
```

AST · строки 551–553

```
551 Инициализирует — : ResultBase( Ok )
552 Операция — new( &m_value ) T( value )
```

<a id="sym-1786413"></a>

## clara::detail::ResultValueBase::operator =

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 555 · function

```
ResultValueBase & clara::detail::ResultValueBase::operator =(ResultValueBase const & other)
```

AST · строки 555–562

```
556 Если ( m_type == ResultBase::Ok )
557   Вызывает m_value.~T()
558 Вызывает ResultBase::operator=(other)
559 Если ( m_type == ResultBase::Ok )
560   Операция — new( &m_value ) T( other.m_value )
561 Возвращает *this
```

<a id="sym-1786414"></a>

## clara::detail::ResultValueBase::~ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 564 · function

```
clara::detail::ResultValueBase::~ResultValueBase()
```

AST · строки 564–567

```
565 Если ( m_type == Ok )
566   Вызывает m_value.~T()
```

<a id="sym-1786415"></a>

## clara::detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 584 · function

```
clara::detail::BasicResult::BasicResult(BasicResult<U> const & other)
```

AST · строки 584–589

```
585 Инициализирует — : ResultValueBase<T>( other.type() ), m_errorMessage( other.errorMessage() )
588 Вызывает assert( type() != ResultBase::Ok )
```

<a id="sym-1786416"></a>

## clara::detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 592 · function

```
BasicResult clara::detail::BasicResult::ok(U const & value)
```

AST · строки 592–592

```
592 Возвращает { ResultBase::Ok, value }
```

<a id="sym-1786417"></a>

## clara::detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 593 · function

```
BasicResult clara::detail::BasicResult::ok()
```

AST · строки 593–593

```
593 Возвращает { ResultBase::Ok }
```

<a id="sym-1786418"></a>

## clara::detail::BasicResult::logicError

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 594 · function

```
BasicResult clara::detail::BasicResult::logicError(std::string const & message)
```

AST · строки 594–594

```
594 Возвращает { ResultBase::LogicError, message }
```

<a id="sym-1786419"></a>

## clara::detail::BasicResult::runtimeError

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 595 · function

```
BasicResult clara::detail::BasicResult::runtimeError(std::string const & message)
```

AST · строки 595–595

```
595 Возвращает { ResultBase::RuntimeError, message }
```

<a id="sym-1786420"></a>

## clara::detail::BasicResult::operator bool

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 597 · function

```
clara::detail::BasicResult::operator bool() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда ResultBase::Ok.

Границы Ctags · строки 597–597

```
597 Возвращает m_type == ResultBase::Ok
```

<a id="sym-1786421"></a>

## clara::detail::BasicResult::type

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 598 · function

```
ResultBase::Type clara::detail::BasicResult::type() const
```

AST · строки 598–598

```
598 Возвращает m_type
```

<a id="sym-1786422"></a>

## clara::detail::BasicResult::errorMessage

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 599 · function

```
std::string clara::detail::BasicResult::errorMessage() const
```

AST · строки 599–599

```
599 Возвращает m_errorMessage
```

<a id="sym-1786423"></a>

## clara::detail::BasicResult::enforceOk

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 602 · function

```
void clara::detail::BasicResult::enforceOk() const
```

AST · строки 602–610

```
606 Вызывает assert( m_type != ResultBase::LogicError )
607 Вызывает assert( m_type != ResultBase::RuntimeError )
608 Если ( m_type != ResultBase::Ok )
609   Вызывает std::abort()
```

<a id="sym-1786424"></a>

## clara::detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 614 · function

```
clara::detail::BasicResult::BasicResult(ResultBase::Type type,std::string const & message)
```

AST · строки 614–619

```
615 Инициализирует — : ResultValueBase<T>(type), m_errorMessage(message)
618 Вызывает assert( m_type != ResultBase::Ok )
```

<a id="sym-1786425"></a>

## clara::detail::ParseState::ParseState

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 632 · function

```
clara::detail::ParseState::ParseState(ParseResultType type,TokenStream const & remainingTokens)
```

AST · строки 632–635

```
633 Инициализирует — : m_type(type), m_remainingTokens( remainingTokens )
635 Пустое тело функции.
```

<a id="sym-1786426"></a>

## clara::detail::ParseState::type

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 637 · function

```
ParseResultType clara::detail::ParseState::type() const
```

AST · строки 637–637

```
637 Возвращает m_type
```

<a id="sym-1786427"></a>

## clara::detail::ParseState::remainingTokens

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 638 · function

```
TokenStream clara::detail::ParseState::remainingTokens() const
```

AST · строки 638–638

```
638 Возвращает m_remainingTokens
```

<a id="sym-1786428"></a>

## clara::detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 655 · function

```
ParserResult clara::detail::convertInto(std::string const & source,T & target)
```

AST · строки 655–663

```
656 Объявляет — std::stringstream ss;
657 Операция — ss << source
658 Операция — ss >> target
659 Если ( ss.fail() )
660   Возвращает ParserResult::runtimeError( "Unable to convert '" + source + "' to destination type" )
661 Иначе
662   Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786429"></a>

## clara::detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 664 · function

```
ParserResult clara::detail::convertInto(std::string const & source,std::string & target)
```

AST · строки 664–667

```
665 Записывает в target значение source
666 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786430"></a>

## clara::detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 668 · function

```
ParserResult clara::detail::convertInto(std::string const & source,bool & target)
```

AST · строки 668–678

```
669 Объявляет — std::string srcLC = source;
670 Вызывает std::transform( srcLC.begin(), srcLC.end(), srcLC.begin(), []( unsigned char c ) { return static_cast<char>( ::tolower( c ) ); } )
671 Если (srcLC == "y" || srcLC == "1" || srcLC == "true" || srcLC == "yes" || srcLC == "on")
672   Записывает в target значение true
673 Иначе
673   Если (srcLC == "n" || srcLC == "0" || srcLC == "false" || srcLC == "no" || srcLC == "off")
674     Записывает в target значение false
675   Иначе
676     Возвращает ParserResult::runtimeError( "Expected a boolean value but did not recognise: '" + source + "'" )
677 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786431"></a>

## clara::detail::convertInto::__anonfe20b09b0202

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 670 · function

```
clara::detail::convertInto::__anonfe20b09b0202( unsigned char c )
```

Лямбда AST · строки 670–670

```
670 Захват лямбды — []
670 Возвращает static_cast<char>( ::tolower( c ) )
```

<a id="sym-1786432"></a>

## clara::detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 681 · function

```
ParserResult clara::detail::convertInto(std::string const & source,CLARA_CONFIG_OPTIONAL_TYPE<T> & target)
```

AST · строки 681–687

```
682 Объявляет — T temp;
683 Объявляет — auto result = convertInto( source, temp );
684 Если ( result )
685   Записывает в target значение std::move(temp)
686 Возвращает result
```

<a id="sym-1786433"></a>

## clara::detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 691 · prototype

```
clara::detail::NonCopyable::NonCopyable()
```

Явное объявление · строки 691–691

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786434"></a>

## clara::detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 692 · prototype

```
clara::detail::NonCopyable::NonCopyable(NonCopyable const &)
```

Явное объявление · строки 692–692

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786435"></a>

## clara::detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 693 · prototype

```
clara::detail::NonCopyable::NonCopyable(NonCopyable &&)
```

Явное объявление · строки 693–693

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1786436"></a>

## clara::detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 694 · prototype

```
NonCopyable & clara::detail::NonCopyable::operator =(NonCopyable const &)
```

Явное объявление · строки 694–694

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1786437"></a>

## clara::detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 695 · prototype

```
NonCopyable & clara::detail::NonCopyable::operator =(NonCopyable &&)
```

Явное объявление · строки 695–695

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1786438"></a>

## clara::detail::BoundRef::~BoundRef

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 699 · prototype

```
clara::detail::BoundRef::~BoundRef()
```

Явное объявление · строки 699–699

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786439"></a>

## clara::detail::BoundRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 700 · function

```
bool clara::detail::BoundRef::isContainer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 700–700

```
700 Возвращает false
```

<a id="sym-1786440"></a>

## clara::detail::BoundRef::isFlag

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 701 · function

```
bool clara::detail::BoundRef::isFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 701–701

```
701 Возвращает false
```

<a id="sym-1786441"></a>

## clara::detail::BoundValueRefBase::setValue

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 704 · prototype

```
ParserResult=0 clara::detail::BoundValueRefBase::setValue(std::string const & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786442"></a>

## clara::detail::BoundFlagRefBase::setFlag

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 707 · prototype

```
ParserResult=0 clara::detail::BoundFlagRefBase::setFlag(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786443"></a>

## clara::detail::BoundFlagRefBase::isFlag

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 708 · function

```
bool clara::detail::BoundFlagRefBase::isFlag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 708–708

```
708 Возвращает true
```

<a id="sym-1786444"></a>

## clara::detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 715 · function

```
clara::detail::BoundValueRef::BoundValueRef(T & ref)
```

AST · строки 715–715

```
715 Инициализирует — : m_ref( ref )
715 Пустое тело функции.
```

<a id="sym-1786445"></a>

## clara::detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 717 · function

```
ParserResult override clara::detail::BoundValueRef::setValue(std::string const & arg)
```

Возвращает результат convertInto с аргументами  arg, m_ref . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–719

```
718 Возвращает convertInto( arg, m_ref )
```

<a id="sym-1786446"></a>

## clara::detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 726 · function

```
clara::detail::BoundValueRef::BoundValueRef(std::vector<T> & ref)
```

AST · строки 726–726

```
726 Инициализирует — : m_ref( ref )
726 Пустое тело функции.
```

<a id="sym-1786447"></a>

## clara::detail::BoundValueRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 728 · function

```
bool override clara::detail::BoundValueRef::isContainer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 728–728

```
728 Возвращает true
```

<a id="sym-1786448"></a>

## clara::detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 730 · function

```
ParserResult override clara::detail::BoundValueRef::setValue(std::string const & arg)
```

AST · строки 730–736

```
731 Объявляет — T temp;
732 Объявляет — auto result = convertInto( arg, temp );
733 Если ( result )
734   Вызывает m_ref.push_back( temp )
735 Возвращает result
```

<a id="sym-1786449"></a>

## clara::detail::BoundFlagRef::BoundFlagRef

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 742 · function

```
clara::detail::BoundFlagRef::BoundFlagRef(bool & ref)
```

AST · строки 742–742

```
742 Инициализирует — : m_ref( ref )
742 Пустое тело функции.
```

<a id="sym-1786450"></a>

## clara::detail::BoundFlagRef::setFlag

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 744 · function

```
ParserResult override clara::detail::BoundFlagRef::setFlag(bool flag)
```

AST · строки 744–747

```
745 Записывает в m_ref значение flag
746 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786451"></a>

## clara::detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 755 · function

```
ParserResult clara::detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

Возвращает результат lambda с аргументами  arg . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–757

```
756 Возвращает lambda( arg )
```

<a id="sym-1786452"></a>

## clara::detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 763 · function

```
ParserResult clara::detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

AST · строки 763–766

```
764 Вызывает lambda( arg )
765 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786453"></a>

## clara::detail::invokeLambda

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 770 · function

```
ParserResult clara::detail::invokeLambda(L const & lambda,std::string const & arg)
```

AST · строки 770–776

```
771 Объявляет — ArgType temp{};
772 Объявляет — auto result = convertInto( arg, temp );
773 Возвращает !result ? result : LambdaInvoker<typename UnaryLambdaTraits<L>::ReturnType>::invoke( lambda, temp )
```

<a id="sym-1786454"></a>

## clara::detail::BoundLambda::BoundLambda

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 784 · function

```
clara::detail::BoundLambda::BoundLambda(L const & lambda)
```

AST · строки 784–784

```
784 Инициализирует — : m_lambda( lambda )
784 Пустое тело функции.
```

<a id="sym-1786455"></a>

## clara::detail::BoundLambda::setValue

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 786 · function

```
ParserResult override clara::detail::BoundLambda::setValue(std::string const & arg)
```

AST · строки 786–788

```
787 Возвращает invokeLambda<typename UnaryLambdaTraits<L>::ArgType>( m_lambda, arg )
```

<a id="sym-1786456"></a>

## clara::detail::BoundFlagLambda::BoundFlagLambda

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 798 · function

```
clara::detail::BoundFlagLambda::BoundFlagLambda(L const & lambda)
```

AST · строки 798–798

```
798 Инициализирует — : m_lambda( lambda )
798 Пустое тело функции.
```

<a id="sym-1786457"></a>

## clara::detail::BoundFlagLambda::setFlag

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 800 · function

```
ParserResult override clara::detail::BoundFlagLambda::setFlag(bool flag)
```

AST · строки 800–802

```
801 Возвращает LambdaInvoker<typename UnaryLambdaTraits<L>::ReturnType>::invoke( m_lambda, flag )
```

<a id="sym-1786458"></a>

## clara::detail::ParserBase::~ParserBase

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 811 · prototype

```
clara::detail::ParserBase::~ParserBase()
```

Явное объявление · строки 811–811

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1786459"></a>

## clara::detail::ParserBase::validate

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 812 · function

```
Result clara::detail::ParserBase::validate() const
```

Возвращает результат Result::ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–812

```
812 Возвращает Result::ok()
```

<a id="sym-1786460"></a>

## clara::detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 813 · prototype

```
InternalParseResult=0 clara::detail::ParserBase::parse(std::string const & exeName,TokenStream const & tokens) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786461"></a>

## clara::detail::ParserBase::cardinality

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 814 · function

```
size_t clara::detail::ParserBase::cardinality() const
```

AST · строки 814–814

```
814 Возвращает 1
```

<a id="sym-1786462"></a>

## clara::detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 816 · function

```
InternalParseResult clara::detail::ParserBase::parse(Args const & args) const
```

AST · строки 816–818

```
817 Возвращает parse( args.exeName(), TokenStream( args ) )
```

<a id="sym-1786463"></a>

## clara::detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 825 · prototype

```
Parser clara::detail::ComposableParserImpl::operator |(T const & other) const
```

[Разбор связанной реализации](symbols-1787.md#sym-1786506)

<a id="sym-1786464"></a>

## clara::detail::ComposableParserImpl::operator +

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 828 · prototype

```
Parser clara::detail::ComposableParserImpl::operator +(T const & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786465"></a>

## clara::detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 840 · function

```
clara::detail::ParserRefImpl::ParserRefImpl(std::shared_ptr<BoundRef> const & ref)
```

AST · строки 840–840

```
840 Инициализирует — : m_ref( ref )
840 Пустое тело функции.
```

<a id="sym-1786466"></a>

## clara::detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 844 · function

```
clara::detail::ParserRefImpl::ParserRefImpl(T & ref,std::string const & hint)
```

AST · строки 844–847

```
845 Инициализирует — : m_ref( std::make_shared<BoundValueRef<T>>( ref ) ), m_hint( hint )
847 Пустое тело функции.
```

<a id="sym-1786467"></a>

## clara::detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 850 · function

```
clara::detail::ParserRefImpl::ParserRefImpl(LambdaT const & ref,std::string const & hint)
```

AST · строки 850–853

```
851 Инициализирует — : m_ref( std::make_shared<BoundLambda<LambdaT>>( ref ) ), m_hint(hint)
853 Пустое тело функции.
```

<a id="sym-1786468"></a>

## clara::detail::ParserRefImpl::operator ()

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 855 · function

```
DerivedT & clara::detail::ParserRefImpl::operator ()(std::string const & description)
```

AST · строки 855–858

```
856 Записывает в m_description значение description
857 Возвращает static_cast<DerivedT &>( *this )
```

<a id="sym-1786469"></a>

## clara::detail::ParserRefImpl::optional

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 860 · function

```
DerivedT & clara::detail::ParserRefImpl::optional()
```

AST · строки 860–863

```
861 Записывает в m_optionality значение Optionality::Optional
862 Возвращает static_cast<DerivedT &>( *this )
```

<a id="sym-1786470"></a>

## clara::detail::ParserRefImpl::required

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 865 · function

```
DerivedT & clara::detail::ParserRefImpl::required()
```

AST · строки 865–868

```
866 Записывает в m_optionality значение Optionality::Required
867 Возвращает static_cast<DerivedT &>( *this )
```

<a id="sym-1786471"></a>

## clara::detail::ParserRefImpl::isOptional

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 870 · function

```
bool clara::detail::ParserRefImpl::isOptional() const
```

Результат определяет оператор == для левого операнда m_optionality и правого операнда Optionality::Optional.

AST · строки 870–872

```
871 Возвращает m_optionality == Optionality::Optional
```

<a id="sym-1786472"></a>

## clara::detail::ParserRefImpl::cardinality

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 874 · function

```
size_t override clara::detail::ParserRefImpl::cardinality() const
```

AST · строки 874–879

```
875 Если ( m_ref->isContainer() )
876   Возвращает 0
877 Иначе
878   Возвращает 1
```

<a id="sym-1786473"></a>

## clara::detail::ParserRefImpl::hint

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 881 · function

```
std::string clara::detail::ParserRefImpl::hint() const
```

AST · строки 881–881

```
881 Возвращает m_hint
```

<a id="sym-1786474"></a>

## clara::detail::ExeName::makeRef

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 889 · function

```
std::shared_ptr<BoundValueRefBase> clara::detail::ExeName::makeRef(LambdaT const & lambda)
```

AST · строки 889–891

```
890 Возвращает std::make_shared<BoundLambda<LambdaT>>( lambda)
```

<a id="sym-1786475"></a>

## clara::detail::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 894 · function

```
clara::detail::ExeName::ExeName()
```

AST · строки 894–894

```
894 Инициализирует — : m_name( std::make_shared<std::string>( "<executable>" ) )
894 Пустое тело функции.
```

<a id="sym-1786476"></a>

## clara::detail::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 896 · function

```
clara::detail::ExeName::ExeName(std::string & ref)
```

AST · строки 896–898

```
896 Инициализирует — : ExeName()
897 Записывает в m_ref значение std::make_shared<BoundValueRef<std::string>>( ref )
```

<a id="sym-1786477"></a>

## clara::detail::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 901 · function

```
clara::detail::ExeName::ExeName(LambdaT const & lambda)
```

AST · строки 901–903

```
901 Инициализирует — : ExeName()
902 Записывает в m_ref значение std::make_shared<BoundLambda<LambdaT>>( lambda )
```

<a id="sym-1786478"></a>

## clara::detail::ExeName::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 906 · function

```
InternalParseResult override clara::detail::ExeName::parse(std::string const &,TokenStream const & tokens) const
```

AST · строки 906–908

```
907 Возвращает InternalParseResult::ok( ParseState( ParseResultType::NoMatch, tokens ) )
```

<a id="sym-1786479"></a>

## clara::detail::ExeName::name

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 910 · function

```
std::string clara::detail::ExeName::name() const
```

AST · строки 910–910

```
910 Возвращает *m_name
```

<a id="sym-1786480"></a>

## clara::detail::ExeName::set

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 911 · function

```
ParserResult clara::detail::ExeName::set(std::string const & newName)
```

AST · строки 911–923

```
913 Объявляет — auto lastSlash = newName.find_last_of( "\\/" );
914 Объявляет — auto filename = ( lastSlash == std::string::npos ) ? newName : newName.substr( lastSlash+1 );
918 Записывает в *m_name значение filename
919 Если ( m_ref )
920   Возвращает m_ref->setValue( filename )
921 Иначе
922   Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1786481"></a>

## clara::detail::Arg::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 930 · function

```
InternalParseResult override clara::detail::Arg::parse(std::string const &,TokenStream const & tokens) const
```

AST · строки 930–948

```
931 Объявляет — auto validationResult = validate();
932 Если ( !validationResult )
933   Возвращает InternalParseResult( validationResult )
935 Объявляет — auto remainingTokens = tokens;
936 Объявляет — auto const &token = *remainingTokens;
937 Если ( token.type != TokenType::Argument )
938   Возвращает InternalParseResult::ok( ParseState( ParseResultType::NoMatch, remainingTokens ) )
940 Вызывает assert( !m_ref->isFlag() )
941 Объявляет — auto valueRef = static_cast<detail::BoundValueRefBase*>( m_ref.get() );
943 Объявляет — auto result = valueRef->setValue( remainingTokens->token );
944 Если ( !result )
945   Возвращает InternalParseResult( result )
946 Иначе
947   Возвращает InternalParseResult::ok( ParseState( ParseResultType::Matched, ++remainingTokens ) )
```

<a id="sym-1786482"></a>

## clara::detail::normaliseOpt

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 951 · function

```
std::string clara::detail::normaliseOpt(std::string const & optName)
```

AST с фрагментами · строки 951–958

```
952 Ветка препроцессора — #ifdef CLARA_PLATFORM_WINDOWS
953   Если ( optName[0] == '/' )
954     Возвращает "-" + optName.substr( 1 )
955   Фрагмент с неоднозначным синтаксисом — else
957 Возвращает optName
```

<a id="sym-1786483"></a>

## clara::detail::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 966 · function

```
clara::detail::Opt::Opt(LambdaT const & ref)
```

AST · строки 966–966

```
966 Инициализирует — : ParserRefImpl( std::make_shared<BoundFlagLambda<LambdaT>>( ref ) )
966 Пустое тело функции.
```

<a id="sym-1786484"></a>

## clara::detail::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 968 · function

```
clara::detail::Opt::Opt(bool & ref)
```

AST · строки 968–968

```
968 Инициализирует — : ParserRefImpl( std::make_shared<BoundFlagRef>( ref ) )
968 Пустое тело функции.
```

<a id="sym-1786485"></a>

## clara::detail::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 971 · function

```
clara::detail::Opt::Opt(LambdaT const & ref,std::string const & hint)
```

AST · строки 971–971

```
971 Инициализирует — : ParserRefImpl( ref, hint )
971 Пустое тело функции.
```

<a id="sym-1786486"></a>

## clara::detail::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 974 · function

```
clara::detail::Opt::Opt(T & ref,std::string const & hint)
```

AST · строки 974–974

```
974 Инициализирует — : ParserRefImpl( ref, hint )
974 Пустое тело функции.
```

<a id="sym-1786487"></a>

## clara::detail::Opt::operator []

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 976 · function

```
Opt & clara::detail::Opt::operator [](std::string const & optName)
```

AST · строки 976–979

```
977 Вызывает m_optNames.push_back( optName )
978 Возвращает *this
```

<a id="sym-1786488"></a>

## clara::detail::Opt::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 981 · function

```
std::vector<HelpColumns> clara::detail::Opt::getHelpColumns() const
```

AST · строки 981–994

```
982 Объявляет — std::ostringstream oss;
983 Объявляет — bool first = true;
984 Перебор — for( auto const &opt : m_optNames )
985   Если (first)
986     Записывает в first значение false
987   Иначе
988     Операция — oss << ", "
989   Операция — oss << opt
991 Если ( !m_hint.empty() )
992   Операция — oss << " <" << m_hint << ">"
993 Возвращает { { oss.str(), m_description } }
```

<a id="sym-1786489"></a>

## clara::detail::Opt::isMatch

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 996 · function

```
bool clara::detail::Opt::isMatch(std::string const & optToken) const
```

AST · строки 996–1003

```
997 Объявляет — auto normalisedToken = normaliseOpt( optToken );
998 Перебор — for( auto const &name : m_optNames )
999   Если ( normaliseOpt( name ) == normalisedToken )
1000     Возвращает true
1002 Возвращает false
```

<a id="sym-1786490"></a>

## clara::detail::Opt::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1007 · function

```
InternalParseResult override clara::detail::Opt::parse(std::string const &,TokenStream const & tokens) const
```

AST · строки 1007–1041

```
1008 Объявляет — auto validationResult = validate();
1009 Если ( !validationResult )
1010   Возвращает InternalParseResult( validationResult )
1012 Объявляет — auto remainingTokens = tokens;
1013 Если ( remainingTokens && remainingTokens->type == TokenType::Option )
1014   Объявляет — auto const &token = *remainingTokens;
1015   Если ( isMatch(token.token ) )
1016     Если ( m_ref->isFlag() )
1017       Объявляет — auto flagRef = static_cast<detail::BoundFlagRefBase*>( m_ref.get() );
1018       Объявляет — auto result = flagRef->setFlag( true );
1019       Если ( !result )
1020         Возвращает InternalParseResult( result )
1021       Если ( result.value() == ParseResultType::ShortCircuitAll )
1022         Возвращает InternalParseResult::ok( ParseState( result.value(), remainingTokens ) )
1023     Иначе
1024       Объявляет — auto valueRef = static_cast<detail::BoundValueRefBase*>( m_ref.get() );
1025       Операция — ++remainingTokens
1026       Если ( !remainingTokens )
1027         Возвращает InternalParseResult::runtimeError( "Expected argument following " + token.token )
1028       Объявляет — auto const &argToken = *remainingTokens;
1029       Если ( argToken.type != TokenType::Argument )
1030         Возвращает InternalParseResult::runtimeError( "Expected argument following " + token.token )
1031       Объявляет — auto result = valueRef->setValue( argToken.token );
1032       Если ( !result )
1033         Возвращает InternalParseResult( result )
1034       Если ( result.value() == ParseResultType::ShortCircuitAll )
1035         Возвращает InternalParseResult::ok( ParseState( result.value(), remainingTokens ) )
1037     Возвращает InternalParseResult::ok( ParseState( ParseResultType::Matched, ++remainingTokens ) )
1040 Возвращает InternalParseResult::ok( ParseState( ParseResultType::NoMatch, remainingTokens ) )
```

<a id="sym-1786491"></a>

## clara::detail::Opt::validate

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1043 · function

```
Result override clara::detail::Opt::validate() const
```

AST · строки 1043–1058

```
1044 Если ( m_optNames.empty() )
1045   Возвращает Result::logicError( "No options supplied to Opt" )
1046 Перебор — for( auto const &name : m_optNames )
1047   Если ( name.empty() )
1048     Возвращает Result::logicError( "Option name cannot be empty" )
1049   Ветка препроцессора — #ifdef CLARA_PLATFORM_WINDOWS
1050     Если ( name[0] != '-' && name[0] != '/' )
1051       Возвращает Result::logicError( "Option name must begin with '-' or '/'" )
1052     Ветка препроцессора — #else
1053       Если ( name[0] != '-' )
1054         Возвращает Result::logicError( "Option name must begin with '-'" )
1057 Возвращает ParserRefImpl::validate()
```

<a id="sym-1786492"></a>

## clara::detail::Help::__anonfe20b09b0302

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1063 · function

```
clara::detail::Help::__anonfe20b09b0302( bool flag )
```

Лямбда AST · строки 1063–1066

```
1063 Захват лямбды — [&]
1064 Записывает в showHelpFlag значение flag
1065 Возвращает ParserResult::ok( ParseResultType::ShortCircuitAll )
```

<a id="sym-1786493"></a>

## clara::detail::Help::Help

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1062 · function

```
clara::detail::Help::Help(bool & showHelpFlag)
```

AST · строки 1062–1072

```
1063 Инициализирует — : Opt([&]( bool flag ) { showHelpFlag = flag; return ParserResult::ok( ParseResultType::ShortCircuitAll ); })
1068 Вызывает static_cast<Opt &>( *this ) ("display usage information") ["-?"]["-h"]["--help"] .optional()
```

<a id="sym-1786494"></a>

## clara::detail::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1082 · function

```
Parser & clara::detail::Parser::operator |=(ExeName const & exeName)
```

AST · строки 1082–1085

```
1083 Записывает в m_exeName значение exeName
1084 Возвращает *this
```

<a id="sym-1786495"></a>

## clara::detail::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1087 · function

```
Parser & clara::detail::Parser::operator |=(Arg const & arg)
```

AST · строки 1087–1090

```
1088 Вызывает m_args.push_back(arg)
1089 Возвращает *this
```

<a id="sym-1786496"></a>

## clara::detail::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1092 · function

```
Parser & clara::detail::Parser::operator |=(Opt const & opt)
```

AST · строки 1092–1095

```
1093 Вызывает m_options.push_back(opt)
1094 Возвращает *this
```

<a id="sym-1786497"></a>

## clara::detail::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1097 · function

```
Parser & clara::detail::Parser::operator |=(Parser const & other)
```

AST · строки 1097–1101

```
1098 Вызывает m_options.insert(m_options.end(), other.m_options.begin(), other.m_options.end())
1099 Вызывает m_args.insert(m_args.end(), other.m_args.begin(), other.m_args.end())
1100 Возвращает *this
```

<a id="sym-1786498"></a>

## clara::detail::Parser::operator |

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1104 · function

```
Parser clara::detail::Parser::operator |(T const & other) const
```

AST · строки 1104–1106

```
1105 Возвращает Parser( *this ) |= other
```

<a id="sym-1786499"></a>

## clara::detail::Parser::operator +=

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1110 · function

```
Parser & clara::detail::Parser::operator +=(T const & other)
```

AST · строки 1110–1110

```
1110 Возвращает operator|=( other )
```

<a id="sym-1786500"></a>

## clara::detail::Parser::operator +

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1112 · function

```
Parser clara::detail::Parser::operator +(T const & other) const
```

AST · строки 1112–1112

```
1112 Возвращает operator|( other )
```

<a id="sym-1786501"></a>

## clara::detail::Parser::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1114 · function

```
std::vector<HelpColumns> clara::detail::Parser::getHelpColumns() const
```

AST · строки 1114–1121

```
1115 Объявляет — std::vector<HelpColumns> cols;
1116 Перебор — for (auto const &o : m_options)
1117   Объявляет — auto childCols = o.getHelpColumns();
1118   Вызывает cols.insert( cols.end(), childCols.begin(), childCols.end() )
1120 Возвращает cols
```

<a id="sym-1786502"></a>

## clara::detail::Parser::writeToStream

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1123 · function

```
void clara::detail::Parser::writeToStream(std::ostream & os) const
```

AST · строки 1123–1162

```
1124 Если (!m_exeName.name().empty())
1125   Операция — os << "usage:\n" << "  " << m_exeName.name() << " "
1126   Объявляет — bool required = true, first = true;
1127   Перебор — for( auto const &arg : m_args )
1128     Если (first)
1129       Записывает в first значение false
1130     Иначе
1131       Операция — os << " "
1132     Если ( arg.isOptional() && required )
1133       Операция — os << "["
1134       Записывает в required значение false
1136     Операция — os << "<" << arg.hint() << ">"
1137     Если ( arg.cardinality() == 0 )
1138       Операция — os << " ... "
1140   Если ( !required )
1141     Операция — os << "]"
1142   Если ( !m_options.empty() )
1143     Операция — os << " options"
1144   Операция — os << "\n\nwhere options are:" << std::endl
1147 Объявляет — auto rows = getHelpColumns();
1148 Объявляет — size_t consoleWidth = CLARA_CONFIG_CONSOLE_WIDTH;
1149 Объявляет — size_t optWidth = 0;
1150 Перебор — for( auto const &cols : rows )
1151   Записывает в optWidth значение (std::max)(optWidth, cols.left.size() + 2)
1153 Записывает в optWidth значение (std::min)(optWidth, consoleWidth/2)
1155 Перебор — for( auto const &cols : rows )
1156   Объявляет — auto row = TextFlow::Column( cols.left ).width( optWidth ).indent( 2 ) + TextFlow::Spacer(4) + TextFlow::Column( cols.right ).width( consoleWidth - 7 - optWidth );
1160   Операция — os << row << std::endl
```

<a id="sym-1786503"></a>

## clara::detail::operator <<

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1164 · function

```
std::ostream & clara::detail::operator <<(std::ostream & os,Parser const & parser)
```

AST · строки 1164–1167

```
1165 Вызывает parser.writeToStream( os )
1166 Возвращает os
```

<a id="sym-1786504"></a>

## clara::detail::Parser::validate

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1169 · function

```
Result override clara::detail::Parser::validate() const
```

AST · строки 1169–1181

```
1170 Перебор — for( auto const &opt : m_options )
1171   Объявляет — auto result = opt.validate();
1172   Если ( !result )
1173     Возвращает result
1175 Перебор — for( auto const &arg : m_args )
1176   Объявляет — auto result = arg.validate();
1177   Если ( !result )
1178     Возвращает result
1180 Возвращает Result::ok()
```

<a id="sym-1786505"></a>

## clara::detail::Parser::parse

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1185 · function

```
InternalParseResult override clara::detail::Parser::parse(std::string const & exeName,TokenStream const & tokens) const
```

AST · строки 1185–1229

```
1187 Операция — struct ParserInfo { ParserBase const* parser = nullptr; size_t count = 0; }
1191 Объявляет — const size_t totalParsers = m_options.size() + m_args.size();
1192 Вызывает assert( totalParsers < 512 )
1194 Объявляет — ParserInfo parseInfos[512];
1197 Объявляет — size_t i = 0;
1198 Перебор — for (auto const &opt : m_options)
1198   Записывает в parseInfos[i++].parser значение &opt
1199 Перебор — for (auto const &arg : m_args)
1199   Записывает в parseInfos[i++].parser значение &arg
1202 Вызывает m_exeName.set( exeName )
1204 Объявляет — auto result = InternalParseResult::ok( ParseState( ParseResultType::NoMatch, tokens ) );
1205 Цикл с условием — while( result.value().remainingTokens() )
1206   Объявляет — bool tokenParsed = false;
1208   Цикл — for( size_t i = 0; i < totalParsers; ++i )
1209     Объявляет — auto& parseInfo = parseInfos[i];
1210     Если ( parseInfo.parser->cardinality() == 0 || parseInfo.count < parseInfo.parser->cardinality() )
1211       Записывает в result значение parseInfo.parser->parse(exeName, result.value().remainingTokens())
1212       Если (!result)
1213         Возвращает result
1214       Если (result.value().type() != ParseResultType::NoMatch)
1215         Записывает в tokenParsed значение true
1216         Операция — ++parseInfo.count
1217         Выходит из ближайшего цикла или switch — break;
1222   Если ( result.value().type() == ParseResultType::ShortCircuitAll )
1223     Возвращает result
1224   Если ( !tokenParsed )
1225     Возвращает InternalParseResult::runtimeError( "Unrecognised token: " + result.value().remainingTokens()->token )
1228 Возвращает result
```

<a id="sym-1786506"></a>

## clara::detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/third_party/clara.hpp, строка 1234 · function

```
Parser clara::detail::ComposableParserImpl::operator |(T const & other) const
```

AST · строки 1234–1236

```
1235 Возвращает Parser() | static_cast<DerivedT const &>( *this ) | other
```

<a id="sym-1786507"></a>

## escape_arg

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 12 · function

```
std::string escape_arg(const std::string & arg)
```

AST · строки 12–43

```
13 Если (arg.empty() == false && arg.find_first_of(" \t\n\v\"") == arg.npos)
15   Возвращает arg
18 Объявляет — std::string escaped;
19 Вызывает escaped.push_back('"')
20 Цикл — for (auto it = arg.begin(); ; ++it)
21   Объявляет — int num_backslashes = 0;
23   Цикл с условием — while (it != arg.end() && *it == '\\')
24     Операция — ++it
25     Операция — ++num_backslashes
28   Если (it == arg.end())
29     Вызывает escaped.append(num_backslashes * 2, '\\')
30     Выходит из ближайшего цикла или switch — break;
31   Иначе
31     Если (*it == '"')
32       Вызывает escaped.append((num_backslashes + 1) * 2, '\\')
33       Вызывает escaped.push_back('"')
34       Вызывает escaped.push_back(*it)
35     Иначе
36       Вызывает escaped.append(num_backslashes, '\\')
37       Вызывает escaped.push_back(*it)
40 Вызывает escaped.push_back('"')
42 Возвращает escaped
```

<a id="sym-1786508"></a>

## create_empty_file

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 46 · function

```
void create_empty_file(std::string const & path)
```

AST · строки 46–49

```
47 Объявляет — std::ofstream ofs(path);
48 Операция — ofs << '\n'
```

<a id="sym-1786509"></a>

## starts_with

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 54 · function

```
bool starts_with(std::string const & str,std::string const & pref)
```

AST · строки 54–56

```
55 Возвращает str.find(pref) == 0
```

<a id="sym-1786510"></a>

## parse_log_file_arg

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 58 · function

```
int parse_log_file_arg(std::string const & arg)
```

AST · строки 58–69

```
59 Вызывает assert(starts_with(arg, logfile_prefix) && "Attempting to parse incorrect arg!")
60 Объявляет — auto fname = arg.substr(logfile_prefix.size());
61 Вызывает create_empty_file(fname)
62 Объявляет — std::regex regex("MemoryChecker\\.(\\d+)\\.log", std::regex::icase);
63 Объявляет — std::smatch match;
64 Если (std::regex_search(fname, match, regex))
65   Возвращает std::stoi(match[1])
66 Иначе
67   Выбрасывает исключение — throw std::domain_error("Couldn't find desired expression in string: " + fname);
```

<a id="sym-1786511"></a>

## catch_path

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 71 · function

```
std::string catch_path(std::string path)
```

AST · строки 71–82

```
72 Объявляет — auto start = path.find("catch");
74 Если (start == std::string::npos)
75   Записывает в start значение path.find("Catch")
77 Если (start == std::string::npos)
78   Выбрасывает исключение — throw std::domain_error("Couldn't find Catch's base path");
80 Объявляет — auto end = path.find_first_of("\\/", start);
81 Возвращает path.substr(0, end)
```

<a id="sym-1786512"></a>

## windowsify_path

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 84 · function

```
std::string windowsify_path(std::string path)
```

AST · строки 84–91

```
85 Перебор — for (auto& c : path)
86   Если (c == '/')
87     Записывает в c значение '\\'
90 Возвращает path
```

<a id="sym-1786513"></a>

## exec_cmd

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 93 · function

```
int exec_cmd(std::string const & cmd,int log_num,std::string const & path)
```

AST · строки 93–117

```
94 Объявляет — std::array<char, 128> buffer;
97 Объявляет — auto real_cmd = "OpenCppCoverage --export_type binary:cov-report" + std::to_string(log_num) + ".bin --quiet " + "--sources " + escape_arg(path) + "\\src" + " --cover_children -- " + cmd;
99 Операция — std::cout << "=== Marker ===: Cmd: " << real_cmd << '\n'
100 Объявляет — auto pipe = _popen(real_cmd.c_str(), "r");
102 Если (!pipe)
103   Выбрасывает исключение — throw std::runtime_error("popen() failed!");
105 Цикл с условием — while (!feof(pipe))
106   Если (fgets(buffer.data(), 128, pipe) != nullptr)
107     Операция — std::cout << buffer.data()
111 Объявляет — auto ret = _pclose(pipe);
112 Если (ret == -1)
113   Выбрасывает исключение — throw std::runtime_error("underlying error in pclose()");
116 Возвращает ret
```

<a id="sym-1786514"></a>

## main

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 125 · function

```
int main(int argc,char ** argv)
```

AST · строки 125–142

```
126 Объявляет — std::vector<std::string> args(argv, argv + argc);
127 Объявляет — auto sep = std::find(begin(args), end(args), separator);
128 Вызывает assert(sep - begin(args) == 2 && "Structure differs from expected!")
130 Объявляет — auto num = parse_log_file_arg(args[1]);
132 Объявляет — auto cmdline = std::accumulate(++sep, end(args), std::string{}, [] (const std::string& lhs, const std::string& rhs) { return lhs + ' ' + escape_arg(rhs); });
136 Защищённый блок — try
137   Возвращает exec_cmd(cmdline, num, windowsify_path(catch_path(args[0])))
138   Обработчик исключения — catch (std::exception const& ex)
139     Операция — std::cerr << "Helper failed with: '" << ex.what() << "'\n"
140     Возвращает 12
```

<a id="sym-1786515"></a>

## main::__anonc557de6e0102

Source/ThirdParty/Catch2/v3.11.0/tools/misc/coverage-helper.cpp, строка 132 · function

```
main::__anonc557de6e0102(const std::string& lhs, const std::string& rhs)
```

Лямбда AST · строки 132–134

```
132 Захват лямбды — []
133 Возвращает lhs + ' ' + escape_arg(rhs)
```

<a id="sym-1786516"></a>

## DetourTransactionBegin

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 559 · prototype

```
LONG WINAPI DetourTransactionBegin(VOID)
```

Комментарий исходника

```
Transaction APIs.
```

<a id="sym-1786517"></a>

## DetourTransactionAbort

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 560 · prototype

```
LONG WINAPI DetourTransactionAbort(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786518"></a>

## DetourTransactionCommit

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 561 · prototype

```
LONG WINAPI DetourTransactionCommit(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786519"></a>

## DetourTransactionCommitEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 562 · prototype

```
LONG WINAPI DetourTransactionCommitEx(_Out_opt_ PVOID ** pppFailedPointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786520"></a>

## DetourUpdateThread

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 564 · prototype

```
LONG WINAPI DetourUpdateThread(_In_ HANDLE hThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786521"></a>

## DetourAttach

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 566 · prototype

```
LONG WINAPI DetourAttach(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786522"></a>

## DetourAttachEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 569 · prototype

```
LONG WINAPI DetourAttachEx(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour,_Out_opt_ PDETOUR_TRAMPOLINE * ppRealTrampoline,_Out_opt_ PVOID * ppRealTarget,_Out_opt_ PVOID * ppRealDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786523"></a>

## DetourDetach

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 575 · prototype

```
LONG WINAPI DetourDetach(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786524"></a>

## DetourSetIgnoreTooSmall

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 578 · prototype

```
BOOL WINAPI DetourSetIgnoreTooSmall(_In_ BOOL fIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786525"></a>

## DetourSetRetainRegions

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 579 · prototype

```
BOOL WINAPI DetourSetRetainRegions(_In_ BOOL fRetain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786526"></a>

## DetourSetSystemRegionLowerBound

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 580 · prototype

```
PVOID WINAPI DetourSetSystemRegionLowerBound(_In_ PVOID pSystemRegionLowerBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786527"></a>

## DetourSetSystemRegionUpperBound

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 581 · prototype

```
PVOID WINAPI DetourSetSystemRegionUpperBound(_In_ PVOID pSystemRegionUpperBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786528"></a>

## DetourFindFunction

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 585 · prototype

```
PVOID WINAPI DetourFindFunction(_In_ LPCSTR pszModule,_In_ LPCSTR pszFunction)
```

Комментарий исходника

```
Code Functions.
```

<a id="sym-1786529"></a>

## DetourCodeFromPointer

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 587 · prototype

```
PVOID WINAPI DetourCodeFromPointer(_In_ PVOID pPointer,_Out_opt_ PVOID * ppGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786530"></a>

## DetourCopyInstruction

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 589 · prototype

```
PVOID WINAPI DetourCopyInstruction(_In_opt_ PVOID pDst,_Inout_opt_ PVOID * ppDstPool,_In_ PVOID pSrc,_Out_opt_ PVOID * ppTarget,_Out_opt_ LONG * plExtra)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786531"></a>

## DetourSetCodeModule

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 594 · prototype

```
BOOL WINAPI DetourSetCodeModule(_In_ HMODULE hModule,_In_ BOOL fLimitReferencesToModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786532"></a>

## DetourAllocateRegionWithinJumpBounds

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 596 · prototype

```
PVOID WINAPI DetourAllocateRegionWithinJumpBounds(_In_ LPCVOID pbTarget,_Out_ PDWORD pcbAllocatedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786533"></a>

## DetourIsFunctionImported

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 598 · prototype

```
BOOL WINAPI DetourIsFunctionImported(_In_ PBYTE pbCode,_In_ PBYTE pbAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786534"></a>

## DetourGetContainingModule

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 603 · prototype

```
HMODULE WINAPI DetourGetContainingModule(_In_ PVOID pvAddr)
```

Комментарий исходника

```
Loaded Binary Functions.
```

<a id="sym-1786535"></a>

## DetourEnumerateModules

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 604 · prototype

```
HMODULE WINAPI DetourEnumerateModules(_In_opt_ HMODULE hModuleLast)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786536"></a>

## DetourGetEntryPoint

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 605 · prototype

```
PVOID WINAPI DetourGetEntryPoint(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786537"></a>

## DetourGetModuleSize

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 606 · prototype

```
ULONG WINAPI DetourGetModuleSize(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786538"></a>

## DetourEnumerateExports

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 607 · prototype

```
BOOL WINAPI DetourEnumerateExports(_In_ HMODULE hModule,_In_opt_ PVOID pContext,_In_ PF_DETOUR_ENUMERATE_EXPORT_CALLBACK pfExport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786539"></a>

## DetourEnumerateImports

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 610 · prototype

```
BOOL WINAPI DetourEnumerateImports(_In_opt_ HMODULE hModule,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_IMPORT_FILE_CALLBACK pfImportFile,_In_opt_ PF_DETOUR_IMPORT_FUNC_CALLBACK pfImportFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786540"></a>

## DetourEnumerateImportsEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 615 · prototype

```
BOOL WINAPI DetourEnumerateImportsEx(_In_opt_ HMODULE hModule,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_IMPORT_FILE_CALLBACK pfImportFile,_In_opt_ PF_DETOUR_IMPORT_FUNC_CALLBACK_EX pfImportFuncEx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786541"></a>

## DetourFindPayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 623 · prototype

```
DetourFindPayload(_In_opt_ HMODULE hModule,_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786542"></a>

## DetourFindPayloadEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 630 · prototype

```
DetourFindPayloadEx(_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786543"></a>

## DetourGetSizeOfPayloads

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 633 · prototype

```
DWORD WINAPI DetourGetSizeOfPayloads(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786544"></a>

## DetourFreePayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 635 · prototype

```
BOOL WINAPI DetourFreePayload(_In_ PVOID pvData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786545"></a>

## DetourBinaryOpen

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 639 · prototype

```
PDETOUR_BINARY WINAPI DetourBinaryOpen(_In_ HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786546"></a>

## DetourBinaryEnumeratePayloads

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 644 · prototype

```
DetourBinaryEnumeratePayloads(_In_ PDETOUR_BINARY pBinary,_Out_opt_ GUID * pGuid,_Out_ DWORD * pcbData,_Inout_ DWORD * pnIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786547"></a>

## DetourBinaryFindPayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 652 · prototype

```
DetourBinaryFindPayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid,_Out_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786548"></a>

## DetourBinarySetPayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 656 · prototype

```
PVOID WINAPI DetourBinarySetPayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid,_In_reads_opt_ (cbData)PVOID pData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786549"></a>

## DetourBinaryDeletePayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 660 · prototype

```
BOOL WINAPI DetourBinaryDeletePayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786550"></a>

## DetourBinaryPurgePayloads

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 661 · prototype

```
BOOL WINAPI DetourBinaryPurgePayloads(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786551"></a>

## DetourBinaryResetImports

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 662 · prototype

```
BOOL WINAPI DetourBinaryResetImports(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786552"></a>

## DetourBinaryEditImports

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 663 · prototype

```
BOOL WINAPI DetourBinaryEditImports(_In_ PDETOUR_BINARY pBinary,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_BINARY_BYWAY_CALLBACK pfByway,_In_opt_ PF_DETOUR_BINARY_FILE_CALLBACK pfFile,_In_opt_ PF_DETOUR_BINARY_SYMBOL_CALLBACK pfSymbol,_In_opt_ PF_DETOUR_BINARY_COMMIT_CALLBACK pfCommit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786553"></a>

## DetourBinaryWrite

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 669 · prototype

```
BOOL WINAPI DetourBinaryWrite(_In_ PDETOUR_BINARY pBinary,_In_ HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786554"></a>

## DetourBinaryClose

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 670 · prototype

```
BOOL WINAPI DetourBinaryClose(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786555"></a>

## DetourFindRemotePayload

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 675 · prototype

```
DetourFindRemotePayload(_In_ HANDLE hProcess,_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786556"></a>

## DetourCreateProcessWithDllA

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 703 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786557"></a>

## DetourCreateProcessWithDllW

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 716 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786558"></a>

## DetourCreateProcessWithDllExA

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 737 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllExA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786559"></a>

## DetourCreateProcessWithDllExW

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 750 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllExW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786560"></a>

## DetourCreateProcessWithDllsA

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 769 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllsA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786561"></a>

## DetourCreateProcessWithDllsW

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 783 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllsW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786562"></a>

## DetourProcessViaHelperA

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 803 · prototype

```
BOOL WINAPI DetourProcessViaHelperA(_In_ DWORD dwTargetPid,_In_ LPCSTR lpDllName,_In_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786563"></a>

## DetourProcessViaHelperW

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 807 · prototype

```
BOOL WINAPI DetourProcessViaHelperW(_In_ DWORD dwTargetPid,_In_ LPCSTR lpDllName,_In_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786564"></a>

## DetourProcessViaHelperDllsA

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 817 · prototype

```
BOOL WINAPI DetourProcessViaHelperDllsA(_In_ DWORD dwTargetPid,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786565"></a>

## DetourProcessViaHelperDllsW

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 822 · prototype

```
BOOL WINAPI DetourProcessViaHelperDllsW(_In_ DWORD dwTargetPid,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786566"></a>

## DetourUpdateProcessWithDll

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 833 · prototype

```
BOOL WINAPI DetourUpdateProcessWithDll(_In_ HANDLE hProcess,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ DWORD nDlls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786567"></a>

## DetourUpdateProcessWithDllEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 837 · prototype

```
BOOL WINAPI DetourUpdateProcessWithDllEx(_In_ HANDLE hProcess,_In_ HMODULE hImage,_In_ BOOL bIs32Bit,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ DWORD nDlls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786568"></a>

## DetourCopyPayloadToProcess

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 843 · prototype

```
BOOL WINAPI DetourCopyPayloadToProcess(_In_ HANDLE hProcess,_In_ REFGUID rguid,_In_reads_bytes_ (cbData)LPCVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786569"></a>

## DetourCopyPayloadToProcessEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 848 · prototype

```
DetourCopyPayloadToProcessEx(_In_ HANDLE hProcess,_In_ REFGUID rguid,_In_reads_bytes_ (cbData)LPCVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786570"></a>

## DetourRestoreAfterWith

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 853 · prototype

```
BOOL WINAPI DetourRestoreAfterWith(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786571"></a>

## DetourRestoreAfterWithEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 854 · prototype

```
BOOL WINAPI DetourRestoreAfterWithEx(_In_reads_bytes_ (cbData)PVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786572"></a>

## DetourIsHelperProcess

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 856 · prototype

```
BOOL WINAPI DetourIsHelperProcess(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786573"></a>

## DetourFinishHelperProcess

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 857 · prototype

```
VOID CALLBACK DetourFinishHelperProcess(_In_ HWND,_In_ HINSTANCE,_In_ LPSTR,_In_ INT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786574"></a>

## DetourAttach

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 882 · function

```
LONG DetourAttach(_Inout_ T * ppPointer,_In_ T pDetour)
```

AST · строки 882–888

```
885 Возвращает DetourAttach( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour))
```

<a id="sym-1786575"></a>

## DetourAttachEx

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 893 · function

```
LONG DetourAttachEx(_Inout_ T * ppPointer,_In_ T pDetour,_Out_opt_ PDETOUR_TRAMPOLINE * ppRealTrampoline,_Out_opt_ T * ppRealTarget,_Out_opt_ T * ppRealDetour)
```

AST · строки 893–905

```
899 Возвращает DetourAttachEx( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour), ppRealTrampoline, reinterpret_cast<void**>(ppRealTarget), reinterpret_cast<void**>(ppRealDetour))
```

<a id="sym-1786576"></a>

## DetourDetach

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 910 · function

```
LONG DetourDetach(_Inout_ T * ppPointer,_In_ T pDetour)
```

AST · строки 910–916

```
913 Возвращает DetourDetach( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour))
```

<a id="sym-1786577"></a>

## InterlockedCompareExchange

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 940 · function

```
LONG InterlockedCompareExchange(_Inout_ LONG * ptr,_In_ LONG nval,_In_ LONG oval)
```

AST · строки 940–943

```
942 Возвращает (LONG)::InterlockedCompareExchange((PVOID*)ptr, (PVOID)nval, (PVOID)oval)
```

<a id="sym-1786578"></a>

## DetourLoadImageHlp

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 985 · prototype

```
PDETOUR_SYM_INFO DetourLoadImageHlp(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786579"></a>

## Detour_AssertExprWithFunctionName

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 996 · prototype

```
int Detour_AssertExprWithFunctionName(int reportType,const char * filename,int linenumber,const char * FunctionName,const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786580"></a>

## DETOUR_IA64_BUNDLE::RelocateBundle

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1068 · prototype

```
UINT DETOUR_IA64_BUNDLE::RelocateBundle(_Inout_ DETOUR_IA64_BUNDLE * pDst,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786581"></a>

## DETOUR_IA64_BUNDLE::RelocateInstruction

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1070 · prototype

```
bool DETOUR_IA64_BUNDLE::RelocateInstruction(_Inout_ DETOUR_IA64_BUNDLE * pDst,_In_ BYTE slot,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786582"></a>

## DETOUR_IA64_BUNDLE::GetTemplate

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1086 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetTemplate() const
```

Комментарий исходника

```
00
f.e. d.c. b.a. 9.8. 7.6. 5.4. 3.2. 1.0.
0000 0000 0000 0000 0000 0000 0000 001f : Template [4..0]
0000 0000 0000 0000 0000 03ff ffff ffe0 : Zero [ 41..  5]
0000 0000 0000 0000 0000 3c00 0000 0000 : Zero [ 45.. 42]
0000 0000 0007 ffff ffff c000 0000 0000 : One  [ 82.. 46]
0000 0000 0078 0000 0000 0000 0000 0000 : One  [ 86.. 83]
0fff ffff ff80 0000 0000 0000 0000 0000 : Two  [123.. 87]
f000 0000 0000 0000 0000 0000 0000 0000 : Two  [127..124]
```

<a id="sym-1786583"></a>

## DETOUR_IA64_BUNDLE::GetInst0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1088 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst0() const
```

Комментарий исходника

```
Get 4 bit opcodes.
```

<a id="sym-1786584"></a>

## DETOUR_IA64_BUNDLE::GetInst1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1089 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786585"></a>

## DETOUR_IA64_BUNDLE::GetInst2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1090 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786586"></a>

## DETOUR_IA64_BUNDLE::GetUnit

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1091 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit(BYTE slot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786587"></a>

## DETOUR_IA64_BUNDLE::GetUnit0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1092 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit0() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786588"></a>

## DETOUR_IA64_BUNDLE::GetUnit1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1093 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786589"></a>

## DETOUR_IA64_BUNDLE::GetUnit2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1094 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786590"></a>

## DETOUR_IA64_BUNDLE::GetData0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1096 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData0() const
```

Комментарий исходника

```
Get 37 bit data.
```

<a id="sym-1786591"></a>

## DETOUR_IA64_BUNDLE::GetData1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1097 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786592"></a>

## DETOUR_IA64_BUNDLE::GetData2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1098 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786593"></a>

## DETOUR_IA64_BUNDLE::GetInstruction

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1101 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction(BYTE slot) const
```

Комментарий исходника

```
Get/set the full 41 bit instructions.
```

<a id="sym-1786594"></a>

## DETOUR_IA64_BUNDLE::GetInstruction0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1102 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction0() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786595"></a>

## DETOUR_IA64_BUNDLE::GetInstruction1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1103 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786596"></a>

## DETOUR_IA64_BUNDLE::GetInstruction2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1104 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786597"></a>

## DETOUR_IA64_BUNDLE::SetInstruction

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1105 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction(BYTE slot,UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786598"></a>

## DETOUR_IA64_BUNDLE::SetInstruction0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1106 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction0(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786599"></a>

## DETOUR_IA64_BUNDLE::SetInstruction1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1107 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction1(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786600"></a>

## DETOUR_IA64_BUNDLE::SetInstruction2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1108 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction2(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786601"></a>

## DETOUR_IA64_BUNDLE::GetBits

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1111 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBits(UINT64 Value,UINT64 Offset,UINT64 Count)
```

[Одноимённые определения макроса](macros.md#macro-611)

Комментарий исходника

```
Get/set bitfields.
```

<a id="sym-1786602"></a>

## DETOUR_IA64_BUNDLE::SetBits

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1112 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetBits(UINT64 Value,UINT64 Offset,UINT64 Count,UINT64 Field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786603"></a>

## DETOUR_IA64_BUNDLE::GetOpcode

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1115 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetOpcode(UINT64 instruction)
```

Комментарий исходника

```
Get specific read-only fields.
```

<a id="sym-1786604"></a>

## DETOUR_IA64_BUNDLE::GetX

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1116 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786605"></a>

## DETOUR_IA64_BUNDLE::GetX3

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1117 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX3(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786606"></a>

## DETOUR_IA64_BUNDLE::GetX6

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1118 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX6(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786607"></a>

## DETOUR_IA64_BUNDLE::GetImm7a

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1121 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm7a(UINT64 instruction)
```

Комментарий исходника

```
Get/set specific fields.
```

<a id="sym-1786608"></a>

## DETOUR_IA64_BUNDLE::SetImm7a

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1122 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm7a(UINT64 instruction,UINT64 imm7a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786609"></a>

## DETOUR_IA64_BUNDLE::GetImm13c

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1123 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm13c(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786610"></a>

## DETOUR_IA64_BUNDLE::SetImm13c

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1124 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm13c(UINT64 instruction,UINT64 imm13c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786611"></a>

## DETOUR_IA64_BUNDLE::GetSignBit

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1125 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetSignBit(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786612"></a>

## DETOUR_IA64_BUNDLE::SetSignBit

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1126 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetSignBit(UINT64 instruction,UINT64 signBit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786613"></a>

## DETOUR_IA64_BUNDLE::GetImm20a

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1127 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm20a(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786614"></a>

## DETOUR_IA64_BUNDLE::SetImm20a

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1128 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm20a(UINT64 instruction,UINT64 imm20a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786615"></a>

## DETOUR_IA64_BUNDLE::GetImm20b

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1129 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm20b(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786616"></a>

## DETOUR_IA64_BUNDLE::SetImm20b

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1130 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm20b(UINT64 instruction,UINT64 imm20b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786617"></a>

## DETOUR_IA64_BUNDLE::SignExtend

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1132 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SignExtend(UINT64 Value,UINT64 Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786618"></a>

## DETOUR_IA64_BUNDLE::IsMovlGp

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1134 · prototype

```
BOOL DETOUR_IA64_BUNDLE::IsMovlGp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786619"></a>

## DETOUR_IA64_BUNDLE::SetInst

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1136 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst(BYTE Slot,BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786620"></a>

## DETOUR_IA64_BUNDLE::SetInst0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1137 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst0(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786621"></a>

## DETOUR_IA64_BUNDLE::SetInst1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1138 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst1(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786622"></a>

## DETOUR_IA64_BUNDLE::SetInst2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1139 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst2(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786623"></a>

## DETOUR_IA64_BUNDLE::SetData

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1140 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData(BYTE Slot,UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786624"></a>

## DETOUR_IA64_BUNDLE::SetData0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1141 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData0(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786625"></a>

## DETOUR_IA64_BUNDLE::SetData1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1142 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData1(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786626"></a>

## DETOUR_IA64_BUNDLE::SetData2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1143 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData2(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786627"></a>

## DETOUR_IA64_BUNDLE::SetNop

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1144 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop(BYTE Slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786628"></a>

## DETOUR_IA64_BUNDLE::SetNop0

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1145 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop0()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786629"></a>

## DETOUR_IA64_BUNDLE::SetNop1

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1146 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop1()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786630"></a>

## DETOUR_IA64_BUNDLE::SetNop2

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1147 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop2()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786631"></a>

## DETOUR_IA64_BUNDLE::IsBrl

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1150 · prototype

```
BOOL DETOUR_IA64_BUNDLE::IsBrl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786632"></a>

## DETOUR_IA64_BUNDLE::SetBrl

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1151 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786633"></a>

## DETOUR_IA64_BUNDLE::SetBrl

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1152 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrl(UINT64 target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786634"></a>

## DETOUR_IA64_BUNDLE::GetBrlTarget

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1153 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBrlTarget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786635"></a>

## DETOUR_IA64_BUNDLE::SetBrlTarget

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1154 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrlTarget(UINT64 target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786636"></a>

## DETOUR_IA64_BUNDLE::SetBrlImm

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1155 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrlImm(UINT64 imm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786637"></a>

## DETOUR_IA64_BUNDLE::GetBrlImm

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1156 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBrlImm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786638"></a>

## DETOUR_IA64_BUNDLE::GetMovlGp

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1158 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetMovlGp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786639"></a>

## DETOUR_IA64_BUNDLE::SetMovlGp

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1159 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetMovlGp(UINT64 gp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786640"></a>

## DETOUR_IA64_BUNDLE::SetStop

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1161 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786641"></a>

## DETOUR_IA64_BUNDLE::Copy

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1163 · prototype

```
UINT DETOUR_IA64_BUNDLE::Copy(_Out_ DETOUR_IA64_BUNDLE * pDst,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786642"></a>

## DETOUR_OFFLINE_LIBRARY

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1191 · prototype

```
X86 DETOUR_OFFLINE_LIBRARY(X64)
```

[Одноимённые определения макроса](macros.md#macro-465)

<a id="sym-1786643"></a>

## DetourVirtualProtectSameExecute

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1211 · prototype

```
DetourVirtualProtectSameExecute(_In_ PVOID pAddress,_In_ SIZE_T nSize,_In_ DWORD dwNewProtect,_Out_ PDWORD pdwOldProtect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786644"></a>

## DetourAreSameGuid

Source/ThirdParty/Detours/Windows/arm64-windows-static-md/detours_arm64-windows-static-md/include/detours/detours.h, строка 1217 · prototype

```
BOOL WINAPI DetourAreSameGuid(_In_ REFGUID left,_In_ REFGUID right)
```

Комментарий исходника

```
Detours must depend only on kernel32.lib, so we cannot use IsEqualGUID
```

<a id="sym-1786645"></a>

## DetourTransactionBegin

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 559 · prototype

```
LONG WINAPI DetourTransactionBegin(VOID)
```

Комментарий исходника

```
Transaction APIs.
```

<a id="sym-1786646"></a>

## DetourTransactionAbort

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 560 · prototype

```
LONG WINAPI DetourTransactionAbort(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786647"></a>

## DetourTransactionCommit

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 561 · prototype

```
LONG WINAPI DetourTransactionCommit(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786648"></a>

## DetourTransactionCommitEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 562 · prototype

```
LONG WINAPI DetourTransactionCommitEx(_Out_opt_ PVOID ** pppFailedPointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786649"></a>

## DetourUpdateThread

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 564 · prototype

```
LONG WINAPI DetourUpdateThread(_In_ HANDLE hThread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786650"></a>

## DetourAttach

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 566 · prototype

```
LONG WINAPI DetourAttach(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786651"></a>

## DetourAttachEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 569 · prototype

```
LONG WINAPI DetourAttachEx(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour,_Out_opt_ PDETOUR_TRAMPOLINE * ppRealTrampoline,_Out_opt_ PVOID * ppRealTarget,_Out_opt_ PVOID * ppRealDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786652"></a>

## DetourDetach

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 575 · prototype

```
LONG WINAPI DetourDetach(_Inout_ PVOID * ppPointer,_In_ PVOID pDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786653"></a>

## DetourSetIgnoreTooSmall

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 578 · prototype

```
BOOL WINAPI DetourSetIgnoreTooSmall(_In_ BOOL fIgnore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786654"></a>

## DetourSetRetainRegions

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 579 · prototype

```
BOOL WINAPI DetourSetRetainRegions(_In_ BOOL fRetain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786655"></a>

## DetourSetSystemRegionLowerBound

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 580 · prototype

```
PVOID WINAPI DetourSetSystemRegionLowerBound(_In_ PVOID pSystemRegionLowerBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786656"></a>

## DetourSetSystemRegionUpperBound

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 581 · prototype

```
PVOID WINAPI DetourSetSystemRegionUpperBound(_In_ PVOID pSystemRegionUpperBound)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786657"></a>

## DetourFindFunction

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 585 · prototype

```
PVOID WINAPI DetourFindFunction(_In_ LPCSTR pszModule,_In_ LPCSTR pszFunction)
```

Комментарий исходника

```
Code Functions.
```

<a id="sym-1786658"></a>

## DetourCodeFromPointer

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 587 · prototype

```
PVOID WINAPI DetourCodeFromPointer(_In_ PVOID pPointer,_Out_opt_ PVOID * ppGlobals)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786659"></a>

## DetourCopyInstruction

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 589 · prototype

```
PVOID WINAPI DetourCopyInstruction(_In_opt_ PVOID pDst,_Inout_opt_ PVOID * ppDstPool,_In_ PVOID pSrc,_Out_opt_ PVOID * ppTarget,_Out_opt_ LONG * plExtra)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786660"></a>

## DetourSetCodeModule

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 594 · prototype

```
BOOL WINAPI DetourSetCodeModule(_In_ HMODULE hModule,_In_ BOOL fLimitReferencesToModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786661"></a>

## DetourAllocateRegionWithinJumpBounds

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 596 · prototype

```
PVOID WINAPI DetourAllocateRegionWithinJumpBounds(_In_ LPCVOID pbTarget,_Out_ PDWORD pcbAllocatedSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786662"></a>

## DetourIsFunctionImported

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 598 · prototype

```
BOOL WINAPI DetourIsFunctionImported(_In_ PBYTE pbCode,_In_ PBYTE pbAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786663"></a>

## DetourGetContainingModule

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 603 · prototype

```
HMODULE WINAPI DetourGetContainingModule(_In_ PVOID pvAddr)
```

Комментарий исходника

```
Loaded Binary Functions.
```

<a id="sym-1786664"></a>

## DetourEnumerateModules

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 604 · prototype

```
HMODULE WINAPI DetourEnumerateModules(_In_opt_ HMODULE hModuleLast)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786665"></a>

## DetourGetEntryPoint

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 605 · prototype

```
PVOID WINAPI DetourGetEntryPoint(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786666"></a>

## DetourGetModuleSize

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 606 · prototype

```
ULONG WINAPI DetourGetModuleSize(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786667"></a>

## DetourEnumerateExports

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 607 · prototype

```
BOOL WINAPI DetourEnumerateExports(_In_ HMODULE hModule,_In_opt_ PVOID pContext,_In_ PF_DETOUR_ENUMERATE_EXPORT_CALLBACK pfExport)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786668"></a>

## DetourEnumerateImports

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 610 · prototype

```
BOOL WINAPI DetourEnumerateImports(_In_opt_ HMODULE hModule,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_IMPORT_FILE_CALLBACK pfImportFile,_In_opt_ PF_DETOUR_IMPORT_FUNC_CALLBACK pfImportFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786669"></a>

## DetourEnumerateImportsEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 615 · prototype

```
BOOL WINAPI DetourEnumerateImportsEx(_In_opt_ HMODULE hModule,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_IMPORT_FILE_CALLBACK pfImportFile,_In_opt_ PF_DETOUR_IMPORT_FUNC_CALLBACK_EX pfImportFuncEx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786670"></a>

## DetourFindPayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 623 · prototype

```
DetourFindPayload(_In_opt_ HMODULE hModule,_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786671"></a>

## DetourFindPayloadEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 630 · prototype

```
DetourFindPayloadEx(_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786672"></a>

## DetourGetSizeOfPayloads

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 633 · prototype

```
DWORD WINAPI DetourGetSizeOfPayloads(_In_opt_ HMODULE hModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786673"></a>

## DetourFreePayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 635 · prototype

```
BOOL WINAPI DetourFreePayload(_In_ PVOID pvData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786674"></a>

## DetourBinaryOpen

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 639 · prototype

```
PDETOUR_BINARY WINAPI DetourBinaryOpen(_In_ HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786675"></a>

## DetourBinaryEnumeratePayloads

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 644 · prototype

```
DetourBinaryEnumeratePayloads(_In_ PDETOUR_BINARY pBinary,_Out_opt_ GUID * pGuid,_Out_ DWORD * pcbData,_Inout_ DWORD * pnIterator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786676"></a>

## DetourBinaryFindPayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 652 · prototype

```
DetourBinaryFindPayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid,_Out_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786677"></a>

## DetourBinarySetPayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 656 · prototype

```
PVOID WINAPI DetourBinarySetPayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid,_In_reads_opt_ (cbData)PVOID pData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786678"></a>

## DetourBinaryDeletePayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 660 · prototype

```
BOOL WINAPI DetourBinaryDeletePayload(_In_ PDETOUR_BINARY pBinary,_In_ REFGUID rguid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786679"></a>

## DetourBinaryPurgePayloads

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 661 · prototype

```
BOOL WINAPI DetourBinaryPurgePayloads(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786680"></a>

## DetourBinaryResetImports

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 662 · prototype

```
BOOL WINAPI DetourBinaryResetImports(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786681"></a>

## DetourBinaryEditImports

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 663 · prototype

```
BOOL WINAPI DetourBinaryEditImports(_In_ PDETOUR_BINARY pBinary,_In_opt_ PVOID pContext,_In_opt_ PF_DETOUR_BINARY_BYWAY_CALLBACK pfByway,_In_opt_ PF_DETOUR_BINARY_FILE_CALLBACK pfFile,_In_opt_ PF_DETOUR_BINARY_SYMBOL_CALLBACK pfSymbol,_In_opt_ PF_DETOUR_BINARY_COMMIT_CALLBACK pfCommit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786682"></a>

## DetourBinaryWrite

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 669 · prototype

```
BOOL WINAPI DetourBinaryWrite(_In_ PDETOUR_BINARY pBinary,_In_ HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786683"></a>

## DetourBinaryClose

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 670 · prototype

```
BOOL WINAPI DetourBinaryClose(_In_ PDETOUR_BINARY pBinary)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786684"></a>

## DetourFindRemotePayload

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 675 · prototype

```
DetourFindRemotePayload(_In_ HANDLE hProcess,_In_ REFGUID rguid,_Out_opt_ DWORD * pcbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786685"></a>

## DetourCreateProcessWithDllA

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 703 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786686"></a>

## DetourCreateProcessWithDllW

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 716 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786687"></a>

## DetourCreateProcessWithDllExA

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 737 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllExA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786688"></a>

## DetourCreateProcessWithDllExW

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 750 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllExW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ LPCSTR lpDllName,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786689"></a>

## DetourCreateProcessWithDllsA

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 769 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllsA(_In_opt_ LPCSTR lpApplicationName,_Inout_opt_ LPSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCSTR lpCurrentDirectory,_In_ LPSTARTUPINFOA lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786690"></a>

## DetourCreateProcessWithDllsW

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 783 · prototype

```
BOOL WINAPI DetourCreateProcessWithDllsW(_In_opt_ LPCWSTR lpApplicationName,_Inout_opt_ LPWSTR lpCommandLine,_In_opt_ LPSECURITY_ATTRIBUTES lpProcessAttributes,_In_opt_ LPSECURITY_ATTRIBUTES lpThreadAttributes,_In_ BOOL bInheritHandles,_In_ DWORD dwCreationFlags,_In_opt_ LPVOID lpEnvironment,_In_opt_ LPCWSTR lpCurrentDirectory,_In_ LPSTARTUPINFOW lpStartupInfo,_Out_ LPPROCESS_INFORMATION lpProcessInformation,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_opt_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786691"></a>

## DetourProcessViaHelperA

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 803 · prototype

```
BOOL WINAPI DetourProcessViaHelperA(_In_ DWORD dwTargetPid,_In_ LPCSTR lpDllName,_In_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786692"></a>

## DetourProcessViaHelperW

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 807 · prototype

```
BOOL WINAPI DetourProcessViaHelperW(_In_ DWORD dwTargetPid,_In_ LPCSTR lpDllName,_In_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786693"></a>

## DetourProcessViaHelperDllsA

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 817 · prototype

```
BOOL WINAPI DetourProcessViaHelperDllsA(_In_ DWORD dwTargetPid,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ PDETOUR_CREATE_PROCESS_ROUTINEA pfCreateProcessA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786694"></a>

## DetourProcessViaHelperDllsW

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 822 · prototype

```
BOOL WINAPI DetourProcessViaHelperDllsW(_In_ DWORD dwTargetPid,_In_ DWORD nDlls,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ PDETOUR_CREATE_PROCESS_ROUTINEW pfCreateProcessW)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786695"></a>

## DetourUpdateProcessWithDll

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 833 · prototype

```
BOOL WINAPI DetourUpdateProcessWithDll(_In_ HANDLE hProcess,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ DWORD nDlls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786696"></a>

## DetourUpdateProcessWithDllEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 837 · prototype

```
BOOL WINAPI DetourUpdateProcessWithDllEx(_In_ HANDLE hProcess,_In_ HMODULE hImage,_In_ BOOL bIs32Bit,_In_reads_ (nDlls)LPCSTR * rlpDlls,_In_ DWORD nDlls)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786697"></a>

## DetourCopyPayloadToProcess

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 843 · prototype

```
BOOL WINAPI DetourCopyPayloadToProcess(_In_ HANDLE hProcess,_In_ REFGUID rguid,_In_reads_bytes_ (cbData)LPCVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786698"></a>

## DetourCopyPayloadToProcessEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 848 · prototype

```
DetourCopyPayloadToProcessEx(_In_ HANDLE hProcess,_In_ REFGUID rguid,_In_reads_bytes_ (cbData)LPCVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786699"></a>

## DetourRestoreAfterWith

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 853 · prototype

```
BOOL WINAPI DetourRestoreAfterWith(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786700"></a>

## DetourRestoreAfterWithEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 854 · prototype

```
BOOL WINAPI DetourRestoreAfterWithEx(_In_reads_bytes_ (cbData)PVOID pvData,_In_ DWORD cbData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786701"></a>

## DetourIsHelperProcess

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 856 · prototype

```
BOOL WINAPI DetourIsHelperProcess(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786702"></a>

## DetourFinishHelperProcess

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 857 · prototype

```
VOID CALLBACK DetourFinishHelperProcess(_In_ HWND,_In_ HINSTANCE,_In_ LPSTR,_In_ INT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786703"></a>

## DetourAttach

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 882 · function

```
LONG DetourAttach(_Inout_ T * ppPointer,_In_ T pDetour)
```

AST · строки 882–888

```
885 Возвращает DetourAttach( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour))
```

<a id="sym-1786704"></a>

## DetourAttachEx

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 893 · function

```
LONG DetourAttachEx(_Inout_ T * ppPointer,_In_ T pDetour,_Out_opt_ PDETOUR_TRAMPOLINE * ppRealTrampoline,_Out_opt_ T * ppRealTarget,_Out_opt_ T * ppRealDetour)
```

AST · строки 893–905

```
899 Возвращает DetourAttachEx( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour), ppRealTrampoline, reinterpret_cast<void**>(ppRealTarget), reinterpret_cast<void**>(ppRealDetour))
```

<a id="sym-1786705"></a>

## DetourDetach

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 910 · function

```
LONG DetourDetach(_Inout_ T * ppPointer,_In_ T pDetour)
```

AST · строки 910–916

```
913 Возвращает DetourDetach( reinterpret_cast<void**>(ppPointer), reinterpret_cast<void*>(pDetour))
```

<a id="sym-1786706"></a>

## InterlockedCompareExchange

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 940 · function

```
LONG InterlockedCompareExchange(_Inout_ LONG * ptr,_In_ LONG nval,_In_ LONG oval)
```

AST · строки 940–943

```
942 Возвращает (LONG)::InterlockedCompareExchange((PVOID*)ptr, (PVOID)nval, (PVOID)oval)
```

<a id="sym-1786707"></a>

## DetourLoadImageHlp

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 985 · prototype

```
PDETOUR_SYM_INFO DetourLoadImageHlp(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786708"></a>

## Detour_AssertExprWithFunctionName

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 996 · prototype

```
int Detour_AssertExprWithFunctionName(int reportType,const char * filename,int linenumber,const char * FunctionName,const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786709"></a>

## DETOUR_IA64_BUNDLE::RelocateBundle

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1068 · prototype

```
UINT DETOUR_IA64_BUNDLE::RelocateBundle(_Inout_ DETOUR_IA64_BUNDLE * pDst,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786710"></a>

## DETOUR_IA64_BUNDLE::RelocateInstruction

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1070 · prototype

```
bool DETOUR_IA64_BUNDLE::RelocateInstruction(_Inout_ DETOUR_IA64_BUNDLE * pDst,_In_ BYTE slot,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786711"></a>

## DETOUR_IA64_BUNDLE::GetTemplate

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1086 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetTemplate() const
```

Комментарий исходника

```
00
f.e. d.c. b.a. 9.8. 7.6. 5.4. 3.2. 1.0.
0000 0000 0000 0000 0000 0000 0000 001f : Template [4..0]
0000 0000 0000 0000 0000 03ff ffff ffe0 : Zero [ 41..  5]
0000 0000 0000 0000 0000 3c00 0000 0000 : Zero [ 45.. 42]
0000 0000 0007 ffff ffff c000 0000 0000 : One  [ 82.. 46]
0000 0000 0078 0000 0000 0000 0000 0000 : One  [ 86.. 83]
0fff ffff ff80 0000 0000 0000 0000 0000 : Two  [123.. 87]
f000 0000 0000 0000 0000 0000 0000 0000 : Two  [127..124]
```

<a id="sym-1786712"></a>

## DETOUR_IA64_BUNDLE::GetInst0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1088 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst0() const
```

Комментарий исходника

```
Get 4 bit opcodes.
```

<a id="sym-1786713"></a>

## DETOUR_IA64_BUNDLE::GetInst1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1089 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786714"></a>

## DETOUR_IA64_BUNDLE::GetInst2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1090 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetInst2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786715"></a>

## DETOUR_IA64_BUNDLE::GetUnit

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1091 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit(BYTE slot) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786716"></a>

## DETOUR_IA64_BUNDLE::GetUnit0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1092 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit0() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786717"></a>

## DETOUR_IA64_BUNDLE::GetUnit1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1093 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786718"></a>

## DETOUR_IA64_BUNDLE::GetUnit2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1094 · prototype

```
BYTE DETOUR_IA64_BUNDLE::GetUnit2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786719"></a>

## DETOUR_IA64_BUNDLE::GetData0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1096 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData0() const
```

Комментарий исходника

```
Get 37 bit data.
```

<a id="sym-1786720"></a>

## DETOUR_IA64_BUNDLE::GetData1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1097 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786721"></a>

## DETOUR_IA64_BUNDLE::GetData2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1098 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetData2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786722"></a>

## DETOUR_IA64_BUNDLE::GetInstruction

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1101 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction(BYTE slot) const
```

Комментарий исходника

```
Get/set the full 41 bit instructions.
```

<a id="sym-1786723"></a>

## DETOUR_IA64_BUNDLE::GetInstruction0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1102 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction0() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786724"></a>

## DETOUR_IA64_BUNDLE::GetInstruction1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1103 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction1() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786725"></a>

## DETOUR_IA64_BUNDLE::GetInstruction2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1104 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetInstruction2() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786726"></a>

## DETOUR_IA64_BUNDLE::SetInstruction

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1105 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction(BYTE slot,UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786727"></a>

## DETOUR_IA64_BUNDLE::SetInstruction0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1106 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction0(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786728"></a>

## DETOUR_IA64_BUNDLE::SetInstruction1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1107 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction1(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786729"></a>

## DETOUR_IA64_BUNDLE::SetInstruction2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1108 · prototype

```
void DETOUR_IA64_BUNDLE::SetInstruction2(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786730"></a>

## DETOUR_IA64_BUNDLE::GetBits

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1111 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBits(UINT64 Value,UINT64 Offset,UINT64 Count)
```

[Одноимённые определения макроса](macros.md#macro-611)

Комментарий исходника

```
Get/set bitfields.
```

<a id="sym-1786731"></a>

## DETOUR_IA64_BUNDLE::SetBits

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1112 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetBits(UINT64 Value,UINT64 Offset,UINT64 Count,UINT64 Field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786732"></a>

## DETOUR_IA64_BUNDLE::GetOpcode

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1115 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetOpcode(UINT64 instruction)
```

Комментарий исходника

```
Get specific read-only fields.
```

<a id="sym-1786733"></a>

## DETOUR_IA64_BUNDLE::GetX

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1116 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786734"></a>

## DETOUR_IA64_BUNDLE::GetX3

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1117 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX3(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786735"></a>

## DETOUR_IA64_BUNDLE::GetX6

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1118 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetX6(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786736"></a>

## DETOUR_IA64_BUNDLE::GetImm7a

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1121 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm7a(UINT64 instruction)
```

Комментарий исходника

```
Get/set specific fields.
```

<a id="sym-1786737"></a>

## DETOUR_IA64_BUNDLE::SetImm7a

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1122 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm7a(UINT64 instruction,UINT64 imm7a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786738"></a>

## DETOUR_IA64_BUNDLE::GetImm13c

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1123 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm13c(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786739"></a>

## DETOUR_IA64_BUNDLE::SetImm13c

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1124 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm13c(UINT64 instruction,UINT64 imm13c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786740"></a>

## DETOUR_IA64_BUNDLE::GetSignBit

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1125 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetSignBit(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786741"></a>

## DETOUR_IA64_BUNDLE::SetSignBit

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1126 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetSignBit(UINT64 instruction,UINT64 signBit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786742"></a>

## DETOUR_IA64_BUNDLE::GetImm20a

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1127 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm20a(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786743"></a>

## DETOUR_IA64_BUNDLE::SetImm20a

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1128 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm20a(UINT64 instruction,UINT64 imm20a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786744"></a>

## DETOUR_IA64_BUNDLE::GetImm20b

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1129 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetImm20b(UINT64 instruction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786745"></a>

## DETOUR_IA64_BUNDLE::SetImm20b

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1130 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SetImm20b(UINT64 instruction,UINT64 imm20b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786746"></a>

## DETOUR_IA64_BUNDLE::SignExtend

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1132 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::SignExtend(UINT64 Value,UINT64 Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786747"></a>

## DETOUR_IA64_BUNDLE::IsMovlGp

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1134 · prototype

```
BOOL DETOUR_IA64_BUNDLE::IsMovlGp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786748"></a>

## DETOUR_IA64_BUNDLE::SetInst

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1136 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst(BYTE Slot,BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786749"></a>

## DETOUR_IA64_BUNDLE::SetInst0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1137 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst0(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786750"></a>

## DETOUR_IA64_BUNDLE::SetInst1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1138 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst1(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786751"></a>

## DETOUR_IA64_BUNDLE::SetInst2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1139 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetInst2(BYTE nInst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786752"></a>

## DETOUR_IA64_BUNDLE::SetData

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1140 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData(BYTE Slot,UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786753"></a>

## DETOUR_IA64_BUNDLE::SetData0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1141 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData0(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786754"></a>

## DETOUR_IA64_BUNDLE::SetData1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1142 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData1(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786755"></a>

## DETOUR_IA64_BUNDLE::SetData2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1143 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetData2(UINT64 nData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786756"></a>

## DETOUR_IA64_BUNDLE::SetNop

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1144 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop(BYTE Slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786757"></a>

## DETOUR_IA64_BUNDLE::SetNop0

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1145 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop0()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786758"></a>

## DETOUR_IA64_BUNDLE::SetNop1

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1146 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop1()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786759"></a>

## DETOUR_IA64_BUNDLE::SetNop2

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1147 · prototype

```
BOOL DETOUR_IA64_BUNDLE::SetNop2()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786760"></a>

## DETOUR_IA64_BUNDLE::IsBrl

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1150 · prototype

```
BOOL DETOUR_IA64_BUNDLE::IsBrl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786761"></a>

## DETOUR_IA64_BUNDLE::SetBrl

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1151 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786762"></a>

## DETOUR_IA64_BUNDLE::SetBrl

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1152 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrl(UINT64 target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786763"></a>

## DETOUR_IA64_BUNDLE::GetBrlTarget

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1153 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBrlTarget() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786764"></a>

## DETOUR_IA64_BUNDLE::SetBrlTarget

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1154 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrlTarget(UINT64 target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786765"></a>

## DETOUR_IA64_BUNDLE::SetBrlImm

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1155 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetBrlImm(UINT64 imm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786766"></a>

## DETOUR_IA64_BUNDLE::GetBrlImm

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1156 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetBrlImm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786767"></a>

## DETOUR_IA64_BUNDLE::GetMovlGp

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1158 · prototype

```
UINT64 DETOUR_IA64_BUNDLE::GetMovlGp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786768"></a>

## DETOUR_IA64_BUNDLE::SetMovlGp

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1159 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetMovlGp(UINT64 gp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786769"></a>

## DETOUR_IA64_BUNDLE::SetStop

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1161 · prototype

```
VOID DETOUR_IA64_BUNDLE::SetStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786770"></a>

## DETOUR_IA64_BUNDLE::Copy

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1163 · prototype

```
UINT DETOUR_IA64_BUNDLE::Copy(_Out_ DETOUR_IA64_BUNDLE * pDst,_Inout_opt_ DETOUR_IA64_BUNDLE * pBundleExtra=NULL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786771"></a>

## DETOUR_OFFLINE_LIBRARY

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1191 · prototype

```
X86 DETOUR_OFFLINE_LIBRARY(X64)
```

[Одноимённые определения макроса](macros.md#macro-465)

<a id="sym-1786772"></a>

## DetourVirtualProtectSameExecute

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1211 · prototype

```
DetourVirtualProtectSameExecute(_In_ PVOID pAddress,_In_ SIZE_T nSize,_In_ DWORD dwNewProtect,_Out_ PDWORD pdwOldProtect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786773"></a>

## DetourAreSameGuid

Source/ThirdParty/Detours/Windows/x64-windows-static-md/detours_x64-windows-static-md/include/detours/detours.h, строка 1217 · prototype

```
BOOL WINAPI DetourAreSameGuid(_In_ REFGUID left,_In_ REFGUID right)
```

Комментарий исходника

```
Detours must depend only on kernel32.lib, so we cannot use IsEqualGUID
```

<a id="sym-1786774"></a>

## DML_BUFFER_TENSOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 116 · prototype

```
DML_BUFFER_TENSOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786775"></a>

## DML_BUFFER_TENSOR_DESC::_Field_size_opt_

Source/ThirdParty/DirectML/include/DirectML.h, строка 117 · prototype

```
DML_BUFFER_TENSOR_DESC::_Field_size_opt_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2064)

<a id="sym-1786776"></a>

## DML_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 903 · prototype

```
DML_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786777"></a>

## DML_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 904 · prototype

```
DML_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786778"></a>

## DML_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 905 · prototype

```
DML_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786779"></a>

## DML_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 906 · prototype

```
DML_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786780"></a>

## DML_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 907 · prototype

```
DML_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786781"></a>

## DML_REDUCE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 931 · prototype

```
DML_REDUCE_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786782"></a>

## DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 939 · prototype

```
DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786783"></a>

## DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 940 · prototype

```
DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786784"></a>

## DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 941 · prototype

```
DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786785"></a>

## DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 942 · prototype

```
DML_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786786"></a>

## DML_LP_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 951 · prototype

```
DML_LP_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786787"></a>

## DML_LP_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 952 · prototype

```
DML_LP_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786788"></a>

## DML_LP_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 953 · prototype

```
DML_LP_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786789"></a>

## DML_LP_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 954 · prototype

```
DML_LP_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786790"></a>

## DML_MAX_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 963 · prototype

```
DML_MAX_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786791"></a>

## DML_MAX_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 964 · prototype

```
DML_MAX_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786792"></a>

## DML_MAX_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 965 · prototype

```
DML_MAX_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786793"></a>

## DML_MAX_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 966 · prototype

```
DML_MAX_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786794"></a>

## DML_SLICE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 983 · prototype

```
DML_SLICE_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786795"></a>

## DML_SLICE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 984 · prototype

```
DML_SLICE_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786796"></a>

## DML_SLICE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 985 · prototype

```
DML_SLICE_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786797"></a>

## DML_SPLIT_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 998 · prototype

```
DML_SPLIT_OPERATOR_DESC::_Field_size_(OutputCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786798"></a>

## DML_JOIN_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1005 · prototype

```
DML_JOIN_OPERATOR_DESC::_Field_size_(InputCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786799"></a>

## DML_PADDING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1017 · prototype

```
DML_PADDING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786800"></a>

## DML_PADDING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1018 · prototype

```
DML_PADDING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786801"></a>

## DML_VALUE_SCALE_2D_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1027 · prototype

```
DML_VALUE_SCALE_2D_OPERATOR_DESC::_Field_size_(ChannelCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786802"></a>

## DML_TILE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1066 · prototype

```
DML_TILE_OPERATOR_DESC::_Field_size_(RepeatsCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786803"></a>

## DML_RNN_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1134 · prototype

```
DML_RNN_OPERATOR_DESC::_Field_size_(ActivationDescCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786804"></a>

## DML_LSTM_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1152 · prototype

```
DML_LSTM_OPERATOR_DESC::_Field_size_(ActivationDescCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786805"></a>

## DML_GRU_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1170 · prototype

```
DML_GRU_OPERATOR_DESC::_Field_size_(ActivationDescCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786806"></a>

## DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1260 · prototype

```
DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786807"></a>

## DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1261 · prototype

```
DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786808"></a>

## DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1262 · prototype

```
DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786809"></a>

## DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1263 · prototype

```
DML_MAX_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786810"></a>

## DML_RESAMPLE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1303 · prototype

```
DML_RESAMPLE_OPERATOR_DESC::_Field_size_(ScaleCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786811"></a>

## DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1420 · prototype

```
DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786812"></a>

## DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1421 · prototype

```
DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786813"></a>

## DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1422 · prototype

```
DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786814"></a>

## DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1423 · prototype

```
DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786815"></a>

## DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1424 · prototype

```
DML_MAX_POOLING2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786816"></a>

## DML_SLICE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1432 · prototype

```
DML_SLICE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786817"></a>

## DML_SLICE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1433 · prototype

```
DML_SLICE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786818"></a>

## DML_SLICE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1434 · prototype

```
DML_SLICE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786819"></a>

## DML_MEAN_VARIANCE_NORMALIZATION1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1470 · prototype

```
DML_MEAN_VARIANCE_NORMALIZATION1_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786820"></a>

## DML_RESAMPLE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1482 · prototype

```
DML_RESAMPLE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786821"></a>

## DML_RESAMPLE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1483 · prototype

```
DML_RESAMPLE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786822"></a>

## DML_RESAMPLE1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1484 · prototype

```
DML_RESAMPLE1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786823"></a>

## DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1517 · prototype

```
DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786824"></a>

## DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1518 · prototype

```
DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786825"></a>

## DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1519 · prototype

```
DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786826"></a>

## DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1520 · prototype

```
DML_CONVOLUTION_INTEGER_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786827"></a>

## DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1537 · prototype

```
DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786828"></a>

## DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1538 · prototype

```
DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786829"></a>

## DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1539 · prototype

```
DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786830"></a>

## DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1540 · prototype

```
DML_QUANTIZED_LINEAR_CONVOLUTION_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786831"></a>

## DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1614 · prototype

```
DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786832"></a>

## DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1615 · prototype

```
DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786833"></a>

## DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1616 · prototype

```
DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786834"></a>

## DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1617 · prototype

```
DML_AVERAGE_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786835"></a>

## DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1627 · prototype

```
DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786836"></a>

## DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1628 · prototype

```
DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786837"></a>

## DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1629 · prototype

```
DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786838"></a>

## DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1630 · prototype

```
DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786839"></a>

## DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1631 · prototype

```
DML_MAX_POOLING_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786840"></a>

## DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1655 · prototype

```
DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786841"></a>

## DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1656 · prototype

```
DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786842"></a>

## DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1657 · prototype

```
DML_RESAMPLE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786843"></a>

## DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1665 · prototype

```
DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786844"></a>

## DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1666 · prototype

```
DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786845"></a>

## DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1667 · prototype

```
DML_SLICE_GRAD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786846"></a>

## DML_ARGMIN_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1691 · prototype

```
DML_ARGMIN_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786847"></a>

## DML_ARGMAX_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1700 · prototype

```
DML_ARGMAX_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786848"></a>

## DML_PADDING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1915 · prototype

```
DML_PADDING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786849"></a>

## DML_PADDING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1916 · prototype

```
DML_PADDING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786850"></a>

## DML_ACTIVATION_SOFTMAX1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1940 · prototype

```
DML_ACTIVATION_SOFTMAX1_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786851"></a>

## DML_ACTIVATION_LOG_SOFTMAX1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1948 · prototype

```
DML_ACTIVATION_LOG_SOFTMAX1_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786852"></a>

## DML_ACTIVATION_HARDMAX1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1956 · prototype

```
DML_ACTIVATION_HARDMAX1_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786853"></a>

## DML_RESAMPLE2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1966 · prototype

```
DML_RESAMPLE2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786854"></a>

## DML_RESAMPLE2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1967 · prototype

```
DML_RESAMPLE2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786855"></a>

## DML_RESAMPLE2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1968 · prototype

```
DML_RESAMPLE2_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786856"></a>

## DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1978 · prototype

```
DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786857"></a>

## DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1979 · prototype

```
DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786858"></a>

## DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 1980 · prototype

```
DML_RESAMPLE_GRAD1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786859"></a>

## DML_LP_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2028 · prototype

```
DML_LP_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786860"></a>

## DML_LP_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2029 · prototype

```
DML_LP_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786861"></a>

## DML_LP_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2030 · prototype

```
DML_LP_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786862"></a>

## DML_LP_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2031 · prototype

```
DML_LP_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786863"></a>

## DML_LP_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2032 · prototype

```
DML_LP_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786864"></a>

## DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2041 · prototype

```
DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786865"></a>

## DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2042 · prototype

```
DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786866"></a>

## DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2043 · prototype

```
DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786867"></a>

## DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2044 · prototype

```
DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786868"></a>

## DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2045 · prototype

```
DML_AVERAGE_POOLING1_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786869"></a>

## DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2073 · prototype

```
DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786870"></a>

## DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2074 · prototype

```
DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786871"></a>

## DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2075 · prototype

```
DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786872"></a>

## DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2076 · prototype

```
DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786873"></a>

## DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2077 · prototype

```
DML_QUANTIZED_LINEAR_AVERAGE_POOLING_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786874"></a>

## DML_MEAN_VARIANCE_NORMALIZATION2_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2104 · prototype

```
DML_MEAN_VARIANCE_NORMALIZATION2_OPERATOR_DESC::_Field_size_(AxisCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786875"></a>

## DML_QUANTIZE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2140 · prototype

```
DML_QUANTIZE_OPERATOR_DESC::_Field_size_(QuantizationTensorCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786876"></a>

## DML_DEQUANTIZE_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2149 · prototype

```
DML_DEQUANTIZE_OPERATOR_DESC::_Field_size_(QuantizationTensorCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786877"></a>

## DML_RESAMPLE3_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2164 · prototype

```
DML_RESAMPLE3_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786878"></a>

## DML_RESAMPLE3_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2165 · prototype

```
DML_RESAMPLE3_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786879"></a>

## DML_RESAMPLE3_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2166 · prototype

```
DML_RESAMPLE3_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786880"></a>

## DML_FOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2175 · prototype

```
DML_FOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786881"></a>

## DML_FOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2176 · prototype

```
DML_FOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786882"></a>

## DML_FOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2177 · prototype

```
DML_FOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786883"></a>

## DML_FOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2178 · prototype

```
DML_FOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786884"></a>

## DML_FOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2179 · prototype

```
DML_FOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786885"></a>

## DML_UNFOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2187 · prototype

```
DML_UNFOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786886"></a>

## DML_UNFOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2188 · prototype

```
DML_UNFOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786887"></a>

## DML_UNFOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2189 · prototype

```
DML_UNFOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786888"></a>

## DML_UNFOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2190 · prototype

```
DML_UNFOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786889"></a>

## DML_UNFOLD_OPERATOR_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2191 · prototype

```
DML_UNFOLD_OPERATOR_DESC::_Field_size_(DimensionCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786890"></a>

## DML_FEATURE_QUERY_FEATURE_LEVELS::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2247 · prototype

```
DML_FEATURE_QUERY_FEATURE_LEVELS::_Field_size_(RequestedFeatureLevelCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786891"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/ThirdParty/DirectML/include/DirectML.h, строка 2285 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(DML_CREATE_DEVICE_FLAGS)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-1786892"></a>

## DMLCreateDevice1

Source/ThirdParty/DirectML/include/DirectML.h, строка 2296 · prototype

```
STDAPI DMLCreateDevice1(ID3D12Device * d3d12Device,DML_CREATE_DEVICE_FLAGS flags,DML_FEATURE_LEVEL minimumFeatureLevel,REFIID riid,_COM_Outptr_opt_ void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786893"></a>

## DML_BUFFER_ARRAY_BINDING::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2490 · prototype

```
DML_BUFFER_ARRAY_BINDING::_Field_size_(BindingCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786894"></a>

## DML_CONSTANT_DATA_GRAPH_NODE_DESC::_Field_size_bytes_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2614 · prototype

```
DML_CONSTANT_DATA_GRAPH_NODE_DESC::_Field_size_bytes_(DataSize) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1786895"></a>

## DML_GRAPH_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2626 · prototype

```
DML_GRAPH_DESC::_Field_size_(NodeCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786896"></a>

## DML_GRAPH_DESC::_Field_size_opt_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2629 · prototype

```
DML_GRAPH_DESC::_Field_size_opt_(InputEdgeCount) const
```

[Одноимённые определения макроса](macros.md#macro-2064)

<a id="sym-1786897"></a>

## DML_GRAPH_DESC::_Field_size_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2632 · prototype

```
DML_GRAPH_DESC::_Field_size_(OutputEdgeCount) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

<a id="sym-1786898"></a>

## DML_GRAPH_DESC::_Field_size_opt_

Source/ThirdParty/DirectML/include/DirectML.h, строка 2635 · prototype

```
DML_GRAPH_DESC::_Field_size_opt_(IntermediateEdgeCount) const
```

[Одноимённые определения макроса](macros.md#macro-2064)

<a id="sym-1786899"></a>

## CRenderedInputPin::CRenderedInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 25 · prototype

```
CRenderedInputPin::CRenderedInputPin(__in_opt LPCTSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786900"></a>

## CRenderedInputPin::CRenderedInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 31 · prototype

```
CRenderedInputPin::CRenderedInputPin(__in_opt LPCSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786901"></a>

## CRenderedInputPin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 39 · prototype

```
STDMETHODIMP CRenderedInputPin::EndOfStream()
```

Комментарий исходника

```
Override methods to track end of stream state
```

<a id="sym-1786902"></a>

## CRenderedInputPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 40 · prototype

```
STDMETHODIMP CRenderedInputPin::EndFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786903"></a>

## CRenderedInputPin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 42 · prototype

```
HRESULT CRenderedInputPin::Active()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786904"></a>

## CRenderedInputPin::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 43 · prototype

```
HRESULT CRenderedInputPin::Run(REFERENCE_TIME tStart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786905"></a>

## CRenderedInputPin::DoCompleteHandling

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amextra.h, строка 52 · prototype

```
void CRenderedInputPin::DoCompleteHandling()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786906"></a>

## CBaseMediaFilter::CBaseMediaFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 75 · prototype

```
CBaseMediaFilter::CBaseMediaFilter(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__in CCritSec * pLock,REFCLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786907"></a>

## CBaseMediaFilter::~CBaseMediaFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 81 · prototype

```
CBaseMediaFilter::~CBaseMediaFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786908"></a>

## CBaseMediaFilter::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 86 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseMediaFilter::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to say what interfaces we support where
```

<a id="sym-1786909"></a>

## CBaseMediaFilter::GetClassID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 92 · prototype

```
STDMETHODIMP CBaseMediaFilter::GetClassID(__out CLSID * pClsID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786910"></a>

## CBaseMediaFilter::GetState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 96 · prototype

```
STDMETHODIMP CBaseMediaFilter::GetState(DWORD dwMSecs,__out FILTER_STATE * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786911"></a>

## CBaseMediaFilter::SetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 98 · prototype

```
STDMETHODIMP CBaseMediaFilter::SetSyncSource(__inout_opt IReferenceClock * pClock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786912"></a>

## CBaseMediaFilter::GetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 100 · prototype

```
STDMETHODIMP CBaseMediaFilter::GetSyncSource(__deref_out_opt IReferenceClock ** pClock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786913"></a>

## CBaseMediaFilter::Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 107 · prototype

```
STDMETHODIMP CBaseMediaFilter::Stop()
```

Комментарий исходника

```
default implementation of Stop and Pause just record the
state. Override to activate or de-activate your filter.
Note that Run when called from Stopped state will call Pause
to ensure activation, so if you are a source or transform
you will probably not need to override Run.
```

<a id="sym-1786914"></a>

## CBaseMediaFilter::Pause

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 108 · prototype

```
STDMETHODIMP CBaseMediaFilter::Pause()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786915"></a>

## CBaseMediaFilter::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 114 · prototype

```
STDMETHODIMP CBaseMediaFilter::Run(REFERENCE_TIME tStart)
```

Комментарий исходника

```
the start parameter is the difference to be added to the
sample's stream time to get the reference time for
its presentation
```

<a id="sym-1786916"></a>

## CBaseMediaFilter::StreamTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 120 · prototype

```
HRESULT CBaseMediaFilter::StreamTime(CRefTime & rtStream)
```

Комментарий исходника

```
return the current stream time - ie find out what
stream time should be appearing now
```

<a id="sym-1786917"></a>

## CBaseMediaFilter::IsActive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 123 · function

```
BOOL CBaseMediaFilter::IsActive()
```

AST · строки 123–126

```
124 Объявляет — CAutoLock cObjectLock(m_pLock);
125 Возвращает ((m_State == State_Paused) || (m_State == State_Running))
```

<a id="sym-1786918"></a>

## CBaseFilter::CBaseFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 170 · prototype

```
CBaseFilter::CBaseFilter(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__in CCritSec * pLock,REFCLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786919"></a>

## CBaseFilter::CBaseFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 176 · prototype

```
CBaseFilter::CBaseFilter(__in_opt LPCTSTR pName,__in_opt LPUNKNOWN pUnk,__in CCritSec * pLock,REFCLSID clsid,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786920"></a>

## CBaseFilter::CBaseFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 183 · prototype

```
CBaseFilter::CBaseFilter(__in_opt LPCSTR pName,__in_opt LPUNKNOWN pUnk,__in CCritSec * pLock,REFCLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786921"></a>

## CBaseFilter::CBaseFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 189 · prototype

```
CBaseFilter::CBaseFilter(__in_opt LPCSTR pName,__in_opt LPUNKNOWN pUnk,__in CCritSec * pLock,REFCLSID clsid,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786922"></a>

## CBaseFilter::~CBaseFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 196 · prototype

```
CBaseFilter::~CBaseFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786923"></a>

## CBaseFilter::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 201 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseFilter::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to say what interfaces we support where
```

<a id="sym-1786924"></a>

## CBaseFilter::NonDelegatingRelease

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 203 · prototype

```
ULONG CBaseFilter::NonDelegatingRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786925"></a>

## CBaseFilter::GetClassID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 210 · prototype

```
STDMETHODIMP CBaseFilter::GetClassID(__out CLSID * pClsID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786926"></a>

## CBaseFilter::GetState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 214 · prototype

```
STDMETHODIMP CBaseFilter::GetState(DWORD dwMSecs,__out FILTER_STATE * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786927"></a>

## CBaseFilter::SetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 216 · prototype

```
STDMETHODIMP CBaseFilter::SetSyncSource(__in_opt IReferenceClock * pClock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786928"></a>

## CBaseFilter::GetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 218 · prototype

```
STDMETHODIMP CBaseFilter::GetSyncSource(__deref_out_opt IReferenceClock ** pClock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786929"></a>

## CBaseFilter::Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 225 · prototype

```
STDMETHODIMP CBaseFilter::Stop()
```

Комментарий исходника

```
override Stop and Pause so we can activate the pins.
Note that Run will call Pause first if activation needed.
Override these if you want to activate your filter rather than
your pins.
```

<a id="sym-1786930"></a>

## CBaseFilter::Pause

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 226 · prototype

```
STDMETHODIMP CBaseFilter::Pause()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786931"></a>

## CBaseFilter::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 231 · prototype

```
STDMETHODIMP CBaseFilter::Run(REFERENCE_TIME tStart)
```

Комментарий исходника

```
the start parameter is the difference to be added to the
sample's stream time to get the reference time for
its presentation
```

<a id="sym-1786932"></a>

## CBaseFilter::StreamTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 237 · prototype

```
HRESULT CBaseFilter::StreamTime(CRefTime & rtStream)
```

Комментарий исходника

```
return the current stream time - ie find out what
stream time should be appearing now
```

<a id="sym-1786933"></a>

## CBaseFilter::IsActive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 240 · function

```
BOOL CBaseFilter::IsActive()
```

AST · строки 240–243

```
241 Объявляет — CAutoLock cObjectLock(m_pLock);
242 Возвращает ((m_State == State_Paused) || (m_State == State_Running))
```

<a id="sym-1786934"></a>

## CBaseFilter::IsStopped

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 246 · function

```
BOOL CBaseFilter::IsStopped()
```

AST · строки 246–248

```
247 Возвращает (m_State == State_Stopped)
```

<a id="sym-1786935"></a>

## CBaseFilter::EnumPins

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 255 · prototype

```
STDMETHODIMP CBaseFilter::EnumPins(__deref_out IEnumPins ** ppEnum)
```

Комментарий исходника

```
pin enumerator
```

<a id="sym-1786936"></a>

## CBaseFilter::FindPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 260 · prototype

```
STDMETHODIMP CBaseFilter::FindPin(LPCWSTR Id,__deref_out IPin ** ppPin)
```

Комментарий исходника

```
default behaviour of FindPin assumes pin ids are their names
```

<a id="sym-1786937"></a>

## CBaseFilter::QueryFilterInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 265 · prototype

```
STDMETHODIMP CBaseFilter::QueryFilterInfo(__out FILTER_INFO * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786938"></a>

## CBaseFilter::JoinFilterGraph

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 268 · prototype

```
STDMETHODIMP CBaseFilter::JoinFilterGraph(__inout_opt IFilterGraph * pGraph,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786939"></a>

## CBaseFilter::QueryVendorInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 275 · prototype

```
STDMETHODIMP CBaseFilter::QueryVendorInfo(__deref_out LPWSTR * pVendorInfo)
```

Комментарий исходника

```
return a Vendor information string. Optional - may return E_NOTIMPL.
memory returned should be freed using CoTaskMemFree
default implementation returns E_NOTIMPL
```

<a id="sym-1786940"></a>

## CBaseFilter::NotifyEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 284 · prototype

```
HRESULT CBaseFilter::NotifyEvent(long EventCode,LONG_PTR EventParam1,LONG_PTR EventParam2)
```

Комментарий исходника

```
send an event notification to the filter graph if we know about it.
returns S_OK if delivered, S_FALSE if the filter graph does not sink
events, or an error otherwise.
```

<a id="sym-1786941"></a>

## CBaseFilter::GetFilterGraph

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 290 · function

```
__out_opt IFilterGraph * CBaseFilter::GetFilterGraph()
```

Границы Ctags · строки 290–292

```
291 Возвращает m_pGraph
```

<a id="sym-1786942"></a>

## CBaseFilter::ReconnectPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 298 · prototype

```
HRESULT CBaseFilter::ReconnectPin(IPin * pPin,__in_opt AM_MEDIA_TYPE const * pmt)
```

Комментарий исходника

```
Request reconnect
pPin is the pin to reconnect
pmt is the type to reconnect with - can be NULL
Calls ReconnectEx on the filter graph
```

<a id="sym-1786943"></a>

## CBaseFilter::GetPinVersion

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 301 · prototype

```
LONG CBaseFilter::GetPinVersion()
```

Комментарий исходника

```
find out the current pin version (used by enumerators)
```

<a id="sym-1786944"></a>

## CBaseFilter::IncrementPinVersion

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 302 · prototype

```
void CBaseFilter::IncrementPinVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786945"></a>

## CBaseFilter::GetPinCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 306 · prototype

```
int CBaseFilter::GetPinCount()
```

Комментарий исходника

```
you need to supply these to access the pins from the enumerator
and for default Stop and Pause/Run activation.
```

<a id="sym-1786946"></a>

## CBaseFilter::GetPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 307 · prototype

```
CBasePin * CBaseFilter::GetPin(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786947"></a>

## CBaseFilter::Register

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 311 · prototype

```
STDMETHODIMP CBaseFilter::Register()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786948"></a>

## CBaseFilter::Unregister

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 312 · prototype

```
STDMETHODIMP CBaseFilter::Unregister()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786949"></a>

## CBaseFilter::GetSetupData

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 317 · function

```
__out_opt LPAMOVIESETUP_FILTER CBaseFilter::GetSetupData()
```

AST · строки 317–317

```
317 Возвращает NULL
```

<a id="sym-1786950"></a>

## CBasePin::DisplayPinInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 359 · prototype

```
void CBasePin::DisplayPinInfo(IPin * pReceivePin)
```

[Разбор связанной реализации](symbols-1787.md#sym-1786952)

<a id="sym-1786951"></a>

## CBasePin::DisplayTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 360 · prototype

```
void CBasePin::DisplayTypeInfo(IPin * pPin,const CMediaType * pmt)
```

[Разбор связанной реализации](symbols-1787.md#sym-1786953)

<a id="sym-1786952"></a>

## CBasePin::DisplayPinInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 362 · function

```
void CBasePin::DisplayPinInfo(IPin * pReceivePin)
```

Границы Ctags · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1786953"></a>

## CBasePin::DisplayTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 363 · function

```
void CBasePin::DisplayTypeInfo(IPin * pPin,const CMediaType * pmt)
```

Границы Ctags · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-1786954"></a>

## CBasePin::AttemptConnection

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 371 · prototype

```
HRESULT CBasePin::AttemptConnection(IPin * pReceivePin,const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786955"></a>

## CBasePin::TryMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 378 · prototype

```
HRESULT CBasePin::TryMediaTypes(IPin * pReceivePin,__in_opt const CMediaType * pmt,IEnumMediaTypes * pEnum)
```

Комментарий исходника

```
try all the media types in this enumerator - for each that
we accept, try to connect using ReceiveConnection.
```

<a id="sym-1786956"></a>

## CBasePin::AgreeMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 387 · prototype

```
HRESULT CBasePin::AgreeMediaType(IPin * pReceivePin,const CMediaType * pmt)
```

Комментарий исходника

```
establish a connection with a suitable mediatype. Needs to
propose a media type if the pmt pointer is null or partially
specified - use TryMediaTypes on both our and then the other pin's
enumerator until we find one that works.
```

<a id="sym-1786957"></a>

## CBasePin::CBasePin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 393 · prototype

```
CBasePin::CBasePin(__in_opt LPCTSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName,PIN_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786958"></a>

## CBasePin::CBasePin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 401 · prototype

```
CBasePin::CBasePin(__in_opt LPCSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName,PIN_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786959"></a>

## CBasePin::~CBasePin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 409 · prototype

```
CBasePin::~CBasePin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786960"></a>

## CBasePin::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 413 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBasePin::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786961"></a>

## CBasePin::NonDelegatingRelease

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 414 · prototype

```
ULONG CBasePin::NonDelegatingRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786962"></a>

## CBasePin::NonDelegatingAddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 415 · prototype

```
ULONG CBasePin::NonDelegatingAddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786963"></a>

## CBasePin::Connect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 422 · prototype

```
STDMETHODIMP CBasePin::Connect(IPin * pReceivePin,__in_opt const AM_MEDIA_TYPE * pmt)
```

Комментарий исходника

```
take lead role in establishing a connection. Media type pointer
may be null, or may point to partially-specified mediatype
(subtype or format type may be GUID_NULL).
```

<a id="sym-1786964"></a>

## CBasePin::ReceiveConnection

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 428 · prototype

```
STDMETHODIMP CBasePin::ReceiveConnection(IPin * pConnector,const AM_MEDIA_TYPE * pmt)
```

Комментарий исходника

```
(passive) accept a connection from another pin
```

<a id="sym-1786965"></a>

## CBasePin::Disconnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 433 · prototype

```
STDMETHODIMP CBasePin::Disconnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786966"></a>

## CBasePin::ConnectedTo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 435 · prototype

```
STDMETHODIMP CBasePin::ConnectedTo(__deref_out IPin ** pPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786967"></a>

## CBasePin::ConnectionMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 437 · prototype

```
STDMETHODIMP CBasePin::ConnectionMediaType(__out AM_MEDIA_TYPE * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786968"></a>

## CBasePin::QueryPinInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 439 · prototype

```
STDMETHODIMP CBasePin::QueryPinInfo(__out PIN_INFO * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786969"></a>

## CBasePin::QueryDirection

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 443 · prototype

```
STDMETHODIMP CBasePin::QueryDirection(__out PIN_DIRECTION * pPinDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786970"></a>

## CBasePin::QueryId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 447 · prototype

```
STDMETHODIMP CBasePin::QueryId(__deref_out LPWSTR * Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786971"></a>

## CBasePin::QueryAccept

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 452 · prototype

```
STDMETHODIMP CBasePin::QueryAccept(const AM_MEDIA_TYPE * pmt)
```

Комментарий исходника

```
does the pin support this media type
```

<a id="sym-1786972"></a>

## CBasePin::EnumMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 457 · prototype

```
STDMETHODIMP CBasePin::EnumMediaTypes(__deref_out IEnumMediaTypes ** ppEnum)
```

Комментарий исходника

```
return an enumerator for this pins preferred media types
```

<a id="sym-1786973"></a>

## CBasePin::QueryInternalConnections

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 468 · function

```
STDMETHODIMP CBasePin::QueryInternalConnections(__out_ecount_part (* nPin,* nPin)IPin ** apPin,__inout ULONG * nPin)
```

AST · строки 468–472

```
472 Возвращает E_NOTIMPL
```

<a id="sym-1786974"></a>

## CBasePin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 475 · prototype

```
STDMETHODIMP CBasePin::EndOfStream(void)
```

Комментарий исходника

```
Called when no more data will be sent
```

<a id="sym-1786975"></a>

## CBasePin::NewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 483 · prototype

```
STDMETHODIMP CBasePin::NewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

Комментарий исходника

```
NewSegment notifies of the start/stop/rate applying to the data
about to be received. Default implementation records data and
returns S_OK.
Override this to pass downstream.
```

<a id="sym-1786976"></a>

## CBasePin::Notify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 492 · prototype

```
STDMETHODIMP CBasePin::Notify(IBaseFilter * pSender,Quality q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786977"></a>

## CBasePin::SetSink

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 494 · prototype

```
STDMETHODIMP CBasePin::SetSink(IQualityControl * piqc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786978"></a>

## CBasePin::IsConnected

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 499 · function

```
BOOL CBasePin::IsConnected(void)
```

AST · строки 499–499

```
499 Возвращает (m_Connected != NULL)
```

<a id="sym-1786979"></a>

## CBasePin::GetConnected

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 501 · function

```
IPin * CBasePin::GetConnected()
```

AST · строки 501–501

```
501 Возвращает m_Connected
```

<a id="sym-1786980"></a>

## CBasePin::IsStopped

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 504 · function

```
BOOL CBasePin::IsStopped()
```

AST · строки 504–506

```
505 Возвращает (m_pFilter->m_State == State_Stopped)
```

<a id="sym-1786981"></a>

## CBasePin::GetMediaTypeVersion

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 509 · prototype

```
LONG CBasePin::GetMediaTypeVersion()
```

Комментарий исходника

```
find out the current type version (used by enumerators)
```

<a id="sym-1786982"></a>

## CBasePin::IncrementTypeVersion

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 510 · prototype

```
void CBasePin::IncrementTypeVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786983"></a>

## CBasePin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 514 · prototype

```
HRESULT CBasePin::Active(void)
```

Комментарий исходника

```
switch the pin to active (paused or running) mode
not an error to call this if already active
```

<a id="sym-1786984"></a>

## CBasePin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 517 · prototype

```
HRESULT CBasePin::Inactive(void)
```

Комментарий исходника

```
switch the pin to inactive state - may already be inactive
```

<a id="sym-1786985"></a>

## CBasePin::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 520 · prototype

```
HRESULT CBasePin::Run(REFERENCE_TIME tStart)
```

Комментарий исходника

```
Notify of Run() from filter
```

<a id="sym-1786986"></a>

## CBasePin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 523 · prototype

```
HRESULT CBasePin::CheckMediaType(const CMediaType *)
```

Комментарий исходника

```
check if the pin can support this specific proposed type and format
```

<a id="sym-1786987"></a>

## CBasePin::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 526 · prototype

```
HRESULT CBasePin::SetMediaType(const CMediaType *)
```

Комментарий исходника

```
set the connection to use this format (previously agreed)
```

<a id="sym-1786988"></a>

## CBasePin::CheckConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 530 · prototype

```
HRESULT CBasePin::CheckConnect(IPin *)
```

Комментарий исходника

```
check that the connection is ok before verifying it
can be overridden eg to check what interfaces will be supported.
```

<a id="sym-1786989"></a>

## CBasePin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 533 · prototype

```
HRESULT CBasePin::BreakConnect()
```

Комментарий исходника

```
Set and release resources required for a connection
```

<a id="sym-1786990"></a>

## CBasePin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 534 · prototype

```
HRESULT CBasePin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1786991"></a>

## CBasePin::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 537 · prototype

```
HRESULT CBasePin::GetMediaType(int iPosition,__inout CMediaType * pMediaType)
```

Комментарий исходника

```
returns the preferred formats for a pin
```

<a id="sym-1786992"></a>

## CBasePin::CurrentStopTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 540 · function

```
REFERENCE_TIME CBasePin::CurrentStopTime()
```

AST · строки 540–542

```
541 Возвращает m_tStop
```

<a id="sym-1786993"></a>

## CBasePin::CurrentStartTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 543 · function

```
REFERENCE_TIME CBasePin::CurrentStartTime()
```

AST · строки 543–545

```
544 Возвращает m_tStart
```

<a id="sym-1786994"></a>

## CBasePin::CurrentRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 546 · function

```
double CBasePin::CurrentRate()
```

AST · строки 546–548

```
547 Возвращает m_dRate
```

<a id="sym-1786995"></a>

## CBasePin::Name

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 551 · function

```
LPWSTR CBasePin::Name()
```

AST · строки 551–551

```
551 Возвращает m_pName
```

<a id="sym-1786996"></a>

## CBasePin::SetReconnectWhenActive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 554 · function

```
void CBasePin::SetReconnectWhenActive(bool bCanReconnect)
```

Выполняет присваивание m_bCanReconnectWhenActive из bCanReconnect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–557

```
556 Записывает в m_bCanReconnectWhenActive значение bCanReconnect
```

<a id="sym-1786997"></a>

## CBasePin::CanReconnectWhenActive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 559 · function

```
bool CBasePin::CanReconnectWhenActive()
```

AST · строки 559–562

```
561 Возвращает m_bCanReconnectWhenActive
```

<a id="sym-1786998"></a>

## CBasePin::DisconnectInternal

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 565 · prototype

```
STDMETHODIMP CBasePin::DisconnectInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786999"></a>

## CEnumPins::AreWeOutOfSync

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 607 · function

```
BOOL CEnumPins::AreWeOutOfSync()
```

AST · строки 607–609

```
608 Возвращает (m_pFilter->GetPinVersion() == m_Version ? FALSE : TRUE)
```

<a id="sym-1787000"></a>

## CEnumPins::Refresh

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 614 · prototype

```
STDMETHODIMP CEnumPins::Refresh()
```

Реализация для этой записи пока не установлена.

