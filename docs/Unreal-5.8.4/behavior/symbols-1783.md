# Записи 1782001–1783000

[По модулям](README.md) · [Предыдущий том](symbols-1782.md) · [Следующий том](symbols-1784.md)

<a id="sym-1782001"></a>

## Catch::Matchers::RangeEquals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13192 · function

```
RangeEqualsMatcher<RangeLike,Equality> Catch::Matchers::RangeEquals(RangeLike && range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 13192–13195

```
13194 Возвращает { CATCH_FORWARD( range ), CATCH_FORWARD( predicate ) }
```

<a id="sym-1782002"></a>

## Catch::Matchers::RangeEquals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13208 · function

```
RangeEqualsMatcher<std::initializer_list<T>,Equality> Catch::Matchers::RangeEquals(std::initializer_list<T> range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 13208–13211

```
13210 Возвращает { range, CATCH_FORWARD( predicate ) }
```

<a id="sym-1782003"></a>

## Catch::Matchers::UnorderedRangeEquals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13224 · function

```
UnorderedRangeEqualsMatcher<RangeLike,Equality> Catch::Matchers::UnorderedRangeEquals(RangeLike && range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 13224–13227

```
13226 Возвращает { CATCH_FORWARD( range ), CATCH_FORWARD( predicate ) }
```

<a id="sym-1782004"></a>

## Catch::Matchers::UnorderedRangeEquals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13240 · function

```
UnorderedRangeEqualsMatcher<std::initializer_list<T>,Equality> Catch::Matchers::UnorderedRangeEquals(std::initializer_list<T> range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 13240–13243

```
13242 Возвращает { range, CATCH_FORWARD( predicate ) }
```

<a id="sym-1782005"></a>

## Catch::Matchers::CasedString::CasedString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13260 · prototype

```
Catch::Matchers::CasedString::CasedString(std::string const & str,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780254)

<a id="sym-1782006"></a>

## Catch::Matchers::CasedString::adjustString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13261 · prototype

```
std::string Catch::Matchers::CasedString::adjustString(std::string const & str) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780255)

<a id="sym-1782007"></a>

## Catch::Matchers::CasedString::caseSensitivitySuffix

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13262 · prototype

```
StringRef Catch::Matchers::CasedString::caseSensitivitySuffix() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780256)

<a id="sym-1782008"></a>

## Catch::Matchers::StringMatcherBase::StringMatcherBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13274 · prototype

```
Catch::Matchers::StringMatcherBase::StringMatcherBase(StringRef operation,CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780257)

<a id="sym-1782009"></a>

## Catch::Matchers::StringMatcherBase::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13276 · prototype

```
std::string Catch::Matchers::StringMatcherBase::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780258)

<a id="sym-1782010"></a>

## Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13281 · prototype

```
Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780259)

<a id="sym-1782011"></a>

## Catch::Matchers::StringEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13282 · prototype

```
bool Catch::Matchers::StringEqualsMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780260)

<a id="sym-1782012"></a>

## Catch::Matchers::StringContainsMatcher::StringContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13286 · prototype

```
Catch::Matchers::StringContainsMatcher::StringContainsMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780261)

<a id="sym-1782013"></a>

## Catch::Matchers::StringContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13287 · prototype

```
bool Catch::Matchers::StringContainsMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780262)

<a id="sym-1782014"></a>

## Catch::Matchers::StartsWithMatcher::StartsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13291 · prototype

```
Catch::Matchers::StartsWithMatcher::StartsWithMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780263)

<a id="sym-1782015"></a>

## Catch::Matchers::StartsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13292 · prototype

```
bool Catch::Matchers::StartsWithMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780264)

<a id="sym-1782016"></a>

## Catch::Matchers::EndsWithMatcher::EndsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13296 · prototype

```
Catch::Matchers::EndsWithMatcher::EndsWithMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780265)

<a id="sym-1782017"></a>

## Catch::Matchers::EndsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13297 · prototype

```
bool Catch::Matchers::EndsWithMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780266)

<a id="sym-1782018"></a>

## Catch::Matchers::RegexMatcher::RegexMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13305 · prototype

```
Catch::Matchers::RegexMatcher::RegexMatcher(std::string regex,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780267)

<a id="sym-1782019"></a>

## Catch::Matchers::RegexMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13306 · prototype

```
bool Catch::Matchers::RegexMatcher::match(std::string const & matchee) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780268)

<a id="sym-1782020"></a>

## Catch::Matchers::RegexMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13307 · prototype

```
std::string Catch::Matchers::RegexMatcher::describe() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780269)

<a id="sym-1782021"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13311 · prototype

```
StringEqualsMatcher Catch::Matchers::Equals(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780270)

Комментарий исходника

```
! Creates matcher that accepts strings that are exactly equal to `str`
```

<a id="sym-1782022"></a>

## Catch::Matchers::ContainsSubstring

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13313 · prototype

```
StringContainsMatcher Catch::Matchers::ContainsSubstring(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780271)

Комментарий исходника

```
! Creates matcher that accepts strings that contain `str`
```

<a id="sym-1782023"></a>

## Catch::Matchers::EndsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13315 · prototype

```
EndsWithMatcher Catch::Matchers::EndsWith(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780272)

Комментарий исходника

```
! Creates matcher that accepts strings that _end_ with `str`
```

<a id="sym-1782024"></a>

## Catch::Matchers::StartsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13317 · prototype

```
StartsWithMatcher Catch::Matchers::StartsWith(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780273)

Комментарий исходника

```
! Creates matcher that accepts strings that _start_ with `str`
```

<a id="sym-1782025"></a>

## Catch::Matchers::Matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13319 · prototype

```
RegexMatcher Catch::Matchers::Matches(std::string const & regex,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780274)

Комментарий исходника

```
! Creates matcher that accepts strings matching `regex`
```

<a id="sym-1782026"></a>

## Catch::Matchers::VectorContainsElementMatcher::VectorContainsElementMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13341 · function

```
Catch::Matchers::VectorContainsElementMatcher::VectorContainsElementMatcher(T const & comparator)
```

AST · строки 13341–13343

```
13341 Инициализирует — : m_comparator(comparator)
13343 Пустое тело функции.
```

<a id="sym-1782027"></a>

## Catch::Matchers::VectorContainsElementMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13345 · function

```
bool Catch::Matchers::VectorContainsElementMatcher::match(std::vector<T,Alloc> const & v) const
```

AST · строки 13345–13352

```
13346 Перебор — for (auto const& el : v)
13347   Если (el == m_comparator)
13348     Возвращает true
13351 Возвращает false
```

<a id="sym-1782028"></a>

## Catch::Matchers::VectorContainsElementMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13354 · function

```
std::string Catch::Matchers::VectorContainsElementMatcher::describe() const
```

AST · строки 13354–13356

```
13355 Возвращает "Contains: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1782029"></a>

## Catch::Matchers::ContainsMatcher::ContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13364 · function

```
Catch::Matchers::ContainsMatcher::ContainsMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13364–13366

```
13364 Инициализирует — : m_comparator( comparator )
13366 Пустое тело функции.
```

<a id="sym-1782030"></a>

## Catch::Matchers::ContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13368 · function

```
bool Catch::Matchers::ContainsMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 13368–13385

```
13370 Если (m_comparator.size() > v.size())
13371   Возвращает false
13372 Перебор — for (auto const& comparator : m_comparator)
13373   Объявляет — auto present = false;
13374   Перебор — for (const auto& el : v)
13375     Если (el == comparator)
13376       Записывает в present значение true
13377       Выходит из ближайшего цикла или switch — break;
13380   Если (!present)
13381     Возвращает false
13384 Возвращает true
```

<a id="sym-1782031"></a>

## Catch::Matchers::ContainsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13386 · function

```
std::string Catch::Matchers::ContainsMatcher::describe() const
```

AST · строки 13386–13388

```
13387 Возвращает "Contains: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1782032"></a>

## Catch::Matchers::EqualsMatcher::EqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13396 · function

```
Catch::Matchers::EqualsMatcher::EqualsMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13396–13398

```
13396 Инициализирует — : m_comparator( comparator )
13398 Пустое тело функции.
```

<a id="sym-1782033"></a>

## Catch::Matchers::EqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13400 · function

```
bool Catch::Matchers::EqualsMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 13400–13410

```
13405 Если ( m_comparator.size() != v.size() )
13405   Возвращает false
13406 Цикл — for ( std::size_t i = 0; i < v.size(); ++i )
13407   Если ( !( m_comparator[i] == v[i] ) )
13407     Возвращает false
13409 Возвращает true
```

<a id="sym-1782034"></a>

## Catch::Matchers::EqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13411 · function

```
std::string Catch::Matchers::EqualsMatcher::describe() const
```

AST · строки 13411–13413

```
13412 Возвращает "Equals: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1782035"></a>

## Catch::Matchers::ApproxMatcher::ApproxMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13422 · function

```
Catch::Matchers::ApproxMatcher::ApproxMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13422–13424

```
13422 Инициализирует — : m_comparator( comparator )
13424 Пустое тело функции.
```

<a id="sym-1782036"></a>

## Catch::Matchers::ApproxMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13426 · function

```
bool Catch::Matchers::ApproxMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 13426–13433

```
13427 Если (m_comparator.size() != v.size())
13428   Возвращает false
13429 Цикл — for (std::size_t i = 0; i < v.size(); ++i)
13430   Если (m_comparator[i] != approx(v[i]))
13431     Возвращает false
13432 Возвращает true
```

<a id="sym-1782037"></a>

## Catch::Matchers::ApproxMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13434 · function

```
std::string Catch::Matchers::ApproxMatcher::describe() const
```

AST · строки 13434–13436

```
13435 Возвращает "is approx: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1782038"></a>

## Catch::Matchers::ApproxMatcher::epsilon

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13438 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::epsilon(T const & newEpsilon)
```

Границы Ctags · строки 13438–13441

```
13439 Вызывает approx.epsilon(static_cast<double>(newEpsilon))
13440 Возвращает *this
```

<a id="sym-1782039"></a>

## Catch::Matchers::ApproxMatcher::margin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13443 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::margin(T const & newMargin)
```

Границы Ctags · строки 13443–13446

```
13444 Вызывает approx.margin(static_cast<double>(newMargin))
13445 Возвращает *this
```

<a id="sym-1782040"></a>

## Catch::Matchers::ApproxMatcher::scale

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13448 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::scale(T const & newScale)
```

Границы Ctags · строки 13448–13451

```
13449 Вызывает approx.scale(static_cast<double>(newScale))
13450 Возвращает *this
```

<a id="sym-1782041"></a>

## Catch::Matchers::UnorderedEqualsMatcher::UnorderedEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13459 · function

```
Catch::Matchers::UnorderedEqualsMatcher::UnorderedEqualsMatcher(std::vector<T,AllocComp> const & target)
```

AST · строки 13459–13461

```
13459 Инициализирует — : m_target(target)
13461 Пустое тело функции.
```

<a id="sym-1782042"></a>

## Catch::Matchers::UnorderedEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13462 · function

```
bool Catch::Matchers::UnorderedEqualsMatcher::match(std::vector<T,AllocMatch> const & vec) const
```

AST · строки 13462–13467

```
13463 Если (m_target.size() != vec.size())
13464   Возвращает false
13466 Возвращает std::is_permutation(m_target.begin(), m_target.end(), vec.begin())
```

<a id="sym-1782043"></a>

## Catch::Matchers::UnorderedEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13469 · function

```
std::string Catch::Matchers::UnorderedEqualsMatcher::describe() const
```

AST · строки 13469–13471

```
13470 Возвращает "UnorderedEquals: " + ::Catch::Detail::stringify(m_target)
```

<a id="sym-1782044"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13480 · function

```
ContainsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Contains(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13480–13482

```
13481 Возвращает ContainsMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1782045"></a>

## Catch::Matchers::VectorContains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13486 · function

```
VectorContainsElementMatcher<T,Alloc> Catch::Matchers::VectorContains(T const & comparator)
```

AST · строки 13486–13488

```
13487 Возвращает VectorContainsElementMatcher<T, Alloc>(comparator)
```

<a id="sym-1782046"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13492 · function

```
EqualsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Equals(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13492–13494

```
13493 Возвращает EqualsMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1782047"></a>

## Catch::Matchers::Approx

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13498 · function

```
ApproxMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Approx(std::vector<T,AllocComp> const & comparator)
```

AST · строки 13498–13500

```
13499 Возвращает ApproxMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1782048"></a>

## Catch::Matchers::UnorderedEquals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13504 · function

```
UnorderedEqualsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::UnorderedEquals(std::vector<T,AllocComp> const & target)
```

AST · строки 13504–13506

```
13505 Возвращает UnorderedEqualsMatcher<T, AllocComp, AllocMatch>(target)
```

<a id="sym-1782049"></a>

## Catch::ReporterBase::ReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13577 · prototype

```
Catch::ReporterBase::ReporterBase(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780281)

<a id="sym-1782050"></a>

## Catch::ReporterBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13586 · prototype

```
void Catch::ReporterBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780283)

Комментарий исходника

```
Provides a simple default listing of reporters.

Should look roughly like the reporter listing in v2 and earlier
versions of Catch2.
```

<a id="sym-1782051"></a>

## Catch::ReporterBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13594 · prototype

```
void Catch::ReporterBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780284)

Комментарий исходника

```
Provides a simple default listing of listeners

Looks similarly to listing of reporters, but with listener type
instead of reporter name.
```

<a id="sym-1782052"></a>

## Catch::ReporterBase::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13603 · prototype

```
void Catch::ReporterBase::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780285)

Комментарий исходника

```
Provides a simple default listing of tests.

Should look roughly like the test listing in v2 and earlier versions
of Catch2. Especially supports low-verbosity listing that mimics the
old `--list-test-names-only` output.
```

<a id="sym-1782053"></a>

## Catch::ReporterBase::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13610 · prototype

```
void Catch::ReporterBase::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780286)

Комментарий исходника

```
Provides a simple default listing of tags.

Should look roughly like the tag listing in v2 and earlier versions
of Catch2.
```

<a id="sym-1782054"></a>

## Catch::StreamingReporterBase::StreamingReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13624 · function

```
Catch::StreamingReporterBase::StreamingReporterBase(ReporterConfig && _config)
```

AST · строки 13624–13626

```
13624 Инициализирует — : ReporterBase(CATCH_MOVE(_config))
13626 Пустое тело функции.
```

<a id="sym-1782055"></a>

## Catch::StreamingReporterBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13629 · function

```
void Catch::StreamingReporterBase::benchmarkPreparing(StringRef)
```

AST · строки 13629–13629

```
13629 Пустое тело функции.
```

<a id="sym-1782056"></a>

## Catch::StreamingReporterBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13630 · function

```
void Catch::StreamingReporterBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 13630–13630

```
13630 Пустое тело функции.
```

<a id="sym-1782057"></a>

## Catch::StreamingReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13631 · function

```
void Catch::StreamingReporterBase::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 13631–13631

```
13631 Пустое тело функции.
```

<a id="sym-1782058"></a>

## Catch::StreamingReporterBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13632 · function

```
void Catch::StreamingReporterBase::benchmarkFailed(StringRef)
```

AST · строки 13632–13632

```
13632 Пустое тело функции.
```

<a id="sym-1782059"></a>

## Catch::StreamingReporterBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13634 · function

```
void Catch::StreamingReporterBase::fatalErrorEncountered(StringRef)
```

AST · строки 13634–13634

```
13634 Пустое тело функции.
```

<a id="sym-1782060"></a>

## Catch::StreamingReporterBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13635 · function

```
void Catch::StreamingReporterBase::noMatchingTestCases(StringRef)
```

AST · строки 13635–13635

```
13635 Пустое тело функции.
```

<a id="sym-1782061"></a>

## Catch::StreamingReporterBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13636 · function

```
void Catch::StreamingReporterBase::reportInvalidTestSpec(StringRef)
```

AST · строки 13636–13636

```
13636 Пустое тело функции.
```

<a id="sym-1782062"></a>

## Catch::StreamingReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13638 · prototype

```
void Catch::StreamingReporterBase::testRunStarting(TestRunInfo const & _testRunInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780499)

<a id="sym-1782063"></a>

## Catch::StreamingReporterBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13640 · function

```
void Catch::StreamingReporterBase::testCaseStarting(TestCaseInfo const & _testInfo)
```

AST · строки 13640–13642

```
13641 Записывает в currentTestCaseInfo значение &_testInfo
```

<a id="sym-1782064"></a>

## Catch::StreamingReporterBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13643 · function

```
void Catch::StreamingReporterBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 13643–13643

```
13643 Пустое тело функции.
```

<a id="sym-1782065"></a>

## Catch::StreamingReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13644 · function

```
void Catch::StreamingReporterBase::sectionStarting(SectionInfo const & _sectionInfo)
```

Передаёт управление m_sectionStack.push_back с аргументами _sectionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 13644–13646

```
13645 Вызывает m_sectionStack.push_back(_sectionInfo)
```

<a id="sym-1782066"></a>

## Catch::StreamingReporterBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13648 · function

```
void Catch::StreamingReporterBase::assertionStarting(AssertionInfo const &)
```

AST · строки 13648–13648

```
13648 Пустое тело функции.
```

<a id="sym-1782067"></a>

## Catch::StreamingReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13649 · function

```
void Catch::StreamingReporterBase::assertionEnded(AssertionStats const &)
```

AST · строки 13649–13649

```
13649 Пустое тело функции.
```

<a id="sym-1782068"></a>

## Catch::StreamingReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13651 · function

```
void Catch::StreamingReporterBase::sectionEnded(SectionStats const &)
```

Передаёт управление m_sectionStack.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13651–13653

```
13652 Вызывает m_sectionStack.pop_back()
```

<a id="sym-1782069"></a>

## Catch::StreamingReporterBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13654 · function

```
void Catch::StreamingReporterBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 13654–13654

```
13654 Пустое тело функции.
```

<a id="sym-1782070"></a>

## Catch::StreamingReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13655 · function

```
void Catch::StreamingReporterBase::testCaseEnded(TestCaseStats const &)
```

Выполняет присваивание currentTestCaseInfo из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13655–13657

```
13656 Записывает в currentTestCaseInfo значение nullptr
```

<a id="sym-1782071"></a>

## Catch::StreamingReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13658 · prototype

```
void Catch::StreamingReporterBase::testRunEnded(TestRunStats const &)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780500)

<a id="sym-1782072"></a>

## Catch::StreamingReporterBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13660 · function

```
void Catch::StreamingReporterBase::skipTest(TestCaseInfo const &)
```

AST · строки 13660–13663

```
13660 Пустое тело функции.
```

<a id="sym-1782073"></a>

## Catch::AutomakeReporter::AutomakeReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13685 · function

```
Catch::AutomakeReporter::AutomakeReporter(ReporterConfig && _config)
```

AST · строки 13685–13688

```
13685 Инициализирует — : StreamingReporterBase( CATCH_MOVE( _config ) )
13687 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1782074"></a>

## Catch::AutomakeReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13692 · function

```
std::string Catch::AutomakeReporter::getDescription()
```

AST · строки 13692–13695

```
13693 Объявляет — using namespace std::string_literals;
13694 Возвращает "Reports test results in the format of Automake .trs files"s
```

<a id="sym-1782075"></a>

## Catch::AutomakeReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13697 · prototype

```
void Catch::AutomakeReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780279)

<a id="sym-1782076"></a>

## Catch::AutomakeReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13698 · prototype

```
void Catch::AutomakeReporter::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780280)

<a id="sym-1782077"></a>

## Catch::CompactReporter::CompactReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13716 · function

```
Catch::CompactReporter::CompactReporter(ReporterConfig && _config)
```

AST · строки 13716–13719

```
13716 Инициализирует — : StreamingReporterBase( CATCH_MOVE( _config ) )
13718 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1782078"></a>

## Catch::CompactReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13723 · prototype

```
std::string Catch::CompactReporter::getDescription()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780299)

<a id="sym-1782079"></a>

## Catch::CompactReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13725 · prototype

```
void Catch::CompactReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780300)

<a id="sym-1782080"></a>

## Catch::CompactReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13727 · prototype

```
void Catch::CompactReporter::testRunStarting(TestRunInfo const & _testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780301)

<a id="sym-1782081"></a>

## Catch::CompactReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13729 · prototype

```
void Catch::CompactReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780302)

<a id="sym-1782082"></a>

## Catch::CompactReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13731 · prototype

```
void Catch::CompactReporter::sectionEnded(SectionStats const & _sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780303)

<a id="sym-1782083"></a>

## Catch::CompactReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13733 · prototype

```
void Catch::CompactReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780304)

<a id="sym-1782084"></a>

## Catch::ConsoleReporter::ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13754 · prototype

```
Catch::ConsoleReporter::ConsoleReporter(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780330)

<a id="sym-1782085"></a>

## Catch::ConsoleReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13756 · prototype

```
std::string Catch::ConsoleReporter::getDescription()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780332)

<a id="sym-1782086"></a>

## Catch::ConsoleReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13758 · prototype

```
void Catch::ConsoleReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780333)

<a id="sym-1782087"></a>

## Catch::ConsoleReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13759 · prototype

```
void Catch::ConsoleReporter::reportInvalidTestSpec(StringRef arg)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780334)

<a id="sym-1782088"></a>

## Catch::ConsoleReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13761 · prototype

```
void Catch::ConsoleReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780335)

<a id="sym-1782089"></a>

## Catch::ConsoleReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13763 · prototype

```
void Catch::ConsoleReporter::sectionStarting(SectionInfo const & _sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780336)

<a id="sym-1782090"></a>

## Catch::ConsoleReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13764 · prototype

```
void Catch::ConsoleReporter::sectionEnded(SectionStats const & _sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780337)

<a id="sym-1782091"></a>

## Catch::ConsoleReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13766 · prototype

```
void Catch::ConsoleReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780338)

<a id="sym-1782092"></a>

## Catch::ConsoleReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13767 · prototype

```
void Catch::ConsoleReporter::benchmarkStarting(BenchmarkInfo const & info)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780339)

<a id="sym-1782093"></a>

## Catch::ConsoleReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13768 · prototype

```
void Catch::ConsoleReporter::benchmarkEnded(BenchmarkStats<> const & stats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780340)

<a id="sym-1782094"></a>

## Catch::ConsoleReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13769 · prototype

```
void Catch::ConsoleReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780341)

<a id="sym-1782095"></a>

## Catch::ConsoleReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13771 · prototype

```
void Catch::ConsoleReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780342)

<a id="sym-1782096"></a>

## Catch::ConsoleReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13772 · prototype

```
void Catch::ConsoleReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780343)

<a id="sym-1782097"></a>

## Catch::ConsoleReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13773 · prototype

```
void Catch::ConsoleReporter::testRunStarting(TestRunInfo const & _testRunInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780344)

<a id="sym-1782098"></a>

## Catch::ConsoleReporter::lazyPrint

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13776 · prototype

```
void Catch::ConsoleReporter::lazyPrint()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780345)

<a id="sym-1782099"></a>

## Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13778 · prototype

```
void Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780346)

<a id="sym-1782100"></a>

## Catch::ConsoleReporter::lazyPrintRunInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13779 · prototype

```
void Catch::ConsoleReporter::lazyPrintRunInfo()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780347)

<a id="sym-1782101"></a>

## Catch::ConsoleReporter::printTestCaseAndSectionHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13780 · prototype

```
void Catch::ConsoleReporter::printTestCaseAndSectionHeader()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780348)

<a id="sym-1782102"></a>

## Catch::ConsoleReporter::printClosedHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13782 · prototype

```
void Catch::ConsoleReporter::printClosedHeader(std::string const & _name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780349)

<a id="sym-1782103"></a>

## Catch::ConsoleReporter::printOpenHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13783 · prototype

```
void Catch::ConsoleReporter::printOpenHeader(std::string const & _name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780350)

<a id="sym-1782104"></a>

## Catch::ConsoleReporter::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13787 · prototype

```
void Catch::ConsoleReporter::printHeaderString(std::string const & _string,std::size_t indent=0)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780351)

Комментарий исходника

```
if string has a : in first line will set indent to follow it on
subsequent lines
```

<a id="sym-1782105"></a>

## Catch::ConsoleReporter::printTotalsDivider

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13789 · prototype

```
void Catch::ConsoleReporter::printTotalsDivider(Totals const & totals)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780352)

<a id="sym-1782106"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13819 · prototype

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(AssertionStats const & assertion)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780357)

<a id="sym-1782107"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13820 · prototype

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(BenchmarkStats<> const & benchmark)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780358)

<a id="sym-1782108"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13822 · prototype

```
bool Catch::Detail::AssertionOrBenchmarkResult::isAssertion() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780359)

<a id="sym-1782109"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isBenchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13823 · prototype

```
bool Catch::Detail::AssertionOrBenchmarkResult::isBenchmark() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780360)

<a id="sym-1782110"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13825 · prototype

```
AssertionStats const & Catch::Detail::AssertionOrBenchmarkResult::asAssertion() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780361)

<a id="sym-1782111"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asBenchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13826 · prototype

```
BenchmarkStats<> const & Catch::Detail::AssertionOrBenchmarkResult::asBenchmark() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780362)

<a id="sym-1782112"></a>

## Catch::CumulativeReporterBase::Node::Node

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13854 · function

```
Catch::CumulativeReporterBase::Node::Node(T const & _value)
```

AST · строки 13854–13854

```
13854 Инициализирует — : value( _value )
13854 Пустое тело функции.
```

<a id="sym-1782113"></a>

## Catch::CumulativeReporterBase::SectionNode::SectionNode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13861 · function

```
Catch::CumulativeReporterBase::SectionNode::SectionNode(SectionStats const & _stats)
```

AST · строки 13861–13861

```
13861 Инициализирует — : stats(_stats)
13861 Пустое тело функции.
```

<a id="sym-1782114"></a>

## Catch::CumulativeReporterBase::SectionNode::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13863 · function

```
bool Catch::CumulativeReporterBase::SectionNode::operator ==(SectionNode const & other) const
```

Результат определяет оператор == для левого операнда stats.sectionInfo.lineInfo и правого операнда other.stats.sectionInfo.lineInfo.

AST · строки 13863–13865

```
13864 Возвращает stats.sectionInfo.lineInfo == other.stats.sectionInfo.lineInfo
```

<a id="sym-1782115"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13867 · prototype

```
bool Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780370)

<a id="sym-1782116"></a>

## Catch::CumulativeReporterBase::CumulativeReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13882 · function

```
Catch::CumulativeReporterBase::CumulativeReporterBase(ReporterConfig && _config)
```

AST · строки 13882–13884

```
13882 Инициализирует — : ReporterBase(CATCH_MOVE(_config))
13884 Пустое тело функции.
```

<a id="sym-1782117"></a>

## Catch::CumulativeReporterBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13887 · function

```
void Catch::CumulativeReporterBase::benchmarkPreparing(StringRef)
```

AST · строки 13887–13887

```
13887 Пустое тело функции.
```

<a id="sym-1782118"></a>

## Catch::CumulativeReporterBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13888 · function

```
void Catch::CumulativeReporterBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 13888–13888

```
13888 Пустое тело функции.
```

<a id="sym-1782119"></a>

## Catch::CumulativeReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13889 · prototype

```
void Catch::CumulativeReporterBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780364)

<a id="sym-1782120"></a>

## Catch::CumulativeReporterBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13890 · function

```
void Catch::CumulativeReporterBase::benchmarkFailed(StringRef)
```

AST · строки 13890–13890

```
13890 Пустое тело функции.
```

<a id="sym-1782121"></a>

## Catch::CumulativeReporterBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13892 · function

```
void Catch::CumulativeReporterBase::noMatchingTestCases(StringRef)
```

AST · строки 13892–13892

```
13892 Пустое тело функции.
```

<a id="sym-1782122"></a>

## Catch::CumulativeReporterBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13893 · function

```
void Catch::CumulativeReporterBase::reportInvalidTestSpec(StringRef)
```

AST · строки 13893–13893

```
13893 Пустое тело функции.
```

<a id="sym-1782123"></a>

## Catch::CumulativeReporterBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13894 · function

```
void Catch::CumulativeReporterBase::fatalErrorEncountered(StringRef)
```

AST · строки 13894–13894

```
13894 Пустое тело функции.
```

<a id="sym-1782124"></a>

## Catch::CumulativeReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13896 · function

```
void Catch::CumulativeReporterBase::testRunStarting(TestRunInfo const &)
```

AST · строки 13896–13896

```
13896 Пустое тело функции.
```

<a id="sym-1782125"></a>

## Catch::CumulativeReporterBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13898 · function

```
void Catch::CumulativeReporterBase::testCaseStarting(TestCaseInfo const &)
```

AST · строки 13898–13898

```
13898 Пустое тело функции.
```

<a id="sym-1782126"></a>

## Catch::CumulativeReporterBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13899 · function

```
void Catch::CumulativeReporterBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 13899–13899

```
13899 Пустое тело функции.
```

<a id="sym-1782127"></a>

## Catch::CumulativeReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13900 · prototype

```
void Catch::CumulativeReporterBase::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780365)

<a id="sym-1782128"></a>

## Catch::CumulativeReporterBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13902 · function

```
void Catch::CumulativeReporterBase::assertionStarting(AssertionInfo const &)
```

AST · строки 13902–13902

```
13902 Пустое тело функции.
```

<a id="sym-1782129"></a>

## Catch::CumulativeReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13904 · prototype

```
void Catch::CumulativeReporterBase::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780366)

<a id="sym-1782130"></a>

## Catch::CumulativeReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13905 · prototype

```
void Catch::CumulativeReporterBase::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780367)

<a id="sym-1782131"></a>

## Catch::CumulativeReporterBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13906 · function

```
void Catch::CumulativeReporterBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 13906–13906

```
13906 Пустое тело функции.
```

<a id="sym-1782132"></a>

## Catch::CumulativeReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13907 · prototype

```
void Catch::CumulativeReporterBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780368)

<a id="sym-1782133"></a>

## Catch::CumulativeReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13908 · prototype

```
void Catch::CumulativeReporterBase::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780369)

<a id="sym-1782134"></a>

## Catch::CumulativeReporterBase::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13910 · prototype

```
void Catch::CumulativeReporterBase::testRunEndedCumulative()
```

Явное объявление · строки 13910–13910

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782135"></a>

## Catch::CumulativeReporterBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13912 · function

```
void Catch::CumulativeReporterBase::skipTest(TestCaseInfo const &)
```

AST · строки 13912–13912

```
13912 Пустое тело функции.
```

<a id="sym-1782136"></a>

## Catch::EventListenerBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13959 · prototype

```
void Catch::EventListenerBase::reportInvalidTestSpec(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780384)

<a id="sym-1782137"></a>

## Catch::EventListenerBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13960 · prototype

```
void Catch::EventListenerBase::fatalErrorEncountered(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780372)

<a id="sym-1782138"></a>

## Catch::EventListenerBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13962 · prototype

```
void Catch::EventListenerBase::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780373)

<a id="sym-1782139"></a>

## Catch::EventListenerBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13963 · prototype

```
void Catch::EventListenerBase::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780374)

<a id="sym-1782140"></a>

## Catch::EventListenerBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13964 · prototype

```
void Catch::EventListenerBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780375)

<a id="sym-1782141"></a>

## Catch::EventListenerBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13965 · prototype

```
void Catch::EventListenerBase::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780376)

<a id="sym-1782142"></a>

## Catch::EventListenerBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13967 · prototype

```
void Catch::EventListenerBase::assertionStarting(AssertionInfo const & assertionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780377)

<a id="sym-1782143"></a>

## Catch::EventListenerBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13968 · prototype

```
void Catch::EventListenerBase::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780378)

<a id="sym-1782144"></a>

## Catch::EventListenerBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13970 · prototype

```
void Catch::EventListenerBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780379)

<a id="sym-1782145"></a>

## Catch::EventListenerBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13972 · prototype

```
void Catch::EventListenerBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780380)

<a id="sym-1782146"></a>

## Catch::EventListenerBase::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13974 · prototype

```
void Catch::EventListenerBase::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780381)

<a id="sym-1782147"></a>

## Catch::EventListenerBase::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13975 · prototype

```
void Catch::EventListenerBase::listTags(std::vector<TagInfo> const & tagInfos)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780382)

<a id="sym-1782148"></a>

## Catch::EventListenerBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13977 · prototype

```
void Catch::EventListenerBase::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780383)

<a id="sym-1782149"></a>

## Catch::EventListenerBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13978 · prototype

```
void Catch::EventListenerBase::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780385)

<a id="sym-1782150"></a>

## Catch::EventListenerBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13979 · prototype

```
void Catch::EventListenerBase::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780386)

<a id="sym-1782151"></a>

## Catch::EventListenerBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13980 · prototype

```
void Catch::EventListenerBase::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780387)

<a id="sym-1782152"></a>

## Catch::EventListenerBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13982 · prototype

```
void Catch::EventListenerBase::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780388)

<a id="sym-1782153"></a>

## Catch::EventListenerBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13983 · prototype

```
void Catch::EventListenerBase::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780389)

<a id="sym-1782154"></a>

## Catch::EventListenerBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13984 · prototype

```
void Catch::EventListenerBase::testCasePartialEnded(TestCaseStats const & testCaseStats,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780390)

<a id="sym-1782155"></a>

## Catch::EventListenerBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13986 · prototype

```
void Catch::EventListenerBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780391)

<a id="sym-1782156"></a>

## Catch::EventListenerBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13987 · prototype

```
void Catch::EventListenerBase::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780392)

<a id="sym-1782157"></a>

## Catch::EventListenerBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 13988 · prototype

```
void Catch::EventListenerBase::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780393)

<a id="sym-1782158"></a>

## Catch::getFormattedDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14011 · prototype

```
std::string Catch::getFormattedDuration(double duration)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780395)

Комментарий исходника

```
Returns double formatted as %.3f (format expected on output)
```

<a id="sym-1782159"></a>

## Catch::shouldShowDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14014 · prototype

```
bool Catch::shouldShowDuration(IConfig const & config,double duration)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780396)

Комментарий исходника

```
! Should the reporter show duration of test given current configuration?
```

<a id="sym-1782160"></a>

## Catch::serializeFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14016 · prototype

```
std::string Catch::serializeFilters(std::vector<std::string> const & filters)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780397)

<a id="sym-1782161"></a>

## Catch::lineOfChars::lineOfChars

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14020 · function

```
Catch::lineOfChars::lineOfChars(char c_)
```

AST · строки 14020–14020

```
14020 Инициализирует — : c( c_ )
14020 Пустое тело функции.
```

<a id="sym-1782162"></a>

## Catch::defaultListReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14034 · prototype

```
void Catch::defaultListReporters(std::ostream & out,std::vector<ReporterDescription> const & descriptions,Verbosity verbosity)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780399)

<a id="sym-1782163"></a>

## Catch::defaultListListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14042 · prototype

```
void Catch::defaultListListeners(std::ostream & out,std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780401)

Комментарий исходника

```
Lists listeners descriptions to the provided stream in user-friendly
format
```

<a id="sym-1782164"></a>

## Catch::defaultListTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14052 · prototype

```
void Catch::defaultListTags(std::ostream & out,std::vector<TagInfo> const & tags,bool isFiltered)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780403)

Комментарий исходника

```
Lists tag information to the provided stream in user-friendly format

Used as the default listing implementation by the first party reporter
bases. The output should be backwards compatible with the output of
Catch2 v2 binaries.
```

<a id="sym-1782165"></a>

## Catch::defaultListTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14063 · prototype

```
void Catch::defaultListTests(std::ostream & out,ColourImpl * streamColour,std::vector<TestCaseHandle> const & tests,bool isFiltered,Verbosity verbosity)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780405)

Комментарий исходника

```
Lists test case information to the provided stream in user-friendly
format

Used as the default listing implementation by the first party reporter
bases. The output is backwards compatible with the output of Catch2
v2 binaries, and also supports the format specific to the old
`--list-test-names-only` option, for people who used it in integrations.
```

<a id="sym-1782166"></a>

## Catch::printTestRunTotals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14074 · prototype

```
void Catch::printTestRunTotals(std::ostream & stream,ColourImpl & streamColour,Totals const & totals)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780412)

Комментарий исходника

```
Prints test run totals to the provided stream in user-friendly format

Used by the console and compact reporters.
```

<a id="sym-1782167"></a>

## Catch::JsonReporter::JsonReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14093 · prototype

```
Catch::JsonReporter::JsonReporter(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780416)

<a id="sym-1782168"></a>

## Catch::JsonReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14097 · prototype

```
std::string Catch::JsonReporter::getDescription()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780427)

<a id="sym-1782169"></a>

## Catch::JsonReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14100 · prototype

```
void Catch::JsonReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780428)

<a id="sym-1782170"></a>

## Catch::JsonReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14101 · prototype

```
void Catch::JsonReporter::testRunEnded(TestRunStats const & runStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780430)

<a id="sym-1782171"></a>

## Catch::JsonReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14103 · prototype

```
void Catch::JsonReporter::testCaseStarting(TestCaseInfo const & tcInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780431)

<a id="sym-1782172"></a>

## Catch::JsonReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14104 · prototype

```
void Catch::JsonReporter::testCaseEnded(TestCaseStats const & tcStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780432)

<a id="sym-1782173"></a>

## Catch::JsonReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14106 · prototype

```
void Catch::JsonReporter::testCasePartialStarting(TestCaseInfo const & tcInfo,uint64_t index)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780433)

<a id="sym-1782174"></a>

## Catch::JsonReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14108 · prototype

```
void Catch::JsonReporter::testCasePartialEnded(TestCaseStats const & tcStats,uint64_t index)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780434)

<a id="sym-1782175"></a>

## Catch::JsonReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14111 · prototype

```
void Catch::JsonReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780435)

<a id="sym-1782176"></a>

## Catch::JsonReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14112 · prototype

```
void Catch::JsonReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780436)

<a id="sym-1782177"></a>

## Catch::JsonReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14114 · prototype

```
void Catch::JsonReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780437)

<a id="sym-1782178"></a>

## Catch::JsonReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14118 · prototype

```
void Catch::JsonReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780438)

<a id="sym-1782179"></a>

## Catch::JsonReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14119 · prototype

```
void Catch::JsonReporter::benchmarkStarting(BenchmarkInfo const &)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780439)

<a id="sym-1782180"></a>

## Catch::JsonReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14120 · prototype

```
void Catch::JsonReporter::benchmarkEnded(BenchmarkStats<> const &)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780440)

<a id="sym-1782181"></a>

## Catch::JsonReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14121 · prototype

```
void Catch::JsonReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780441)

<a id="sym-1782182"></a>

## Catch::JsonReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14123 · prototype

```
void Catch::JsonReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780442)

<a id="sym-1782183"></a>

## Catch::JsonReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14125 · prototype

```
void Catch::JsonReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780443)

<a id="sym-1782184"></a>

## Catch::JsonReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14127 · prototype

```
void Catch::JsonReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780444)

<a id="sym-1782185"></a>

## Catch::JsonReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14128 · prototype

```
void Catch::JsonReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780445)

<a id="sym-1782186"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14137 · prototype

```
JsonArrayWriter & Catch::JsonReporter::startArray()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780418)

<a id="sym-1782187"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14138 · prototype

```
JsonArrayWriter & Catch::JsonReporter::startArray(StringRef key)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780419)

<a id="sym-1782188"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14140 · prototype

```
JsonObjectWriter & Catch::JsonReporter::startObject()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780420)

<a id="sym-1782189"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14141 · prototype

```
JsonObjectWriter & Catch::JsonReporter::startObject(StringRef key)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780421)

<a id="sym-1782190"></a>

## Catch::JsonReporter::endObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14143 · prototype

```
void Catch::JsonReporter::endObject()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780422)

<a id="sym-1782191"></a>

## Catch::JsonReporter::endArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14144 · prototype

```
void Catch::JsonReporter::endArray()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780423)

<a id="sym-1782192"></a>

## Catch::JsonReporter::isInside

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14146 · prototype

```
bool Catch::JsonReporter::isInside(Writer writer)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780424)

<a id="sym-1782193"></a>

## Catch::JsonReporter::startListing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14148 · prototype

```
void Catch::JsonReporter::startListing()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780425)

<a id="sym-1782194"></a>

## Catch::JsonReporter::endListing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14149 · prototype

```
void Catch::JsonReporter::endListing()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780426)

<a id="sym-1782195"></a>

## Catch::JunitReporter::JunitReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14178 · prototype

```
Catch::JunitReporter::JunitReporter(ReporterConfig && _config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780451)

<a id="sym-1782196"></a>

## Catch::JunitReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14180 · prototype

```
std::string Catch::JunitReporter::getDescription()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780452)

<a id="sym-1782197"></a>

## Catch::JunitReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14182 · prototype

```
void Catch::JunitReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780453)

<a id="sym-1782198"></a>

## Catch::JunitReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14184 · prototype

```
void Catch::JunitReporter::testCaseStarting(TestCaseInfo const & testCaseInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780454)

<a id="sym-1782199"></a>

## Catch::JunitReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14185 · prototype

```
void Catch::JunitReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780455)

<a id="sym-1782200"></a>

## Catch::JunitReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14187 · prototype

```
void Catch::JunitReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780456)

<a id="sym-1782201"></a>

## Catch::JunitReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14189 · prototype

```
void Catch::JunitReporter::testRunEndedCumulative()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780457)

<a id="sym-1782202"></a>

## Catch::JunitReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14192 · prototype

```
void Catch::JunitReporter::writeRun(TestRunNode const & testRunNode,double suiteTime)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780458)

<a id="sym-1782203"></a>

## Catch::JunitReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14194 · prototype

```
void Catch::JunitReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780459)

<a id="sym-1782204"></a>

## Catch::JunitReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14196 · prototype

```
void Catch::JunitReporter::writeSection(std::string const & className,std::string const & rootName,SectionNode const & sectionNode,bool testOkToFail)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780460)

<a id="sym-1782205"></a>

## Catch::JunitReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14201 · prototype

```
void Catch::JunitReporter::writeAssertions(SectionNode const & sectionNode)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780461)

<a id="sym-1782206"></a>

## Catch::JunitReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14202 · prototype

```
void Catch::JunitReporter::writeAssertion(AssertionStats const & stats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780462)

<a id="sym-1782207"></a>

## Catch::MultiReporter::updatePreferences

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14237 · prototype

```
void Catch::MultiReporter::updatePreferences(IEventListener const & reporterish)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780463)

<a id="sym-1782208"></a>

## Catch::MultiReporter::MultiReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14240 · function

```
Catch::MultiReporter::MultiReporter(IConfig const * config)
```

AST · строки 14240–14243

```
14240 Инициализирует — : IEventListener( config )
14242 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1782209"></a>

## Catch::MultiReporter::addListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14247 · prototype

```
void Catch::MultiReporter::addListener(IEventListenerPtr && listener)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780464)

<a id="sym-1782210"></a>

## Catch::MultiReporter::addReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14248 · prototype

```
void Catch::MultiReporter::addReporter(IEventListenerPtr && reporter)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780465)

<a id="sym-1782211"></a>

## Catch::MultiReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14252 · prototype

```
void Catch::MultiReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780466)

<a id="sym-1782212"></a>

## Catch::MultiReporter::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14253 · prototype

```
void Catch::MultiReporter::fatalErrorEncountered(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780467)

<a id="sym-1782213"></a>

## Catch::MultiReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14254 · prototype

```
void Catch::MultiReporter::reportInvalidTestSpec(StringRef arg)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780468)

<a id="sym-1782214"></a>

## Catch::MultiReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14256 · prototype

```
void Catch::MultiReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780469)

<a id="sym-1782215"></a>

## Catch::MultiReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14257 · prototype

```
void Catch::MultiReporter::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780470)

<a id="sym-1782216"></a>

## Catch::MultiReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14258 · prototype

```
void Catch::MultiReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780471)

<a id="sym-1782217"></a>

## Catch::MultiReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14259 · prototype

```
void Catch::MultiReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780472)

<a id="sym-1782218"></a>

## Catch::MultiReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14261 · prototype

```
void Catch::MultiReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780473)

<a id="sym-1782219"></a>

## Catch::MultiReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14262 · prototype

```
void Catch::MultiReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780474)

<a id="sym-1782220"></a>

## Catch::MultiReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14263 · prototype

```
void Catch::MultiReporter::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780475)

<a id="sym-1782221"></a>

## Catch::MultiReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14264 · prototype

```
void Catch::MultiReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780476)

<a id="sym-1782222"></a>

## Catch::MultiReporter::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14265 · prototype

```
void Catch::MultiReporter::assertionStarting(AssertionInfo const & assertionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780477)

<a id="sym-1782223"></a>

## Catch::MultiReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14267 · prototype

```
void Catch::MultiReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780478)

<a id="sym-1782224"></a>

## Catch::MultiReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14268 · prototype

```
void Catch::MultiReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780479)

<a id="sym-1782225"></a>

## Catch::MultiReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14269 · prototype

```
void Catch::MultiReporter::testCasePartialEnded(TestCaseStats const & testStats,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780480)

<a id="sym-1782226"></a>

## Catch::MultiReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14270 · prototype

```
void Catch::MultiReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780481)

<a id="sym-1782227"></a>

## Catch::MultiReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14271 · prototype

```
void Catch::MultiReporter::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780482)

<a id="sym-1782228"></a>

## Catch::MultiReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14273 · prototype

```
void Catch::MultiReporter::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780483)

<a id="sym-1782229"></a>

## Catch::MultiReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14275 · prototype

```
void Catch::MultiReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780484)

<a id="sym-1782230"></a>

## Catch::MultiReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14276 · prototype

```
void Catch::MultiReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780485)

<a id="sym-1782231"></a>

## Catch::MultiReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14277 · prototype

```
void Catch::MultiReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780486)

<a id="sym-1782232"></a>

## Catch::MultiReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14278 · prototype

```
void Catch::MultiReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780487)

<a id="sym-1782233"></a>

## Catch::Detail::registerReporterImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14309 · prototype

```
void Catch::Detail::registerReporterImpl(std::string const & name,IReporterFactoryPtr reporterPtr)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780488)

Комментарий исходника

```
! Indirection for reporter registration, so that the error handling is
! independent on the reporter's concrete type
```

<a id="sym-1782234"></a>

## Catch::Detail::registerListenerImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14312 · prototype

```
void Catch::Detail::registerListenerImpl(Detail::unique_ptr<EventListenerFactory> listenerFactory)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780489)

Комментарий исходника

```
! Actually registers the factory, independent on listener's concrete type
```

<a id="sym-1782235"></a>

## Catch::ReporterFactory::create

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14321 · function

```
IEventListenerPtr Catch::ReporterFactory::create(ReporterConfig && config) const
```

AST · строки 14321–14323

```
14322 Возвращает Detail::make_unique<T>( CATCH_MOVE(config) )
```

<a id="sym-1782236"></a>

## Catch::ReporterFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14325 · function

```
std::string Catch::ReporterFactory::getDescription() const
```

Возвращает результат T::getDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14325–14327

```
14326 Возвращает T::getDescription()
```

<a id="sym-1782237"></a>

## Catch::ReporterRegistrar::ReporterRegistrar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14334 · function

```
Catch::ReporterRegistrar::ReporterRegistrar(std::string const & name)
```

AST · строки 14334–14337

```
14335 Вызывает registerReporterImpl( name, Detail::make_unique<ReporterFactory<T>>() )
```

<a id="sym-1782238"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14346 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl(std::true_type) const
```

Возвращает результат T::getDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14346–14348

```
14347 Возвращает T::getDescription()
```

<a id="sym-1782239"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14350 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl(std::false_type) const
```

AST · строки 14350–14352

```
14351 Возвращает "(No description provided)"
```

<a id="sym-1782240"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::TypedListenerFactory

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14355 · function

```
Catch::ListenerRegistrar::TypedListenerFactory::TypedListenerFactory(StringRef listenerName)
```

AST · строки 14355–14356

```
14355 Инициализирует — : m_listenerName( listenerName )
14356 Пустое тело функции.
```

<a id="sym-1782241"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::create

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14358 · function

```
IEventListenerPtr Catch::ListenerRegistrar::TypedListenerFactory::create(IConfig const * config) const
```

AST · строки 14358–14360

```
14359 Возвращает Detail::make_unique<T>( config )
```

<a id="sym-1782242"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14362 · function

```
StringRef Catch::ListenerRegistrar::TypedListenerFactory::getName() const
```

AST · строки 14362–14364

```
14363 Возвращает m_listenerName
```

<a id="sym-1782243"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14366 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescription() const
```

Возвращает результат getDescriptionImpl с аргументами  Detail::has_description<T>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14366–14368

```
14367 Возвращает getDescriptionImpl( Detail::has_description<T>{} )
```

<a id="sym-1782244"></a>

## Catch::ListenerRegistrar::ListenerRegistrar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14372 · function

```
Catch::ListenerRegistrar::ListenerRegistrar(StringRef listenerName)
```

AST · строки 14372–14374

```
14373 Вызывает registerListenerImpl( Detail::make_unique<TypedListenerFactory>(listenerName) )
```

<a id="sym-1782245"></a>

## Catch::SonarQubeReporter::SonarQubeReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14419 · function

```
Catch::SonarQubeReporter::SonarQubeReporter(ReporterConfig && config)
```

AST · строки 14419–14426

```
14420 Инициализирует — : CumulativeReporterBase(CATCH_MOVE(config)) , xml(m_stream)
14422 Записывает в m_preferences.shouldRedirectStdOut значение true
14423 Записывает в m_preferences.shouldReportAllAssertions значение false
14424 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
14425 Записывает в m_shouldStoreSuccesfulAssertions значение false
```

<a id="sym-1782246"></a>

## Catch::SonarQubeReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14428 · function

```
std::string Catch::SonarQubeReporter::getDescription()
```

AST · строки 14428–14431

```
14429 Объявляет — using namespace std::string_literals;
14430 Возвращает "Reports test results in the Generic Test Data SonarQube XML format"s
```

<a id="sym-1782247"></a>

## Catch::SonarQubeReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14433 · prototype

```
void Catch::SonarQubeReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780491)

<a id="sym-1782248"></a>

## Catch::SonarQubeReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14435 · function

```
void Catch::SonarQubeReporter::testRunEndedCumulative()
```

AST · строки 14435–14438

```
14436 Вызывает writeRun( *m_testRun )
14437 Вызывает xml.endElement()
```

<a id="sym-1782249"></a>

## Catch::SonarQubeReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14440 · prototype

```
void Catch::SonarQubeReporter::writeRun(TestRunNode const & runNode)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780492)

<a id="sym-1782250"></a>

## Catch::SonarQubeReporter::writeTestFile

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14442 · prototype

```
void Catch::SonarQubeReporter::writeTestFile(StringRef filename,std::vector<TestCaseNode const * > const & testCaseNodes)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780493)

<a id="sym-1782251"></a>

## Catch::SonarQubeReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14444 · prototype

```
void Catch::SonarQubeReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780494)

<a id="sym-1782252"></a>

## Catch::SonarQubeReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14446 · prototype

```
void Catch::SonarQubeReporter::writeSection(std::string const & rootName,SectionNode const & sectionNode,bool okToFail)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780495)

<a id="sym-1782253"></a>

## Catch::SonarQubeReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14448 · prototype

```
void Catch::SonarQubeReporter::writeAssertions(SectionNode const & sectionNode,bool okToFail)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780496)

<a id="sym-1782254"></a>

## Catch::SonarQubeReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14450 · prototype

```
void Catch::SonarQubeReporter::writeAssertion(AssertionStats const & stats,bool okToFail)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780497)

<a id="sym-1782255"></a>

## Catch::TAPReporter::TAPReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14470 · function

```
Catch::TAPReporter::TAPReporter(ReporterConfig && config)
```

AST · строки 14470–14474

```
14470 Инициализирует — : StreamingReporterBase( CATCH_MOVE(config) )
14472 Записывает в m_preferences.shouldReportAllAssertions значение true
14473 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1782256"></a>

## Catch::TAPReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14476 · function

```
std::string Catch::TAPReporter::getDescription()
```

AST · строки 14476–14479

```
14477 Объявляет — using namespace std::string_literals;
14478 Возвращает "Reports test results in TAP format, suitable for test harnesses"s
```

<a id="sym-1782257"></a>

## Catch::TAPReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14481 · prototype

```
void Catch::TAPReporter::testRunStarting(TestRunInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780512)

<a id="sym-1782258"></a>

## Catch::TAPReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14483 · prototype

```
void Catch::TAPReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780513)

<a id="sym-1782259"></a>

## Catch::TAPReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14485 · prototype

```
void Catch::TAPReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780514)

<a id="sym-1782260"></a>

## Catch::TAPReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14487 · prototype

```
void Catch::TAPReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780515)

<a id="sym-1782261"></a>

## Catch::TeamCityReporter::TeamCityReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14513 · function

```
Catch::TeamCityReporter::TeamCityReporter(ReporterConfig && _config)
```

AST · строки 14513–14518

```
14514 Инициализирует — : StreamingReporterBase( CATCH_MOVE(_config) )
14516 Записывает в m_preferences.shouldRedirectStdOut значение true
14517 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1782262"></a>

## Catch::TeamCityReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14522 · function

```
std::string Catch::TeamCityReporter::getDescription()
```

AST · строки 14522–14525

```
14523 Объявляет — using namespace std::string_literals;
14524 Возвращает "Reports test results as TeamCity service messages"s
```

<a id="sym-1782263"></a>

## Catch::TeamCityReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14527 · prototype

```
void Catch::TeamCityReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780519)

<a id="sym-1782264"></a>

## Catch::TeamCityReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14528 · prototype

```
void Catch::TeamCityReporter::testRunEnded(TestRunStats const & runStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780520)

<a id="sym-1782265"></a>

## Catch::TeamCityReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14531 · prototype

```
void Catch::TeamCityReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780521)

<a id="sym-1782266"></a>

## Catch::TeamCityReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14533 · function

```
void Catch::TeamCityReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 14533–14536

```
14534 Записывает в m_headerPrintedForThisSection значение false
14535 Вызывает StreamingReporterBase::sectionStarting( sectionInfo )
```

<a id="sym-1782267"></a>

## Catch::TeamCityReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14538 · prototype

```
void Catch::TeamCityReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780522)

<a id="sym-1782268"></a>

## Catch::TeamCityReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14540 · prototype

```
void Catch::TeamCityReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780523)

<a id="sym-1782269"></a>

## Catch::TeamCityReporter::printSectionHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14543 · prototype

```
void Catch::TeamCityReporter::printSectionHeader(std::ostream & os)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780524)

<a id="sym-1782270"></a>

## Catch::XmlReporter::XmlReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14567 · prototype

```
Catch::XmlReporter::XmlReporter(ReporterConfig && _config)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780525)

<a id="sym-1782271"></a>

## Catch::XmlReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14571 · prototype

```
std::string Catch::XmlReporter::getDescription()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780527)

<a id="sym-1782272"></a>

## Catch::XmlReporter::getStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14573 · prototype

```
std::string Catch::XmlReporter::getStylesheetRef() const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780528)

<a id="sym-1782273"></a>

## Catch::XmlReporter::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14575 · prototype

```
void Catch::XmlReporter::writeSourceInfo(SourceLineInfo const & sourceInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780529)

<a id="sym-1782274"></a>

## Catch::XmlReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14579 · prototype

```
void Catch::XmlReporter::testRunStarting(TestRunInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780530)

<a id="sym-1782275"></a>

## Catch::XmlReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14581 · prototype

```
void Catch::XmlReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780531)

<a id="sym-1782276"></a>

## Catch::XmlReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14583 · prototype

```
void Catch::XmlReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780532)

<a id="sym-1782277"></a>

## Catch::XmlReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14585 · prototype

```
void Catch::XmlReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780533)

<a id="sym-1782278"></a>

## Catch::XmlReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14587 · prototype

```
void Catch::XmlReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780534)

<a id="sym-1782279"></a>

## Catch::XmlReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14589 · prototype

```
void Catch::XmlReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780535)

<a id="sym-1782280"></a>

## Catch::XmlReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14591 · prototype

```
void Catch::XmlReporter::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780536)

<a id="sym-1782281"></a>

## Catch::XmlReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14593 · prototype

```
void Catch::XmlReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780537)

<a id="sym-1782282"></a>

## Catch::XmlReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14594 · prototype

```
void Catch::XmlReporter::benchmarkStarting(BenchmarkInfo const &)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780538)

<a id="sym-1782283"></a>

## Catch::XmlReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14595 · prototype

```
void Catch::XmlReporter::benchmarkEnded(BenchmarkStats<> const &)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780539)

<a id="sym-1782284"></a>

## Catch::XmlReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14596 · prototype

```
void Catch::XmlReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780540)

<a id="sym-1782285"></a>

## Catch::XmlReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14598 · prototype

```
void Catch::XmlReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780541)

<a id="sym-1782286"></a>

## Catch::XmlReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14599 · prototype

```
void Catch::XmlReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780542)

<a id="sym-1782287"></a>

## Catch::XmlReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14600 · prototype

```
void Catch::XmlReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780543)

<a id="sym-1782288"></a>

## Catch::XmlReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 14601 · prototype

```
void Catch::XmlReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780544)

<a id="sym-1782289"></a>

## Catch::Benchmark::Benchmark::Benchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 40 · function

```
Catch::Benchmark::Benchmark::Benchmark(std::string && benchmarkName)
```

AST · строки 40–41

```
41 Инициализирует — : name(CATCH_MOVE(benchmarkName))
41 Пустое тело функции.
```

<a id="sym-1782290"></a>

## Catch::Benchmark::Benchmark::Benchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 44 · function

```
Catch::Benchmark::Benchmark::Benchmark(std::string && benchmarkName,FUN && func)
```

AST · строки 44–45

```
45 Инициализирует — : fun(CATCH_MOVE(func)), name(CATCH_MOVE(benchmarkName))
45 Пустое тело функции.
```

<a id="sym-1782291"></a>

## Catch::Benchmark::Benchmark::prepare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 48 · function

```
ExecutionPlan Catch::Benchmark::Benchmark::prepare(const IConfig & cfg,Environment env)
```

AST · строки 48–54

```
49 Объявляет — auto min_time = env.clock_resolution.mean * Detail::minimum_ticks;
50 Объявляет — auto run_time = std::max(min_time, std::chrono::duration_cast<decltype(min_time)>(cfg.benchmarkWarmupTime()));
51 Объявляет — auto&& test = Detail::run_for_at_least<Clock>(std::chrono::duration_cast<IDuration>(run_time), 1, fun);
52 Объявляет — int new_iters = static_cast<int>(std::ceil(min_time * test.iterations / test.elapsed));
53 Возвращает { new_iters, test.elapsed / test.iterations * new_iters * cfg.benchmarkSamples(), CATCH_MOVE(fun), std::chrono::duration_cast<FDuration>(cfg.benchmarkWarmupTime()), Detail::warmup_iterations }
```

<a id="sym-1782292"></a>

## Catch::Benchmark::Benchmark::run

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 57 · function

```
void Catch::Benchmark::Benchmark::run()
```

AST с фрагментами · строки 57–95

```
58 Операция — static_assert( Clock::is_steady, "Benchmarking clock should be steady" );
60 Объявляет — auto const* cfg = getCurrentContext().getConfig();
62 Объявляет — auto env = Detail::measure_environment<Clock>();
64 Вызывает getResultCapture().benchmarkPreparing(name)
65 Операция — CATCH_TRY{ auto plan = user_code([&] { return prepare<Clock>(*cfg, env); })
70 Объявляет — BenchmarkInfo info { CATCH_MOVE(name), plan.estimated_duration.count(), plan.iterations_per_sample, cfg->benchmarkSamples(), cfg->benchmarkResamples(), env.clock_resolution.mean.count(), env.clock_cost.mean.count() };
80 Вызывает getResultCapture().benchmarkStarting(info)
82 Объявляет — auto samples = user_code([&] { return plan.template run<Clock>(*cfg, env); });
86 Объявляет — auto analysis = Detail::analyse(*cfg, samples.data(), samples.data() + samples.size());
87 Объявляет — BenchmarkStats<> stats{ CATCH_MOVE(info), CATCH_MOVE(analysis.samples), analysis.mean, analysis.standard_deviation, analysis.outliers, analysis.outlier_variance };
88 Вызывает getResultCapture().benchmarkEnded(stats)
```

<a id="sym-1782293"></a>

## Catch::Benchmark::Benchmark::run::__anonc9f989010102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 66 · function

```
Catch::Benchmark::Benchmark::run::__anonc9f989010102
```

Лямбда AST · строки 66–68

```
66 Захват лямбды — [&]
67 Возвращает prepare<Clock>(*cfg, env)
```

<a id="sym-1782294"></a>

## Catch::Benchmark::Benchmark::run::__anonc9f989010202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 82 · function

```
Catch::Benchmark::Benchmark::run::__anonc9f989010202
```

Лямбда AST · строки 82–84

```
82 Захват лямбды — [&]
83 Возвращает plan.template run<Clock>(*cfg, env)
```

<a id="sym-1782295"></a>

## Catch::Benchmark::Benchmark::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 99 · function

```
Benchmark & Catch::Benchmark::Benchmark::operator =(Fun func)
```

Границы Ctags · строки 99–106

```
100 Объявляет — auto const* cfg = getCurrentContext().getConfig();
101 Если (!cfg->skipBenchmarks())
102   Записывает в fun значение Detail::BenchmarkFunction(func)
103   Вызывает run()
105 Возвращает *this
```

<a id="sym-1782296"></a>

## Catch::Benchmark::Benchmark::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_benchmark.hpp, строка 108 · function

```
Catch::Benchmark::Benchmark::operator bool()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 108–110

```
109 Возвращает true
```

<a id="sym-1782297"></a>

## Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.cpp, строка 14 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782298"></a>

## Catch::Benchmark::Detail::ChronometerConcept::start

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 22 · prototype

```
void Catch::Benchmark::Detail::ChronometerConcept::start()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782299"></a>

## Catch::Benchmark::Detail::ChronometerConcept::finish

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 23 · prototype

```
void Catch::Benchmark::Detail::ChronometerConcept::finish()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782300"></a>

## Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 24 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1782301"></a>

## Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 26 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782302"></a>

## Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 27 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept(ChronometerConcept const &)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782303"></a>

## Catch::Benchmark::Detail::ChronometerConcept::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 28 · prototype

```
ChronometerConcept & Catch::Benchmark::Detail::ChronometerConcept::operator =(ChronometerConcept const &)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1782304"></a>

## Catch::Benchmark::Detail::ChronometerModel::start

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 32 · function

```
void Catch::Benchmark::Detail::ChronometerModel::start()
```

AST · строки 32–32

```
32 Записывает в started значение Clock::now()
```

<a id="sym-1782305"></a>

## Catch::Benchmark::Detail::ChronometerModel::finish

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 33 · function

```
void Catch::Benchmark::Detail::ChronometerModel::finish()
```

AST · строки 33–33

```
33 Записывает в finished значение Clock::now()
```

<a id="sym-1782306"></a>

## Catch::Benchmark::Detail::ChronometerModel::elapsed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 35 · function

```
IDuration Catch::Benchmark::Detail::ChronometerModel::elapsed() const
```

AST · строки 35–38

```
36 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>( finished - started )
```

<a id="sym-1782307"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 48 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun)
```

AST · строки 48–48

```
48 Вызывает measure(CATCH_FORWARD(fun), is_callable<Fun(int)>())
```

<a id="sym-1782308"></a>

## Catch::Benchmark::Chronometer::runs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 50 · function

```
int Catch::Benchmark::Chronometer::runs() const
```

AST · строки 50–50

```
50 Возвращает repeats
```

<a id="sym-1782309"></a>

## Catch::Benchmark::Chronometer::Chronometer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 52 · function

```
Catch::Benchmark::Chronometer::Chronometer(Detail::ChronometerConcept & meter,int repeats_)
```

AST · строки 52–54

```
53 Инициализирует — : impl(&meter) , repeats(repeats_)
54 Пустое тело функции.
```

<a id="sym-1782310"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 58 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun,std::false_type)
```

AST · строки 58–60

```
59 Вызывает measure([&fun](int) { return fun(); }, std::true_type())
```

<a id="sym-1782311"></a>

## Catch::Benchmark::Chronometer::measure::__anone0d3db1c0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 59 · function

```
Catch::Benchmark::Chronometer::measure::__anone0d3db1c0102(int)
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — [&fun]
59 Возвращает fun()
```

<a id="sym-1782312"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_chronometer.hpp, строка 63 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun,std::true_type)
```

AST · строки 63–69

```
64 Вызывает Detail::optimizer_barrier()
65 Вызывает impl->start()
66 Цикл — for (int i = 0; i < repeats; ++i)
66   Вызывает invoke_deoptimized(fun, i)
67 Вызывает impl->finish()
68 Вызывает Detail::optimizer_barrier()
```

<a id="sym-1782313"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 23 · prototype

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782314"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 25 · function

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage(const ObjectStorage & other)
```

AST · строки 25–28

```
27 Операция — new(&data) T(other.stored_object())
```

<a id="sym-1782315"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 30 · function

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage(ObjectStorage && other)
```

AST · строки 30–33

```
32 Операция — new(data) T(CATCH_MOVE(other.stored_object()))
```

<a id="sym-1782316"></a>

## Catch::Benchmark::Detail::ObjectStorage::~ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 35 · function

```
Catch::Benchmark::Detail::ObjectStorage::~ObjectStorage()
```

AST · строки 35–35

```
35 Вызывает destruct_on_exit<T>()
```

<a id="sym-1782317"></a>

## Catch::Benchmark::Detail::ObjectStorage::construct

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 38 · function

```
void Catch::Benchmark::Detail::ObjectStorage::construct(Args &&...args)
```

AST · строки 38–41

```
40 Операция — new (data) T(CATCH_FORWARD(args)...)
```

<a id="sym-1782318"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 44 · function

```
std::enable_if_t<AllowManualDestruction> Catch::Benchmark::Detail::ObjectStorage::destruct()
```

AST · строки 44–47

```
46 Вызывает stored_object().~T()
```

<a id="sym-1782319"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 52 · function

```
void Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit(std::enable_if_t<Destruct,U> * =nullptr)
```

Границы Ctags · строки 52–52

```
52 Вызывает destruct<true>()
```

<a id="sym-1782320"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 55 · function

```
void Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit(std::enable_if_t<!Destruct,U> * =nullptr)
```

Границы Ctags · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1782321"></a>

## Catch::Benchmark::Detail::ObjectStorage::stored_object

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 61 · function

```
T & Catch::Benchmark::Detail::ObjectStorage::stored_object()
```

Границы Ctags · строки 61–61

```
61 Возвращает *reinterpret_cast<T*>( data )
```

<a id="sym-1782322"></a>

## Catch::Benchmark::Detail::ObjectStorage::stored_object

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_constructor.hpp, строка 63 · function

```
T const & Catch::Benchmark::Detail::ObjectStorage::stored_object() const
```

Границы Ctags · строки 63–65

```
64 Возвращает *reinterpret_cast<T const*>( data )
```

<a id="sym-1782323"></a>

## Catch::Benchmark::ExecutionPlan::run

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_execution_plan.hpp, строка 32 · function

```
std::vector<FDuration> Catch::Benchmark::ExecutionPlan::run(const IConfig & cfg,Environment env) const
```

AST · строки 32–53

```
34 Вызывает Detail::run_for_at_least<Clock>( std::chrono::duration_cast<IDuration>( warmup_time ), warmup_iterations, Detail::repeat( []() { return Clock::now(); } ) )
40 Объявляет — std::vector<FDuration> times;
41 Объявляет — const auto num_samples = cfg.benchmarkSamples();
42 Вызывает times.reserve( num_samples )
43 Цикл — for ( size_t i = 0; i < num_samples; ++i )
44   Объявляет — Detail::ChronometerModel<Clock> model;
45   Вызывает this->benchmark( Chronometer( model, iterations_per_sample ) )
46   Объявляет — auto sample_time = model.elapsed() - env.clock_cost.mean;
47   Если ( sample_time < FDuration::zero() )
48     Записывает в sample_time значение FDuration::zero()
50   Вызывает times.push_back(sample_time / iterations_per_sample)
52 Возвращает times
```

<a id="sym-1782324"></a>

## Catch::Benchmark::ExecutionPlan::run::__anon559855740102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_execution_plan.hpp, строка 37 · function

```
Catch::Benchmark::ExecutionPlan::run::__anon559855740102()
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает Clock::now()
```

<a id="sym-1782325"></a>

## Catch::Benchmark::keep_memory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 25 · function

```
void Catch::Benchmark::keep_memory(T * p)
```

AST · строки 25–27

```
26 Операция — asm volatile("" : : "g"(p) : "memory")
```

<a id="sym-1782326"></a>

## Catch::Benchmark::keep_memory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 28 · function

```
void Catch::Benchmark::keep_memory()
```

AST · строки 28–30

```
29 Операция — asm volatile("" : : : "memory")
```

<a id="sym-1782327"></a>

## Catch::Benchmark::Detail::optimizer_barrier

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 33 · function

```
void Catch::Benchmark::Detail::optimizer_barrier()
```

Передаёт управление keep_memory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает keep_memory()
```

<a id="sym-1782328"></a>

## Catch::Benchmark::deoptimize_value

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 62 · function

```
void Catch::Benchmark::deoptimize_value(T && x)
```

Передаёт управление keep_memory с аргументами &x. Сам вызов записан как отдельная инструкция.

AST · строки 62–64

```
63 Вызывает keep_memory(&x)
```

<a id="sym-1782329"></a>

## Catch::Benchmark::invoke_deoptimized

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 67 · function

```
std::enable_if_t<!std::is_same<void,decltype(fn (args...)) >::value> Catch::Benchmark::invoke_deoptimized(Fn && fn,Args &&...args)
```

AST · строки 67–69

```
68 Вызывает deoptimize_value(CATCH_FORWARD(fn) (CATCH_FORWARD(args)...))
```

<a id="sym-1782330"></a>

## Catch::Benchmark::invoke_deoptimized

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_optimizer.hpp, строка 72 · function

```
std::enable_if_t<std::is_same<void,decltype(fn (args...)) >::value> Catch::Benchmark::invoke_deoptimized(Fn && fn,Args &&...args)
```

AST · строки 72–74

```
73 Вызывает CATCH_FORWARD((fn)) (CATCH_FORWARD(args)...)
```

<a id="sym-1782331"></a>

## Catch::Benchmark::OutlierClassification::total

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/catch_outlier_classification.hpp, строка 22 · function

```
int Catch::Benchmark::OutlierClassification::total() const
```

AST · строки 22–24

```
23 Возвращает low_severe + low_mild + high_mild + high_severe
```

<a id="sym-1782332"></a>

## Catch::Benchmark::Detail::analyse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_analyse.cpp, строка 22 · function

```
SampleAnalysis Catch::Benchmark::Detail::analyse(const IConfig & cfg,FDuration * first,FDuration * last)
```

AST · строки 22–82

```
23 Если (!cfg.benchmarkNoAnalysis())
24   Объявляет — std::vector<double> samples;
25   Вызывает samples.reserve(static_cast<size_t>(last - first))
26   Цикл — for (auto current = first; current != last; ++current)
27     Вызывает samples.push_back( current->count() )
30   Объявляет — auto analysis = Catch::Benchmark::Detail::analyse_samples( cfg.benchmarkConfidenceInterval(), cfg.benchmarkResamples(), samples.data(), samples.data() + samples.size() );
35   Объявляет — auto outliers = Catch::Benchmark::Detail::classify_outliers( samples.data(), samples.data() + samples.size() );
38   Объявляет — auto wrap_estimate = [](Estimate<double> e) { return Estimate<FDuration> { FDuration(e.point), FDuration(e.lower_bound), FDuration(e.upper_bound), e.confidence_interval, }; };
46   Объявляет — std::vector<FDuration> samples2;
47   Вызывает samples2.reserve(samples.size())
48   Перебор — for (auto s : samples)
49     Вызывает samples2.push_back( FDuration( s ) )
52   Возвращает { CATCH_MOVE(samples2), wrap_estimate(analysis.mean), wrap_estimate(analysis.standard_deviation), outliers, analysis.outlier_variance, }
59 Иначе
60   Объявляет — std::vector<FDuration> samples;
61   Вызывает samples.reserve(static_cast<size_t>(last - first))
63   Объявляет — FDuration mean = FDuration(0);
64   Объявляет — int i = 0;
65   Цикл — for (auto it = first; it < last; ++it, ++i)
66     Вызывает samples.push_back(*it)
67     Обновляет mean операцией += с *it
69   Обновляет mean операцией /= с i
71   Возвращает SampleAnalysis{ CATCH_MOVE(samples), Estimate<FDuration>{ mean, mean, mean, 0.0 }, Estimate<FDuration>{ FDuration( 0 ), FDuration( 0 ), FDuration( 0 ), 0.0 }, OutlierClassification{}, 0.0 }
```

<a id="sym-1782333"></a>

## Catch::Benchmark::Detail::analyse::__anonff5026600102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_analyse.cpp, строка 38 · function

```
Catch::Benchmark::Detail::analyse::__anonff5026600102(Estimate<double> e)
```

Лямбда AST · строки 38–45

```
38 Захват лямбды — []
39 Возвращает Estimate<FDuration> { FDuration(e.point), FDuration(e.lower_bound), FDuration(e.upper_bound), e.confidence_interval, }
```

<a id="sym-1782334"></a>

## Catch::Benchmark::Detail::analyse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_analyse.hpp, строка 22 · prototype

```
SampleAnalysis Catch::Benchmark::Detail::analyse(const IConfig & cfg,FDuration * first,FDuration * last)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782332)

<a id="sym-1782335"></a>

## Catch::Benchmark::Detail::do_nothing::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.cpp, строка 15 · function

```
void Catch::Benchmark::Detail::do_nothing::operator ()() const
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1782336"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.cpp, строка 18 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782337"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.cpp, строка 19 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction()
```

AST · строки 19–20

```
19 Инициализирует — : f( new model<do_nothing>{ {} } )
20 Пустое тело функции.
```

<a id="sym-1782338"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::call

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 36 · prototype

```
void Catch::Benchmark::Detail::BenchmarkFunction::callable::call(Chronometer meter) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782339"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 37 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1782340"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::callable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 39 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::callable()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782341"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::callable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 40 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::callable(callable &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782342"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 41 · prototype

```
callable & Catch::Benchmark::Detail::BenchmarkFunction::callable::operator =(callable &&)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1782343"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::model

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 45 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::model::model(Fun && fun_)
```

AST · строки 45–45

```
45 Инициализирует — : fun(CATCH_MOVE(fun_))
45 Пустое тело функции.
```

<a id="sym-1782344"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::model

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 46 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::model::model(Fun const & fun_)
```

AST · строки 46–46

```
46 Инициализирует — : fun(fun_)
46 Пустое тело функции.
```

<a id="sym-1782345"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 48 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter) const
```

AST · строки 48–50

```
49 Вызывает call(meter, is_callable<Fun(Chronometer)>())
```

<a id="sym-1782346"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 51 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter,std::true_type) const
```

Передаёт управление fun с аргументами meter. Сам вызов записан как отдельная инструкция.

AST · строки 51–53

```
52 Вызывает fun(meter)
```

<a id="sym-1782347"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 54 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter,std::false_type) const
```

Передаёт управление meter.measure с аргументами fun. Сам вызов записан как отдельная инструкция.

AST · строки 54–56

```
55 Вызывает meter.measure(fun)
```

<a id="sym-1782348"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 62 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782337)

<a id="sym-1782349"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 66 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction(Fun && fun)
```

AST · строки 66–67

```
67 Инициализирует — : f(new model<std::decay_t<Fun>>(CATCH_FORWARD(fun)))
67 Пустое тело функции.
```

<a id="sym-1782350"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 69 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction(BenchmarkFunction && that)
```

AST · строки 69–70

```
69 Инициализирует — : f( CATCH_MOVE( that.f ) )
70 Пустое тело функции.
```

<a id="sym-1782351"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 73 · function

```
BenchmarkFunction & Catch::Benchmark::Detail::BenchmarkFunction::operator =(BenchmarkFunction && that)
```

AST · строки 73–76

```
74 Записывает в f значение CATCH_MOVE( that.f )
75 Возвращает *this
```

<a id="sym-1782352"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_benchmark_function.hpp, строка 78 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::operator ()(Chronometer meter) const
```

Передаёт управление f->call с аргументами meter. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает f->call(meter)
```

<a id="sym-1782353"></a>

## Catch::Benchmark::Detail::CompleteInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_complete_invoke.hpp, строка 30 · function

```
Result Catch::Benchmark::Detail::CompleteInvoker::invoke(Fun && fun,Args &&...args)
```

AST · строки 30–32

```
31 Возвращает CATCH_FORWARD(fun)(CATCH_FORWARD(args)...)
```

<a id="sym-1782354"></a>

## Catch::Benchmark::Detail::CompleteInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_complete_invoke.hpp, строка 37 · function

```
CompleteType_t<void> Catch::Benchmark::Detail::CompleteInvoker::invoke(Fun && fun,Args &&...args)
```

AST · строки 37–40

```
38 Вызывает CATCH_FORWARD(fun)(CATCH_FORWARD(args)...)
39 Возвращает {}
```

<a id="sym-1782355"></a>

## Catch::Benchmark::Detail::complete_invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_complete_invoke.hpp, строка 45 · function

```
CompleteType_t<FunctionReturnType<Fun,Args...>> Catch::Benchmark::Detail::complete_invoke(Fun && fun,Args &&...args)
```

AST · строки 45–47

```
46 Возвращает CompleteInvoker<FunctionReturnType<Fun, Args...>>::invoke(CATCH_FORWARD(fun), CATCH_FORWARD(args)...)
```

<a id="sym-1782356"></a>

## Catch::Benchmark::user_code

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_complete_invoke.hpp, строка 52 · function

```
Detail::CompleteType_t<FunctionReturnType<Fun>> Catch::Benchmark::user_code(Fun && fun)
```

AST · строки 52–54

```
53 Возвращает Detail::complete_invoke(CATCH_FORWARD(fun))
```

<a id="sym-1782357"></a>

## Catch::Benchmark::Detail::resolution

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 28 · function

```
std::vector<double> Catch::Benchmark::Detail::resolution(int k)
```

AST · строки 28–45

```
29 Объявляет — const size_t points = static_cast<size_t>( k + 1 );
32 Объявляет — std::vector<TimePoint<Clock>> times(points);
33 Перебор — for ( auto& time : times )
34   Записывает в time значение Clock::now()
37 Объявляет — std::vector<double> deltas;
38 Вызывает deltas.reserve(static_cast<size_t>(k))
39 Цикл — for ( size_t idx = 1; idx < points; ++idx )
40   Вызывает deltas.push_back( static_cast<double>( ( times[idx] - times[idx - 1] ).count() ) )
44 Возвращает deltas
```

<a id="sym-1782358"></a>

## Catch::Benchmark::Detail::warmup

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 58 · function

```
int Catch::Benchmark::Detail::warmup()
```

AST · строки 58–61

```
59 Возвращает run_for_at_least<Clock>(warmup_time, warmup_seed, &resolution<Clock>) .iterations
```

<a id="sym-1782359"></a>

## Catch::Benchmark::Detail::estimate_clock_resolution

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 63 · function

```
EnvironmentEstimate Catch::Benchmark::Detail::estimate_clock_resolution(int iterations)
```

AST · строки 63–70

```
64 Объявляет — auto r = run_for_at_least<Clock>(clock_resolution_estimation_time, iterations, &resolution<Clock>) .result;
66 Возвращает { FDuration(mean(r.data(), r.data() + r.size())), classify_outliers(r.data(), r.data() + r.size()), }
```

<a id="sym-1782360"></a>

## Catch::Benchmark::Detail::estimate_clock_cost

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 72 · function

```
EnvironmentEstimate Catch::Benchmark::Detail::estimate_clock_cost(FDuration resolution)
```

AST · строки 72–99

```
73 Объявляет — auto time_limit = (std::min)( resolution * clock_cost_estimation_tick_limit, FDuration(clock_cost_estimation_time_limit));
76 Объявляет — auto time_clock = [](int k) { return Detail::measure<Clock>([k] { for (int i = 0; i < k; ++i) { volatile auto ignored = Clock::now(); (void)ignored; } }).elapsed; };
84 Вызывает time_clock(1)
85 Объявляет — int iters = clock_cost_estimation_iterations;
86 Объявляет — auto&& r = run_for_at_least<Clock>(clock_cost_estimation_time, iters, time_clock);
87 Объявляет — std::vector<double> times;
88 Объявляет — int nsamples = static_cast<int>(std::ceil(time_limit / r.elapsed));
89 Вызывает times.reserve(static_cast<size_t>(nsamples))
90 Цикл — for ( int s = 0; s < nsamples; ++s )
91   Вызывает times.push_back( static_cast<double>( ( time_clock( r.iterations ) / r.iterations ) .count() ) )
95 Возвращает { FDuration(mean(times.data(), times.data() + times.size())), classify_outliers(times.data(), times.data() + times.size()), }
```

<a id="sym-1782361"></a>

## Catch::Benchmark::Detail::estimate_clock_cost::__anon6561b7df0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 76 · function

```
Catch::Benchmark::Detail::estimate_clock_cost::__anon6561b7df0102(int k)
```

Лямбда AST · строки 76–83

```
76 Захват лямбды — []
77 Возвращает Detail::measure<Clock>([k] { for (int i = 0; i < k; ++i) { volatile auto ignored = Clock::now(); (void)ignored; } }).elapsed
```

<a id="sym-1782362"></a>

## Catch::Benchmark::Detail::estimate_clock_cost::__anon6561b7df0102::__anon6561b7df0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 77 · function

```
Catch::Benchmark::Detail::estimate_clock_cost::__anon6561b7df0102::__anon6561b7df0202
```

Лямбда AST · строки 77–82

```
77 Захват лямбды — [k]
78 Цикл — for (int i = 0; i < k; ++i)
79   Объявляет — volatile auto ignored = Clock::now();
80   Операция — (void)ignored
```

<a id="sym-1782363"></a>

## Catch::Benchmark::Detail::measure_environment

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_estimate_clock.hpp, строка 102 · function

```
Environment Catch::Benchmark::Detail::measure_environment()
```

AST · строки 102–121

```
103 Ветка препроцессора — #if defined(__clang__)
104   Операция — # pragma clang diagnostic push
105   Операция — # pragma clang diagnostic ignored "-Wexit-time-destructors"
107 Объявляет — static Catch::Detail::unique_ptr<Environment> env;
108 Ветка препроцессора — #if defined(__clang__)
109   Операция — # pragma clang diagnostic pop
111 Если (env)
112   Возвращает *env
115 Объявляет — auto iters = Detail::warmup<Clock>();
116 Объявляет — auto resolution = Detail::estimate_clock_resolution<Clock>(iters);
117 Объявляет — auto cost = Detail::estimate_clock_cost<Clock>(resolution.mean);
119 Записывает в env значение Catch::Detail::make_unique<Environment>( Environment{resolution, cost} )
120 Возвращает *env
```

<a id="sym-1782364"></a>

## Catch::Benchmark::Detail::measure

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_measure.hpp, строка 21 · function

```
TimingOf<Fun,Args...> Catch::Benchmark::Detail::measure(Fun && fun,Args &&...args)
```

AST · строки 21–27

```
22 Объявляет — auto start = Clock::now();
23 Объявляет — auto&& r = Detail::complete_invoke(CATCH_FORWARD(fun), CATCH_FORWARD(args)...);
24 Объявляет — auto end = Clock::now();
25 Объявляет — auto delta = end - start;
26 Возвращает { delta, CATCH_FORWARD(r), 1 }
```

<a id="sym-1782365"></a>

## Catch::Benchmark::Detail::repeater::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_repeat.hpp, строка 21 · function

```
void Catch::Benchmark::Detail::repeater::operator ()(int k) const
```

AST · строки 21–25

```
22 Цикл — for (int i = 0; i < k; ++i)
23   Вызывает fun()
```

<a id="sym-1782366"></a>

## Catch::Benchmark::Detail::repeat

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_repeat.hpp, строка 29 · function

```
repeater<std::decay_t<Fun>> Catch::Benchmark::Detail::repeat(Fun && fun)
```

AST · строки 29–31

```
30 Возвращает { CATCH_FORWARD(fun) }
```

<a id="sym-1782367"></a>

## Catch::Benchmark::Detail::optimized_away_error::what

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.cpp, строка 18 · prototype

```
const char * Catch::Benchmark::Detail::optimized_away_error::what() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779416) · [вариант 2](symbols-1783.md#sym-1782368)

<a id="sym-1782368"></a>

## Catch::Benchmark::Detail::optimized_away_error::what

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.cpp, строка 21 · function

```
const char * Catch::Benchmark::Detail::optimized_away_error::what() const
```

AST · строки 21–23

```
22 Возвращает "could not measure benchmark, maybe it was optimized away"
```

<a id="sym-1782369"></a>

## Catch::Benchmark::Detail::throw_optimized_away_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.cpp, строка 25 · function

```
void Catch::Benchmark::Detail::throw_optimized_away_error()
```

Передаёт управление Catch::throw_exception с аргументами optimized_away_error{}. Сам вызов записан как отдельная инструкция.

AST · строки 25–27

```
26 Вызывает Catch::throw_exception(optimized_away_error{})
```

<a id="sym-1782370"></a>

## Catch::Benchmark::Detail::measure_one

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.hpp, строка 27 · function

```
TimingOf<Fun,int> Catch::Benchmark::Detail::measure_one(Fun && fun,int iters,std::false_type)
```

AST · строки 27–29

```
28 Возвращает Detail::measure<Clock>(fun, iters)
```

<a id="sym-1782371"></a>

## Catch::Benchmark::Detail::measure_one

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.hpp, строка 31 · function

```
TimingOf<Fun,Chronometer> Catch::Benchmark::Detail::measure_one(Fun && fun,int iters,std::true_type)
```

AST · строки 31–36

```
32 Объявляет — Detail::ChronometerModel<Clock> meter;
33 Объявляет — auto&& result = Detail::complete_invoke(fun, Chronometer(meter, iters));
35 Возвращает { meter.elapsed(), CATCH_MOVE(result), iters }
```

<a id="sym-1782372"></a>

## Catch::Benchmark::Detail::throw_optimized_away_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.hpp, строка 43 · prototype

```
void Catch::Benchmark::Detail::throw_optimized_away_error()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782369)

<a id="sym-1782373"></a>

## Catch::Benchmark::Detail::run_for_at_least

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_run_for_at_least.hpp, строка 47 · function

```
TimingOf<Fun,run_for_at_least_argument_t<Clock,Fun>> Catch::Benchmark::Detail::run_for_at_least(IDuration how_long,const int initial_iterations,Fun && fun)
```

AST · строки 47–60

```
50 Объявляет — auto iters = initial_iterations;
51 Цикл с условием — while (iters < (1 << 30))
52   Объявляет — auto&& Timing = measure_one<Clock>(fun, iters, is_callable<Fun(Chronometer)>());
54   Если (Timing.elapsed >= how_long)
55     Возвращает { Timing.elapsed, CATCH_MOVE(Timing.result), iters }
57   Обновляет iters операцией *= с 2
59 Вызывает throw_optimized_away_error()
```

<a id="sym-1782374"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::resample

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 36 · function

```
sample Catch::Benchmark::Detail::__anone1c602c20111::resample(URng & rng,unsigned int resamples,double const * first,double const * last,Estimator & estimator)
```

AST · строки 36–59

```
41 Объявляет — auto n = static_cast<size_t>( last - first );
42 Объявляет — Catch::uniform_integer_distribution<size_t> dist( 0, n - 1 );
44 Объявляет — sample out;
45 Вызывает out.reserve( resamples )
46 Объявляет — std::vector<double> resampled;
47 Вызывает resampled.reserve( n )
48 Цикл — for ( size_t i = 0; i < resamples; ++i )
49   Вызывает resampled.clear()
50   Цикл — for ( size_t s = 0; s < n; ++s )
51     Вызывает resampled.push_back( first[dist( rng )] )
53   Объявляет — const auto estimate = estimator( resampled.data(), resampled.data() + resampled.size() );
55   Вызывает out.push_back( estimate )
57 Вызывает std::sort( out.begin(), out.end() )
58 Возвращает out
```

<a id="sym-1782375"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 61 · function

```
double Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance(Estimate<double> mean,Estimate<double> stddev,int n)
```

AST · строки 61–92

```
64 Объявляет — double sb = stddev.point;
65 Объявляет — double mn = mean.point / n;
66 Объявляет — double mg_min = mn / 2.;
67 Объявляет — double sg = (std::min)( mg_min / 4., sb / std::sqrt( n ) );
68 Объявляет — double sg2 = sg * sg;
69 Объявляет — double sb2 = sb * sb;
71 Объявляет — auto c_max = [n, mn, sb2, sg2]( double x ) -> double { double k = mn - x; double d = k * k; double nd = n * d; double k0 = -n * nd; double k1 = sb2 - n * sg2 + nd; double det = k1 * k1 - 4 * sg2 * k0; return static_cast<int>( -2. * k0 / ( k1 + std::sqrt( det ) ) ); };
82 Объявляет — auto var_out = [n, sb2, sg2]( double c ) { double nc = n - c; return ( nc / n ) * ( sb2 - nc * sg2 ); };
87 Возвращает (std::min)( var_out( 1 ), var_out( (std::min)( c_max( 0. ), c_max( mg_min ) ) ) ) / sb2
```

<a id="sym-1782376"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance::__anone1c602c20202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 71 · function

```
double Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance::__anone1c602c20202( double x )
```

Лямбда AST · строки 71–80

```
71 Захват лямбды — [n, mn, sb2, sg2]
72 Объявляет — double k = mn - x;
73 Объявляет — double d = k * k;
74 Объявляет — double nd = n * d;
75 Объявляет — double k0 = -n * nd;
76 Объявляет — double k1 = sb2 - n * sg2 + nd;
77 Объявляет — double det = k1 * k1 - 4 * sg2 * k0;
78 Возвращает static_cast<int>( -2. * k0 / ( k1 + std::sqrt( det ) ) )
```

<a id="sym-1782377"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance::__anone1c602c20302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 82 · function

```
Catch::Benchmark::Detail::__anone1c602c20111::outlier_variance::__anone1c602c20302( double c )
```

Лямбда AST · строки 82–85

```
82 Захват лямбды — [n, sb2, sg2]
83 Объявляет — double nc = n - c;
84 Возвращает ( nc / n ) * ( sb2 - nc * sg2 )
```

<a id="sym-1782378"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::erf_inv

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 94 · function

```
double Catch::Benchmark::Detail::__anone1c602c20111::erf_inv(double x)
```

AST · строки 94–168

```
97 Объявляет — double w, p;
99 Записывает в w значение -log( ( 1.0 - x ) * ( 1.0 + x ) )
101 Если ( w < 6.250000 )
102   Записывает в w значение w - 3.125000
103   Записывает в p значение -3.6444120640178196996e-21
104   Записывает в p значение -1.685059138182016589e-19 + p * w
105   Записывает в p значение 1.2858480715256400167e-18 + p * w
106   Записывает в p значение 1.115787767802518096e-17 + p * w
107   Записывает в p значение -1.333171662854620906e-16 + p * w
108   Записывает в p значение 2.0972767875968561637e-17 + p * w
109   Записывает в p значение 6.6376381343583238325e-15 + p * w
110   Записывает в p значение -4.0545662729752068639e-14 + p * w
111   Записывает в p значение -8.1519341976054721522e-14 + p * w
112   Записывает в p значение 2.6335093153082322977e-12 + p * w
113   Записывает в p значение -1.2975133253453532498e-11 + p * w
114   Записывает в p значение -5.4154120542946279317e-11 + p * w
115   Записывает в p значение 1.051212273321532285e-09 + p * w
116   Записывает в p значение -4.1126339803469836976e-09 + p * w
117   Записывает в p значение -2.9070369957882005086e-08 + p * w
118   Записывает в p значение 4.2347877827932403518e-07 + p * w
119   Записывает в p значение -1.3654692000834678645e-06 + p * w
120   Записывает в p значение -1.3882523362786468719e-05 + p * w
121   Записывает в p значение 0.0001867342080340571352 + p * w
122   Записывает в p значение -0.00074070253416626697512 + p * w
123   Записывает в p значение -0.0060336708714301490533 + p * w
124   Записывает в p значение 0.24015818242558961693 + p * w
125   Записывает в p значение 1.6536545626831027356 + p * w
126 Иначе
126   Если ( w < 16.000000 )
127     Записывает в w значение sqrt( w ) - 3.250000
128     Записывает в p значение 2.2137376921775787049e-09
129     Записывает в p значение 9.0756561938885390979e-08 + p * w
130     Записывает в p значение -2.7517406297064545428e-07 + p * w
131     Записывает в p значение 1.8239629214389227755e-08 + p * w
132     Записывает в p значение 1.5027403968909827627e-06 + p * w
133     Записывает в p значение -4.013867526981545969e-06 + p * w
134     Записывает в p значение 2.9234449089955446044e-06 + p * w
135     Записывает в p значение 1.2475304481671778723e-05 + p * w
136     Записывает в p значение -4.7318229009055733981e-05 + p * w
137     Записывает в p значение 6.8284851459573175448e-05 + p * w
138     Записывает в p значение 2.4031110387097893999e-05 + p * w
139     Записывает в p значение -0.0003550375203628474796 + p * w
140     Записывает в p значение 0.00095328937973738049703 + p * w
141     Записывает в p значение -0.0016882755560235047313 + p * w
142     Записывает в p значение 0.0024914420961078508066 + p * w
143     Записывает в p значение -0.0037512085075692412107 + p * w
144     Записывает в p значение 0.005370914553590063617 + p * w
145     Записывает в p значение 1.0052589676941592334 + p * w
146     Записывает в p значение 3.0838856104922207635 + p * w
147   Иначе
148     Записывает в w значение sqrt( w ) - 5.000000
149     Записывает в p значение -2.7109920616438573243e-11
150     Записывает в p значение -2.5556418169965252055e-10 + p * w
151     Записывает в p значение 1.5076572693500548083e-09 + p * w
152     Записывает в p значение -3.7894654401267369937e-09 + p * w
153     Записывает в p значение 7.6157012080783393804e-09 + p * w
154     Записывает в p значение -1.4960026627149240478e-08 + p * w
155     Записывает в p значение 2.9147953450901080826e-08 + p * w
156     Записывает в p значение -6.7711997758452339498e-08 + p * w
157     Записывает в p значение 2.2900482228026654717e-07 + p * w
158     Записывает в p значение -9.9298272942317002539e-07 + p * w
159     Записывает в p значение 4.5260625972231537039e-06 + p * w
160     Записывает в p значение -1.9681778105531670567e-05 + p * w
161     Записывает в p значение 7.5995277030017761139e-05 + p * w
162     Записывает в p значение -0.00021503011930044477347 + p * w
163     Записывает в p значение -0.00013871931833623122026 + p * w
164     Записывает в p значение 1.0103004648645343977 + p * w
165     Записывает в p значение 4.8499064014085844221 + p * w
167 Возвращает p * x
```

<a id="sym-1782379"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::standard_deviation

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 171 · function

```
double Catch::Benchmark::Detail::__anone1c602c20111::standard_deviation(double const * first,double const * last)
```

AST · строки 171–183

```
172 Объявляет — auto m = Catch::Benchmark::Detail::mean( first, last );
173 Объявляет — double variance = std::accumulate( first, last, 0., [m]( double a, double b ) { double diff = b - m; return a + diff * diff; } ) / static_cast<double>( last - first );
182 Возвращает std::sqrt( variance )
```

<a id="sym-1782380"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::standard_deviation::__anone1c602c20402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 177 · function

```
Catch::Benchmark::Detail::__anone1c602c20111::standard_deviation::__anone1c602c20402( double a, double b )
```

Лямбда AST · строки 177–180

```
177 Захват лямбды — [m]
178 Объявляет — double diff = b - m;
179 Возвращает a + diff * diff
```

<a id="sym-1782381"></a>

## Catch::Benchmark::Detail::__anone1c602c20111::jackknife

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 185 · function

```
sample Catch::Benchmark::Detail::__anone1c602c20111::jackknife(double (* estimator)(double const *,double const *),double * first,double * last)
```

AST · строки 185–199

```
189 Объявляет — const auto second = first + 1;
190 Объявляет — sample results;
191 Вызывает results.reserve( static_cast<size_t>( last - first ) )
193 Цикл — for ( auto it = first; it != last; ++it )
194   Вызывает std::iter_swap( it, first )
195   Вызывает results.push_back( estimator( second, last ) )
198 Возвращает results
```

<a id="sym-1782382"></a>

## Catch::Benchmark::Detail::weighted_average_quantile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 211 · function

```
double Catch::Benchmark::Detail::weighted_average_quantile(int k,int q,double * first,double * last)
```

AST · строки 211–227

```
215 Объявляет — auto count = last - first;
216 Объявляет — double idx = static_cast<double>((count - 1) * k) / static_cast<double>(q);
217 Объявляет — int j = static_cast<int>(idx);
218 Объявляет — double g = idx - j;
219 Вызывает std::nth_element(first, first + j, last)
220 Объявляет — auto xj = first[j];
221 Если ( Catch::Detail::directCompare( g, 0 ) )
222   Возвращает xj
225 Объявляет — auto xj1 = *std::min_element(first + (j + 1), last);
226 Возвращает xj + g * (xj1 - xj)
```

<a id="sym-1782383"></a>

## Catch::Benchmark::Detail::classify_outliers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 230 · function

```
OutlierClassification Catch::Benchmark::Detail::classify_outliers(double const * first,double const * last)
```

AST · строки 230–256

```
231 Объявляет — std::vector<double> copy( first, last );
233 Объявляет — auto q1 = weighted_average_quantile( 1, 4, copy.data(), copy.data() + copy.size() );
234 Объявляет — auto q3 = weighted_average_quantile( 3, 4, copy.data(), copy.data() + copy.size() );
235 Объявляет — auto iqr = q3 - q1;
236 Объявляет — auto los = q1 - ( iqr * 3. );
237 Объявляет — auto lom = q1 - ( iqr * 1.5 );
238 Объявляет — auto him = q3 + ( iqr * 1.5 );
239 Объявляет — auto his = q3 + ( iqr * 3. );
241 Объявляет — OutlierClassification o;
242 Цикл — for ( ; first != last; ++first )
243   Объявляет — const double t = *first;
244   Если ( t < los )
245     Операция — ++o.low_severe
246   Иначе
246     Если ( t < lom )
247       Операция — ++o.low_mild
248     Иначе
248       Если ( t > his )
249         Операция — ++o.high_severe
250       Иначе
250         Если ( t > him )
251           Операция — ++o.high_mild
253   Операция — ++o.samples_seen
255 Возвращает o
```

<a id="sym-1782384"></a>

## Catch::Benchmark::Detail::mean

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 258 · function

```
double Catch::Benchmark::Detail::mean(double const * first,double const * last)
```

AST · строки 258–266

```
259 Объявляет — auto count = last - first;
260 Объявляет — double sum = 0.;
261 Цикл с условием — while (first != last)
262   Обновляет sum операцией += с *first
263   Операция — ++first
265 Возвращает sum / static_cast<double>(count)
```

<a id="sym-1782385"></a>

## Catch::Benchmark::Detail::normal_cdf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 268 · function

```
double Catch::Benchmark::Detail::normal_cdf(double x)
```

AST · строки 268–270

```
269 Возвращает std::erfc( -x / std::sqrt( 2.0 ) ) / 2.0
```

<a id="sym-1782386"></a>

## Catch::Benchmark::Detail::erfc_inv

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 272 · function

```
double Catch::Benchmark::Detail::erfc_inv(double x)
```

Возвращает результат erf_inv с аргументами 1.0 - x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–274

```
273 Возвращает erf_inv(1.0 - x)
```

<a id="sym-1782387"></a>

## Catch::Benchmark::Detail::normal_quantile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 276 · function

```
double Catch::Benchmark::Detail::normal_quantile(double p)
```

AST · строки 276–290

```
277 Объявляет — static const double ROOT_TWO = std::sqrt(2.0);
279 Объявляет — double result = 0.0;
280 Вызывает assert(p >= 0 && p <= 1)
281 Если (p < 0 || p > 1)
282   Возвращает result
285 Записывает в result значение -erfc_inv(2.0 * p)
287 Обновляет result операцией *= /*sd * */ с ROOT_TWO
289 Возвращает result
```

<a id="sym-1782388"></a>

## Catch::Benchmark::Detail::bootstrap

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 293 · function

```
Estimate<double> Catch::Benchmark::Detail::bootstrap(double confidence_level,double * first,double * last,sample const & resample,double (* estimator)(double const *,double const *))
```

AST · строки 293–348

```
298 Объявляет — auto n_samples = last - first;
300 Объявляет — double point = estimator( first, last );
302 Если ( n_samples == 1 )
303   Возвращает { point, point, point, confidence_level }
305 Объявляет — sample jack = jackknife( estimator, first, last );
306 Объявляет — double jack_mean = mean( jack.data(), jack.data() + jack.size() );
308 Объявляет — double sum_squares = 0, sum_cubes = 0;
309 Перебор — for ( double x : jack )
310   Объявляет — auto difference = jack_mean - x;
311   Объявляет — auto square = difference * difference;
312   Объявляет — auto cube = square * difference;
313   Обновляет sum_squares операцией += с square
314   Обновляет sum_cubes операцией += с cube
317 Объявляет — double accel = sum_cubes / ( 6 * std::pow( sum_squares, 1.5 ) );
318 Объявляет — long n = static_cast<long>( resample.size() );
319 Объявляет — double prob_n = static_cast<double>( std::count_if( resample.begin(), resample.end(), [point]( double x ) { return x < point; } )) / static_cast<double>( n );
325 Если ( Catch::Detail::directCompare( prob_n, 0. ) )
326   Возвращает { point, point, point, confidence_level }
329 Объявляет — double bias = normal_quantile( prob_n );
330 Объявляет — double z1 = normal_quantile( ( 1. - confidence_level ) / 2. );
332 Объявляет — auto cumn = [n]( double x ) -> long { return std::lround( normal_cdf( x ) * static_cast<double>( n ) ); };
336 Объявляет — auto a = [bias, accel]( double b ) { return bias + b / ( 1. - accel * b ); };
339 Объявляет — double b1 = bias + z1;
340 Объявляет — double b2 = bias - z1;
341 Объявляет — double a1 = a( b1 );
342 Объявляет — double a2 = a( b2 );
343 Объявляет — auto lo = static_cast<size_t>( (std::max)( cumn( a1 ), 0l ) );
344 Объявляет — auto hi = static_cast<size_t>( (std::min)( cumn( a2 ), n - 1 ) );
347 Возвращает { point, resample[lo], resample[hi], confidence_level }
```

<a id="sym-1782389"></a>

## Catch::Benchmark::Detail::bootstrap::__anone1c602c20502

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 322 · function

```
Catch::Benchmark::Detail::bootstrap::__anone1c602c20502( double x )
```

Лямбда AST · строки 322–322

```
322 Захват лямбды — [point]
322 Возвращает x < point
```

<a id="sym-1782390"></a>

## Catch::Benchmark::Detail::bootstrap::__anone1c602c20602

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 332 · function

```
long Catch::Benchmark::Detail::bootstrap::__anone1c602c20602( double x )
```

Лямбда AST · строки 332–335

```
332 Захват лямбды — [n]
333 Возвращает std::lround( normal_cdf( x ) * static_cast<double>( n ) )
```

<a id="sym-1782391"></a>

## Catch::Benchmark::Detail::bootstrap::__anone1c602c20702

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 336 · function

```
Catch::Benchmark::Detail::bootstrap::__anone1c602c20702( double b )
```

Лямбда AST · строки 336–338

```
336 Захват лямбды — [bias, accel]
337 Возвращает bias + b / ( 1. - accel * b )
```

<a id="sym-1782392"></a>

## Catch::Benchmark::Detail::analyse_samples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 350 · function

```
bootstrap_analysis Catch::Benchmark::Detail::analyse_samples(double confidence_level,unsigned int n_resamples,double * first,double * last)
```

AST · строки 350–390

```
354 Объявляет — auto mean = &Detail::mean;
355 Объявляет — auto stddev = &standard_deviation;
357 Ветка препроцессора — #if defined(CATCH_CONFIG_USE_ASYNC)
358   Объявляет — auto Estimate = [=](double(*f)(double const*, double const*)) { std::random_device rd; auto seed = rd(); return std::async(std::launch::async, [=] { SimplePcg32 rng( seed ); auto resampled = resample(rng, n_resamples, first, last, f); return bootstrap(confidence_level, first, last, resampled, f); }); };
368   Объявляет — auto mean_future = Estimate(mean);
369   Объявляет — auto stddev_future = Estimate(stddev);
371   Объявляет — auto mean_estimate = mean_future.get();
372   Объявляет — auto stddev_estimate = stddev_future.get();
373   Ветка препроцессора — #else
374     Объявляет — auto Estimate = [=](double(*f)(double const* , double const*)) { std::random_device rd; auto seed = rd(); SimplePcg32 rng( seed ); auto resampled = resample(rng, n_resamples, first, last, f); return bootstrap(confidence_level, first, last, resampled, f); };
382     Объявляет — auto mean_estimate = Estimate(mean);
383     Объявляет — auto stddev_estimate = Estimate(stddev);
386 Объявляет — auto n = static_cast<int>(last - first);
387 Объявляет — double outlier_variance = Detail::outlier_variance(mean_estimate, stddev_estimate, n);
389 Возвращает { mean_estimate, stddev_estimate, outlier_variance }
```

<a id="sym-1782393"></a>

## Catch::Benchmark::Detail::analyse_samples::__anone1c602c20802

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 358 · function

```
Catch::Benchmark::Detail::analyse_samples::__anone1c602c20802(double(*f)(double const*, double const*))
```

Лямбда AST · строки 358–366

```
358 Захват лямбды — [=]
359 Объявляет — std::random_device rd;
360 Объявляет — auto seed = rd();
361 Возвращает std::async(std::launch::async, [=] { SimplePcg32 rng( seed ); auto resampled = resample(rng, n_resamples, first, last, f); return bootstrap(confidence_level, first, last, resampled, f); })
```

<a id="sym-1782394"></a>

## Catch::Benchmark::Detail::analyse_samples::__anone1c602c20802::__anone1c602c20902

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 361 · function

```
Catch::Benchmark::Detail::analyse_samples::__anone1c602c20802::__anone1c602c20902
```

Лямбда AST · строки 361–365

```
361 Захват лямбды — [=]
362 Объявляет — SimplePcg32 rng( seed );
363 Объявляет — auto resampled = resample(rng, n_resamples, first, last, f);
364 Возвращает bootstrap(confidence_level, first, last, resampled, f)
```

<a id="sym-1782395"></a>

## Catch::Benchmark::Detail::analyse_samples::__anone1c602c20a02

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.cpp, строка 374 · function

```
Catch::Benchmark::Detail::analyse_samples::__anone1c602c20a02(double(*f)(double const* , double const*))
```

Лямбда AST · строки 374–380

```
374 Захват лямбды — [=]
375 Объявляет — std::random_device rd;
376 Объявляет — auto seed = rd();
377 Объявляет — SimplePcg32 rng( seed );
378 Объявляет — auto resampled = resample(rng, n_resamples, first, last, f);
379 Возвращает bootstrap(confidence_level, first, last, resampled, f)
```

<a id="sym-1782396"></a>

## Catch::Benchmark::Detail::weighted_average_quantile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 23 · prototype

```
double Catch::Benchmark::Detail::weighted_average_quantile(int k,int q,double * first,double * last)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782382)

<a id="sym-1782397"></a>

## Catch::Benchmark::Detail::classify_outliers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 29 · prototype

```
OutlierClassification Catch::Benchmark::Detail::classify_outliers(double const * first,double const * last)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782383)

<a id="sym-1782398"></a>

## Catch::Benchmark::Detail::mean

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 31 · prototype

```
double Catch::Benchmark::Detail::mean(double const * first,double const * last)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782384)

<a id="sym-1782399"></a>

## Catch::Benchmark::Detail::normal_cdf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 33 · prototype

```
double Catch::Benchmark::Detail::normal_cdf(double x)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782385)

<a id="sym-1782400"></a>

## Catch::Benchmark::Detail::erfc_inv

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 35 · prototype

```
double Catch::Benchmark::Detail::erfc_inv(double x)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782386)

<a id="sym-1782401"></a>

## Catch::Benchmark::Detail::normal_quantile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 37 · prototype

```
double Catch::Benchmark::Detail::normal_quantile(double p)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782387)

<a id="sym-1782402"></a>

## Catch::Benchmark::Detail::bootstrap

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 40 · prototype

```
Estimate<double> Catch::Benchmark::Detail::bootstrap(double confidence_level,double * first,double * last,sample const & resample,double (* estimator)(double const *,double const *))
```

[Разбор связанной реализации](symbols-1783.md#sym-1782388)

<a id="sym-1782403"></a>

## Catch::Benchmark::Detail::analyse_samples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/benchmark/detail/catch_stats.hpp, строка 52 · prototype

```
bootstrap_analysis Catch::Benchmark::Detail::analyse_samples(double confidence_level,unsigned int n_resamples,double * first,double * last)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782392)

<a id="sym-1782404"></a>

## Catch::getActiveTestName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_active_test.cpp, строка 18 · function

```
const std::string Catch::getActiveTestName()
```

AST · строки 18–23

```
19 Если ( auto* CurrentTest = getRunCapture().getCurrentTest() )
20   Возвращает CurrentTest->name
21 Иначе
22   Вызывает CATCH_INTERNAL_ERROR( "No active test instance" )
```

<a id="sym-1782405"></a>

## Catch::getActiveTestTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_active_test.cpp, строка 25 · function

```
const std::string Catch::getActiveTestTags()
```

AST · строки 25–30

```
26 Если ( auto* CurrentTest = getRunCapture().getCurrentTest() )
27   Возвращает CurrentTest->tagsAsString()
28 Иначе
29   Вызывает CATCH_INTERNAL_ERROR( "No active test instance" )
```

<a id="sym-1782406"></a>

## Catch::getActiveTestName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_active_test.hpp, строка 14 · prototype

```
const std::string Catch::getActiveTestName()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782404)

<a id="sym-1782407"></a>

## Catch::getActiveTestTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_active_test.hpp, строка 15 · prototype

```
const std::string Catch::getActiveTestTags()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782405)

<a id="sym-1782408"></a>

## __anon5c4208b10111::marginComparison

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 19 · function

```
bool __anon5c4208b10111::marginComparison(double lhs,double rhs,double margin)
```

AST · строки 19–21

```
20 Возвращает (lhs + margin >= rhs) && (rhs + margin >= lhs)
```

<a id="sym-1782409"></a>

## Catch::Approx::Approx

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 27 · function

```
Catch::Approx::Approx(double value)
```

AST · строки 27–32

```
28 Инициализирует — : m_epsilon( static_cast<double>(std::numeric_limits<float>::epsilon())*100. ), m_margin( 0.0 ), m_scale( 0.0 ), m_value( value )
32 Пустое тело функции.
```

<a id="sym-1782410"></a>

## Catch::Approx::custom

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 34 · function

```
Approx Catch::Approx::custom()
```

Возвращает результат Approx с аргументами  0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает Approx( 0 )
```

<a id="sym-1782411"></a>

## Catch::Approx::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 38 · function

```
Approx Catch::Approx::operator -() const
```

AST · строки 38–42

```
39 Объявляет — auto temp(*this);
40 Записывает в temp.m_value значение -temp.m_value
41 Возвращает temp
```

<a id="sym-1782412"></a>

## Catch::Approx::toString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 45 · function

```
std::string Catch::Approx::toString() const
```

AST · строки 45–49

```
46 Объявляет — ReusableStringStream rss;
47 Операция — rss << "Approx( " << ::Catch::Detail::stringify( m_value ) << " )"
48 Возвращает rss.str()
```

<a id="sym-1782413"></a>

## Catch::Approx::equalityComparisonImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 51 · function

```
bool Catch::Approx::equalityComparisonImpl(const double other) const
```

AST · строки 51–56

```
54 Возвращает marginComparison(m_value, other, m_margin) || marginComparison(m_value, other, m_epsilon * (m_scale + std::fabs(std::isinf(m_value)? 0 : m_value)))
```

<a id="sym-1782414"></a>

## Catch::Approx::setMargin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 58 · function

```
void Catch::Approx::setMargin(double newMargin)
```

AST · строки 58–63

```
59 Вызывает CATCH_ENFORCE(newMargin >= 0, "Invalid Approx::margin: " << newMargin << '.' << " Approx::Margin has to be non-negative.")
62 Записывает в m_margin значение newMargin
```

<a id="sym-1782415"></a>

## Catch::Approx::setEpsilon

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 65 · function

```
void Catch::Approx::setEpsilon(double newEpsilon)
```

AST · строки 65–70

```
66 Вызывает CATCH_ENFORCE(newEpsilon >= 0 && newEpsilon <= 1.0, "Invalid Approx::epsilon: " << newEpsilon << '.' << " Approx::epsilon has to be in [0, 1]")
69 Записывает в m_epsilon значение newEpsilon
```

<a id="sym-1782416"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 73 · function

```
Approx Catch::literals::operator ""_a(long double val)
```

Возвращает результат Approx с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает Approx(val)
```

<a id="sym-1782417"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 76 · function

```
Approx Catch::literals::operator ""_a(unsigned long long val)
```

Возвращает результат Approx с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–78

```
77 Возвращает Approx(val)
```

<a id="sym-1782418"></a>

## Catch::StringMaker::Approx::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.cpp, строка 81 · function

```
std::string Catch::StringMaker::Approx::convert(Catch::Approx const & value)
```

Возвращает результат value.toString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает value.toString()
```

<a id="sym-1782419"></a>

## Catch::Approx::equalityComparisonImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 19 · prototype

```
bool Catch::Approx::equalityComparisonImpl(double other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1782420"></a>

## Catch::Approx::setMargin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 21 · prototype

```
void Catch::Approx::setMargin(double margin)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782414)

Комментарий исходника

```
Sets and validates the new margin (margin >= 0)
```

<a id="sym-1782421"></a>

## Catch::Approx::setEpsilon

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 23 · prototype

```
void Catch::Approx::setEpsilon(double epsilon)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782415)

Комментарий исходника

```
Sets and validates the new epsilon (0 < epsilon < 1)
```

<a id="sym-1782422"></a>

## Catch::Approx::Approx

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 26 · prototype

```
Catch::Approx::Approx(double value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782409)

<a id="sym-1782423"></a>

## Catch::Approx::custom

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 28 · prototype

```
Approx Catch::Approx::custom()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782410)

<a id="sym-1782424"></a>

## Catch::Approx::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 30 · prototype

```
Approx Catch::Approx::operator -() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782411)

<a id="sym-1782425"></a>

## Catch::Approx::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 33 · function

```
Approx Catch::Approx::operator ()(T const & value) const
```

AST · строки 33–39

```
34 Объявляет — Approx approx( static_cast<double>(value) );
35 Записывает в approx.m_epsilon значение m_epsilon
36 Записывает в approx.m_margin значение m_margin
37 Записывает в approx.m_scale значение m_scale
38 Возвращает approx
```

<a id="sym-1782426"></a>

## Catch::Approx::Approx

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 42 · function

```
Catch::Approx::Approx(T const & value)
```

AST · строки 42–43

```
42 Инициализирует — : Approx(static_cast<double>(value))
43 Пустое тело функции.
```

<a id="sym-1782427"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 47 · function

```
bool Catch::operator ==(const T & lhs,Approx const & rhs)
```

AST · строки 47–50

```
48 Объявляет — auto lhs_v = static_cast<double>(lhs);
49 Возвращает rhs.equalityComparisonImpl(lhs_v)
```

<a id="sym-1782428"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 53 · function

```
bool Catch::operator ==(Approx const & lhs,const T & rhs)
```

AST · строки 53–55

```
54 Возвращает operator==( rhs, lhs )
```

<a id="sym-1782429"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 58 · function

```
bool Catch::operator !=(T const & lhs,Approx const & rhs)
```

AST · строки 58–60

```
59 Возвращает !operator==( lhs, rhs )
```

<a id="sym-1782430"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 63 · function

```
bool Catch::operator !=(Approx const & lhs,T const & rhs)
```

AST · строки 63–65

```
64 Возвращает !operator==( rhs, lhs )
```

<a id="sym-1782431"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 68 · function

```
bool Catch::operator <=(T const & lhs,Approx const & rhs)
```

AST · строки 68–70

```
69 Возвращает static_cast<double>(lhs) < rhs.m_value || lhs == rhs
```

<a id="sym-1782432"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 73 · function

```
bool Catch::operator <=(Approx const & lhs,T const & rhs)
```

AST · строки 73–75

```
74 Возвращает lhs.m_value < static_cast<double>(rhs) || lhs == rhs
```

<a id="sym-1782433"></a>

## Catch::operator >=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 78 · function

```
bool Catch::operator >=(T const & lhs,Approx const & rhs)
```

AST · строки 78–80

```
79 Возвращает static_cast<double>(lhs) > rhs.m_value || lhs == rhs
```

<a id="sym-1782434"></a>

## Catch::operator >=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 83 · function

```
bool Catch::operator >=(Approx const & lhs,T const & rhs)
```

AST · строки 83–85

```
84 Возвращает lhs.m_value > static_cast<double>(rhs) || lhs == rhs
```

<a id="sym-1782435"></a>

## Catch::Approx::epsilon

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 88 · function

```
Approx & Catch::Approx::epsilon(T const & newEpsilon)
```

Границы Ctags · строки 88–92

```
89 Объявляет — const auto epsilonAsDouble = static_cast<double>(newEpsilon);
90 Вызывает setEpsilon(epsilonAsDouble)
91 Возвращает *this
```

<a id="sym-1782436"></a>

## Catch::Approx::margin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 95 · function

```
Approx & Catch::Approx::margin(T const & newMargin)
```

Границы Ctags · строки 95–99

```
96 Объявляет — const auto marginAsDouble = static_cast<double>(newMargin);
97 Вызывает setMargin(marginAsDouble)
98 Возвращает *this
```

<a id="sym-1782437"></a>

## Catch::Approx::scale

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 102 · function

```
Approx & Catch::Approx::scale(T const & newScale)
```

Границы Ctags · строки 102–105

```
103 Записывает в m_scale значение static_cast<double>(newScale)
104 Возвращает *this
```

<a id="sym-1782438"></a>

## Catch::Approx::toString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 107 · prototype

```
std::string Catch::Approx::toString() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782412)

<a id="sym-1782439"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 117 · prototype

```
Approx Catch::literals::operator ""_a(long double val)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782416)

<a id="sym-1782440"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 118 · prototype

```
Approx Catch::literals::operator ""_a(unsigned long long val)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782417)

<a id="sym-1782441"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_approx.hpp, строка 123 · prototype

```
std::string Catch::StringMaker::convert(Catch::Approx const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782442"></a>

## Catch::AssertionResultData::AssertionResultData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 14 · function

```
Catch::AssertionResultData::AssertionResultData(ResultWas::OfType _resultType,LazyExpression const & _lazyExpression)
```

AST · строки 14–16

```
14 Инициализирует — : lazyExpression(_lazyExpression), resultType(_resultType)
16 Пустое тело функции.
```

<a id="sym-1782443"></a>

## Catch::AssertionResultData::reconstructExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 18 · function

```
std::string Catch::AssertionResultData::reconstructExpression() const
```

AST · строки 18–28

```
20 Если ( reconstructedExpression.empty() )
21   Если ( lazyExpression )
22     Объявляет — ReusableStringStream rss;
23     Операция — rss << lazyExpression
24     Записывает в reconstructedExpression значение rss.str()
27 Возвращает reconstructedExpression
```

<a id="sym-1782444"></a>

## Catch::AssertionResult::AssertionResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 30 · function

```
Catch::AssertionResult::AssertionResult(AssertionInfo const & info,AssertionResultData && data)
```

AST · строки 30–33

```
31 Инициализирует — : m_info( info ), m_resultData( CATCH_MOVE(data) )
33 Пустое тело функции.
```

<a id="sym-1782445"></a>

## Catch::AssertionResult::succeeded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 36 · function

```
bool Catch::AssertionResult::succeeded() const
```

Возвращает результат Catch::isOk с аргументами  m_resultData.resultType . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–38

```
37 Возвращает Catch::isOk( m_resultData.resultType )
```

<a id="sym-1782446"></a>

## Catch::AssertionResult::isOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 41 · function

```
bool Catch::AssertionResult::isOk() const
```

AST · строки 41–43

```
42 Возвращает Catch::isOk( m_resultData.resultType ) || shouldSuppressFailure( m_info.resultDisposition )
```

<a id="sym-1782447"></a>

## Catch::AssertionResult::getResultType

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 45 · function

```
ResultWas::OfType Catch::AssertionResult::getResultType() const
```

AST · строки 45–47

```
46 Возвращает m_resultData.resultType
```

<a id="sym-1782448"></a>

## Catch::AssertionResult::hasExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 49 · function

```
bool Catch::AssertionResult::hasExpression() const
```

AST · строки 49–51

```
50 Возвращает !m_info.capturedExpression.empty()
```

<a id="sym-1782449"></a>

## Catch::AssertionResult::hasMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 53 · function

```
bool Catch::AssertionResult::hasMessage() const
```

AST · строки 53–55

```
54 Возвращает !m_resultData.message.empty()
```

<a id="sym-1782450"></a>

## Catch::AssertionResult::getExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 57 · function

```
std::string Catch::AssertionResult::getExpression() const
```

AST · строки 57–68

```
59 Объявляет — std::string expr;
59 Вызывает expr.reserve(m_info.capturedExpression.size() + 3)
60 Если (isFalseTest(m_info.resultDisposition))
61   Обновляет expr операцией += с "!("
63 Обновляет expr операцией += с m_info.capturedExpression
64 Если (isFalseTest(m_info.resultDisposition))
65   Обновляет expr операцией += с ')'
67 Возвращает expr
```

<a id="sym-1782451"></a>

## Catch::AssertionResult::getExpressionInMacro

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 70 · function

```
std::string Catch::AssertionResult::getExpressionInMacro() const
```

AST · строки 70–81

```
71 Если ( m_info.macroName.empty() )
72   Возвращает static_cast<std::string>( m_info.capturedExpression )
74 Объявляет — std::string expr;
75 Вызывает expr.reserve( m_info.macroName.size() + m_info.capturedExpression.size() + 4 )
76 Обновляет expr операцией += с m_info.macroName
77 Обновляет expr операцией += с "( "
78 Обновляет expr операцией += с m_info.capturedExpression
79 Обновляет expr операцией += с " )"
80 Возвращает expr
```

<a id="sym-1782452"></a>

## Catch::AssertionResult::hasExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 83 · function

```
bool Catch::AssertionResult::hasExpandedExpression() const
```

AST · строки 83–85

```
84 Возвращает hasExpression() && getExpandedExpression() != getExpression()
```

<a id="sym-1782453"></a>

## Catch::AssertionResult::getExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 87 · function

```
std::string Catch::AssertionResult::getExpandedExpression() const
```

AST · строки 87–92

```
88 Объявляет — std::string expr = m_resultData.reconstructExpression();
89 Возвращает expr.empty() ? getExpression() : expr
```

<a id="sym-1782454"></a>

## Catch::AssertionResult::getMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 94 · function

```
StringRef Catch::AssertionResult::getMessage() const
```

AST · строки 94–96

```
95 Возвращает m_resultData.message
```

<a id="sym-1782455"></a>

## Catch::AssertionResult::getSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 97 · function

```
SourceLineInfo Catch::AssertionResult::getSourceInfo() const
```

AST · строки 97–99

```
98 Возвращает m_info.lineInfo
```

<a id="sym-1782456"></a>

## Catch::AssertionResult::getTestMacroName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.cpp, строка 101 · function

```
StringRef Catch::AssertionResult::getTestMacroName() const
```

AST · строки 101–103

```
102 Возвращает m_info.macroName
```

<a id="sym-1782457"></a>

## Catch::AssertionResultData::AssertionResultData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 23 · prototype

```
Catch::AssertionResultData::AssertionResultData()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1782458"></a>

## Catch::AssertionResultData::AssertionResultData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 25 · prototype

```
Catch::AssertionResultData::AssertionResultData(ResultWas::OfType _resultType,LazyExpression const & _lazyExpression)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782442)

<a id="sym-1782459"></a>

## Catch::AssertionResultData::reconstructExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 32 · prototype

```
std::string Catch::AssertionResultData::reconstructExpression() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782443)

<a id="sym-1782460"></a>

## Catch::AssertionResult::AssertionResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 37 · prototype

```
Catch::AssertionResult::AssertionResult()
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1782461"></a>

## Catch::AssertionResult::AssertionResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 38 · prototype

```
Catch::AssertionResult::AssertionResult(AssertionInfo const & info,AssertionResultData && data)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782444)

<a id="sym-1782462"></a>

## Catch::AssertionResult::isOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 40 · prototype

```
bool Catch::AssertionResult::isOk() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782446)

<a id="sym-1782463"></a>

## Catch::AssertionResult::succeeded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 41 · prototype

```
bool Catch::AssertionResult::succeeded() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782445)

<a id="sym-1782464"></a>

## Catch::AssertionResult::getResultType

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 42 · prototype

```
ResultWas::OfType Catch::AssertionResult::getResultType() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782447)

<a id="sym-1782465"></a>

## Catch::AssertionResult::hasExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 43 · prototype

```
bool Catch::AssertionResult::hasExpression() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782448)

<a id="sym-1782466"></a>

## Catch::AssertionResult::hasMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 44 · prototype

```
bool Catch::AssertionResult::hasMessage() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782449)

<a id="sym-1782467"></a>

## Catch::AssertionResult::getExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 45 · prototype

```
std::string Catch::AssertionResult::getExpression() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782450)

<a id="sym-1782468"></a>

## Catch::AssertionResult::getExpressionInMacro

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 46 · prototype

```
std::string Catch::AssertionResult::getExpressionInMacro() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782451)

<a id="sym-1782469"></a>

## Catch::AssertionResult::hasExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 47 · prototype

```
bool Catch::AssertionResult::hasExpandedExpression() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782452)

<a id="sym-1782470"></a>

## Catch::AssertionResult::getExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 48 · prototype

```
std::string Catch::AssertionResult::getExpandedExpression() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782453)

<a id="sym-1782471"></a>

## Catch::AssertionResult::getMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 49 · prototype

```
StringRef Catch::AssertionResult::getMessage() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782454)

<a id="sym-1782472"></a>

## Catch::AssertionResult::getSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 50 · prototype

```
SourceLineInfo Catch::AssertionResult::getSourceInfo() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782455)

<a id="sym-1782473"></a>

## Catch::AssertionResult::getTestMacroName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_assertion_result.hpp, строка 51 · prototype

```
StringRef Catch::AssertionResult::getTestMacroName() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782456)

<a id="sym-1782474"></a>

## Catch::__anon6c69a2cd0111::enableBazelEnvSupport

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 24 · function

```
bool Catch::__anon6c69a2cd0111::enableBazelEnvSupport()
```

AST · строки 24–30

```
25 Ветка препроцессора — #if defined( CATCH_CONFIG_BAZEL_SUPPORT )
26   Возвращает true
27   Ветка препроцессора — #else
28     Возвращает Detail::getEnv( "BAZEL_TEST" ) != nullptr
```

<a id="sym-1782475"></a>

## Catch::__anon6c69a2cd0111::readBazelShardingOptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 37 · function

```
Optional<bazelShardingOptions> Catch::__anon6c69a2cd0111::readBazelShardingOptions()
```

AST · строки 37–83

```
38 Объявляет — const auto bazelShardIndex = Detail::getEnv( "TEST_SHARD_INDEX" );
39 Объявляет — const auto bazelShardTotal = Detail::getEnv( "TEST_TOTAL_SHARDS" );
40 Объявляет — const auto bazelShardInfoFile = Detail::getEnv( "TEST_SHARD_STATUS_FILE" );
43 Объявляет — const bool has_all = bazelShardIndex && bazelShardTotal && bazelShardInfoFile;
45 Если ( !has_all )
48   Объявляет — auto warn = []( const char* env_var ) { Catch::cerr() << "Warning: Bazel shard configuration is missing '" << env_var << "'. Shard configuration is skipped.\n"; };
53   Если ( !bazelShardIndex )
54     Вызывает warn( "TEST_SHARD_INDEX" )
56   Если ( !bazelShardTotal )
57     Вызывает warn( "TEST_TOTAL_SHARDS" )
59   Если ( !bazelShardInfoFile )
60     Вызывает warn( "TEST_SHARD_STATUS_FILE" )
62   Возвращает {}
65 Объявляет — auto shardIndex = parseUInt( bazelShardIndex );
66 Если ( !shardIndex )
67   Операция — Catch::cerr() << "Warning: could not parse 'TEST_SHARD_INDEX' ('" << bazelShardIndex << "') as unsigned int.\n"
70   Возвращает {}
72 Объявляет — auto shardTotal = parseUInt( bazelShardTotal );
73 Если ( !shardTotal )
74   Операция — Catch::cerr() << "Warning: could not parse 'TEST_TOTAL_SHARD' ('" << bazelShardTotal << "') as unsigned int.\n"
77   Возвращает {}
80 Возвращает bazelShardingOptions{ *shardIndex, *shardTotal, bazelShardInfoFile }
```

<a id="sym-1782476"></a>

## Catch::__anon6c69a2cd0111::readBazelShardingOptions::__anon6c69a2cd0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 48 · function

```
Catch::__anon6c69a2cd0111::readBazelShardingOptions::__anon6c69a2cd0202( const char* env_var )
```

Лямбда AST · строки 48–52

```
48 Захват лямбды — []
49 Операция — Catch::cerr() << "Warning: Bazel shard configuration is missing '" << env_var << "'. Shard configuration is skipped.\n"
```

<a id="sym-1782477"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 87 · function

```
bool Catch::operator ==(ProcessedReporterSpec const & lhs,ProcessedReporterSpec const & rhs)
```

AST · строки 87–93

```
89 Возвращает lhs.name == rhs.name && lhs.outputFilename == rhs.outputFilename && lhs.colourMode == rhs.colourMode && lhs.customOptions == rhs.customOptions
```

<a id="sym-1782478"></a>

## Catch::Config::Config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 95 · function

```
Catch::Config::Config(ConfigData const & data)
```

AST · строки 95–161

```
95 Инициализирует — : m_data( data )
101 Перебор — for (auto& elem : m_data.testsOrTags)
102   Записывает в elem значение trim(elem)
104 Перебор — for (auto& elem : m_data.sectionsToRun)
105   Записывает в elem значение trim(elem)
109 Если ( m_data.reporterSpecifications.empty() )
110   Ветка препроцессора — #if defined( CATCH_CONFIG_DEFAULT_REPORTER )
111     Объявляет — const auto default_spec = CATCH_CONFIG_DEFAULT_REPORTER;
112     Ветка препроцессора — #else
113       Объявляет — const auto default_spec = "console";
115   Объявляет — auto parsed = parseReporterSpec(default_spec);
116   Вызывает CATCH_ENFORCE( parsed, "Cannot parse the provided default reporter spec: '" << default_spec << '\'' )
119   Вызывает m_data.reporterSpecifications.push_back( std::move( *parsed ) )
124 Если ( enableBazelEnvSupport() )
125   Вызывает readBazelEnvVars()
130 Объявляет — TestSpecParser parser( ITagAliasRegistry::get() );
131 Если ( !m_data.testsOrTags.empty() )
132   Записывает в m_hasTestFilters значение true
133   Перебор — for ( auto const& testOrTags : m_data.testsOrTags )
134     Вызывает parser.parse( testOrTags )
137 Записывает в m_testSpec значение parser.testSpec()
142 Объявляет — bool defaultOutputUsed = false;
143 Перебор — for ( auto const& reporterSpec : m_data.reporterSpecifications )
147   Если ( reporterSpec.outputFile().none() )
148     Вызывает CATCH_ENFORCE( !defaultOutputUsed, "Internal error: cannot use default output for " "multiple reporters" )
151     Записывает в defaultOutputUsed значение true
154   Вызывает m_processedReporterSpecs.push_back( ProcessedReporterSpec{ reporterSpec.name(), reporterSpec.outputFile() ? *reporterSpec.outputFile() : data.defaultOutputFilename, reporterSpec.colourMode().valueOr( data.defaultColourMode ), reporterSpec.customOptions() } )
```

<a id="sym-1782479"></a>

## Catch::Config::~Config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 163 · prototype

```
Catch::Config::~Config()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782480"></a>

## Catch::Config::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 166 · function

```
bool Catch::Config::listTests() const
```

AST · строки 166–166

```
166 Возвращает m_data.listTests
```

<a id="sym-1782481"></a>

## Catch::Config::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 167 · function

```
bool Catch::Config::listTags() const
```

AST · строки 167–167

```
167 Возвращает m_data.listTags
```

<a id="sym-1782482"></a>

## Catch::Config::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 168 · function

```
bool Catch::Config::listReporters() const
```

AST · строки 168–168

```
168 Возвращает m_data.listReporters
```

<a id="sym-1782483"></a>

## Catch::Config::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 169 · function

```
bool Catch::Config::listListeners() const
```

AST · строки 169–169

```
169 Возвращает m_data.listListeners
```

<a id="sym-1782484"></a>

## Catch::Config::getTestsOrTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 171 · function

```
std::vector<std::string> const & Catch::Config::getTestsOrTags() const
```

Границы Ctags · строки 171–171

```
171 Возвращает m_data.testsOrTags
```

<a id="sym-1782485"></a>

## Catch::Config::getSectionsToRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 172 · function

```
std::vector<std::string> const & Catch::Config::getSectionsToRun() const
```

Границы Ctags · строки 172–172

```
172 Возвращает m_data.sectionsToRun
```

<a id="sym-1782486"></a>

## Catch::Config::getReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 174 · function

```
std::vector<ReporterSpec> const & Catch::Config::getReporterSpecs() const
```

Границы Ctags · строки 174–176

```
175 Возвращает m_data.reporterSpecifications
```

<a id="sym-1782487"></a>

## Catch::Config::getProcessedReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 179 · function

```
std::vector<ProcessedReporterSpec> const & Catch::Config::getProcessedReporterSpecs() const
```

AST · строки 179–181

```
180 Возвращает m_processedReporterSpecs
```

<a id="sym-1782488"></a>

## Catch::Config::testSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 183 · function

```
TestSpec const & Catch::Config::testSpec() const
```

Границы Ctags · строки 183–183

```
183 Возвращает m_testSpec
```

<a id="sym-1782489"></a>

## Catch::Config::hasTestFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 184 · function

```
bool Catch::Config::hasTestFilters() const
```

AST · строки 184–184

```
184 Возвращает m_hasTestFilters
```

<a id="sym-1782490"></a>

## Catch::Config::showHelp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 186 · function

```
bool Catch::Config::showHelp() const
```

AST · строки 186–186

```
186 Возвращает m_data.showHelp
```

<a id="sym-1782491"></a>

## Catch::Config::getExitGuardFilePath

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 188 · function

```
std::string const & Catch::Config::getExitGuardFilePath() const
```

Границы Ctags · строки 188–188

```
188 Возвращает m_data.prematureExitGuardFilePath
```

<a id="sym-1782492"></a>

## Catch::Config::allowThrows

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 191 · function

```
bool Catch::Config::allowThrows() const
```

Возвращает результат применения оператора ! к m_data.noThrow.

AST · строки 191–191

```
191 Возвращает !m_data.noThrow
```

<a id="sym-1782493"></a>

## Catch::Config::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 192 · function

```
StringRef Catch::Config::name() const
```

AST · строки 192–192

```
192 Возвращает m_data.name.empty() ? m_data.processName : m_data.name
```

<a id="sym-1782494"></a>

## Catch::Config::includeSuccessfulResults

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 193 · function

```
bool Catch::Config::includeSuccessfulResults() const
```

AST · строки 193–193

```
193 Возвращает m_data.showSuccessfulTests
```

<a id="sym-1782495"></a>

## Catch::Config::warnAboutMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 194 · function

```
bool Catch::Config::warnAboutMissingAssertions() const
```

AST · строки 194–196

```
195 Возвращает !!( m_data.warnings & WarnAbout::NoAssertions )
```

<a id="sym-1782496"></a>

## Catch::Config::warnAboutUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 197 · function

```
bool Catch::Config::warnAboutUnmatchedTestSpecs() const
```

AST · строки 197–199

```
198 Возвращает !!( m_data.warnings & WarnAbout::UnmatchedTestSpec )
```

<a id="sym-1782497"></a>

## Catch::Config::zeroTestsCountAsSuccess

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 200 · function

```
bool Catch::Config::zeroTestsCountAsSuccess() const
```

AST · строки 200–200

```
200 Возвращает m_data.allowZeroTests
```

<a id="sym-1782498"></a>

## Catch::Config::showDurations

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 201 · function

```
ShowDurations Catch::Config::showDurations() const
```

AST · строки 201–201

```
201 Возвращает m_data.showDurations
```

<a id="sym-1782499"></a>

## Catch::Config::minDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 202 · function

```
double Catch::Config::minDuration() const
```

AST · строки 202–202

```
202 Возвращает m_data.minDuration
```

<a id="sym-1782500"></a>

## Catch::Config::runOrder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 203 · function

```
TestRunOrder Catch::Config::runOrder() const
```

AST · строки 203–203

```
203 Возвращает m_data.runOrder
```

<a id="sym-1782501"></a>

## Catch::Config::rngSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 204 · function

```
uint32_t Catch::Config::rngSeed() const
```

AST · строки 204–204

```
204 Возвращает m_data.rngSeed
```

<a id="sym-1782502"></a>

## Catch::Config::shardCount

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 205 · function

```
unsigned int Catch::Config::shardCount() const
```

AST · строки 205–205

```
205 Возвращает m_data.shardCount
```

<a id="sym-1782503"></a>

## Catch::Config::shardIndex

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 206 · function

```
unsigned int Catch::Config::shardIndex() const
```

AST · строки 206–206

```
206 Возвращает m_data.shardIndex
```

<a id="sym-1782504"></a>

## Catch::Config::defaultColourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 207 · function

```
ColourMode Catch::Config::defaultColourMode() const
```

AST · строки 207–207

```
207 Возвращает m_data.defaultColourMode
```

<a id="sym-1782505"></a>

## Catch::Config::shouldDebugBreak

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 208 · function

```
bool Catch::Config::shouldDebugBreak() const
```

AST · строки 208–208

```
208 Возвращает m_data.shouldDebugBreak
```

<a id="sym-1782506"></a>

## Catch::Config::abortAfter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 209 · function

```
int Catch::Config::abortAfter() const
```

AST · строки 209–209

```
209 Возвращает m_data.abortAfter
```

<a id="sym-1782507"></a>

## Catch::Config::showInvisibles

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 210 · function

```
bool Catch::Config::showInvisibles() const
```

AST · строки 210–210

```
210 Возвращает m_data.showInvisibles
```

<a id="sym-1782508"></a>

## Catch::Config::verbosity

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 211 · function

```
Verbosity Catch::Config::verbosity() const
```

AST · строки 211–211

```
211 Возвращает m_data.verbosity
```

<a id="sym-1782509"></a>

## Catch::Config::skipBenchmarks

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 213 · function

```
bool Catch::Config::skipBenchmarks() const
```

AST · строки 213–213

```
213 Возвращает m_data.skipBenchmarks
```

<a id="sym-1782510"></a>

## Catch::Config::benchmarkNoAnalysis

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 214 · function

```
bool Catch::Config::benchmarkNoAnalysis() const
```

AST · строки 214–214

```
214 Возвращает m_data.benchmarkNoAnalysis
```

<a id="sym-1782511"></a>

## Catch::Config::benchmarkSamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 215 · function

```
unsigned int Catch::Config::benchmarkSamples() const
```

AST · строки 215–215

```
215 Возвращает m_data.benchmarkSamples
```

<a id="sym-1782512"></a>

## Catch::Config::benchmarkConfidenceInterval

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 216 · function

```
double Catch::Config::benchmarkConfidenceInterval() const
```

AST · строки 216–216

```
216 Возвращает m_data.benchmarkConfidenceInterval
```

<a id="sym-1782513"></a>

## Catch::Config::benchmarkResamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 217 · function

```
unsigned int Catch::Config::benchmarkResamples() const
```

AST · строки 217–217

```
217 Возвращает m_data.benchmarkResamples
```

<a id="sym-1782514"></a>

## Catch::Config::benchmarkWarmupTime

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 218 · function

```
std::chrono::milliseconds Catch::Config::benchmarkWarmupTime() const
```

Возвращает результат std::chrono::milliseconds с аргументами m_data.benchmarkWarmupTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает std::chrono::milliseconds(m_data.benchmarkWarmupTime)
```

<a id="sym-1782515"></a>

## Catch::Config::readBazelEnvVars

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.cpp, строка 220 · function

```
void Catch::Config::readBazelEnvVars()
```

AST · строки 220–271

```
226 Объявляет — const auto bazelOutputFile = Detail::getEnv( "XML_OUTPUT_FILE" );
228 Если ( bazelOutputFile )
229   Вызывает m_data.reporterSpecifications.push_back( { "junit", std::string( bazelOutputFile ), {}, {} } )
233 Объявляет — const auto bazelTestSpec = Detail::getEnv( "TESTBRIDGE_TEST_ONLY" );
234 Если ( bazelTestSpec )
237   Вызывает m_data.testsOrTags.clear()
238   Вызывает m_data.testsOrTags.push_back( bazelTestSpec )
241 Объявляет — const auto bazelShardOptions = readBazelShardingOptions();
242 Если ( bazelShardOptions )
243   Объявляет — std::ofstream f( bazelShardOptions->shardFilePath, std::ios_base::out | std::ios_base::trunc );
245   Если ( f.is_open() )
246     Операция — f << ""
247     Записывает в m_data.shardIndex значение bazelShardOptions->shardIndex
248     Записывает в m_data.shardCount значение bazelShardOptions->shardCount
252 Объявляет — const auto bazelExitGuardFile = Detail::getEnv( "TEST_PREMATURE_EXIT_FILE" );
253 Если (bazelExitGuardFile)
254   Записывает в m_data.prematureExitGuardFilePath значение bazelExitGuardFile
257 Объявляет — const auto bazelRandomSeed = Detail::getEnv( "TEST_RANDOM_SEED" );
258 Если ( bazelRandomSeed )
259   Объявляет — auto parsedSeed = parseUInt( bazelRandomSeed, 0 );
260   Если ( !parsedSeed )
264     Операция — Catch::cerr() << "Warning: could not parse 'TEST_RANDOM_SEED' ('" << bazelRandomSeed << "') as proper seed.\n"
267   Иначе
268     Записывает в m_data.rngSeed значение *parsedSeed
```

<a id="sym-1782516"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 40 · function

```
bool Catch::operator !=(ProcessedReporterSpec const & lhs,ProcessedReporterSpec const & rhs)
```

AST · строки 40–43

```
42 Возвращает !( lhs == rhs )
```

<a id="sym-1782517"></a>

## Catch::Config::Config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 98 · prototype

```
Catch::Config::Config()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782518"></a>

## Catch::Config::Config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 99 · prototype

```
Catch::Config::Config(ConfigData const & data)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782478)

<a id="sym-1782519"></a>

## Catch::Config::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 102 · prototype

```
bool Catch::Config::listTests() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782480)

<a id="sym-1782520"></a>

## Catch::Config::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 103 · prototype

```
bool Catch::Config::listTags() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782481)

<a id="sym-1782521"></a>

## Catch::Config::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 104 · prototype

```
bool Catch::Config::listReporters() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782482)

<a id="sym-1782522"></a>

## Catch::Config::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 105 · prototype

```
bool Catch::Config::listListeners() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782483)

<a id="sym-1782523"></a>

## Catch::Config::getReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 107 · prototype

```
std::vector<ReporterSpec> const & Catch::Config::getReporterSpecs() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782486)

<a id="sym-1782524"></a>

## Catch::Config::getProcessedReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 109 · prototype

```
std::vector<ProcessedReporterSpec> const & Catch::Config::getProcessedReporterSpecs() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782487)

<a id="sym-1782525"></a>

## Catch::Config::getTestsOrTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 111 · prototype

```
std::vector<std::string> const & Catch::Config::getTestsOrTags() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782484)

<a id="sym-1782526"></a>

## Catch::Config::getSectionsToRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 112 · prototype

```
std::vector<std::string> const & Catch::Config::getSectionsToRun() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782485)

<a id="sym-1782527"></a>

## Catch::Config::testSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 114 · prototype

```
TestSpec const & Catch::Config::testSpec() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782488)

<a id="sym-1782528"></a>

## Catch::Config::hasTestFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 115 · prototype

```
bool Catch::Config::hasTestFilters() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782489)

<a id="sym-1782529"></a>

## Catch::Config::showHelp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 117 · prototype

```
bool Catch::Config::showHelp() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782490)

<a id="sym-1782530"></a>

## Catch::Config::getExitGuardFilePath

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 119 · prototype

```
std::string const & Catch::Config::getExitGuardFilePath() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782491)

<a id="sym-1782531"></a>

## Catch::Config::allowThrows

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 122 · prototype

```
bool Catch::Config::allowThrows() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782492)

Комментарий исходника

```
IConfig interface
```

<a id="sym-1782532"></a>

## Catch::Config::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 123 · prototype

```
StringRef Catch::Config::name() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782493)

<a id="sym-1782533"></a>

## Catch::Config::includeSuccessfulResults

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 124 · prototype

```
bool Catch::Config::includeSuccessfulResults() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782494)

<a id="sym-1782534"></a>

## Catch::Config::warnAboutMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 125 · prototype

```
bool Catch::Config::warnAboutMissingAssertions() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782495)

<a id="sym-1782535"></a>

## Catch::Config::warnAboutUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 126 · prototype

```
bool Catch::Config::warnAboutUnmatchedTestSpecs() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782496)

<a id="sym-1782536"></a>

## Catch::Config::zeroTestsCountAsSuccess

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 127 · prototype

```
bool Catch::Config::zeroTestsCountAsSuccess() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782497)

<a id="sym-1782537"></a>

## Catch::Config::showDurations

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 128 · prototype

```
ShowDurations Catch::Config::showDurations() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782498)

<a id="sym-1782538"></a>

## Catch::Config::minDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 129 · prototype

```
double Catch::Config::minDuration() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782499)

<a id="sym-1782539"></a>

## Catch::Config::runOrder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 130 · prototype

```
TestRunOrder Catch::Config::runOrder() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782500)

<a id="sym-1782540"></a>

## Catch::Config::rngSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 131 · prototype

```
uint32_t Catch::Config::rngSeed() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782501)

<a id="sym-1782541"></a>

## Catch::Config::shardCount

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 132 · prototype

```
unsigned int Catch::Config::shardCount() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782502)

<a id="sym-1782542"></a>

## Catch::Config::shardIndex

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 133 · prototype

```
unsigned int Catch::Config::shardIndex() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782503)

<a id="sym-1782543"></a>

## Catch::Config::defaultColourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 134 · prototype

```
ColourMode Catch::Config::defaultColourMode() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782504)

<a id="sym-1782544"></a>

## Catch::Config::shouldDebugBreak

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 135 · prototype

```
bool Catch::Config::shouldDebugBreak() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782505)

<a id="sym-1782545"></a>

## Catch::Config::abortAfter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 136 · prototype

```
int Catch::Config::abortAfter() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782506)

<a id="sym-1782546"></a>

## Catch::Config::showInvisibles

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 137 · prototype

```
bool Catch::Config::showInvisibles() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782507)

<a id="sym-1782547"></a>

## Catch::Config::verbosity

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 138 · prototype

```
Verbosity Catch::Config::verbosity() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782508)

<a id="sym-1782548"></a>

## Catch::Config::skipBenchmarks

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 139 · prototype

```
bool Catch::Config::skipBenchmarks() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782509)

<a id="sym-1782549"></a>

## Catch::Config::benchmarkNoAnalysis

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 140 · prototype

```
bool Catch::Config::benchmarkNoAnalysis() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782510)

<a id="sym-1782550"></a>

## Catch::Config::benchmarkSamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 141 · prototype

```
unsigned int Catch::Config::benchmarkSamples() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782511)

<a id="sym-1782551"></a>

## Catch::Config::benchmarkConfidenceInterval

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 142 · prototype

```
double Catch::Config::benchmarkConfidenceInterval() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782512)

<a id="sym-1782552"></a>

## Catch::Config::benchmarkResamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 143 · prototype

```
unsigned int Catch::Config::benchmarkResamples() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782513)

<a id="sym-1782553"></a>

## Catch::Config::benchmarkWarmupTime

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 144 · prototype

```
std::chrono::milliseconds Catch::Config::benchmarkWarmupTime() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782514)

<a id="sym-1782554"></a>

## Catch::Config::readBazelEnvVars

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_config.hpp, строка 148 · prototype

```
void Catch::Config::readBazelEnvVars()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782515)

Комментарий исходника

```
Reads Bazel env vars and applies them to the config
```

<a id="sym-1782555"></a>

## Catch::getSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_get_random_seed.cpp, строка 15 · function

```
std::uint32_t Catch::getSeed()
```

AST · строки 15–17

```
16 Возвращает getCurrentContext().getConfig()->rngSeed()
```

<a id="sym-1782556"></a>

## Catch::getSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_get_random_seed.hpp, строка 15 · prototype

```
std::uint32_t Catch::getSeed()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782555)

Комментарий исходника

```
! Returns Catch2's current RNG seed.
```

<a id="sym-1782557"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 21 · function

```
Catch::ScopedMessage::ScopedMessage(MessageBuilder && builder)
```

AST · строки 21–26

```
21 Инициализирует — : m_messageId( builder.m_info.sequence )
23 Объявляет — MessageInfo info( CATCH_MOVE( builder.m_info ) );
24 Записывает в info.message значение builder.m_stream.str()
25 Вызывает IResultCapture::pushScopedMessage( CATCH_MOVE( info ) )
```

<a id="sym-1782558"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 28 · function

```
Catch::ScopedMessage::ScopedMessage(ScopedMessage && old)
```

AST · строки 28–31

```
28 Инициализирует — : m_messageId( old.m_messageId )
30 Записывает в old.m_moved значение true
```

<a id="sym-1782559"></a>

## Catch::ScopedMessage::~ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 33 · function

```
Catch::ScopedMessage::~ScopedMessage()
```

AST · строки 33–35

```
34 Если ( !m_moved )
34   Вызывает IResultCapture::popScopedMessage( m_messageId )
```

<a id="sym-1782560"></a>

## Catch::Capturer::Capturer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 38 · function

```
Catch::Capturer::Capturer(StringRef macroName,SourceLineInfo const & lineInfo,ResultWas::OfType resultType,StringRef names)
```

AST · строки 38–99

```
42 Объявляет — auto trimmed = [&] (size_t start, size_t end) { while (names[start] == ',' || isspace(static_cast<unsigned char>(names[start]))) { ++start; } while (names[end] == ',' || isspace(static_cast<unsigned char>(names[end]))) { --end; } return names.substr(start, end - start + 1); };
51 Объявляет — auto skipq = [&] (size_t start, char quote) { for (auto i = start + 1; i < names.size() ; ++i) { if (names[i] == quote) return i; if (names[i] == '\\') ++i; } CATCH_INTERNAL_ERROR("CAPTURE parsing encountered unmatched quote"); };
61 Объявляет — size_t start = 0;
62 Объявляет — std::stack<char> openings;
63 Цикл — for (size_t pos = 0; pos < names.size(); ++pos)
64   Объявляет — char c = names[pos];
65   Выбор ветви — switch (c)
66     Ветка '['
67     Ветка '{'
68     Ветка '('
72       Вызывает openings.push(c)
73       Выходит из ближайшего цикла или switch — break;
74     Ветка ']'
75     Ветка '}'
76     Ветка ')'
78       Вызывает openings.pop()
79       Выходит из ближайшего цикла или switch — break;
80     Ветка '"'
81     Ветка '\''
82       Записывает в pos значение skipq(pos, c)
83       Выходит из ближайшего цикла или switch — break;
84     Ветка ','
85       Если (start != pos && openings.empty())
86         Вызывает m_messages.emplace_back(macroName, lineInfo, resultType)
87         Обновляет m_messages.back().message операцией += с trimmed(start, pos)
88         Обновляет m_messages.back().message операцией += с " := "_sr
89         Записывает в start значение pos
91       Выходит из ближайшего цикла или switch — break;
92     Ветка default
92       Операция — ;
95 Вызывает assert(openings.empty() && "Mismatched openings")
96 Вызывает m_messages.emplace_back(macroName, lineInfo, resultType)
97 Обновляет m_messages.back().message операцией += с trimmed(start, names.size() - 1)
98 Обновляет m_messages.back().message операцией += с " := "_sr
```

<a id="sym-1782561"></a>

## Catch::Capturer::Capturer::__anone88d80dc0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 42 · function

```
Catch::Capturer::Capturer::__anone88d80dc0102(size_t start, size_t end)
```

Лямбда AST · строки 42–50

```
42 Захват лямбды — [&]
43 Цикл с условием — while (names[start] == ',' || isspace(static_cast<unsigned char>(names[start])))
44   Операция — ++start
46 Цикл с условием — while (names[end] == ',' || isspace(static_cast<unsigned char>(names[end])))
47   Операция — --end
49 Возвращает names.substr(start, end - start + 1)
```

<a id="sym-1782562"></a>

## Catch::Capturer::Capturer::__anone88d80dc0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 51 · function

```
Catch::Capturer::Capturer::__anone88d80dc0202(size_t start, char quote)
```

Лямбда AST · строки 51–59

```
51 Захват лямбды — [&]
52 Цикл — for (auto i = start + 1; i < names.size() ; ++i)
53   Если (names[i] == quote)
54     Возвращает i
55   Если (names[i] == '\\')
56     Операция — ++i
58 Вызывает CATCH_INTERNAL_ERROR("CAPTURE parsing encountered unmatched quote")
```

<a id="sym-1782563"></a>

## Catch::Capturer::~Capturer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 100 · function

```
Catch::Capturer::~Capturer()
```

AST · строки 100–105

```
101 Вызывает assert( m_captured == m_messages.size() )
102 Перебор — for (auto const& message : m_messages)
103   Вызывает IResultCapture::popScopedMessage( message.sequence )
```

<a id="sym-1782564"></a>

## Catch::Capturer::captureValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.cpp, строка 107 · function

```
void Catch::Capturer::captureValue(size_t index,std::string const & value)
```

AST · строки 107–112

```
108 Вызывает assert( index < m_messages.size() )
109 Обновляет m_messages[index].message операцией += с value
110 Вызывает IResultCapture::pushScopedMessage( CATCH_MOVE( m_messages[index] ) )
111 Операция — m_captured++
```

<a id="sym-1782565"></a>

## Catch::MessageStream::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 30 · function

```
MessageStream & Catch::MessageStream::operator <<(T const & value)
```

Границы Ctags · строки 30–33

```
31 Операция — m_stream << value
32 Возвращает *this
```

<a id="sym-1782566"></a>

## Catch::MessageBuilder::MessageBuilder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 39 · function

```
Catch::MessageBuilder::MessageBuilder(StringRef macroName,SourceLineInfo const & lineInfo,ResultWas::OfType type)
```

AST · строки 39–42

```
41 Инициализирует — : m_info(macroName, lineInfo, type)
42 Пустое тело функции.
```

<a id="sym-1782567"></a>

## Catch::MessageBuilder::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 45 · function

```
MessageBuilder && Catch::MessageBuilder::operator <<(T const & value)
```

Границы Ctags · строки 45–48

```
46 Операция — m_stream << value
47 Возвращает CATCH_MOVE(*this)
```

<a id="sym-1782568"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 55 · prototype

```
Catch::ScopedMessage::ScopedMessage(MessageBuilder && builder)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782557)

<a id="sym-1782569"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 56 · prototype

```
Catch::ScopedMessage::ScopedMessage(ScopedMessage & duplicate)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1782570"></a>

## Catch::ScopedMessage::ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 57 · prototype

```
Catch::ScopedMessage::ScopedMessage(ScopedMessage && old)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782558)

<a id="sym-1782571"></a>

## Catch::ScopedMessage::~ScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 58 · prototype

```
Catch::ScopedMessage::~ScopedMessage()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782559)

<a id="sym-1782572"></a>

## Catch::Capturer::Capturer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 68 · prototype

```
Catch::Capturer::Capturer(StringRef macroName,SourceLineInfo const & lineInfo,ResultWas::OfType resultType,StringRef names)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782560)

<a id="sym-1782573"></a>

## Catch::Capturer::Capturer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 70 · prototype

```
Catch::Capturer::Capturer(Capturer const &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1782574"></a>

## Catch::Capturer::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 71 · prototype

```
Capturer & Catch::Capturer::operator =(Capturer const &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1782575"></a>

## Catch::Capturer::~Capturer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 73 · prototype

```
Catch::Capturer::~Capturer()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782563)

<a id="sym-1782576"></a>

## Catch::Capturer::captureValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 75 · prototype

```
void Catch::Capturer::captureValue(size_t index,std::string const & value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782564)

<a id="sym-1782577"></a>

## Catch::Capturer::captureValues

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 78 · function

```
void Catch::Capturer::captureValues(size_t index,T const & value)
```

AST · строки 78–80

```
79 Вызывает captureValue( index, Catch::Detail::stringify( value ) )
```

<a id="sym-1782578"></a>

## Catch::Capturer::captureValues

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_message.hpp, строка 83 · function

```
void Catch::Capturer::captureValues(size_t index,T const & value,Ts const &...values)
```

AST · строки 83–86

```
84 Вызывает captureValue( index, Catch::Detail::stringify(value) )
85 Вызывает captureValues( index+1, values... )
```

<a id="sym-1782579"></a>

## Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 29 · prototype

```
Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782580"></a>

## Catch::__anonc02634ae0111::RegistryHub::RegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 38 · prototype

```
Catch::__anonc02634ae0111::RegistryHub::RegistryHub()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782581"></a>

## Catch::__anonc02634ae0111::RegistryHub::getReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 39 · function

```
ReporterRegistry const & Catch::__anonc02634ae0111::RegistryHub::getReporterRegistry() const
```

Границы Ctags · строки 39–41

```
40 Возвращает m_reporterRegistry
```

<a id="sym-1782582"></a>

## Catch::__anonc02634ae0111::RegistryHub::getTestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 42 · function

```
ITestCaseRegistry const & Catch::__anonc02634ae0111::RegistryHub::getTestCaseRegistry() const
```

Границы Ctags · строки 42–44

```
43 Возвращает m_testCaseRegistry
```

<a id="sym-1782583"></a>

## Catch::__anonc02634ae0111::RegistryHub::getTestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 45 · function

```
ITestGroupEventRegistry const & Catch::__anonc02634ae0111::RegistryHub::getTestGroupEventRegistry() const
```

Границы Ctags · строки 45–47

```
46 Возвращает m_testGroupEventRegistry
```

<a id="sym-1782584"></a>

## Catch::__anonc02634ae0111::RegistryHub::getExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 48 · function

```
IExceptionTranslatorRegistry const & Catch::__anonc02634ae0111::RegistryHub::getExceptionTranslatorRegistry() const
```

Границы Ctags · строки 48–50

```
49 Возвращает m_exceptionTranslatorRegistry
```

<a id="sym-1782585"></a>

## Catch::__anonc02634ae0111::RegistryHub::getTagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 51 · function

```
ITagAliasRegistry const & Catch::__anonc02634ae0111::RegistryHub::getTagAliasRegistry() const
```

Границы Ctags · строки 51–53

```
52 Возвращает m_tagAliasRegistry
```

<a id="sym-1782586"></a>

## Catch::__anonc02634ae0111::RegistryHub::getStartupExceptionRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 54 · function

```
StartupExceptionRegistry const & Catch::__anonc02634ae0111::RegistryHub::getStartupExceptionRegistry() const
```

Границы Ctags · строки 54–56

```
55 Возвращает m_exceptionRegistry
```

<a id="sym-1782587"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 59 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

AST · строки 59–61

```
60 Вызывает m_reporterRegistry.registerReporter( name, CATCH_MOVE(factory) )
```

<a id="sym-1782588"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 62 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

AST · строки 62–64

```
63 Вызывает m_reporterRegistry.registerListener( CATCH_MOVE(factory) )
```

<a id="sym-1782589"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 65 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

Передаёт управление m_testGroupEventRegistry.registerTestGroupEvent с аргументами  group, stage, invoker . Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает m_testGroupEventRegistry.registerTestGroupEvent( group, stage, invoker )
```

<a id="sym-1782590"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 68 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerTest(Detail::unique_ptr<TestCaseInfo> && testInfo,Detail::unique_ptr<ITestInvoker> && invoker)
```

AST · строки 68–70

```
69 Вызывает m_testCaseRegistry.registerTest( CATCH_MOVE(testInfo), CATCH_MOVE(invoker) )
```

<a id="sym-1782591"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 71 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

AST · строки 71–73

```
72 Вызывает m_exceptionTranslatorRegistry.registerTranslator( CATCH_MOVE(translator) )
```

<a id="sym-1782592"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerTagAlias

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 74 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerTagAlias(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

Передаёт управление m_tagAliasRegistry.add с аргументами  alias, tag, lineInfo . Сам вызов записан как отдельная инструкция.

AST · строки 74–76

```
75 Вызывает m_tagAliasRegistry.add( alias, tag, lineInfo )
```

<a id="sym-1782593"></a>

## Catch::__anonc02634ae0111::RegistryHub::registerStartupException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 77 · function

```
void Catch::__anonc02634ae0111::RegistryHub::registerStartupException()
```

AST · строки 77–83

```
78 Ветка препроцессора — #if !defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
79   Вызывает m_exceptionRegistry.add(std::current_exception())
80   Ветка препроцессора — #else
81     Вызывает CATCH_INTERNAL_ERROR("Attempted to register active exception under CATCH_CONFIG_DISABLE_EXCEPTIONS!")
```

<a id="sym-1782594"></a>

## Catch::__anonc02634ae0111::RegistryHub::getMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 84 · function

```
IMutableEnumValuesRegistry & Catch::__anonc02634ae0111::RegistryHub::getMutableEnumValuesRegistry()
```

Границы Ctags · строки 84–86

```
85 Возвращает m_enumValuesRegistry
```

<a id="sym-1782595"></a>

## Catch::getRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 101 · function

```
IRegistryHub const & Catch::getRegistryHub()
```

Возвращает результат RegistryHubSingleton::get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–103

```
102 Возвращает RegistryHubSingleton::get()
```

<a id="sym-1782596"></a>

## Catch::getMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 104 · function

```
IMutableRegistryHub & Catch::getMutableRegistryHub()
```

Возвращает результат RegistryHubSingleton::getMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–106

```
105 Возвращает RegistryHubSingleton::getMutable()
```

<a id="sym-1782597"></a>

## Catch::cleanUp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 107 · function

```
void Catch::cleanUp()
```

Передаёт управление cleanupSingletons без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–109

```
108 Вызывает cleanupSingletons()
```

<a id="sym-1782598"></a>

## Catch::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_registry_hub.cpp, строка 110 · function

```
std::string Catch::translateActiveException()
```

AST · строки 110–112

```
111 Возвращает getRegistryHub().getExceptionTranslatorRegistry().translateActiveException()
```

<a id="sym-1782599"></a>

## Catch::SectionInfo::SectionInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_section_info.hpp, строка 24 · function

```
Catch::SectionInfo::SectionInfo(SourceLineInfo const & _lineInfo,std::string _name,const char * const=nullptr)
```

AST · строки 24–28

```
25 Инициализирует — : name(CATCH_MOVE(_name)), lineInfo(_lineInfo)
28 Пустое тело функции.
```

<a id="sym-1782600"></a>

## Catch::__anon83d7c7fb0111::createReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 38 · function

```
IEventListenerPtr Catch::__anon83d7c7fb0111::createReporter(std::string const & reporterName,ReporterConfig && config)
```

AST · строки 38–43

```
39 Объявляет — auto reporter = Catch::getRegistryHub().getReporterRegistry().create(reporterName, CATCH_MOVE(config));
40 Вызывает CATCH_ENFORCE(reporter, "No reporter registered with name: '" << reporterName << '\'')
42 Возвращает reporter
```

<a id="sym-1782601"></a>

## Catch::__anon83d7c7fb0111::prepareReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 45 · function

```
IEventListenerPtr Catch::__anon83d7c7fb0111::prepareReporters(Config const * config)
```

AST · строки 45–74

```
46 Если (Catch::getRegistryHub().getReporterRegistry().getListeners().empty() && config->getProcessedReporterSpecs().size() == 1)
48   Объявляет — auto const& spec = config->getProcessedReporterSpecs()[0];
49   Возвращает createReporter( spec.name, ReporterConfig( config, makeStream( spec.outputFilename ), spec.colourMode, spec.customOptions ) )
57 Объявляет — auto multi = Detail::make_unique<MultiReporter>(config);
59 Объявляет — auto const& listeners = Catch::getRegistryHub().getReporterRegistry().getListeners();
60 Перебор — for (auto const& listener : listeners)
61   Вызывает multi->addListener(listener->create(config))
64 Перебор — for ( auto const& reporterSpec : config->getProcessedReporterSpecs() )
65   Вызывает multi->addReporter( createReporter( reporterSpec.name, ReporterConfig( config, makeStream( reporterSpec.outputFilename ), reporterSpec.colourMode, reporterSpec.customOptions ) ) )
73 Возвращает multi
```

<a id="sym-1782602"></a>

## Catch::__anon83d7c7fb0111::TestGroup::TestGroup

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 78 · function

```
Catch::__anon83d7c7fb0111::TestGroup::TestGroup(IEventListenerPtr && reporter,Config const * config)
```

AST · строки 78–112

```
78 Инициализирует — : m_reporter(reporter.get()), m_config{config}, m_context{config, CATCH_MOVE(reporter)}
83 Вызывает assert( m_config->testSpec().getInvalidSpecs().empty() && "Invalid test specs should be handled before running tests" )
86 Объявляет — auto const& allTestCases = getAllTestCasesSorted(*m_config);
87 Объявляет — auto const& testSpec = m_config->testSpec();
88 Если ( !testSpec.hasFilters() )
89   Объявляет — auto const& allGroups = getRegistryHub().getTestCaseRegistry().getAllGroups();
90   Перебор — for ( auto const& group : allGroups )
91     Вызывает m_filtered_groups.insert( group.first )
93   Перебор — for ( auto const& test : allTestCases )
94     Если ( !test.getTestCaseInfo().isHidden() )
95       Вызывает m_tests.emplace( &test )
98 Иначе
99   Записывает в m_matches значение testSpec.matchesByFilter( allTestCases, *m_config )
101   Перебор — for ( auto const& match : m_matches )
102     Вызывает m_tests.insert( match.tests.begin(), match.tests.end() )
104     Перебор — for (auto const& test : match.tests)
106       Вызывает m_filtered_groups.insert( test->getTestCaseInfo().group )
111 Записывает в m_tests значение createShard(m_tests, m_config->shardCount(), m_config->shardIndex())
```

<a id="sym-1782603"></a>

## Catch::__anon83d7c7fb0111::TestGroup::execute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 114 · function

```
Totals Catch::__anon83d7c7fb0111::TestGroup::execute()
```

AST · строки 114–139

```
115 Если (!m_context.aborting())
116   Вызывает m_context.testsStarting(m_filtered_groups)
119 Объявляет — Totals totals;
120 Перебор — for (auto const& testCase : m_tests)
121   Если (!m_context.aborting())
122     Обновляет totals операцией += с m_context.runTest(*testCase)
123   Иначе
124     Вызывает m_reporter->skipTest(testCase->getTestCaseInfo())
127 Если (!m_context.aborting())
128   Вызывает m_context.testsFinished(m_filtered_groups)
131 Перебор — for (auto const& match : m_matches)
132   Если (match.tests.empty())
133     Записывает в m_unmatchedTestSpecs значение true
134     Вызывает m_reporter->noMatchingTestCases( match.name )
138 Возвращает totals
```

<a id="sym-1782604"></a>

## Catch::__anon83d7c7fb0111::TestGroup::hadUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 141 · function

```
bool Catch::__anon83d7c7fb0111::TestGroup::hadUnmatchedTestSpecs() const
```

AST · строки 141–143

```
142 Возвращает m_unmatchedTestSpecs
```

<a id="sym-1782605"></a>

## Catch::__anon83d7c7fb0111::applyFilenamesAsTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 156 · function

```
void Catch::__anon83d7c7fb0111::applyFilenamesAsTags()
```

AST · строки 156–160

```
157 Перебор — for (auto const& testInfo : getRegistryHub().getTestCaseRegistry().getAllInfos())
158   Вызывает testInfo->addFilenameTag()
```

<a id="sym-1782606"></a>

## Catch::__anon83d7c7fb0111::setUpGuardFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 164 · function

```
void Catch::__anon83d7c7fb0111::setUpGuardFile(std::string const & guardFilePath)
```

AST с фрагментами · строки 164–194

```
165 Если ( !guardFilePath.empty() )
166   Ветка препроцессора — #if defined( _MSC_VER )
167     Объявляет — std::FILE* file = nullptr;
168     Если ( fopen_s( &file, guardFilePath.c_str(), "w" ) )
169       Объявляет — char msgBuffer[100];
170       Объявляет — const auto err = errno;
171       Объявляет — std::string errMsg;
172       Если ( !strerror_s( msgBuffer, err ) )
173         Записывает в errMsg значение msgBuffer
174       Иначе
175         Записывает в errMsg значение "Could not translate errno to a string"
178       Операция — #else
179       Объявляет — std::FILE* file = std::fopen( guardFilePath.c_str(), "w" );
180       Если ( !file )
181         Объявляет — const auto err = errno;
182         Объявляет — const char* errMsg = std::strerror( err );
183         Операция — #endif
185         Вызывает CATCH_RUNTIME_ERROR( "Could not open the exit guard file '" << guardFilePath << "' because '" << errMsg << "' (" << err << ')' )
189       Объявляет — const int ret = std::fclose( file );
190       Вызывает CATCH_ENFORCE( ret == 0, "Error when closing the exit guard file: " << ret )
```

<a id="sym-1782607"></a>

## Catch::__anon83d7c7fb0111::tearDownGuardFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 197 · function

```
void Catch::__anon83d7c7fb0111::tearDownGuardFile(std::string const & guardFilePath)
```

AST · строки 197–204

```
198 Если ( !guardFilePath.empty() )
199   Объявляет — const int ret = std::remove( guardFilePath.c_str() );
200   Вызывает CATCH_ENFORCE( ret == 0, "Error when removing the exit guard file: " << ret )
```

<a id="sym-1782608"></a>

## Catch::Session::Session

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 208 · function

```
Catch::Session::Session()
```

AST с фрагментами · строки 208–241

```
209 Объявляет — static bool alreadyInstantiated = false;
210 Если ( alreadyInstantiated )
211   Операция — CATCH_TRY { CATCH_INTERNAL_ERROR( "Only one instance of Catch::Session can ever be used" )
212 Операция — CATCH_CATCH_ALL { getMutableRegistryHub().registerStartupException(); }
```

<a id="sym-1782609"></a>

## Catch::Session::~Session

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 242 · function

```
Catch::Session::~Session()
```

Передаёт управление Catch::cleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–244

```
243 Вызывает Catch::cleanUp()
```

<a id="sym-1782610"></a>

## Catch::Session::showHelp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 246 · function

```
void Catch::Session::showHelp() const
```

AST · строки 246–251

```
247 Операция — Catch::cout() << "\nCatch2 v" << libraryVersion() << '\n' << m_cli << '\n' << "For more detailed usage please see the project docs\n\n" << std::flush
```

<a id="sym-1782611"></a>

## Catch::Session::libIdentify

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 252 · function

```
void Catch::Session::libIdentify()
```

AST · строки 252–258

```
253 Операция — Catch::cout() << std::left << std::setw(16) << "description: " << "A Catch2 test executable\n" << std::left << std::setw(16) << "category: " << "testframework\n" << std::left << std::setw(16) << "framework: " << "Catch2\n" << std::left << std::setw(16) << "version: " << libraryVersion() << '\n' << std::flush
```

<a id="sym-1782612"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 260 · function

```
int Catch::Session::applyCommandLine(int argc,char const * const * argv)
```

AST · строки 260–287

```
261 Если ( m_startupExceptions )
261   Возвращает UnspecifiedErrorExitCode
263 Объявляет — auto result = m_cli.parse( Clara::Args( argc, argv ) );
265 Если ( !result )
266   Вызывает config()
267   Вызывает getCurrentMutableContext().setConfig(m_config.get())
268   Объявляет — auto errStream = makeStream( "%stderr" );
269   Объявляет — auto colour = makeColourImpl( ColourMode::PlatformDefault, errStream.get() );
271   Операция — errStream->stream() << colour->guardColour( Colour::Red ) << "\nError(s) in input:\n" << TextFlow::Column( result.errorMessage() ).indent( 2 ) << "\n\n"
276   Операция — errStream->stream() << "Run with -? for usage\n\n" << std::flush
277   Возвращает UnspecifiedErrorExitCode
280 Если ( m_configData.showHelp )
281   Вызывает showHelp()
282 Если ( m_configData.libIdentify )
283   Вызывает libIdentify()
285 Вызывает m_config.reset()
286 Возвращает 0
```

<a id="sym-1782613"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 290 · function

```
int Catch::Session::applyCommandLine(int argc,wchar_t const * const * argv)
```

AST с фрагментами · строки 290–310

```
292 Объявляет — char **utf8Argv = new char *[ argc ];
294 Цикл — for ( int i = 0; i < argc; ++i )
295   Объявляет — int bufSize = WideCharToMultiByte( CP_UTF8, 0, argv[i], -1, nullptr, 0, nullptr, nullptr );
297   Записывает в utf8Argv[ i ] значение new char[ bufSize ]
299   Вызывает WideCharToMultiByte( CP_UTF8, 0, argv[i], -1, utf8Argv[i], bufSize, nullptr, nullptr )
302 Объявляет — int returnCode = applyCommandLine( argc, utf8Argv );
304 Цикл — for ( int i = 0; i < argc; ++i )
305   Операция — delete [] utf8Argv[ i ]
307 Операция — delete [] utf8Argv
309 Возвращает returnCode
```

<a id="sym-1782614"></a>

## Catch::Session::useConfigData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 313 · function

```
void Catch::Session::useConfigData(ConfigData const & configData)
```

AST · строки 313–316

```
314 Записывает в m_configData значение configData
315 Вызывает m_config.reset()
```

<a id="sym-1782615"></a>

## Catch::Session::run

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 318 · function

```
int Catch::Session::run()
```

AST · строки 318–330

```
319 Если ( ( m_configData.waitForKeypress & WaitForKeypress::BeforeStart ) != 0 )
320   Операция — Catch::cout() << "...waiting for enter/ return before starting\n" << std::flush
321   Вызывает static_cast<void>(std::getchar())
323 Объявляет — int exitCode = runInternal();
325 Если ( ( m_configData.waitForKeypress & WaitForKeypress::BeforeExit ) != 0 )
326   Операция — Catch::cout() << "...waiting for enter/ return before exiting, with code: " << exitCode << '\n' << std::flush
327   Вызывает static_cast<void>(std::getchar())
329 Возвращает exitCode
```

<a id="sym-1782616"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 332 · function

```
Clara::Parser const & Catch::Session::cli() const
```

Границы Ctags · строки 332–334

```
333 Возвращает m_cli
```

<a id="sym-1782617"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 335 · function

```
void Catch::Session::cli(Clara::Parser const & newParser)
```

Выполняет присваивание m_cli из newParser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–337

```
336 Записывает в m_cli значение newParser
```

<a id="sym-1782618"></a>

## Catch::Session::configData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 338 · function

```
ConfigData & Catch::Session::configData()
```

Границы Ctags · строки 338–340

```
339 Возвращает m_configData
```

<a id="sym-1782619"></a>

## Catch::Session::config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 341 · function

```
Config & Catch::Session::config()
```

Границы Ctags · строки 341–345

```
342 Если ( !m_config )
343   Записывает в m_config значение Detail::make_unique<Config>( m_configData )
344 Возвращает *m_config
```

<a id="sym-1782620"></a>

## Catch::Session::runInternal

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.cpp, строка 347 · function

```
int Catch::Session::runInternal()
```

AST с фрагментами · строки 347–428

```
348 Если ( m_startupExceptions )
348   Возвращает UnspecifiedErrorExitCode
350 Если (m_configData.showHelp || m_configData.libIdentify)
351   Возвращает 0
354 Если ( m_configData.shardIndex >= m_configData.shardCount )
355   Операция — Catch::cerr() << "The shard count (" << m_configData.shardCount << ") must be greater than the shard index (" << m_configData.shardIndex << ")\n" << std::flush
359   Возвращает UnspecifiedErrorExitCode
362 Операция — CATCH_TRY { config()
367 Вызывает setUpGuardFile( m_config->getExitGuardFilePath() )
369 Вызывает seedRng( *m_config )
371 Если (m_configData.filenamesAsTags)
372   Вызывает applyFilenamesAsTags()
376 Вызывает getCurrentMutableContext().setConfig(m_config.get())
379 Объявляет — auto reporter = prepareReporters(m_config.get());
381 Объявляет — auto const& invalidSpecs = m_config->testSpec().getInvalidSpecs();
382 Если ( !invalidSpecs.empty() )
383   Перебор — for ( auto const& spec : invalidSpecs )
384     Вызывает reporter->reportInvalidTestSpec( spec )
386   Возвращает InvalidTestSpecExitCode
391 Если (list(*reporter, *m_config))
392   Возвращает 0
395 Объявляет — TestGroup tests { CATCH_MOVE(reporter), m_config.get() };
396 Объявляет — auto const totals = tests.execute();
400 Вызывает tearDownGuardFile( m_config->getExitGuardFilePath() )
402 Если ( tests.hadUnmatchedTestSpecs() && m_config->warnAboutUnmatchedTestSpecs() )
404   Возвращает UnmatchedTestSpecExitCode
407 Если ( totals.testCases.total() == 0 && !m_config->zeroTestsCountAsSuccess() )
409   Возвращает NoTestsRunExitCode
412 Если ( totals.testCases.total() > 0 && totals.testCases.total() == totals.testCases.skipped && !m_config->zeroTestsCountAsSuccess() )
415   Возвращает AllTestsSkippedExitCode
418 Если ( totals.assertions.failed )
418   Возвращает TestFailureExitCode
419 Возвращает 0
```

<a id="sym-1782621"></a>

## Catch::Session::Session

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 30 · prototype

```
Catch::Session::Session()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782608)

<a id="sym-1782622"></a>

## Catch::Session::~Session

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 31 · prototype

```
Catch::Session::~Session()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782609)

<a id="sym-1782623"></a>

## Catch::Session::showHelp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 33 · prototype

```
void Catch::Session::showHelp() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782610)

<a id="sym-1782624"></a>

## Catch::Session::libIdentify

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 34 · prototype

```
void Catch::Session::libIdentify()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782611)

<a id="sym-1782625"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 36 · prototype

```
int Catch::Session::applyCommandLine(int argc,char const * const * argv)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782612)

<a id="sym-1782626"></a>

## Catch::Session::applyCommandLine

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 38 · prototype

```
int Catch::Session::applyCommandLine(int argc,wchar_t const * const * argv)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782613)

<a id="sym-1782627"></a>

## Catch::Session::useConfigData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 41 · prototype

```
void Catch::Session::useConfigData(ConfigData const & configData)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782614)

<a id="sym-1782628"></a>

## Catch::Session::run

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 44 · function

```
int Catch::Session::run(int argc,CharT const * const argv[])
```

AST · строки 44–51

```
45 Если (m_startupExceptions)
46   Возвращает 1
47 Объявляет — int returnCode = applyCommandLine(argc, argv);
48 Если (returnCode == 0)
49   Записывает в returnCode значение run()
50 Возвращает returnCode
```

<a id="sym-1782629"></a>

## Catch::Session::run

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 53 · prototype

```
int Catch::Session::run()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782615)

<a id="sym-1782630"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 55 · prototype

```
Clara::Parser const & Catch::Session::cli() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782616)

<a id="sym-1782631"></a>

## Catch::Session::cli

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 56 · prototype

```
void Catch::Session::cli(Clara::Parser const & newParser)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782617)

<a id="sym-1782632"></a>

## Catch::Session::configData

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 57 · prototype

```
ConfigData & Catch::Session::configData()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782618)

<a id="sym-1782633"></a>

## Catch::Session::config

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 58 · prototype

```
Config & Catch::Session::config()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782619)

<a id="sym-1782634"></a>

## Catch::Session::runInternal

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_session.hpp, строка 60 · prototype

```
int Catch::Session::runInternal()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782620)

<a id="sym-1782635"></a>

## Catch::TagAlias::TagAlias

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tag_alias.hpp, строка 18 · function

```
Catch::TagAlias::TagAlias(std::string const & _tag,SourceLineInfo _lineInfo)
```

AST · строки 18–21

```
18 Инициализирует — : tag(_tag), lineInfo(_lineInfo)
21 Пустое тело функции.
```

<a id="sym-1782636"></a>

## Catch::RegistrarForTagAliases::RegistrarForTagAliases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tag_alias_autoregistrar.cpp, строка 15 · function

```
Catch::RegistrarForTagAliases::RegistrarForTagAliases(char const * alias,char const * tag,SourceLineInfo const & lineInfo)
```

AST с фрагментами · строки 15–22

```
16 Операция — CATCH_TRY { getMutableRegistryHub().registerTagAlias(alias, tag, lineInfo)
```

<a id="sym-1782637"></a>

## Catch::RegistrarForTagAliases::RegistrarForTagAliases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tag_alias_autoregistrar.hpp, строка 18 · prototype

```
Catch::RegistrarForTagAliases::RegistrarForTagAliases(char const * alias,char const * tag,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782636)

<a id="sym-1782638"></a>

## Catch::__anon9a72413d0111::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 25 · function

```
TestCaseProperties Catch::__anon9a72413d0111::operator |(TestCaseProperties lhs,TestCaseProperties rhs)
```

AST · строки 25–29

```
26 Возвращает static_cast<TestCaseProperties>( static_cast<TCP_underlying_type>(lhs) | static_cast<TCP_underlying_type>(rhs) )
```

<a id="sym-1782639"></a>

## Catch::__anon9a72413d0111::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 31 · function

```
TestCaseProperties & Catch::__anon9a72413d0111::operator |=(TestCaseProperties & lhs,TestCaseProperties rhs)
```

Границы Ctags · строки 31–36

```
32 Записывает в lhs значение static_cast<TestCaseProperties>( static_cast<TCP_underlying_type>(lhs) | static_cast<TCP_underlying_type>(rhs) )
35 Возвращает lhs
```

<a id="sym-1782640"></a>

## Catch::__anon9a72413d0111::operator &

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 38 · function

```
TestCaseProperties Catch::__anon9a72413d0111::operator &(TestCaseProperties lhs,TestCaseProperties rhs)
```

AST · строки 38–42

```
39 Возвращает static_cast<TestCaseProperties>( static_cast<TCP_underlying_type>(lhs) & static_cast<TCP_underlying_type>(rhs) )
```

<a id="sym-1782641"></a>

## Catch::__anon9a72413d0111::applies

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 44 · function

```
bool Catch::__anon9a72413d0111::applies(TestCaseProperties tcp)
```

AST · строки 44–48

```
45 Операция — static_assert(static_cast<TCP_underlying_type>(TestCaseProperties::None) == 0, "TestCaseProperties::None must be equal to 0");
47 Возвращает tcp != TestCaseProperties::None
```

<a id="sym-1782642"></a>

## Catch::__anon9a72413d0111::parseSpecialTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 50 · function

```
TestCaseProperties Catch::__anon9a72413d0111::parseSpecialTag(StringRef tag)
```

AST · строки 50–65

```
51 Если ( !tag.empty() && tag[0] == '.' )
52   Возвращает TestCaseProperties::IsHidden
53 Иначе
53   Если ( tag == "!throws"_sr )
54     Возвращает TestCaseProperties::Throws
55   Иначе
55     Если ( tag == "!shouldfail"_sr )
56       Возвращает TestCaseProperties::ShouldFail
57     Иначе
57       Если ( tag == "!mayfail"_sr )
58         Возвращает TestCaseProperties::MayFail
59       Иначе
59         Если ( tag == "!nonportable"_sr )
60           Возвращает TestCaseProperties::NonPortable
61         Иначе
61           Если ( tag == "!benchmark"_sr )
62             Возвращает TestCaseProperties::Benchmark | TestCaseProperties::IsHidden
63           Иначе
64             Возвращает TestCaseProperties::None
```

<a id="sym-1782643"></a>

## Catch::__anon9a72413d0111::isReservedTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 66 · function

```
bool Catch::__anon9a72413d0111::isReservedTag(StringRef tag)
```

AST · строки 66–70

```
67 Возвращает parseSpecialTag( tag ) == TestCaseProperties::None && tag.size() > 0 && !std::isalnum( static_cast<unsigned char>(tag[0]) )
```

<a id="sym-1782644"></a>

## Catch::__anon9a72413d0111::enforceNotReservedTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 71 · function

```
void Catch::__anon9a72413d0111::enforceNotReservedTag(StringRef tag,SourceLineInfo const & _lineInfo)
```

AST · строки 71–76

```
72 Вызывает CATCH_ENFORCE( !isReservedTag(tag), "Tag name: [" << tag << "] is not allowed.\n" << "Tag names starting with non alphanumeric characters are reserved\n" << _lineInfo )
```

<a id="sym-1782645"></a>

## Catch::__anon9a72413d0111::makeDefaultName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 78 · function

```
std::string Catch::__anon9a72413d0111::makeDefaultName()
```

AST · строки 78–81

```
79 Объявляет — static size_t counter = 0;
80 Возвращает "Anonymous test case " + std::to_string(++counter)
```

<a id="sym-1782646"></a>

## Catch::__anon9a72413d0111::extractFilenamePart

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 83 · function

```
StringRef Catch::__anon9a72413d0111::extractFilenamePart(StringRef filename)
```

AST · строки 83–98

```
84 Объявляет — size_t lastDot = filename.size();
85 Цикл с условием — while (lastDot > 0 && filename[lastDot - 1] != '.')
86   Операция — --lastDot
89 Если ( lastDot == 0 )
89   Возвращает StringRef()
91 Операция — --lastDot
92 Объявляет — size_t nameStart = lastDot;
93 Цикл с условием — while (nameStart > 0 && filename[nameStart - 1] != '/' && filename[nameStart - 1] != '\\')
94   Операция — --nameStart
97 Возвращает filename.substr(nameStart, lastDot - nameStart)
```

<a id="sym-1782647"></a>

## Catch::__anon9a72413d0111::sizeOfExtraTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 101 · function

```
size_t Catch::__anon9a72413d0111::sizeOfExtraTags(StringRef filepath)
```

AST · строки 101–105

```
103 Объявляет — const size_t extras = 3 + 3;
104 Возвращает extractFilenamePart(filepath).size() + extras
```

<a id="sym-1782648"></a>

## Catch::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 108 · function

```
bool Catch::operator <(Tag const & lhs,Tag const & rhs)
```

AST · строки 108–111

```
109 Объявляет — Detail::CaseInsensitiveLess cmp;
110 Возвращает cmp( lhs.original, rhs.original )
```

<a id="sym-1782649"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 112 · function

```
bool Catch::operator ==(Tag const & lhs,Tag const & rhs)
```

AST · строки 112–115

```
113 Объявляет — Detail::CaseInsensitiveEqualTo cmp;
114 Возвращает cmp( lhs.original, rhs.original )
```

<a id="sym-1782650"></a>

## Catch::makeTestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 118 · function

```
Detail::unique_ptr<TestCaseInfo> Catch::makeTestCaseInfo(StringRef _className,NameAndTags const & nameAndTags,SourceLineInfo const & _lineInfo,StringRef _group)
```

AST · строки 118–123

```
122 Возвращает Detail::make_unique<TestCaseInfo>(_className, nameAndTags, _lineInfo, _group)
```

<a id="sym-1782651"></a>

## Catch::TestCaseInfo::TestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 125 · function

```
Catch::TestCaseInfo::TestCaseInfo(StringRef _className,NameAndTags const & _nameAndTags,SourceLineInfo const & _lineInfo,StringRef _group)
```

AST · строки 125–203

```
128 Инициализирует — : name( _nameAndTags.name.empty() ? makeDefaultName() : _nameAndTags.name ), group(_group), className( _className ), lineInfo( _lineInfo )
134 Объявляет — StringRef originalTags = _nameAndTags.tags;
137 Объявляет — auto requiredSize = originalTags.size() + sizeOfExtraTags(_lineInfo.file);
138 Вызывает backingTags.reserve(requiredSize)
142 Объявляет — size_t tagStart = 0;
143 Объявляет — size_t tagEnd = 0;
144 Объявляет — bool inTag = false;
145 Цикл — for (size_t idx = 0; idx < originalTags.size(); ++idx)
146   Объявляет — auto c = originalTags[idx];
147   Если (c == '[')
148     Вызывает CATCH_ENFORCE( !inTag, "Found '[' inside a tag while registering test case '" << _nameAndTags.name << "' at " << _lineInfo )
153     Записывает в inTag значение true
154     Записывает в tagStart значение idx
156   Если (c == ']')
157     Вызывает CATCH_ENFORCE( inTag, "Found unmatched ']' while registering test case '" << _nameAndTags.name << "' at " << _lineInfo )
162     Записывает в inTag значение false
163     Записывает в tagEnd значение idx
164     Вызывает assert(tagStart < tagEnd)
169     Объявляет — StringRef tagStr = originalTags.substr(tagStart+1, tagEnd - tagStart - 1);
170     Вызывает CATCH_ENFORCE( !tagStr.empty(), "Found an empty tag while registering test case '" << _nameAndTags.name << "' at " << _lineInfo )
175     Вызывает enforceNotReservedTag(tagStr, lineInfo)
176     Обновляет properties операцией |= с parseSpecialTag(tagStr)
180     Если (tagStr.size() > 1 && tagStr[0] == '.')
181       Записывает в tagStr значение tagStr.substr(1, tagStr.size() - 1)
186     Вызывает internalAppendTag(tagStr)
189 Вызывает CATCH_ENFORCE( !inTag, "Found an unclosed tag while registering test case '" << _nameAndTags.name << "' at " << _lineInfo )
195 Если (isHidden())
196   Вызывает internalAppendTag("."_sr)
200 Вызывает std::sort(begin(tags), end(tags))
201 Вызывает tags.erase(std::unique(begin(tags), end(tags)), end(tags))
```

<a id="sym-1782652"></a>

## Catch::TestCaseInfo::isHidden

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 205 · function

```
bool Catch::TestCaseInfo::isHidden() const
```

Возвращает результат applies с аргументами  properties & TestCaseProperties::IsHidden . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–207

```
206 Возвращает applies( properties & TestCaseProperties::IsHidden )
```

<a id="sym-1782653"></a>

## Catch::TestCaseInfo::throws

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 208 · function

```
bool Catch::TestCaseInfo::throws() const
```

Возвращает результат applies с аргументами  properties & TestCaseProperties::Throws . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–210

```
209 Возвращает applies( properties & TestCaseProperties::Throws )
```

<a id="sym-1782654"></a>

## Catch::TestCaseInfo::okToFail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 211 · function

```
bool Catch::TestCaseInfo::okToFail() const
```

AST · строки 211–213

```
212 Возвращает applies( properties & (TestCaseProperties::ShouldFail | TestCaseProperties::MayFail ) )
```

<a id="sym-1782655"></a>

## Catch::TestCaseInfo::expectedToFail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 214 · function

```
bool Catch::TestCaseInfo::expectedToFail() const
```

AST · строки 214–216

```
215 Возвращает applies( properties & (TestCaseProperties::ShouldFail) )
```

<a id="sym-1782656"></a>

## Catch::TestCaseInfo::addFilenameTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 218 · function

```
void Catch::TestCaseInfo::addFilenameTag()
```

AST · строки 218–222

```
219 Объявляет — std::string combined("#");
220 Обновляет combined операцией += с extractFilenamePart(lineInfo.file)
221 Вызывает internalAppendTag(combined)
```

<a id="sym-1782657"></a>

## Catch::TestCaseInfo::tagsAsString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 224 · function

```
std::string Catch::TestCaseInfo::tagsAsString() const
```

AST · строки 224–239

```
225 Объявляет — std::string ret;
227 Объявляет — std::size_t full_size = 2 * tags.size();
228 Перебор — for (const auto& tag : tags)
229   Обновляет full_size операцией += с tag.original.size()
231 Вызывает ret.reserve(full_size)
232 Перебор — for (const auto& tag : tags)
233   Вызывает ret.push_back('[')
234   Обновляет ret операцией += с tag.original
235   Вызывает ret.push_back(']')
238 Возвращает ret
```

<a id="sym-1782658"></a>

## Catch::TestCaseInfo::internalAppendTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 241 · function

```
void Catch::TestCaseInfo::internalAppendTag(StringRef tagStr)
```

AST · строки 241–248

```
242 Обновляет backingTags операцией += с '['
243 Объявляет — const auto backingStart = backingTags.size();
244 Обновляет backingTags операцией += с tagStr
245 Объявляет — const auto backingEnd = backingTags.size();
246 Обновляет backingTags операцией += с ']'
247 Вызывает tags.emplace_back(StringRef(backingTags.c_str() + backingStart, backingEnd - backingStart))
```

<a id="sym-1782659"></a>

## Catch::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.cpp, строка 250 · function

```
bool Catch::operator <(TestCaseInfo const & lhs,TestCaseInfo const & rhs)
```

AST · строки 250–267

```
254 Объявляет — const auto cmpGroup = lhs.group.compare( rhs.group );
255 Если ( cmpGroup != 0 )
256   Возвращает cmpGroup < 0
258 Объявляет — const auto cmpName = lhs.name.compare( rhs.name );
259 Если ( cmpName != 0 )
260   Возвращает cmpName < 0
262 Объявляет — const auto cmpClassName = lhs.className.compare( rhs.className );
263 Если ( cmpClassName != 0 )
264   Возвращает cmpClassName < 0
266 Возвращает lhs.tags < rhs.tags
```

<a id="sym-1782660"></a>

## Catch::Tag::Tag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 37 · function

```
Catch::Tag::Tag(StringRef original_)
```

AST · строки 37–39

```
37 Инициализирует — : original(original_)
39 Пустое тело функции.
```

<a id="sym-1782661"></a>

## Catch::TestCaseInfo::TestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 70 · prototype

```
Catch::TestCaseInfo::TestCaseInfo(StringRef _className,NameAndTags const & _nameAndTags,SourceLineInfo const & _lineInfo,StringRef _group=DefaultGroup)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782651)

<a id="sym-1782662"></a>

## Catch::TestCaseInfo::isHidden

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 75 · prototype

```
bool Catch::TestCaseInfo::isHidden() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782652)

<a id="sym-1782663"></a>

## Catch::TestCaseInfo::throws

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 76 · prototype

```
bool Catch::TestCaseInfo::throws() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782653)

<a id="sym-1782664"></a>

## Catch::TestCaseInfo::okToFail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 77 · prototype

```
bool Catch::TestCaseInfo::okToFail() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782654)

<a id="sym-1782665"></a>

## Catch::TestCaseInfo::expectedToFail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 78 · prototype

```
bool Catch::TestCaseInfo::expectedToFail() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782655)

<a id="sym-1782666"></a>

## Catch::TestCaseInfo::addFilenameTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 81 · prototype

```
void Catch::TestCaseInfo::addFilenameTag()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782656)

Комментарий исходника

```
Adds the tag(s) with test's filename (for the -# flag)
```

<a id="sym-1782667"></a>

## Catch::TestCaseInfo::tagsAsString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 88 · prototype

```
std::string Catch::TestCaseInfo::tagsAsString() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782657)

<a id="sym-1782668"></a>

## Catch::TestCaseInfo::internalAppendTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 97 · prototype

```
void Catch::TestCaseInfo::internalAppendTag(StringRef tagString)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782658)

Комментарий исходника

```
Internally we copy tags to the backing storage and then add
refs to this storage to the tags vector.
```

<a id="sym-1782669"></a>

## Catch::TestCaseHandle::TestCaseHandle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 116 · function

```
Catch::TestCaseHandle::TestCaseHandle(TestCaseInfo * info,ITestInvoker * invoker)
```

AST · строки 116–117

```
116 Инициализирует — : m_info(info), m_invoker(invoker)
117 Пустое тело функции.
```

<a id="sym-1782670"></a>

## Catch::TestCaseHandle::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 119 · function

```
void Catch::TestCaseHandle::prepareTestCase() const
```

Передаёт управление m_invoker->prepareTestCase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает m_invoker->prepareTestCase()
```

<a id="sym-1782671"></a>

## Catch::TestCaseHandle::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 123 · function

```
void Catch::TestCaseHandle::tearDownTestCase() const
```

Передаёт управление m_invoker->tearDownTestCase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает m_invoker->tearDownTestCase()
```

<a id="sym-1782672"></a>

## Catch::TestCaseHandle::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 127 · function

```
void Catch::TestCaseHandle::invoke() const
```

Передаёт управление m_invoker->invoke без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–129

```
128 Вызывает m_invoker->invoke()
```

<a id="sym-1782673"></a>

## Catch::TestCaseHandle::getTestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 131 · function

```
TestCaseInfo const & Catch::TestCaseHandle::getTestCaseInfo() const
```

Границы Ctags · строки 131–133

```
132 Возвращает *m_info
```

<a id="sym-1782674"></a>

## Catch::makeTestCaseInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_case_info.hpp, строка 137 · prototype

```
Detail::unique_ptr<TestCaseInfo> Catch::makeTestCaseInfo(StringRef className,NameAndTags const & nameAndTags,SourceLineInfo const & lineInfo,StringRef group=DefaultGroup)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782650)

<a id="sym-1782675"></a>

## Catch::TestGroupHandle::setBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 13 · function

```
void Catch::TestGroupHandle::setBeforeAllTestsInvoker(IGroupLifecycleEventInvoker * beforeAllTestsInvoker)
```

AST · строки 13–22

```
14 Если (!m_beforeAllTestsInvoker)
16   Записывает в m_beforeAllTestsInvoker значение beforeAllTestsInvoker
18 Иначе
20   Вызывает CATCH_RUNTIME_ERROR("Before all tests handler already set for group " << m_group)
```

<a id="sym-1782676"></a>

## Catch::TestGroupHandle::setAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 24 · function

```
void Catch::TestGroupHandle::setAfterAllTestsInvoker(IGroupLifecycleEventInvoker * afterAllTestsInvoker)
```

AST · строки 24–33

```
25 Если (!m_afterAllTestsInvoker)
27   Записывает в m_afterAllTestsInvoker значение afterAllTestsInvoker
29 Иначе
31   Вызывает CATCH_RUNTIME_ERROR("After all tests handler already set for group " << m_group)
```

<a id="sym-1782677"></a>

## Catch::TestGroupHandle::setBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 35 · function

```
void Catch::TestGroupHandle::setBeforeEachTestInvoker(IGroupLifecycleEventInvoker * beforeEachTestInvoker)
```

AST · строки 35–44

```
36 Если (!m_beforeEachTestInvoker)
38   Записывает в m_beforeEachTestInvoker значение beforeEachTestInvoker
40 Иначе
42   Вызывает CATCH_RUNTIME_ERROR("Before each test handler already set for group " << m_group)
```

<a id="sym-1782678"></a>

## Catch::TestGroupHandle::setAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 46 · function

```
void Catch::TestGroupHandle::setAfterEachTestInvoker(IGroupLifecycleEventInvoker * afterEachTestInvoker)
```

AST · строки 46–55

```
47 Если (!m_afterEachTestInvoker)
49   Записывает в m_afterEachTestInvoker значение afterEachTestInvoker
51 Иначе
53   Вызывает CATCH_RUNTIME_ERROR("After each test handler already set for group " << m_group)
```

<a id="sym-1782679"></a>

## Catch::TestGroupHandle::setBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 57 · function

```
void Catch::TestGroupHandle::setBeforeAllGlobalInvoker(IGroupLifecycleEventInvoker * beforeAllGlobalInvoker)
```

AST · строки 57–66

```
58 Если (!m_beforeAllGlobalInvoker)
60   Записывает в m_beforeAllGlobalInvoker значение beforeAllGlobalInvoker
62 Иначе
64   Вызывает CATCH_RUNTIME_ERROR("Before all global handler already set for group " << m_group)
```

<a id="sym-1782680"></a>

## Catch::TestGroupHandle::setAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 68 · function

```
void Catch::TestGroupHandle::setAfterAllGlobalInvoker(IGroupLifecycleEventInvoker * afterAllGlobalInvoker)
```

AST · строки 68–77

```
69 Если (!m_afterAllGlobalInvoker)
71   Записывает в m_afterAllGlobalInvoker значение afterAllGlobalInvoker
73 Иначе
75   Вызывает CATCH_RUNTIME_ERROR("After all global handler already set for group " << m_group)
```

<a id="sym-1782681"></a>

## Catch::TestGroupHandle::getBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 79 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllTestsInvoker() const
```

AST · строки 79–81

```
80 Возвращает m_beforeAllTestsInvoker
```

<a id="sym-1782682"></a>

## Catch::TestGroupHandle::getAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 83 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllTestsInvoker() const
```

AST · строки 83–85

```
84 Возвращает m_afterAllTestsInvoker
```

<a id="sym-1782683"></a>

## Catch::TestGroupHandle::getBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 87 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeEachTestInvoker() const
```

AST · строки 87–89

```
88 Возвращает m_beforeEachTestInvoker
```

<a id="sym-1782684"></a>

## Catch::TestGroupHandle::getAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 91 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterEachTestInvoker() const
```

AST · строки 91–93

```
92 Возвращает m_afterEachTestInvoker
```

<a id="sym-1782685"></a>

## Catch::TestGroupHandle::getBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 95 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllGlobalInvoker() const
```

AST · строки 95–97

```
96 Возвращает m_beforeAllGlobalInvoker
```

<a id="sym-1782686"></a>

## Catch::TestGroupHandle::getAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 99 · function

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllGlobalInvoker() const
```

AST · строки 99–101

```
100 Возвращает m_afterAllGlobalInvoker
```

<a id="sym-1782687"></a>

## Catch::TestGroupHandle::getGroupName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.cpp, строка 103 · function

```
std::string const & Catch::TestGroupHandle::getGroupName() const
```

Границы Ctags · строки 103–105

```
104 Возвращает m_group
```

<a id="sym-1782688"></a>

## Catch::TestGroupHandle::TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 31 · function

```
Catch::TestGroupHandle::TestGroupHandle(std::string group)
```

AST · строки 31–32

```
31 Инициализирует — : m_group( group )
32 Пустое тело функции.
```

<a id="sym-1782689"></a>

## Catch::TestGroupHandle::TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 34 · function

```
Catch::TestGroupHandle::TestGroupHandle()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1782690"></a>

## Catch::TestGroupHandle::~TestGroupHandle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 36 · function

```
Catch::TestGroupHandle::~TestGroupHandle()
```

AST · строки 36–43

```
37 Операция — delete m_beforeAllTestsInvoker
38 Операция — delete m_afterAllTestsInvoker
39 Операция — delete m_beforeEachTestInvoker
40 Операция — delete m_afterEachTestInvoker
41 Операция — delete m_beforeAllGlobalInvoker
42 Операция — delete m_afterAllGlobalInvoker
```

<a id="sym-1782691"></a>

## Catch::TestGroupHandle::setBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 45 · prototype

```
void Catch::TestGroupHandle::setBeforeAllTestsInvoker(IGroupLifecycleEventInvoker * beforeAllTestsInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782675)

<a id="sym-1782692"></a>

## Catch::TestGroupHandle::setAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 46 · prototype

```
void Catch::TestGroupHandle::setAfterAllTestsInvoker(IGroupLifecycleEventInvoker * afterAllTestsInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782676)

<a id="sym-1782693"></a>

## Catch::TestGroupHandle::setBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 47 · prototype

```
void Catch::TestGroupHandle::setBeforeEachTestInvoker(IGroupLifecycleEventInvoker * beforeEachTestInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782677)

<a id="sym-1782694"></a>

## Catch::TestGroupHandle::setAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 48 · prototype

```
void Catch::TestGroupHandle::setAfterEachTestInvoker(IGroupLifecycleEventInvoker * afterEachTestInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782678)

<a id="sym-1782695"></a>

## Catch::TestGroupHandle::setBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 49 · prototype

```
void Catch::TestGroupHandle::setBeforeAllGlobalInvoker(IGroupLifecycleEventInvoker * beforeAllGlobalInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782679)

<a id="sym-1782696"></a>

## Catch::TestGroupHandle::setAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 50 · prototype

```
void Catch::TestGroupHandle::setAfterAllGlobalInvoker(IGroupLifecycleEventInvoker * afterAllGlobalInvoker)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782680)

<a id="sym-1782697"></a>

## Catch::TestGroupHandle::getBeforeAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 52 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllTestsInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782681)

<a id="sym-1782698"></a>

## Catch::TestGroupHandle::getAfterAllTestsInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 53 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllTestsInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782682)

<a id="sym-1782699"></a>

## Catch::TestGroupHandle::getBeforeEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 54 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeEachTestInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782683)

<a id="sym-1782700"></a>

## Catch::TestGroupHandle::getAfterEachTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 55 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterEachTestInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782684)

<a id="sym-1782701"></a>

## Catch::TestGroupHandle::getBeforeAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 56 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getBeforeAllGlobalInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782685)

<a id="sym-1782702"></a>

## Catch::TestGroupHandle::getAfterAllGlobalInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 57 · prototype

```
IGroupLifecycleEventInvoker * Catch::TestGroupHandle::getAfterAllGlobalInvoker() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782686)

<a id="sym-1782703"></a>

## Catch::TestGroupHandle::getGroupName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 59 · prototype

```
std::string const & Catch::TestGroupHandle::getGroupName() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782687)

<a id="sym-1782704"></a>

## Catch::TestGroupHandles::getGroupHandle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_group_info.hpp, строка 68 · function

```
TestGroupHandle * Catch::TestGroupHandles::getGroupHandle(std::string group)
```

AST · строки 68–75

```
70 Если ( m_groupHandles.find( group ) == m_groupHandles.end() )
71   Объявляет — TestGroupHandle newGroupHandle( group );
72   Вызывает m_groupHandles.emplace(group, newGroupHandle)
74 Возвращает &m_groupHandles[ group ]
```

<a id="sym-1782705"></a>

## Catch::TestRunInfo::TestRunInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_run_info.hpp, строка 16 · function

```
Catch::TestRunInfo::TestRunInfo(StringRef _name)
```

AST · строки 16–16

```
16 Инициализирует — : name(_name)
16 Пустое тело функции.
```

<a id="sym-1782706"></a>

## Catch::TestSpec::Pattern::Pattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 22 · function

```
Catch::TestSpec::Pattern::Pattern(std::string const & name)
```

Границы Ctags · строки 22–24

```
24 Пустое тело функции.
```

<a id="sym-1782707"></a>

## Catch::TestSpec::Pattern::~Pattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 26 · prototype

```
Catch::TestSpec::Pattern::~Pattern()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782708"></a>

## Catch::TestSpec::Pattern::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 28 · function

```
std::string const & Catch::TestSpec::Pattern::name() const
```

Границы Ctags · строки 28–30

```
29 Возвращает m_name
```

<a id="sym-1782709"></a>

## Catch::TestSpec::NamePattern::NamePattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 33 · function

```
Catch::TestSpec::NamePattern::NamePattern(std::string const & name,std::string const & filterString)
```

Границы Ctags · строки 33–36

```
36 Пустое тело функции.
```

<a id="sym-1782710"></a>

## Catch::TestSpec::NamePattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 38 · function

```
bool Catch::TestSpec::NamePattern::matches(TestCaseInfo const & testCase) const
```

Возвращает результат m_wildcardPattern.matches с аргументами  testCase.name . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 38–40

```
39 Возвращает m_wildcardPattern.matches( testCase.name )
```

<a id="sym-1782711"></a>

## Catch::TestSpec::NamePattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 42 · function

```
void Catch::TestSpec::NamePattern::serializeTo(std::ostream & out) const
```

Границы Ctags · строки 42–44

```
43 Операция — out << '"' << name() << '"'
```

<a id="sym-1782712"></a>

## Catch::TestSpec::TagPattern::TagPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 47 · function

```
Catch::TestSpec::TagPattern::TagPattern(std::string const & tag,std::string const & filterString)
```

Границы Ctags · строки 47–50

```
50 Пустое тело функции.
```

<a id="sym-1782713"></a>

## Catch::TestSpec::TagPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 52 · function

```
bool Catch::TestSpec::TagPattern::matches(TestCaseInfo const & testCase) const
```

Границы Ctags · строки 52–56

```
53 Возвращает std::find( begin( testCase.tags ), end( testCase.tags ), Tag( m_tag ) ) != end( testCase.tags )
```

<a id="sym-1782714"></a>

## Catch::TestSpec::TagPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 58 · function

```
void Catch::TestSpec::TagPattern::serializeTo(std::ostream & out) const
```

Границы Ctags · строки 58–60

```
59 Операция — out << name()
```

<a id="sym-1782715"></a>

## Catch::TestSpec::GroupPattern::GroupPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 62 · function

```
Catch::TestSpec::GroupPattern::GroupPattern(std::string const & group,std::string const & filterString)
```

Границы Ctags · строки 62–65

```
65 Пустое тело функции.
```

<a id="sym-1782716"></a>

## Catch::TestSpec::GroupPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 67 · function

```
bool Catch::TestSpec::GroupPattern::matches(TestCaseInfo const & testCase) const
```

Границы Ctags · строки 67–69

```
68 Возвращает m_wildcardPatternGroup.matches( testCase.group.data() )
```

<a id="sym-1782717"></a>

## Catch::TestSpec::GroupPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 71 · function

```
void Catch::TestSpec::GroupPattern::serializeTo(std::ostream & out) const
```

Границы Ctags · строки 71–73

```
72 Операция — out << '<' << name() << '>'
```

<a id="sym-1782718"></a>

## Catch::TestSpec::Filter::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 75 · function

```
bool Catch::TestSpec::Filter::matches(TestCaseInfo const & testCase) const
```

Границы Ctags · строки 75–89

```
76 Объявляет — bool should_use = !testCase.isHidden();
77 Перебор — for (auto const& pattern : m_required)
78   Записывает в should_use значение true
79   Если (!pattern->matches(testCase))
80     Возвращает false
83 Перебор — for (auto const& pattern : m_forbidden)
84   Если (pattern->matches(testCase))
85     Возвращает false
88 Возвращает should_use
```

<a id="sym-1782719"></a>

## Catch::TestSpec::Filter::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 91 · function

```
void Catch::TestSpec::Filter::serializeTo(std::ostream & out) const
```

Границы Ctags · строки 91–107

```
92 Объявляет — bool first = true;
93 Перебор — for ( auto const& pattern : m_required )
94   Если ( !first )
95     Операция — out << ' '
97   Операция — out << *pattern
98   Записывает в first значение false
100 Перебор — for ( auto const& pattern : m_forbidden )
101   Если ( !first )
102     Операция — out << ' '
104   Операция — out << *pattern
105   Записывает в first значение false
```

<a id="sym-1782720"></a>

## Catch::TestSpec::extractFilterName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 110 · function

```
std::string Catch::TestSpec::extractFilterName(Filter const & filter)
```

AST · строки 110–114

```
111 Объявляет — Catch::ReusableStringStream sstr;
112 Операция — sstr << filter
113 Возвращает sstr.str()
```

<a id="sym-1782721"></a>

## Catch::TestSpec::hasFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 116 · function

```
bool Catch::TestSpec::hasFilters() const
```

AST · строки 116–118

```
117 Возвращает !m_filters.empty()
```

<a id="sym-1782722"></a>

## Catch::TestSpec::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 120 · function

```
bool Catch::TestSpec::matches(TestCaseInfo const & testCase) const
```

AST · строки 120–122

```
121 Возвращает std::any_of( m_filters.begin(), m_filters.end(), [&]( Filter const& f ){ return f.matches( testCase ); } )
```

<a id="sym-1782723"></a>

## Catch::TestSpec::matches::__anon6a9a11810102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 121 · function

```
Catch::TestSpec::matches::__anon6a9a11810102( Filter const& f )
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [&]
121 Возвращает f.matches( testCase )
```

<a id="sym-1782724"></a>

## Catch::TestSpec::matchesByFilter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 124 · function

```
TestSpec::Matches Catch::TestSpec::matchesByFilter(std::vector<TestCaseHandle> const & testCases,IConfig const & config) const
```

AST · строки 124–137

```
125 Объявляет — Matches matches;
126 Вызывает matches.reserve( m_filters.size() )
127 Перебор — for ( auto const& filter : m_filters )
128   Объявляет — std::vector<TestCaseHandle const*> currentMatches;
129   Перебор — for ( auto const& test : testCases )
130     Если ( isThrowSafe( test, config ) && filter.matches( test.getTestCaseInfo() ) )
132       Вызывает currentMatches.emplace_back( &test )
133   Вызывает matches.push_back( FilterMatch{ extractFilterName( filter ), currentMatches } )
136 Возвращает matches
```

<a id="sym-1782725"></a>

## Catch::TestSpec::getInvalidSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 139 · function

```
const TestSpec::vectorStrings & Catch::TestSpec::getInvalidSpecs() const
```

Границы Ctags · строки 139–141

```
140 Возвращает m_invalidSpecs
```

<a id="sym-1782726"></a>

## Catch::TestSpec::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.cpp, строка 143 · function

```
void Catch::TestSpec::serializeTo(std::ostream & out) const
```

AST · строки 143–152

```
144 Объявляет — bool first = true;
145 Перебор — for ( auto const& filter : m_filters )
146   Если ( !first )
147     Операция — out << ','
149   Операция — out << filter
150   Записывает в first значение false
```

<a id="sym-1782727"></a>

## Catch::TestSpec::Pattern::Pattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 33 · prototype

```
Catch::TestSpec::Pattern::Pattern(std::string const & name)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782706)

<a id="sym-1782728"></a>

## Catch::TestSpec::Pattern::~Pattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 34 · prototype

```
Catch::TestSpec::Pattern::~Pattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-1782729"></a>

## Catch::TestSpec::Pattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 35 · prototype

```
bool Catch::TestSpec::Pattern::matches(TestCaseInfo const & testCase) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782730"></a>

## Catch::TestSpec::Pattern::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 36 · prototype

```
std::string const & Catch::TestSpec::Pattern::name() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782708)

<a id="sym-1782731"></a>

## Catch::TestSpec::Pattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 38 · prototype

```
void Catch::TestSpec::Pattern::serializeTo(std::ostream & out) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782732"></a>

## Catch::TestSpec::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 40 · function

```
std::ostream & Catch::TestSpec::operator <<(std::ostream & out,Pattern const & pattern)
```

Границы Ctags · строки 40–44

```
42 Вызывает pattern.serializeTo( out )
43 Возвращает out
```

<a id="sym-1782733"></a>

## Catch::TestSpec::NamePattern::NamePattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 51 · prototype

```
Catch::TestSpec::NamePattern::NamePattern(std::string const & name,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782709)

<a id="sym-1782734"></a>

## Catch::TestSpec::NamePattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 52 · prototype

```
bool Catch::TestSpec::NamePattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782710)

<a id="sym-1782735"></a>

## Catch::TestSpec::NamePattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 54 · prototype

```
void Catch::TestSpec::NamePattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782711)

<a id="sym-1782736"></a>

## Catch::TestSpec::TagPattern::TagPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 61 · prototype

```
Catch::TestSpec::TagPattern::TagPattern(std::string const & tag,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782712)

<a id="sym-1782737"></a>

## Catch::TestSpec::TagPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 62 · prototype

```
bool Catch::TestSpec::TagPattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782713)

<a id="sym-1782738"></a>

## Catch::TestSpec::TagPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 64 · prototype

```
void Catch::TestSpec::TagPattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782714)

<a id="sym-1782739"></a>

## Catch::TestSpec::GroupPattern::GroupPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 71 · prototype

```
Catch::TestSpec::GroupPattern::GroupPattern(std::string const & group,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782715)

<a id="sym-1782740"></a>

## Catch::TestSpec::GroupPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 72 · prototype

```
bool Catch::TestSpec::GroupPattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782716)

<a id="sym-1782741"></a>

## Catch::TestSpec::GroupPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 74 · prototype

```
void Catch::TestSpec::GroupPattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782717)

<a id="sym-1782742"></a>

## Catch::TestSpec::Filter::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 84 · prototype

```
void Catch::TestSpec::Filter::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782719)

Комментарий исходника

```
! Serializes this filter into a string that would be parsed into
! an equivalent filter
```

<a id="sym-1782743"></a>

## Catch::TestSpec::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 85 · function

```
std::ostream & Catch::TestSpec::operator <<(std::ostream & out,Filter const & f)
```

Границы Ctags · строки 85–88

```
86 Вызывает f.serializeTo( out )
87 Возвращает out
```

<a id="sym-1782744"></a>

## Catch::TestSpec::Filter::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 90 · prototype

```
bool Catch::TestSpec::Filter::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782718)

<a id="sym-1782745"></a>

## Catch::TestSpec::extractFilterName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 93 · prototype

```
std::string Catch::TestSpec::extractFilterName(Filter const & filter)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782720)

<a id="sym-1782746"></a>

## Catch::TestSpec::hasFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 103 · prototype

```
bool Catch::TestSpec::hasFilters() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782721)

<a id="sym-1782747"></a>

## Catch::TestSpec::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 104 · prototype

```
bool Catch::TestSpec::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782722)

<a id="sym-1782748"></a>

## Catch::TestSpec::matchesByFilter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 105 · prototype

```
Matches Catch::TestSpec::matchesByFilter(std::vector<TestCaseHandle> const & testCases,IConfig const & config) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782724)

<a id="sym-1782749"></a>

## Catch::TestSpec::getInvalidSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 106 · prototype

```
const vectorStrings & Catch::TestSpec::getInvalidSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1782750"></a>

## Catch::TestSpec::serializeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 115 · prototype

```
void Catch::TestSpec::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782726)

Комментарий исходника

```
! Serializes this test spec into a string that would be parsed into
! equivalent test spec
```

<a id="sym-1782751"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_test_spec.hpp, строка 116 · function

```
std::ostream & Catch::operator <<(std::ostream & out,TestSpec const & spec)
```

Границы Ctags · строки 116–120

```
118 Вызывает spec.serializeTo( out )
119 Возвращает out
```

<a id="sym-1782752"></a>

## Catch::__anon444de7380111::getCurrentNanosecondsSinceEpoch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 15 · function

```
uint64_t Catch::__anon444de7380111::getCurrentNanosecondsSinceEpoch()
```

AST · строки 15–17

```
16 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>(std::chrono::steady_clock::now().time_since_epoch()).count()
```

<a id="sym-1782753"></a>

## Catch::Timer::start

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 20 · function

```
void Catch::Timer::start()
```

AST · строки 20–22

```
21 Записывает в m_nanoseconds значение getCurrentNanosecondsSinceEpoch()
```

<a id="sym-1782754"></a>

## Catch::Timer::getElapsedNanoseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 23 · function

```
uint64_t Catch::Timer::getElapsedNanoseconds() const
```

AST · строки 23–25

```
24 Возвращает getCurrentNanosecondsSinceEpoch() - m_nanoseconds
```

<a id="sym-1782755"></a>

## Catch::Timer::getElapsedMicroseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 26 · function

```
uint64_t Catch::Timer::getElapsedMicroseconds() const
```

AST · строки 26–28

```
27 Возвращает getElapsedNanoseconds()/1000
```

<a id="sym-1782756"></a>

## Catch::Timer::getElapsedMilliseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 29 · function

```
unsigned int Catch::Timer::getElapsedMilliseconds() const
```

AST · строки 29–31

```
30 Возвращает static_cast<unsigned int>(getElapsedMicroseconds()/1000)
```

<a id="sym-1782757"></a>

## Catch::Timer::getElapsedSeconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.cpp, строка 32 · function

```
double Catch::Timer::getElapsedSeconds() const
```

AST · строки 32–34

```
33 Возвращает static_cast<double>(getElapsedMicroseconds())/1000000.0
```

<a id="sym-1782758"></a>

## Catch::Timer::start

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.hpp, строка 18 · prototype

```
void Catch::Timer::start()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782753)

<a id="sym-1782759"></a>

## Catch::Timer::getElapsedNanoseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.hpp, строка 19 · prototype

```
uint64_t Catch::Timer::getElapsedNanoseconds() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782754)

<a id="sym-1782760"></a>

## Catch::Timer::getElapsedMicroseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.hpp, строка 20 · prototype

```
uint64_t Catch::Timer::getElapsedMicroseconds() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782755)

<a id="sym-1782761"></a>

## Catch::Timer::getElapsedMilliseconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.hpp, строка 21 · prototype

```
unsigned int Catch::Timer::getElapsedMilliseconds() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782756)

<a id="sym-1782762"></a>

## Catch::Timer::getElapsedSeconds

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_timer.hpp, строка 22 · prototype

```
double Catch::Timer::getElapsedSeconds() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782757)

<a id="sym-1782763"></a>

## Catch::Detail::__anon5e3ce7710111::Endianness::which

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 30 · function

```
Arch Catch::Detail::__anon5e3ce7710111::Endianness::which()
```

AST · строки 30–36

```
31 Объявляет — int one = 1;
34 Объявляет — auto value = *reinterpret_cast<char*>(&one);
35 Возвращает value ? Little : Big
```

<a id="sym-1782764"></a>

## Catch::Detail::__anon5e3ce7710111::fpToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 40 · function

```
std::string Catch::Detail::__anon5e3ce7710111::fpToString(T value,int precision)
```

AST · строки 40–57

```
41 Если (Catch::isnan(value))
42   Возвращает "nan"
45 Объявляет — ReusableStringStream rss;
46 Операция — rss << std::setprecision(precision) << std::fixed << value
49 Объявляет — std::string d = rss.str();
50 Объявляет — std::size_t i = d.find_last_not_of('0');
51 Если (i != std::string::npos && i != d.size() - 1)
52   Если (d[i] == '.')
53     Операция — i++
54   Записывает в d значение d.substr(0, i + 1)
56 Возвращает d
```

<a id="sym-1782765"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 60 · function

```
std::string Catch::Detail::convertIntoString(StringRef string,bool escapeInvisibles)
```

AST · строки 60–96

```
61 Объявляет — std::string ret;
64 Вызывает ret.reserve( string.size() + 2 )
66 Если ( !escapeInvisibles )
67   Обновляет ret операцией += с '"'
68   Обновляет ret операцией += с string
69   Обновляет ret операцией += с '"'
70   Возвращает ret
73 Объявляет — size_t last_start = 0;
74 Объявляет — auto write_to = [&]( size_t idx ) { if ( last_start < idx ) { ret += string.substr( last_start, idx - last_start ); } last_start = idx + 1; };
81 Обновляет ret операцией += с '"'
82 Цикл — for ( size_t i = 0; i < string.size(); ++i )
83   Объявляет — const char c = string[i];
84   Если ( c == '\r' || c == '\n' || c == '\t' || c == '\f' )
85     Вызывает write_to( i )
86     Если ( c == '\r' )
86       Вызывает ret.append( "\\r" )
87     Если ( c == '\n' )
87       Вызывает ret.append( "\\n" )
88     Если ( c == '\t' )
88       Вызывает ret.append( "\\t" )
89     Если ( c == '\f' )
89       Вызывает ret.append( "\\f" )
92 Вызывает write_to( string.size() )
93 Обновляет ret операцией += с '"'
95 Возвращает ret
```

<a id="sym-1782766"></a>

## Catch::Detail::convertIntoString::__anon5e3ce7710202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 74 · function

```
Catch::Detail::convertIntoString::__anon5e3ce7710202( size_t idx )
```

Лямбда AST · строки 74–79

```
74 Захват лямбды — [&]
75 Если ( last_start < idx )
76   Обновляет ret операцией += с string.substr( last_start, idx - last_start )
78 Записывает в last_start значение idx + 1
```

<a id="sym-1782767"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 98 · function

```
std::string Catch::Detail::convertIntoString(StringRef string)
```

AST · строки 98–100

```
99 Возвращает convertIntoString(string, getCurrentContext().getConfig()->showInvisibles())
```

<a id="sym-1782768"></a>

## Catch::Detail::rawMemoryToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 102 · function

```
std::string Catch::Detail::rawMemoryToString(const void * object,std::size_t size)
```

AST · строки 102–116

```
104 Объявляет — int i = 0, end = static_cast<int>( size ), inc = 1;
105 Если ( Endianness::which() == Endianness::Little )
106   Записывает в i значение end-1
107   Записывает в end значение inc = -1
110 Объявляет — unsigned char const *bytes = static_cast<unsigned char const *>(object);
111 Объявляет — ReusableStringStream rss;
112 Операция — rss << "0x" << std::setfill('0') << std::hex
113 Цикл — for( ; i != end; i += inc )
114   Операция — rss << std::setw(2) << static_cast<unsigned>(bytes[i])
115 Возвращает rss.str()
```

<a id="sym-1782769"></a>

## Catch::Detail::makeExceptionHappenedString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 118 · function

```
std::string Catch::Detail::makeExceptionHappenedString()
```

AST · строки 118–122

```
119 Возвращает "{ stringification failed with an exception: \"" + translateActiveException() + "\" }"
```

<a id="sym-1782770"></a>

## Catch::StringMaker::string::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 134 · function

```
std::string Catch::StringMaker::string::convert(const std::string & str)
```

Возвращает результат Detail::convertIntoString с аргументами  str . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает Detail::convertIntoString( str )
```

<a id="sym-1782771"></a>

## Catch::StringMaker::string_view::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 139 · function

```
std::string Catch::StringMaker::string_view::convert(std::string_view str)
```

AST · строки 139–141

```
140 Возвращает Detail::convertIntoString( StringRef( str.data(), str.size() ) )
```

<a id="sym-1782772"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 144 · function

```
std::string Catch::StringMaker::convert(char const * str)
```

AST · строки 144–150

```
145 Если (str)
146   Возвращает Detail::convertIntoString( str )
147 Иначе
148   Возвращает { "{null string}" }
```

<a id="sym-1782773"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 151 · function

```
std::string Catch::StringMaker::convert(char * str)
```

AST · строки 151–157

```
152 Если (str)
153   Возвращает Detail::convertIntoString( str )
154 Иначе
155   Возвращает { "{null string}" }
```

<a id="sym-1782774"></a>

## Catch::StringMaker::wstring::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 160 · function

```
std::string Catch::StringMaker::wstring::convert(const std::wstring & wstr)
```

AST · строки 160–167

```
161 Объявляет — std::string s;
162 Вызывает s.reserve(wstr.size())
163 Перебор — for (auto c : wstr)
164   Обновляет s операцией += с (c <= 0xff) ? static_cast<char>(c) : '?'
166 Возвращает ::Catch::Detail::stringify(s)
```

<a id="sym-1782775"></a>

## Catch::StringMaker::wstring_view::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 170 · function

```
std::string Catch::StringMaker::wstring_view::convert(std::wstring_view str)
```

AST · строки 170–172

```
171 Возвращает StringMaker<std::wstring>::convert(std::wstring(str))
```

<a id="sym-1782776"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 175 · function

```
std::string Catch::StringMaker::convert(wchar_t const * str)
```

AST · строки 175–181

```
176 Если (str)
177   Возвращает ::Catch::Detail::stringify(std::wstring{ str })
178 Иначе
179   Возвращает { "{null string}" }
```

<a id="sym-1782777"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 182 · function

```
std::string Catch::StringMaker::convert(wchar_t * str)
```

AST · строки 182–188

```
183 Если (str)
184   Возвращает ::Catch::Detail::stringify(std::wstring{ str })
185 Иначе
186   Возвращает { "{null string}" }
```

<a id="sym-1782778"></a>

## Catch::StringMaker::byte::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 193 · function

```
std::string Catch::StringMaker::byte::convert(std::byte value)
```

AST · строки 193–195

```
194 Возвращает ::Catch::Detail::stringify(std::to_integer<unsigned long long>(value))
```

<a id="sym-1782779"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 198 · function

```
std::string Catch::StringMaker::convert(int value)
```

AST · строки 198–200

```
199 Возвращает ::Catch::Detail::stringify(static_cast<long long>(value))
```

<a id="sym-1782780"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 201 · function

```
std::string Catch::StringMaker::convert(long value)
```

AST · строки 201–203

```
202 Возвращает ::Catch::Detail::stringify(static_cast<long long>(value))
```

<a id="sym-1782781"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 204 · function

```
std::string Catch::StringMaker::convert(long long value)
```

AST · строки 204–211

```
205 Объявляет — ReusableStringStream rss;
206 Операция — rss << value
207 Если (value > Detail::hexThreshold)
208   Операция — rss << " (0x" << std::hex << value << ')'
210 Возвращает rss.str()
```

<a id="sym-1782782"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 213 · function

```
std::string Catch::StringMaker::convert(unsigned int value)
```

AST · строки 213–215

```
214 Возвращает ::Catch::Detail::stringify(static_cast<unsigned long long>(value))
```

<a id="sym-1782783"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 216 · function

```
std::string Catch::StringMaker::convert(unsigned long value)
```

AST · строки 216–218

```
217 Возвращает ::Catch::Detail::stringify(static_cast<unsigned long long>(value))
```

<a id="sym-1782784"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 219 · function

```
std::string Catch::StringMaker::convert(unsigned long long value)
```

AST · строки 219–226

```
220 Объявляет — ReusableStringStream rss;
221 Операция — rss << value
222 Если (value > Detail::hexThreshold)
223   Операция — rss << " (0x" << std::hex << value << ')'
225 Возвращает rss.str()
```

<a id="sym-1782785"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 228 · function

```
std::string Catch::StringMaker::convert(signed char value)
```

AST · строки 228–244

```
229 Если (value == '\r')
230   Возвращает "'\\r'"
231 Иначе
231   Если (value == '\f')
232     Возвращает "'\\f'"
233   Иначе
233     Если (value == '\n')
234       Возвращает "'\\n'"
235     Иначе
235       Если (value == '\t')
236         Возвращает "'\\t'"
237       Иначе
237         Если ('\0' <= value && value < ' ')
238           Возвращает ::Catch::Detail::stringify(static_cast<unsigned int>(value))
239         Иначе
240           Объявляет — char chstr[] = "' '";
241           Записывает в chstr[1] значение value
242           Возвращает chstr
```

<a id="sym-1782786"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 245 · function

```
std::string Catch::StringMaker::convert(char c)
```

AST · строки 245–247

```
246 Возвращает ::Catch::Detail::stringify(static_cast<signed char>(c))
```

<a id="sym-1782787"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 248 · function

```
std::string Catch::StringMaker::convert(unsigned char value)
```

AST · строки 248–250

```
249 Возвращает ::Catch::Detail::stringify(static_cast<char>(value))
```

<a id="sym-1782788"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 254 · function

```
std::string Catch::StringMaker::convert(float value)
```

AST · строки 254–256

```
255 Возвращает Detail::fpToString(value, precision) + 'f'
```

<a id="sym-1782789"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.cpp, строка 260 · function

```
std::string Catch::StringMaker::convert(double value)
```

Возвращает результат Detail::fpToString с аргументами value, precision. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает Detail::fpToString(value, precision)
```

<a id="sym-1782790"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 34 · prototype

```
std::ostream & operator <<(std::ostream &,Catch_global_namespace_dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782791"></a>

## Catch::Detail::catch_strnlen

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 43 · function

```
std::size_t Catch::Detail::catch_strnlen(const char * str,std::size_t n)
```

AST · строки 43–49

```
44 Объявляет — auto ret = std::char_traits<char>::find(str, n, '\0');
45 Если (ret != nullptr)
46   Возвращает static_cast<std::size_t>(ret - str)
48 Возвращает n
```

<a id="sym-1782792"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 54 · prototype

```
std::string Catch::Detail::convertIntoString(StringRef string,bool escapeInvisibles)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782765)

Комментарий исходника

```
! Encases `string in quotes, and optionally escapes invisibles
```

<a id="sym-1782793"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 58 · prototype

```
std::string Catch::Detail::convertIntoString(StringRef string)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782767)

Комментарий исходника

```
! Encases `string` in quotes, and escapes invisibles if user requested
! it via CLI
```

<a id="sym-1782794"></a>

## Catch::Detail::rawMemoryToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 60 · prototype

```
std::string Catch::Detail::rawMemoryToString(const void * object,std::size_t size)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782768)

<a id="sym-1782795"></a>

## Catch::Detail::rawMemoryToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 63 · function

```
std::string Catch::Detail::rawMemoryToString(const T & object)
```

AST · строки 63–65

```
64 Возвращает rawMemoryToString( &object, sizeof(object) )
```

<a id="sym-1782796"></a>

## Catch::Detail::convertUnknownEnumToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 77 · prototype

```
std::string Catch::Detail::convertUnknownEnumToString(E e)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780797) · [вариант 2](symbols-1783.md#sym-1782804)

Употребления имени в той же области · [строка 2583](symbols-1781.md#sym-1780792) · [строка 97](symbols-1783.md#sym-1782799)

<a id="sym-1782797"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 82 · function

```
Catch::Detail::convertUnstreamable(T const &)
```

Возвращает результат std::string с аргументами Detail::unprintableString. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–84

```
83 Возвращает std::string(Detail::unprintableString)
```

<a id="sym-1782798"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 88 · function

```
Catch::Detail::convertUnstreamable(T const & ex)
```

Возвращает результат ex.what без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–90

```
89 Возвращает ex.what()
```

<a id="sym-1782799"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 96 · function

```
std::enable_if_t<std::is_enum<T>::value,std::string> Catch::Detail::convertUnstreamable(T const & value)
```

Возвращает результат convertUnknownEnumToString с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–98

```
97 Возвращает convertUnknownEnumToString( value )
```

<a id="sym-1782800"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 120 · function

```
std::enable_if_t<::Catch::Detail::IsStreamInsertable_v<Fake>,std::string> Catch::StringMaker::convert(const Fake & value)
```

AST с фрагментами · строки 120–126

```
121 Объявляет — ReusableStringStream rss;
124 Вызывает rss.operator<<(value)
125 Возвращает rss.str()
```

<a id="sym-1782801"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 131 · function

```
std::enable_if_t<!::Catch::Detail::IsStreamInsertable_v<Fake>,std::string> Catch::StringMaker::convert(const Fake & value)
```

AST · строки 131–137

```
132 Ветка препроцессора — #if !defined(CATCH_CONFIG_FALLBACK_STRINGIFIER)
133   Возвращает Detail::convertUnstreamable(value)
134   Ветка препроцессора — #else
135     Возвращает CATCH_CONFIG_FALLBACK_STRINGIFIER(value)
```

<a id="sym-1782802"></a>

## Catch::Detail::makeExceptionHappenedString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 142 · prototype

```
std::string Catch::Detail::makeExceptionHappenedString()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782769)

<a id="sym-1782803"></a>

## Catch::Detail::stringify

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 147 · function

```
std::string Catch::Detail::stringify(const T & e)
```

AST с фрагментами · строки 147–153

```
148 Операция — CATCH_TRY { return ::Catch::StringMaker< std::remove_cv_t<std::remove_reference_t<T>>>::convert( e )
```

<a id="sym-1782804"></a>

## Catch::Detail::convertUnknownEnumToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 156 · function

```
std::string Catch::Detail::convertUnknownEnumToString(E e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CATCH_TOSTRING_HPP_INCLUDED
```

AST · строки 156–158

```
157 Возвращает ::Catch::Detail::stringify(static_cast<std::underlying_type_t<E>>(e))
```

<a id="sym-1782805"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 173 · prototype

```
std::string Catch::StringMaker::convert(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782806"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 179 · prototype

```
std::string Catch::StringMaker::convert(std::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782807"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 185 · prototype

```
std::string Catch::StringMaker::convert(char const * str)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782772)

<a id="sym-1782808"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 189 · prototype

```
std::string Catch::StringMaker::convert(char * str)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782773)

<a id="sym-1782809"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 195 · prototype

```
std::string Catch::StringMaker::convert(const std::wstring & wstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782810"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 201 · prototype

```
std::string Catch::StringMaker::convert(std::wstring_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782811"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 207 · prototype

```
std::string Catch::StringMaker::convert(wchar_t const * str)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782776)

<a id="sym-1782812"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 211 · prototype

```
std::string Catch::StringMaker::convert(wchar_t * str)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782777)

<a id="sym-1782813"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 217 · function

```
std::string Catch::StringMaker::convert(char const * str)
```

AST · строки 217–220

```
218 Возвращает Detail::convertIntoString( StringRef( str, Detail::catch_strnlen( str, SZ ) ) )
```

<a id="sym-1782814"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 224 · function

```
std::string Catch::StringMaker::convert(signed char const * str)
```

AST · строки 224–228

```
225 Объявляет — auto reinterpreted = reinterpret_cast<char const*>(str);
226 Возвращает Detail::convertIntoString( StringRef(reinterpreted, Detail::catch_strnlen(reinterpreted, SZ)))
```

<a id="sym-1782815"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 232 · function

```
std::string Catch::StringMaker::convert(unsigned char const * str)
```

AST · строки 232–236

```
233 Объявляет — auto reinterpreted = reinterpret_cast<char const*>(str);
234 Возвращает Detail::convertIntoString( StringRef(reinterpreted, Detail::catch_strnlen(reinterpreted, SZ)))
```

<a id="sym-1782816"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 242 · prototype

```
std::string Catch::StringMaker::convert(std::byte value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1782817"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 247 · prototype

```
std::string Catch::StringMaker::convert(int value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782779)

<a id="sym-1782818"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 251 · prototype

```
std::string Catch::StringMaker::convert(long value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782780)

<a id="sym-1782819"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 255 · prototype

```
std::string Catch::StringMaker::convert(long long value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782781)

<a id="sym-1782820"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 259 · prototype

```
std::string Catch::StringMaker::convert(unsigned int value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782782)

<a id="sym-1782821"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 263 · prototype

```
std::string Catch::StringMaker::convert(unsigned long value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782783)

<a id="sym-1782822"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 267 · prototype

```
std::string Catch::StringMaker::convert(unsigned long long value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782784)

<a id="sym-1782823"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 272 · function

```
std::string Catch::StringMaker::convert(bool b)
```

AST · строки 272–275

```
273 Объявляет — using namespace std::string_literals;
274 Возвращает b ? "true"s : "false"s
```

<a id="sym-1782824"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 280 · prototype

```
std::string Catch::StringMaker::convert(char c)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782786)

<a id="sym-1782825"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 284 · prototype

```
std::string Catch::StringMaker::convert(signed char value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782785)

<a id="sym-1782826"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 288 · prototype

```
std::string Catch::StringMaker::convert(unsigned char value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782787)

<a id="sym-1782827"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 293 · function

```
std::string Catch::StringMaker::convert(std::nullptr_t)
```

AST · строки 293–296

```
294 Объявляет — using namespace std::string_literals;
295 Возвращает "nullptr"s
```

<a id="sym-1782828"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 301 · prototype

```
std::string Catch::StringMaker::convert(float value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782788)

<a id="sym-1782829"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 307 · prototype

```
std::string Catch::StringMaker::convert(double value)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782789)

<a id="sym-1782830"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 314 · function

```
std::string Catch::StringMaker::convert(U * p)
```

AST · строки 314–320

```
315 Если (p)
316   Возвращает ::Catch::Detail::rawMemoryToString(p)
317 Иначе
318   Возвращает "nullptr"
```

<a id="sym-1782831"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 325 · function

```
std::string Catch::StringMaker::convert(R C::* p)
```

AST · строки 325–331

```
326 Если (p)
327   Возвращает ::Catch::Detail::rawMemoryToString(p)
328 Иначе
329   Возвращает "nullptr"
```

<a id="sym-1782832"></a>

## Catch::Detail::rangeToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 345 · function

```
std::string Catch::Detail::rangeToString(InputIterator first,Sentinel last)
```

AST · строки 345–355

```
346 Объявляет — ReusableStringStream rss;
347 Операция — rss << "{ "
348 Если (first != last)
349   Операция — rss << ::Catch::Detail::stringify(*first)
350   Цикл — for (++first; first != last; ++first)
351     Операция — rss << ", " << ::Catch::Detail::stringify(*first)
353 Операция — rss << " }"
354 Возвращает rss.str()
```

<a id="sym-1782833"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 377 · function

```
std::string Catch::StringMaker::convert(const std::pair<T1,T2> & pair)
```

AST · строки 377–385

```
378 Объявляет — ReusableStringStream rss;
379 Операция — rss << "{ " << ::Catch::Detail::stringify(pair.first) << ", " << ::Catch::Detail::stringify(pair.second) << " }"
384 Возвращает rss.str()
```

<a id="sym-1782834"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 395 · function

```
std::string Catch::StringMaker::convert(const std::optional<T> & optional)
```

AST · строки 395–401

```
396 Если (optional.has_value())
397   Возвращает ::Catch::Detail::stringify(*optional)
398 Иначе
399   Возвращает "{ }"
```

<a id="sym-1782835"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 405 · function

```
std::string Catch::StringMaker::convert(const std::nullopt_t &)
```

AST · строки 405–407

```
406 Возвращает "{ }"
```

<a id="sym-1782836"></a>

## Catch::Detail::TupleElementPrinter::print

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 423 · function

```
void Catch::Detail::TupleElementPrinter::print(const Tuple & tuple,std::ostream & os)
```

AST · строки 423–427

```
424 Операция — os << (N ? ", " : " ") << ::Catch::Detail::stringify(std::get<N>(tuple))
426 Вызывает TupleElementPrinter<Tuple, N + 1>::print(tuple, os)
```

<a id="sym-1782837"></a>

## Catch::Detail::TupleElementPrinter::print

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 435 · function

```
void Catch::Detail::TupleElementPrinter::print(const Tuple &,std::ostream &)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-1782838"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 443 · function

```
std::string Catch::StringMaker::convert(const std::tuple<Types...> & tuple)
```

AST · строки 443–449

```
444 Объявляет — ReusableStringStream rss;
445 Операция — rss << '{'
446 Вызывает Detail::TupleElementPrinter<std::tuple<Types...>>::print(tuple, rss.get())
447 Операция — rss << " }"
448 Возвращает rss.str()
```

<a id="sym-1782839"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 459 · function

```
std::string Catch::StringMaker::convert(const std::monostate &)
```

AST · строки 459–461

```
460 Возвращает "{ }"
```

<a id="sym-1782840"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 466 · function

```
std::string Catch::StringMaker::convert(const std::variant<Elements...> & variant)
```

AST · строки 466–477

```
467 Если (variant.valueless_by_exception())
468   Возвращает "{valueless variant}"
469 Иначе
470   Возвращает std::visit( [](const auto& value) { return ::Catch::Detail::stringify(value); }, variant )
```

<a id="sym-1782841"></a>

## Catch::StringMaker::convert::__anon5e3cfcb60102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 471 · function

```
Catch::StringMaker::convert::__anon5e3cfcb60102(const auto& value)
```

Лямбда AST · строки 471–473

```
471 Захват лямбды — []
472 Возвращает ::Catch::Detail::stringify(value)
```

<a id="sym-1782842"></a>

## Catch::rangeToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 506 · function

```
std::string Catch::rangeToString(Range const & range)
```

AST · строки 506–508

```
507 Возвращает ::Catch::Detail::rangeToString( begin( range ), end( range ) )
```

<a id="sym-1782843"></a>

## Catch::rangeToString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 512 · function

```
std::string Catch::rangeToString(std::vector<bool,Allocator> const & v)
```

AST · строки 512–525

```
513 Объявляет — ReusableStringStream rss;
514 Операция — rss << "{ "
515 Объявляет — bool first = true;
516 Перебор — for( bool b : v )
517   Если ( first )
518     Записывает в first значение false
519   Иначе
520     Операция — rss << ", "
521   Операция — rss << ::Catch::Detail::stringify( b )
523 Операция — rss << " }"
524 Возвращает rss.str()
```

<a id="sym-1782844"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 529 · function

```
std::string Catch::StringMaker::convert(R const & range)
```

Возвращает результат rangeToString с аргументами  range . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–531

```
530 Возвращает rangeToString( range )
```

<a id="sym-1782845"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 536 · function

```
std::string Catch::StringMaker::convert(T const (& arr)[SZ])
```

Возвращает результат rangeToString с аргументами arr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–538

```
537 Возвращает rangeToString(arr)
```

<a id="sym-1782846"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 554 · function

```
std::string Catch::ratio_string::symbol()
```

AST · строки 554–559

```
555 Объявляет — Catch::ReusableStringStream rss;
556 Операция — rss << '[' << Ratio::num << '/' << Ratio::den << ']'
558 Возвращает rss.str()
```

<a id="sym-1782847"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 564 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 564–564

```
564 Возвращает 'a'
```

<a id="sym-1782848"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 568 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 568–568

```
568 Возвращает 'f'
```

<a id="sym-1782849"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 572 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 572–572

```
572 Возвращает 'p'
```

<a id="sym-1782850"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 576 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 576–576

```
576 Возвращает 'n'
```

<a id="sym-1782851"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 580 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 580–580

```
580 Возвращает 'u'
```

<a id="sym-1782852"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 584 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 584–584

```
584 Возвращает 'm'
```

<a id="sym-1782853"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 591 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,Ratio> const & duration)
```

AST · строки 591–595

```
592 Объявляет — ReusableStringStream rss;
593 Операция — rss << duration.count() << ' ' << ratio_string<Ratio>::symbol() << 's'
594 Возвращает rss.str()
```

<a id="sym-1782854"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 599 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<1>> const & duration)
```

AST · строки 599–603

```
600 Объявляет — ReusableStringStream rss;
601 Операция — rss << duration.count() << " s"
602 Возвращает rss.str()
```

<a id="sym-1782855"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 607 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<60>> const & duration)
```

AST · строки 607–611

```
608 Объявляет — ReusableStringStream rss;
609 Операция — rss << duration.count() << " m"
610 Возвращает rss.str()
```

<a id="sym-1782856"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 615 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<3600>> const & duration)
```

AST · строки 615–619

```
616 Объявляет — ReusableStringStream rss;
617 Операция — rss << duration.count() << " h"
618 Возвращает rss.str()
```

<a id="sym-1782857"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 627 · function

```
std::string Catch::StringMaker::convert(std::chrono::time_point<Clock,Duration> const & time_point)
```

AST · строки 627–629

```
628 Возвращает ::Catch::Detail::stringify(time_point.time_since_epoch()) + " since epoch"
```

<a id="sym-1782858"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_tostring.hpp, строка 634 · function

```
std::string Catch::StringMaker::convert(std::chrono::time_point<std::chrono::system_clock,Duration> const & time_point)
```

AST · строки 634–660

```
635 Объявляет — const auto systemish = std::chrono::time_point_cast< std::chrono::system_clock::duration>( time_point );
637 Объявляет — const auto as_time_t = std::chrono::system_clock::to_time_t( systemish );
639 Ветка препроцессора — #ifdef _MSC_VER
640   Объявляет — std::tm timeInfo = {};
641   Объявляет — const auto err = gmtime_s( &timeInfo, &as_time_t );
642   Если ( err )
643     Возвращает "gmtime from provided timepoint has failed. This " "happens e.g. with pre-1970 dates using Microsoft libc"
646   Ветка препроцессора — #else
647     Объявляет — std::tm* timeInfo = std::gmtime( &as_time_t );
650 Объявляет — auto const timeStampSize = sizeof("2017-01-16T17:06:45Z");
651 Объявляет — char timeStamp[timeStampSize];
652 Объявляет — const char * const fmt = "%Y-%m-%dT%H:%M:%SZ";
654 Ветка препроцессора — #ifdef _MSC_VER
655   Вызывает std::strftime(timeStamp, timeStampSize, fmt, &timeInfo)
656   Ветка препроцессора — #else
657     Вызывает std::strftime(timeStamp, timeStampSize, fmt, timeInfo)
659 Возвращает std::string(timeStamp, timeStampSize - 1)
```

<a id="sym-1782859"></a>

## Catch::Counts::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 12 · function

```
Counts Catch::Counts::operator -(Counts const & other) const
```

AST · строки 12–19

```
13 Объявляет — Counts diff;
14 Записывает в diff.passed значение passed - other.passed
15 Записывает в diff.failed значение failed - other.failed
16 Записывает в diff.failedButOk значение failedButOk - other.failedButOk
17 Записывает в diff.skipped значение skipped - other.skipped
18 Возвращает diff
```

<a id="sym-1782860"></a>

## Catch::Counts::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 21 · function

```
Counts & Catch::Counts::operator +=(Counts const & other)
```

Границы Ctags · строки 21–27

```
22 Обновляет passed операцией += с other.passed
23 Обновляет failed операцией += с other.failed
24 Обновляет failedButOk операцией += с other.failedButOk
25 Обновляет skipped операцией += с other.skipped
26 Возвращает *this
```

<a id="sym-1782861"></a>

## Catch::Counts::total

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 29 · function

```
std::uint64_t Catch::Counts::total() const
```

AST · строки 29–31

```
30 Возвращает passed + failed + failedButOk + skipped
```

<a id="sym-1782862"></a>

## Catch::Counts::allPassed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 32 · function

```
bool Catch::Counts::allPassed() const
```

AST · строки 32–34

```
33 Возвращает failed == 0 && failedButOk == 0 && skipped == 0
```

<a id="sym-1782863"></a>

## Catch::Counts::allOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 35 · function

```
bool Catch::Counts::allOk() const
```

Результат определяет оператор == для левого операнда failed и правого операнда 0.

AST · строки 35–37

```
36 Возвращает failed == 0
```

<a id="sym-1782864"></a>

## Catch::Totals::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 39 · function

```
Totals Catch::Totals::operator -(Totals const & other) const
```

AST · строки 39–44

```
40 Объявляет — Totals diff;
41 Записывает в diff.assertions значение assertions - other.assertions
42 Записывает в diff.testCases значение testCases - other.testCases
43 Возвращает diff
```

<a id="sym-1782865"></a>

## Catch::Totals::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 46 · function

```
Totals & Catch::Totals::operator +=(Totals const & other)
```

Границы Ctags · строки 46–50

```
47 Обновляет assertions операцией += с other.assertions
48 Обновляет testCases операцией += с other.testCases
49 Возвращает *this
```

<a id="sym-1782866"></a>

## Catch::Totals::delta

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.cpp, строка 52 · function

```
Totals Catch::Totals::delta(Totals const & prevTotals) const
```

AST · строки 52–63

```
53 Объявляет — Totals diff = *this - prevTotals;
54 Если ( diff.assertions.failed > 0 )
55   Операция — ++diff.testCases.failed
56 Иначе
56   Если ( diff.assertions.failedButOk > 0 )
57     Операция — ++diff.testCases.failedButOk
58   Иначе
58     Если ( diff.assertions.skipped > 0 )
59       Операция — ++ diff.testCases.skipped
60     Иначе
61       Операция — ++diff.testCases.passed
62 Возвращает diff
```

<a id="sym-1782867"></a>

## Catch::Counts::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 16 · prototype

```
Counts Catch::Counts::operator -(Counts const & other) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782859)

<a id="sym-1782868"></a>

## Catch::Counts::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 17 · prototype

```
Counts & Catch::Counts::operator +=(Counts const & other)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782860)

<a id="sym-1782869"></a>

## Catch::Counts::total

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 19 · prototype

```
std::uint64_t Catch::Counts::total() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782861)

<a id="sym-1782870"></a>

## Catch::Counts::allPassed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 20 · prototype

```
bool Catch::Counts::allPassed() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782862)

<a id="sym-1782871"></a>

## Catch::Counts::allOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 21 · prototype

```
bool Catch::Counts::allOk() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782863)

<a id="sym-1782872"></a>

## Catch::Totals::operator -

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 31 · prototype

```
Totals Catch::Totals::operator -(Totals const & other) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782864)

<a id="sym-1782873"></a>

## Catch::Totals::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 32 · prototype

```
Totals & Catch::Totals::operator +=(Totals const & other)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782865)

<a id="sym-1782874"></a>

## Catch::Totals::delta

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_totals.hpp, строка 34 · prototype

```
Totals Catch::Totals::delta(Totals const & prevTotals) const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782866)

<a id="sym-1782875"></a>

## Catch::Detail::registerTranslatorImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_translate_exception.cpp, строка 14 · function

```
void Catch::Detail::registerTranslatorImpl(Detail::unique_ptr<IExceptionTranslator> && translator)
```

AST · строки 14–18

```
16 Вызывает getMutableRegistryHub().registerTranslator( CATCH_MOVE( translator ) )
```

<a id="sym-1782876"></a>

## Catch::Detail::registerTranslatorImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_translate_exception.hpp, строка 19 · prototype

```
void Catch::Detail::registerTranslatorImpl(Detail::unique_ptr<IExceptionTranslator> && translator)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782875)

<a id="sym-1782877"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::ExceptionTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_translate_exception.hpp, строка 28 · function

```
Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::ExceptionTranslator(std::string (* translateFunction)(T const &))
```

AST · строки 28–30

```
29 Инициализирует — : m_translateFunction( translateFunction )
30 Пустое тело функции.
```

<a id="sym-1782878"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::translate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_translate_exception.hpp, строка 32 · function

```
std::string Catch::ExceptionTranslatorRegistrar::ExceptionTranslator::translate(ExceptionTranslators::const_iterator it,ExceptionTranslators::const_iterator itEnd) const
```

AST · строки 32–46

```
33 Ветка препроцессора — #if !defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
34   Защищённый блок — try
35     Если ( it == itEnd )
36       Вызывает std::rethrow_exception(std::current_exception())
37     Иначе
38       Возвращает (*it)->translate( it+1, itEnd )
40     Обработчик исключения — catch( T const& ex )
41       Возвращает m_translateFunction( ex )
43   Ветка препроцессора — #else
44     Возвращает "You should never get here!"
```

<a id="sym-1782879"></a>

## Catch::ExceptionTranslatorRegistrar::ExceptionTranslatorRegistrar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_translate_exception.hpp, строка 54 · function

```
Catch::ExceptionTranslatorRegistrar::ExceptionTranslatorRegistrar(std::string (* translateFunction)(T const &))
```

AST · строки 54–58

```
55 Вызывает Detail::registerTranslatorImpl( Detail::make_unique<ExceptionTranslator<T>>( translateFunction ) )
```

<a id="sym-1782880"></a>

## Catch::Version::Version

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.cpp, строка 13 · function

```
Catch::Version::Version(unsigned int _majorVersion,unsigned int _minorVersion,unsigned int _patchNumber,char const * const _branchName,unsigned int _buildNumber)
```

AST · строки 13–24

```
19 Инициализирует — : majorVersion( _majorVersion ), minorVersion( _minorVersion ), patchNumber( _patchNumber ), branchName( _branchName ), buildNumber( _buildNumber )
24 Пустое тело функции.
```

<a id="sym-1782881"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.cpp, строка 26 · function

```
std::ostream & Catch::operator <<(std::ostream & os,Version const & version)
```

Границы Ctags · строки 26–36

```
27 Операция — os << version.majorVersion << '.' << version.minorVersion << '.' << version.patchNumber
31 Если (version.branchName[0])
32   Операция — os << '-' << version.branchName << '.' << version.buildNumber
35 Возвращает os
```

<a id="sym-1782882"></a>

## Catch::libraryVersion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.cpp, строка 38 · function

```
Version const & Catch::libraryVersion()
```

Границы Ctags · строки 38–41

```
39 Объявляет — static Version version( 3, 11, 0, "", 0 );
40 Возвращает version
```

<a id="sym-1782883"></a>

## Catch::Version::Version

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.hpp, строка 17 · prototype

```
Catch::Version::Version(Version const &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1782884"></a>

## Catch::Version::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.hpp, строка 18 · prototype

```
Version & Catch::Version::operator =(Version const &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1782885"></a>

## Catch::Version::Version

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.hpp, строка 19 · prototype

```
Catch::Version::Version(unsigned int _majorVersion,unsigned int _minorVersion,unsigned int _patchNumber,char const * const _branchName,unsigned int _buildNumber)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782880)

<a id="sym-1782886"></a>

## Catch::libraryVersion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/catch_version.hpp, строка 36 · prototype

```
Version const & Catch::libraryVersion()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782882)

<a id="sym-1782887"></a>

## Catch::GeneratorException::what

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generator_exception.cpp, строка 13 · function

```
const char * Catch::GeneratorException::what() const
```

AST · строки 13–15

```
14 Возвращает m_msg
```

<a id="sym-1782888"></a>

## Catch::GeneratorException::GeneratorException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generator_exception.hpp, строка 22 · function

```
Catch::GeneratorException::GeneratorException(const char * msg)
```

AST · строки 22–24

```
22 Инициализирует — : m_msg(msg)
24 Пустое тело функции.
```

<a id="sym-1782889"></a>

## Catch::GeneratorException::what

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generator_exception.hpp, строка 26 · prototype

```
const char * Catch::GeneratorException::what() const
```

[Разбор связанной реализации](symbols-1783.md#sym-1782887)

<a id="sym-1782890"></a>

## Catch::IGeneratorTracker::~IGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.cpp, строка 16 · prototype

```
Catch::IGeneratorTracker::~IGeneratorTracker()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782891"></a>

## Catch::Generators::Detail::throw_generator_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.cpp, строка 23 · function

```
void Catch::Generators::Detail::throw_generator_exception(char const * msg)
```

Передаёт управление Catch::throw_exception с аргументами GeneratorException{ msg }. Сам вызов записан как отдельная инструкция.

AST · строки 23–25

```
24 Вызывает Catch::throw_exception(GeneratorException{ msg })
```

<a id="sym-1782892"></a>

## Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.cpp, строка 28 · prototype

```
Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782893"></a>

## Catch::Generators::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.cpp, строка 30 · function

```
IGeneratorTracker * Catch::Generators::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

AST · строки 30–32

```
31 Возвращает getResultCapture().acquireGeneratorTracker( generatorName, lineInfo )
```

<a id="sym-1782894"></a>

## Catch::Generators::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.cpp, строка 34 · function

```
IGeneratorTracker * Catch::Generators::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,GeneratorBasePtr && generator)
```

AST · строки 34–39

```
37 Возвращает getResultCapture().createGeneratorTracker( generatorName, lineInfo, CATCH_MOVE( generator ) )
```

<a id="sym-1782895"></a>

## Catch::Generators::Detail::throw_generator_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 29 · prototype

```
void Catch::Generators::Detail::throw_generator_exception(char const * msg)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782891)

Комментарий исходника

```
! Throws GeneratorException with the provided message
```

<a id="sym-1782896"></a>

## Catch::Generators::IGenerator::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 35 · function

```
std::string Catch::Generators::IGenerator::stringifyImpl() const
```

AST · строки 35–37

```
36 Возвращает ::Catch::Detail::stringify( get() )
```

<a id="sym-1782897"></a>

## Catch::Generators::IGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 44 · prototype

```
T const & Catch::Generators::IGenerator::get() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782898"></a>

## Catch::Generators::GeneratorWrapper::GeneratorWrapper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 56 · function

```
Catch::Generators::GeneratorWrapper::GeneratorWrapper(IGenerator<T> * generator)
```

AST · строки 56–57

```
56 Инициализирует — : m_generator(generator)
57 Пустое тело функции.
```

<a id="sym-1782899"></a>

## Catch::Generators::GeneratorWrapper::GeneratorWrapper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 58 · function

```
Catch::Generators::GeneratorWrapper::GeneratorWrapper(GeneratorPtr<T> generator)
```

AST · строки 58–59

```
58 Инициализирует — : m_generator(CATCH_MOVE(generator))
59 Пустое тело функции.
```

<a id="sym-1782900"></a>

## Catch::Generators::GeneratorWrapper::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 61 · function

```
T const & Catch::Generators::GeneratorWrapper::get() const
```

Возвращает результат m_generator->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–63

```
62 Возвращает m_generator->get()
```

<a id="sym-1782901"></a>

## Catch::Generators::GeneratorWrapper::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 64 · function

```
bool Catch::Generators::GeneratorWrapper::next()
```

Возвращает результат m_generator->countedNext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает m_generator->countedNext()
```

<a id="sym-1782902"></a>

## Catch::Generators::SingleValueGenerator::SingleValueGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 74 · function

```
Catch::Generators::SingleValueGenerator::SingleValueGenerator(T const & value)
```

AST · строки 74–76

```
74 Инициализирует — : m_value(value)
76 Пустое тело функции.
```

<a id="sym-1782903"></a>

## Catch::Generators::SingleValueGenerator::SingleValueGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 77 · function

```
Catch::Generators::SingleValueGenerator::SingleValueGenerator(T && value)
```

AST · строки 77–79

```
77 Инициализирует — : m_value(CATCH_MOVE(value))
79 Пустое тело функции.
```

<a id="sym-1782904"></a>

## Catch::Generators::SingleValueGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 81 · function

```
T const & Catch::Generators::SingleValueGenerator::get() const
```

Границы Ctags · строки 81–83

```
82 Возвращает m_value
```

<a id="sym-1782905"></a>

## Catch::Generators::SingleValueGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 84 · function

```
bool Catch::Generators::SingleValueGenerator::next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–86

```
85 Возвращает false
```

<a id="sym-1782906"></a>

## Catch::Generators::FixedValuesGenerator::FixedValuesGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 97 · function

```
Catch::Generators::FixedValuesGenerator::FixedValuesGenerator(std::initializer_list<T> values)
```

AST · строки 97–97

```
97 Инициализирует — : m_values( values )
97 Пустое тело функции.
```

<a id="sym-1782907"></a>

## Catch::Generators::FixedValuesGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 99 · function

```
T const & Catch::Generators::FixedValuesGenerator::get() const
```

Возвращает результат индексирования m_values значением m_idx. Проверка допустимости индекса внутри оператора [] зависит от типа m_values.

Границы Ctags · строки 99–101

```
100 Возвращает m_values[m_idx]
```

<a id="sym-1782908"></a>

## Catch::Generators::FixedValuesGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 102 · function

```
bool Catch::Generators::FixedValuesGenerator::next()
```

AST · строки 102–105

```
103 Операция — ++m_idx
104 Возвращает m_idx < m_values.size()
```

<a id="sym-1782909"></a>

## Catch::Generators::value

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 109 · function

```
GeneratorWrapper<DecayedT> Catch::Generators::value(T && value)
```

AST · строки 109–113

```
110 Возвращает GeneratorWrapper<DecayedT>( Catch::Detail::make_unique<SingleValueGenerator<DecayedT>>( CATCH_FORWARD( value ) ) )
```

<a id="sym-1782910"></a>

## Catch::Generators::values

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 115 · function

```
GeneratorWrapper<T> Catch::Generators::values(std::initializer_list<T> values)
```

AST · строки 115–117

```
116 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<FixedValuesGenerator<T>>(values))
```

<a id="sym-1782911"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 124 · function

```
void Catch::Generators::Generators::add_generator(GeneratorWrapper<T> && generator)
```

AST · строки 124–126

```
125 Вызывает m_generators.emplace_back( CATCH_MOVE( generator ) )
```

<a id="sym-1782912"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 127 · function

```
void Catch::Generators::Generators::add_generator(T const & val)
```

AST · строки 127–129

```
128 Вызывает m_generators.emplace_back( value( val ) )
```

<a id="sym-1782913"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 130 · function

```
void Catch::Generators::Generators::add_generator(T && val)
```

AST · строки 130–132

```
131 Вызывает m_generators.emplace_back( value( CATCH_MOVE( val ) ) )
```

<a id="sym-1782914"></a>

## Catch::Generators::Generators::add_generator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 135 · function

```
std::enable_if_t<!std::is_same<std::decay_t<U>,T>::value> Catch::Generators::Generators::add_generator(U && val)
```

AST · строки 135–137

```
136 Вызывает add_generator( T( CATCH_FORWARD( val ) ) )
```

<a id="sym-1782915"></a>

## Catch::Generators::Generators::add_generators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 139 · function

```
void Catch::Generators::Generators::add_generators(U && valueOrGenerator)
```

AST · строки 139–141

```
140 Вызывает add_generator( CATCH_FORWARD( valueOrGenerator ) )
```

<a id="sym-1782916"></a>

## Catch::Generators::Generators::add_generators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 144 · function

```
void Catch::Generators::Generators::add_generators(U && valueOrGenerator,Gs &&...moreGenerators)
```

AST · строки 144–147

```
145 Вызывает add_generator( CATCH_FORWARD( valueOrGenerator ) )
146 Вызывает add_generators( CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1782917"></a>

## Catch::Generators::Generators::Generators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 151 · function

```
Catch::Generators::Generators::Generators(Gs &&...moreGenerators)
```

AST · строки 151–154

```
152 Вызывает m_generators.reserve(sizeof...(Gs))
153 Вызывает add_generators(CATCH_FORWARD(moreGenerators)...)
```

<a id="sym-1782918"></a>

## Catch::Generators::Generators::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 156 · function

```
T const & Catch::Generators::Generators::get() const
```

Границы Ctags · строки 156–158

```
157 Возвращает m_generators[m_current].get()
```

<a id="sym-1782919"></a>

## Catch::Generators::Generators::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 160 · function

```
bool Catch::Generators::Generators::next()
```

AST · строки 160–169

```
161 Если (m_current >= m_generators.size())
162   Возвращает false
164 Объявляет — const bool current_status = m_generators[m_current].next();
165 Если (!current_status)
166   Операция — ++m_current
168 Возвращает m_current < m_generators.size()
```

<a id="sym-1782920"></a>

## Catch::Generators::table

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 175 · function

```
GeneratorWrapper<std::tuple<std::decay_t<Ts>...>> Catch::Generators::table(std::initializer_list<std::tuple<std::decay_t<Ts>...>> tuples)
```

AST · строки 175–177

```
176 Возвращает values<std::tuple<Ts...>>( tuples )
```

<a id="sym-1782921"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 184 · function

```
Generators<T> Catch::Generators::makeGenerators(GeneratorWrapper<T> && generator,Gs &&...moreGenerators)
```

AST · строки 184–186

```
185 Возвращает Generators<T>(CATCH_MOVE(generator), CATCH_FORWARD(moreGenerators)...)
```

<a id="sym-1782922"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 188 · function

```
Generators<T> Catch::Generators::makeGenerators(GeneratorWrapper<T> && generator)
```

AST · строки 188–190

```
189 Возвращает Generators<T>(CATCH_MOVE(generator))
```

<a id="sym-1782923"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 192 · function

```
Generators<std::decay_t<T>> Catch::Generators::makeGenerators(T && val,Gs &&...moreGenerators)
```

AST · строки 192–194

```
193 Возвращает makeGenerators( value( CATCH_FORWARD( val ) ), CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1782924"></a>

## Catch::Generators::makeGenerators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 196 · function

```
Generators<T> Catch::Generators::makeGenerators(as<T>,U && val,Gs &&...moreGenerators)
```

AST · строки 196–198

```
197 Возвращает makeGenerators( value( T( CATCH_FORWARD( val ) ) ), CATCH_FORWARD( moreGenerators )... )
```

<a id="sym-1782925"></a>

## Catch::Generators::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 200 · prototype

```
IGeneratorTracker * Catch::Generators::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782893)

<a id="sym-1782926"></a>

## Catch::Generators::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 202 · prototype

```
IGeneratorTracker * Catch::Generators::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,GeneratorBasePtr && generator)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782894)

<a id="sym-1782927"></a>

## Catch::Generators::generate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators.hpp, строка 207 · function

```
decltype(generatorExpression ()) ::type Catch::Generators::generate(StringRef generatorName,SourceLineInfo const & lineInfo,L const & generatorExpression)
```

AST · строки 207–223

```
208 Операция — using UnderlyingType = typename decltype(generatorExpression())::type;
210 Объявляет — IGeneratorTracker* tracker = acquireGeneratorTracker( generatorName, lineInfo );
213 Если (!tracker)
214   Записывает в tracker значение createGeneratorTracker( generatorName, lineInfo, Catch::Detail::make_unique<Generators<UnderlyingType>>( generatorExpression() ) )
221 Объявляет — auto const& generator = static_cast<IGenerator<UnderlyingType> const&>( *tracker->getGenerator() );
222 Возвращает generator.get()
```

<a id="sym-1782928"></a>

## Catch::Generators::TakeGenerator::TakeGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 26 · function

```
Catch::Generators::TakeGenerator::TakeGenerator(size_t target,GeneratorWrapper<T> && generator)
```

AST · строки 26–31

```
26 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_target(target)
30 Вызывает assert(target != 0 && "Empty generators are not allowed")
```

<a id="sym-1782929"></a>

## Catch::Generators::TakeGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 32 · function

```
T const & Catch::Generators::TakeGenerator::get() const
```

Возвращает результат m_generator.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–34

```
33 Возвращает m_generator.get()
```

<a id="sym-1782930"></a>

## Catch::Generators::TakeGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 35 · function

```
bool Catch::Generators::TakeGenerator::next()
```

AST · строки 35–48

```
36 Операция — ++m_returned
37 Если (m_returned >= m_target)
38   Возвращает false
41 Объявляет — const auto success = m_generator.next();
44 Если (!success)
45   Записывает в m_returned значение m_target
47 Возвращает success
```

<a id="sym-1782931"></a>

## Catch::Generators::take

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 52 · function

```
GeneratorWrapper<T> Catch::Generators::take(size_t target,GeneratorWrapper<T> && generator)
```

AST · строки 52–54

```
53 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<TakeGenerator<T>>(target, CATCH_MOVE(generator)))
```

<a id="sym-1782932"></a>

## Catch::Generators::FilterGenerator::FilterGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 64 · function

```
Catch::Generators::FilterGenerator::FilterGenerator(P && pred,GeneratorWrapper<T> && generator)
```

AST · строки 64–76

```
64 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_predicate(CATCH_FORWARD(pred))
68 Если (!m_predicate(m_generator.get()))
71   Объявляет — auto has_initial_value = next();
72   Если (!has_initial_value)
73     Вызывает Detail::throw_generator_exception("No valid value found in filtered generator")
```

<a id="sym-1782933"></a>

## Catch::Generators::FilterGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 78 · function

```
T const & Catch::Generators::FilterGenerator::get() const
```

Возвращает результат m_generator.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–80

```
79 Возвращает m_generator.get()
```

<a id="sym-1782934"></a>

## Catch::Generators::FilterGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 82 · function

```
bool Catch::Generators::FilterGenerator::next()
```

AST · строки 82–89

```
83 Объявляет — bool success = m_generator.next();
84 Если (!success)
85   Возвращает false
87 Цикл с условием — while (!m_predicate(m_generator.get()) && (success = m_generator.next()) == true)
87   Операция — ;
88 Возвращает success
```

<a id="sym-1782935"></a>

## Catch::Generators::filter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 94 · function

```
GeneratorWrapper<T> Catch::Generators::filter(Predicate && pred,GeneratorWrapper<T> && generator)
```

AST · строки 94–96

```
95 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<FilterGenerator<T, typename std::remove_reference<Predicate>::type>>(CATCH_FORWARD(pred), CATCH_MOVE(generator)))
```

<a id="sym-1782936"></a>

## Catch::Generators::RepeatGenerator::RepeatGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 109 · function

```
Catch::Generators::RepeatGenerator::RepeatGenerator(size_t repeats,GeneratorWrapper<T> && generator)
```

AST · строки 109–114

```
109 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_target_repeats(repeats)
113 Вызывает assert(m_target_repeats > 0 && "Repeat generator must repeat at least once")
```

<a id="sym-1782937"></a>

## Catch::Generators::RepeatGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 116 · function

```
T const & Catch::Generators::RepeatGenerator::get() const
```

Границы Ctags · строки 116–122

```
117 Если (m_current_repeat == 0)
118   Вызывает m_returned.push_back(m_generator.get())
119   Возвращает m_returned.back()
121 Возвращает m_returned[m_repeat_index]
```

<a id="sym-1782938"></a>

## Catch::Generators::RepeatGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 124 · function

```
bool Catch::Generators::RepeatGenerator::next()
```

AST · строки 124–146

```
131 Если (m_current_repeat == 0)
132   Объявляет — const auto success = m_generator.next();
133   Если (!success)
134     Операция — ++m_current_repeat
136   Возвращает m_current_repeat < m_target_repeats
140 Операция — ++m_repeat_index
141 Если (m_repeat_index == m_returned.size())
142   Записывает в m_repeat_index значение 0
143   Операция — ++m_current_repeat
145 Возвращает m_current_repeat < m_target_repeats
```

<a id="sym-1782939"></a>

## Catch::Generators::repeat

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 150 · function

```
GeneratorWrapper<T> Catch::Generators::repeat(size_t repeats,GeneratorWrapper<T> && generator)
```

AST · строки 150–152

```
151 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RepeatGenerator<T>>(repeats, CATCH_MOVE(generator)))
```

<a id="sym-1782940"></a>

## Catch::Generators::MapGenerator::MapGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 163 · function

```
Catch::Generators::MapGenerator::MapGenerator(F2 && function,GeneratorWrapper<U> && generator)
```

AST · строки 163–167

```
163 Инициализирует — : m_generator(CATCH_MOVE(generator)), m_function(CATCH_FORWARD(function)), m_cache(m_function(m_generator.get()))
167 Пустое тело функции.
```

<a id="sym-1782941"></a>

## Catch::Generators::MapGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 169 · function

```
T const & Catch::Generators::MapGenerator::get() const
```

Границы Ctags · строки 169–171

```
170 Возвращает m_cache
```

<a id="sym-1782942"></a>

## Catch::Generators::MapGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 172 · function

```
bool Catch::Generators::MapGenerator::next()
```

AST · строки 172–178

```
173 Объявляет — const auto success = m_generator.next();
174 Если (success)
175   Записывает в m_cache значение m_function(m_generator.get())
177 Возвращает success
```

<a id="sym-1782943"></a>

## Catch::Generators::map

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 182 · function

```
GeneratorWrapper<T> Catch::Generators::map(Func && function,GeneratorWrapper<U> && generator)
```

AST · строки 182–186

```
183 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<MapGenerator<T, U, Func>>(CATCH_FORWARD(function), CATCH_MOVE(generator)) )
```

<a id="sym-1782944"></a>

## Catch::Generators::map

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 189 · function

```
GeneratorWrapper<T> Catch::Generators::map(Func && function,GeneratorWrapper<U> && generator)
```

AST · строки 189–193

```
190 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<MapGenerator<T, U, Func>>(CATCH_FORWARD(function), CATCH_MOVE(generator)) )
```

<a id="sym-1782945"></a>

## Catch::Generators::ChunkGenerator::ChunkGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 202 · function

```
Catch::Generators::ChunkGenerator::ChunkGenerator(size_t size,GeneratorWrapper<T> generator)
```

AST · строки 202–215

```
202 Инициализирует — : m_chunk_size(size), m_generator(CATCH_MOVE(generator))
205 Вызывает m_chunk.reserve(m_chunk_size)
206 Если (m_chunk_size != 0)
207   Вызывает m_chunk.push_back(m_generator.get())
208   Цикл — for (size_t i = 1; i < m_chunk_size; ++i)
209     Если (!m_generator.next())
210       Вызывает Detail::throw_generator_exception("Not enough values to initialize the first chunk")
212     Вызывает m_chunk.push_back(m_generator.get())
```

<a id="sym-1782946"></a>

## Catch::Generators::ChunkGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 216 · function

```
std::vector<T> const & Catch::Generators::ChunkGenerator::get() const
```

Границы Ctags · строки 216–218

```
217 Возвращает m_chunk
```

<a id="sym-1782947"></a>

## Catch::Generators::ChunkGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 219 · function

```
bool Catch::Generators::ChunkGenerator::next()
```

AST · строки 219–228

```
220 Вызывает m_chunk.clear()
221 Цикл — for (size_t idx = 0; idx < m_chunk_size; ++idx)
222   Если (!m_generator.next())
223     Возвращает false
225   Вызывает m_chunk.push_back(m_generator.get())
227 Возвращает true
```

<a id="sym-1782948"></a>

## Catch::Generators::chunk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_adapters.hpp, строка 232 · function

```
GeneratorWrapper<std::vector<T>> Catch::Generators::chunk(size_t size,GeneratorWrapper<T> && generator)
```

AST · строки 232–236

```
233 Возвращает GeneratorWrapper<std::vector<T>>( Catch::Detail::make_unique<ChunkGenerator<T>>(size, CATCH_MOVE(generator)) )
```

<a id="sym-1782949"></a>

## Catch::Generators::Detail::getSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.cpp, строка 17 · function

```
std::uint32_t Catch::Generators::Detail::getSeed()
```

AST · строки 17–17

```
17 Возвращает sharedRng()()
```

<a id="sym-1782950"></a>

## Catch::Generators::RandomFloatingGenerator::PImpl::PImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.cpp, строка 21 · function

```
Catch::Generators::RandomFloatingGenerator::PImpl::PImpl(long double a,long double b,uint32_t seed)
```

AST · строки 21–22

```
21 Инициализирует — : rng( seed ), dist( a, b )
22 Пустое тело функции.
```

<a id="sym-1782951"></a>

## Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.cpp, строка 28 · function

```
Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator(long double a,long double b,std::uint32_t seed)
```

AST · строки 28–32

```
29 Инициализирует — : m_pimpl(Catch::Detail::make_unique<PImpl>(a, b, seed))
31 Вызывает static_cast<void>( next() )
```

<a id="sym-1782952"></a>

## Catch::Generators::RandomFloatingGenerator::~RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.cpp, строка 34 · prototype

```
Catch::Generators::RandomFloatingGenerator::~RandomFloatingGenerator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782953"></a>

## Catch::Generators::RandomFloatingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.cpp, строка 36 · function

```
bool Catch::Generators::RandomFloatingGenerator::next()
```

AST · строки 36–39

```
37 Записывает в m_current_number значение m_pimpl->dist( m_pimpl->rng )
38 Возвращает true
```

<a id="sym-1782954"></a>

## Catch::Generators::Detail::getSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 23 · prototype

```
std::uint32_t Catch::Generators::Detail::getSeed()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782949)

Комментарий исходника

```
Returns a suitable seed for a random floating generator based off
the primary internal rng. It does so by taking current value from
the rng and returning it as the seed.
```

<a id="sym-1782955"></a>

## Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 32 · function

```
Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator(Float a,Float b,std::uint32_t seed)
```

AST · строки 32–36

```
32 Инициализирует — : m_rng(seed), m_dist(a, b)
35 Вызывает static_cast<void>(next())
```

<a id="sym-1782956"></a>

## Catch::Generators::RandomFloatingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 38 · function

```
Float const & Catch::Generators::RandomFloatingGenerator::get() const
```

Границы Ctags · строки 38–40

```
39 Возвращает m_current_number
```

<a id="sym-1782957"></a>

## Catch::Generators::RandomFloatingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 41 · function

```
bool Catch::Generators::RandomFloatingGenerator::next()
```

AST · строки 41–44

```
42 Записывает в m_current_number значение m_dist(m_rng)
43 Возвращает true
```

<a id="sym-1782958"></a>

## Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 56 · prototype

```
Catch::Generators::RandomFloatingGenerator::RandomFloatingGenerator(long double a,long double b,std::uint32_t seed)
```

[Разбор связанной реализации](symbols-1783.md#sym-1782951)

<a id="sym-1782959"></a>

## Catch::Generators::RandomFloatingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 58 · function

```
long double const & Catch::Generators::RandomFloatingGenerator::get() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_current_number
```

<a id="sym-1782960"></a>

## Catch::Generators::RandomFloatingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 59 · prototype

```
bool Catch::Generators::RandomFloatingGenerator::next()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782953)

<a id="sym-1782961"></a>

## Catch::Generators::RandomIntegerGenerator::RandomIntegerGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 70 · function

```
Catch::Generators::RandomIntegerGenerator::RandomIntegerGenerator(Integer a,Integer b,std::uint32_t seed)
```

AST · строки 70–74

```
70 Инициализирует — : m_rng(seed), m_dist(a, b)
73 Вызывает static_cast<void>(next())
```

<a id="sym-1782962"></a>

## Catch::Generators::RandomIntegerGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 76 · function

```
Integer const & Catch::Generators::RandomIntegerGenerator::get() const
```

Границы Ctags · строки 76–78

```
77 Возвращает m_current_number
```

<a id="sym-1782963"></a>

## Catch::Generators::RandomIntegerGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 79 · function

```
bool Catch::Generators::RandomIntegerGenerator::next()
```

AST · строки 79–82

```
80 Записывает в m_current_number значение m_dist(m_rng)
81 Возвращает true
```

<a id="sym-1782964"></a>

## Catch::Generators::random

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 87 · function

```
std::enable_if_t<std::is_integral<T>::value,GeneratorWrapper<T>> Catch::Generators::random(T a,T b)
```

AST · строки 87–91

```
88 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<RandomIntegerGenerator<T>>(a, b, Detail::getSeed()) )
```

<a id="sym-1782965"></a>

## Catch::Generators::random

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_random.hpp, строка 96 · function

```
std::enable_if_t<std::is_floating_point<T>::value,GeneratorWrapper<T>> Catch::Generators::random(T a,T b)
```

AST · строки 96–100

```
97 Возвращает GeneratorWrapper<T>( Catch::Detail::make_unique<RandomFloatingGenerator<T>>(a, b, Detail::getSeed()) )
```

<a id="sym-1782966"></a>

## Catch::Generators::RangeGenerator::RangeGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 28 · function

```
Catch::Generators::RangeGenerator::RangeGenerator(T const & start,T const & end,T const & step)
```

AST · строки 28–37

```
28 Инициализирует — : m_current(start), m_end(end), m_step(step), m_positive(m_step > T(0))
34 Вызывает assert(m_current != m_end && "Range start and end cannot be equal")
35 Вызывает assert(m_step != T(0) && "Step size cannot be zero")
36 Вызывает assert(((m_positive && m_current <= m_end) || (!m_positive && m_current >= m_end)) && "Step moves away from end")
```

<a id="sym-1782967"></a>

## Catch::Generators::RangeGenerator::RangeGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 39 · function

```
Catch::Generators::RangeGenerator::RangeGenerator(T const & start,T const & end)
```

AST · строки 39–41

```
39 Инициализирует — : RangeGenerator(start, end, (start < end) ? T(1) : T(-1))
41 Пустое тело функции.
```

<a id="sym-1782968"></a>

## Catch::Generators::RangeGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 43 · function

```
T const & Catch::Generators::RangeGenerator::get() const
```

Границы Ctags · строки 43–45

```
44 Возвращает m_current
```

<a id="sym-1782969"></a>

## Catch::Generators::RangeGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 47 · function

```
bool Catch::Generators::RangeGenerator::next()
```

AST · строки 47–50

```
48 Обновляет m_current операцией += с m_step
49 Возвращает (m_positive) ? (m_current < m_end) : (m_current > m_end)
```

<a id="sym-1782970"></a>

## Catch::Generators::range

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 54 · function

```
GeneratorWrapper<T> Catch::Generators::range(T const & start,T const & end,T const & step)
```

AST · строки 54–57

```
55 Операция — static_assert(std::is_arithmetic<T>::value && !std::is_same<T, bool>::value, "Type must be numeric");
56 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RangeGenerator<T>>(start, end, step))
```

<a id="sym-1782971"></a>

## Catch::Generators::range

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 60 · function

```
GeneratorWrapper<T> Catch::Generators::range(T const & start,T const & end)
```

AST · строки 60–63

```
61 Операция — static_assert(std::is_integral<T>::value && !std::is_same<T, bool>::value, "Type must be an integer");
62 Возвращает GeneratorWrapper<T>(Catch::Detail::make_unique<RangeGenerator<T>>(start, end))
```

<a id="sym-1782972"></a>

## Catch::Generators::IteratorGenerator::IteratorGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 76 · function

```
Catch::Generators::IteratorGenerator::IteratorGenerator(InputIterator first,InputSentinel last)
```

AST · строки 76–80

```
76 Инициализирует — :m_elems(first, last)
77 Если (m_elems.empty())
78   Вызывает Detail::throw_generator_exception("IteratorGenerator received no valid values")
```

<a id="sym-1782973"></a>

## Catch::Generators::IteratorGenerator::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 82 · function

```
T const & Catch::Generators::IteratorGenerator::get() const
```

Возвращает результат индексирования m_elems значением m_current. Проверка допустимости индекса внутри оператора [] зависит от типа m_elems.

Границы Ctags · строки 82–84

```
83 Возвращает m_elems[m_current]
```

<a id="sym-1782974"></a>

## Catch::Generators::IteratorGenerator::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 86 · function

```
bool Catch::Generators::IteratorGenerator::next()
```

AST · строки 86–89

```
87 Операция — ++m_current
88 Возвращает m_current != m_elems.size()
```

<a id="sym-1782975"></a>

## Catch::Generators::from_range

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 95 · function

```
GeneratorWrapper<ResultType> Catch::Generators::from_range(InputIterator from,InputSentinel to)
```

AST · строки 95–97

```
96 Возвращает GeneratorWrapper<ResultType>(Catch::Detail::make_unique<IteratorGenerator<ResultType>>(from, to))
```

<a id="sym-1782976"></a>

## Catch::Generators::from_range

Source/ThirdParty/Catch2/v3.11.0/src/catch2/generators/catch_generators_range.hpp, строка 100 · function

```
auto Catch::Generators::from_range(Container const & cnt)
```

AST · строки 100–104

```
101 Объявляет — using std::begin;
102 Объявляет — using std::end;
103 Возвращает from_range( begin( cnt ), end( cnt ) )
```

<a id="sym-1782977"></a>

## Catch::Detail::missingCaptureInstance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.cpp, строка 14 · function

```
void Catch::Detail::missingCaptureInstance()
```

Передаёт управление CATCH_INTERNAL_ERROR с аргументами  "No result capture instance" . Сам вызов записан как отдельная инструкция.

AST · строки 14–16

```
15 Вызывает CATCH_INTERNAL_ERROR( "No result capture instance" )
```

<a id="sym-1782978"></a>

## Catch::IResultCapture::~IResultCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.cpp, строка 19 · prototype

```
Catch::IResultCapture::~IResultCapture()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1782979"></a>

## Catch::IResultCapture::~IResultCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 44 · prototype

```
Catch::IResultCapture::~IResultCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1782980"></a>

## Catch::IResultCapture::notifyAssertionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 46 · prototype

```
void Catch::IResultCapture::notifyAssertionStarted(AssertionInfo const & info)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782981"></a>

## Catch::IResultCapture::sectionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 47 · prototype

```
bool Catch::IResultCapture::sectionStarted(StringRef sectionName,SourceLineInfo const & sectionLineInfo,Counts & assertions)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782982"></a>

## Catch::IResultCapture::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 50 · prototype

```
void Catch::IResultCapture::sectionEnded(SectionEndInfo && endInfo)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782983"></a>

## Catch::IResultCapture::sectionEndedEarly

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 51 · prototype

```
void Catch::IResultCapture::sectionEndedEarly(SectionEndInfo && endInfo)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782984"></a>

## Catch::IResultCapture::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 54 · prototype

```
IGeneratorTracker * Catch::IResultCapture::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782985"></a>

## Catch::IResultCapture::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 57 · prototype

```
IGeneratorTracker * Catch::IResultCapture::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,Generators::GeneratorBasePtr && generator)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782986"></a>

## Catch::IResultCapture::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 61 · prototype

```
void Catch::IResultCapture::benchmarkPreparing(StringRef name)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782987"></a>

## Catch::IResultCapture::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 62 · prototype

```
void Catch::IResultCapture::benchmarkStarting(BenchmarkInfo const & info)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782988"></a>

## Catch::IResultCapture::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 63 · prototype

```
void Catch::IResultCapture::benchmarkEnded(BenchmarkStats<> const & stats)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782989"></a>

## Catch::IResultCapture::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 64 · prototype

```
void Catch::IResultCapture::benchmarkFailed(StringRef error)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782990"></a>

## Catch::IResultCapture::pushScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 66 · prototype

```
void Catch::IResultCapture::pushScopedMessage(MessageInfo && message)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780014) · [вариант 2](symbols-1784.md#sym-1783854)

<a id="sym-1782991"></a>

## Catch::IResultCapture::popScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 67 · prototype

```
void Catch::IResultCapture::popScopedMessage(unsigned int messageId)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780015) · [вариант 2](symbols-1784.md#sym-1783855)

<a id="sym-1782992"></a>

## Catch::IResultCapture::emplaceUnscopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 68 · prototype

```
void Catch::IResultCapture::emplaceUnscopedMessage(MessageBuilder && builder)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780017) · [вариант 2](symbols-1784.md#sym-1783857)

<a id="sym-1782993"></a>

## Catch::IResultCapture::handleFatalErrorCondition

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 70 · prototype

```
void Catch::IResultCapture::handleFatalErrorCondition(StringRef message)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782994"></a>

## Catch::IResultCapture::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 72 · prototype

```
void Catch::IResultCapture::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782995"></a>

## Catch::IResultCapture::handleMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 76 · prototype

```
void Catch::IResultCapture::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782996"></a>

## Catch::IResultCapture::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 81 · prototype

```
void Catch::IResultCapture::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782997"></a>

## Catch::IResultCapture::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 84 · prototype

```
void Catch::IResultCapture::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782998"></a>

## Catch::IResultCapture::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 88 · prototype

```
void Catch::IResultCapture::handleIncomplete(AssertionInfo const & info)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1782999"></a>

## Catch::IResultCapture::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 90 · prototype

```
void Catch::IResultCapture::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783000"></a>

## Catch::IResultCapture::lastAssertionPassed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 96 · prototype

```
bool Catch::IResultCapture::lastAssertionPassed()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

