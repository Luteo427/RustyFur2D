# Записи 1784001–1785000

[По модулям](README.md) · [Предыдущий том](symbols-1784.md) · [Следующий том](symbols-1786.md)

<a id="sym-1784001"></a>

## Catch::TagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.hpp, строка 23 · prototype

```
TagAlias const * Catch::TagAliasRegistry::find(std::string const & alias) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783996)

<a id="sym-1784002"></a>

## Catch::TagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.hpp, строка 24 · prototype

```
std::string Catch::TagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783997)

<a id="sym-1784003"></a>

## Catch::TagAliasRegistry::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.hpp, строка 25 · prototype

```
void Catch::TagAliasRegistry::add(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783998)

<a id="sym-1784004"></a>

## Catch::TestCaseInfoHasher::TestCaseInfoHasher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_info_hasher.cpp, строка 13 · function

```
Catch::TestCaseInfoHasher::TestCaseInfoHasher(hash_t seed)
```

AST · строки 13–13

```
13 Инициализирует — : m_seed( seed )
13 Пустое тело функции.
```

<a id="sym-1784005"></a>

## Catch::TestCaseInfoHasher::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_info_hasher.cpp, строка 15 · function

```
uint32_t Catch::TestCaseInfoHasher::operator ()(TestCaseInfo const & t) const
```

AST · строки 15–42

```
17 Объявляет — const hash_t prime = 1099511628211u;
18 Объявляет — hash_t hash = 14695981039346656037u;
19 Перебор — for ( const char c : t.group )
20   Обновляет hash операцией ^= с c
21   Обновляет hash операцией *= с prime
23 Перебор — for ( const char c : t.name )
24   Обновляет hash операцией ^= с c
25   Обновляет hash операцией *= с prime
27 Перебор — for ( const char c : t.className )
28   Обновляет hash операцией ^= с c
29   Обновляет hash операцией *= с prime
31 Перебор — for ( const Tag& tag : t.tags )
32   Перебор — for ( const char c : tag.original )
33     Обновляет hash операцией ^= с c
34     Обновляет hash операцией *= с prime
37 Обновляет hash операцией ^= с m_seed
38 Обновляет hash операцией *= с prime
39 Объявляет — const uint32_t low{ static_cast<uint32_t>( hash ) };
40 Объявляет — const uint32_t high{ static_cast<uint32_t>( hash >> 32 ) };
41 Возвращает low * high
```

<a id="sym-1784006"></a>

## Catch::TestCaseInfoHasher::TestCaseInfoHasher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_info_hasher.hpp, строка 20 · prototype

```
Catch::TestCaseInfoHasher::TestCaseInfoHasher(hash_t seed)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784004)

<a id="sym-1784007"></a>

## Catch::TestCaseInfoHasher::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_info_hasher.hpp, строка 21 · prototype

```
uint32_t Catch::TestCaseInfoHasher::operator ()(TestCaseInfo const & t) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784005)

<a id="sym-1784008"></a>

## Catch::__anon4df7a3e70111::enforceNoDuplicateTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 25 · function

```
void Catch::__anon4df7a3e70111::enforceNoDuplicateTestCases(std::vector<TestCaseHandle> const & tests)
```

AST · строки 25–45

```
27 Объявляет — auto testInfoCmp = []( TestCaseInfo const* lhs, TestCaseInfo const* rhs ) { return *lhs < *rhs; };
31 Объявляет — std::set<TestCaseInfo const*, decltype( testInfoCmp )&> seenTests( testInfoCmp );
33 Перебор — for ( auto const& test : tests )
34   Объявляет — const auto infoPtr = &test.getTestCaseInfo();
35   Объявляет — const auto prev = seenTests.insert( infoPtr );
36   Вызывает CATCH_ENFORCE( prev.second, "error: test case \"" << infoPtr->name << "\", with tags \"" << infoPtr->tagsAsString() << "\" already defined.\n" << "\tFirst seen at " << ( *prev.first )->lineInfo << "\n" << "\tRedefined at " << infoPtr->lineInfo )
```

<a id="sym-1784009"></a>

## Catch::__anon4df7a3e70111::enforceNoDuplicateTestCases::__anon4df7a3e70202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 28 · function

```
Catch::__anon4df7a3e70111::enforceNoDuplicateTestCases::__anon4df7a3e70202( TestCaseInfo const* lhs, TestCaseInfo const* rhs )
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — []
29 Возвращает *lhs < *rhs
```

<a id="sym-1784010"></a>

## Catch::__anon4df7a3e70111::matchTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 47 · function

```
bool Catch::__anon4df7a3e70111::matchTest(TestCaseHandle const & testCase,TestSpec const & testSpec,IConfig const & config)
```

AST · строки 47–52

```
50 Возвращает testSpec.matches( testCase.getTestCaseInfo() ) && isThrowSafe( testCase, config )
```

<a id="sym-1784011"></a>

## Catch::sortTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 56 · function

```
std::vector<TestCaseHandle> Catch::sortTests(IConfig const & config,std::vector<TestCaseHandle> const & unsortedTestCases)
```

AST · строки 56–112

```
57 Выбор ветви — switch (config.runOrder())
58   Ветка TestRunOrder::Declared
59     Возвращает unsortedTestCases
61   Ветка TestRunOrder::LexicographicallySorted
62     Объявляет — std::vector<TestCaseHandle> sorted = unsortedTestCases;
63     Вызывает std::sort( sorted.begin(), sorted.end(), []( TestCaseHandle const& lhs, TestCaseHandle const& rhs ) { return lhs.getTestCaseInfo() < rhs.getTestCaseInfo(); } )
70     Возвращает sorted
72   Ветка TestRunOrder::Randomized
73     Операция — using TestWithHash = std::pair<TestCaseInfoHasher::hash_t, TestCaseHandle>;
75     Объявляет — TestCaseInfoHasher h{ config.rngSeed() };
76     Объявляет — std::vector<TestWithHash> indexed_tests;
77     Вызывает indexed_tests.reserve(unsortedTestCases.size())
79     Перебор — for (auto const& handle : unsortedTestCases)
80       Вызывает indexed_tests.emplace_back(h(handle.getTestCaseInfo()), handle)
83     Вызывает std::sort( indexed_tests.begin(), indexed_tests.end(), []( TestWithHash const& lhs, TestWithHash const& rhs ) { if ( lhs.first == rhs.first ) { return lhs.second.getTestCaseInfo() < rhs.second.getTestCaseInfo(); } return lhs.first < rhs.first; } )
94     Вызывает std::sort( indexed_tests.begin(), indexed_tests.end(), []( TestWithHash const& lhs, TestWithHash const& rhs ) { return lhs.second.getTestCaseInfo().group < rhs.second.getTestCaseInfo().group; } )
100     Объявляет — std::vector<TestCaseHandle> randomized;
101     Вызывает randomized.reserve(indexed_tests.size())
103     Перебор — for (auto const& indexed : indexed_tests)
104       Вызывает randomized.push_back(indexed.second)
107     Возвращает randomized
111 Вызывает CATCH_INTERNAL_ERROR("Unknown test order value!")
```

<a id="sym-1784012"></a>

## Catch::sortTests::__anon4df7a3e70302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 66 · function

```
Catch::sortTests::__anon4df7a3e70302( TestCaseHandle const& lhs, TestCaseHandle const& rhs )
```

Лямбда AST · строки 66–68

```
66 Захват лямбды — []
67 Возвращает lhs.getTestCaseInfo() < rhs.getTestCaseInfo()
```

<a id="sym-1784013"></a>

## Catch::sortTests::__anon4df7a3e70402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 85 · function

```
Catch::sortTests::__anon4df7a3e70402( TestWithHash const& lhs, TestWithHash const& rhs )
```

Лямбда AST · строки 85–91

```
85 Захват лямбды — []
86 Если ( lhs.first == rhs.first )
87   Возвращает lhs.second.getTestCaseInfo() < rhs.second.getTestCaseInfo()
90 Возвращает lhs.first < rhs.first
```

<a id="sym-1784014"></a>

## Catch::sortTests::__anon4df7a3e70502

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 96 · function

```
Catch::sortTests::__anon4df7a3e70502( TestWithHash const& lhs, TestWithHash const& rhs )
```

Лямбда AST · строки 96–99

```
96 Захват лямбды — []
97 Возвращает lhs.second.getTestCaseInfo().group < rhs.second.getTestCaseInfo().group
```

<a id="sym-1784015"></a>

## Catch::isThrowSafe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 114 · function

```
bool Catch::isThrowSafe(TestCaseHandle const & testCase,IConfig const & config)
```

AST · строки 114–116

```
115 Возвращает !testCase.getTestCaseInfo().throws() || config.allowThrows()
```

<a id="sym-1784016"></a>

## Catch::filterTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 118 · function

```
std::vector<TestCaseHandle> Catch::filterTests(std::vector<TestCaseHandle> const & testCases,TestSpec const & testSpec,IConfig const & config)
```

AST · строки 118–128

```
119 Объявляет — std::vector<TestCaseHandle> filtered;
120 Вызывает filtered.reserve( testCases.size() )
121 Перебор — for (auto const& testCase : testCases)
122   Если ((!testSpec.hasFilters() && !testCase.getTestCaseInfo().isHidden()) || (testSpec.hasFilters() && matchTest(testCase, testSpec, config)))
124     Вызывает filtered.push_back(testCase)
127 Возвращает createShard(filtered, config.shardCount(), config.shardIndex())
```

<a id="sym-1784017"></a>

## Catch::getAllTestCasesSorted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 129 · function

```
std::vector<TestCaseHandle> const & Catch::getAllTestCasesSorted(IConfig const & config)
```

Границы Ctags · строки 129–131

```
130 Возвращает getRegistryHub().getTestCaseRegistry().getAllTestsSorted( config )
```

<a id="sym-1784018"></a>

## Catch::TestRegistry::~TestRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 133 · prototype

```
Catch::TestRegistry::~TestRegistry()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784019"></a>

## Catch::TestRegistry::registerTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 135 · function

```
void Catch::TestRegistry::registerTest(Detail::unique_ptr<TestCaseInfo> testInfo,Detail::unique_ptr<ITestInvoker> testInvoker)
```

AST · строки 135–148

```
136 Объявляет — auto handlesForGroup = m_groups.find(testInfo.get()->group);
137 Если (handlesForGroup == m_groups.end())
138   Объявляет — std::vector<TestCaseHandle> newGroupHandles;
139   Вызывает newGroupHandles.emplace_back(testInfo.get(), testInvoker.get())
140   Вызывает m_groups.emplace(testInfo.get()->group, newGroupHandles)
141 Иначе
142   Вызывает handlesForGroup->second.emplace_back(testInfo.get(), testInvoker.get())
145 Вызывает m_viewed_test_infos.push_back(testInfo.get())
146 Вызывает m_owned_test_infos.push_back(CATCH_MOVE(testInfo))
147 Вызывает m_invokers.push_back(CATCH_MOVE(testInvoker))
```

<a id="sym-1784020"></a>

## Catch::TestRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 150 · function

```
std::vector<TestCaseInfo * > const & Catch::TestRegistry::getAllInfos() const
```

Границы Ctags · строки 150–152

```
151 Возвращает m_viewed_test_infos
```

<a id="sym-1784021"></a>

## Catch::TestRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 154 · function

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::TestRegistry::getAllGroups() const
```

Границы Ctags · строки 154–156

```
155 Возвращает m_groups
```

<a id="sym-1784022"></a>

## Catch::TestRegistry::updateAllTestHandles

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 158 · function

```
void Catch::TestRegistry::updateAllTestHandles() const
```

AST · строки 158–163

```
159 Вызывает m_handles.clear()
160 Перебор — for ( auto const& group : m_groups )
161   Вызывает m_handles.insert( m_handles.end(), group.second.begin(), group.second.end() )
```

<a id="sym-1784023"></a>

## Catch::TestRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 165 · function

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTests() const
```

Границы Ctags · строки 165–168

```
166 Вызывает updateAllTestHandles()
167 Возвращает m_handles
```

<a id="sym-1784024"></a>

## Catch::TestRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.cpp, строка 169 · function

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTestsSorted(IConfig const & config) const
```

Границы Ctags · строки 169–179

```
170 Вызывает updateAllTestHandles()
171 Если ( m_sortedFunctions.empty() )
172   Вызывает enforceNoDuplicateTestCases( m_handles )
174 Если ( m_currentSortOrder != config.runOrder() || m_sortedFunctions.empty() )
175   Записывает в m_sortedFunctions значение sortTests( config, m_handles )
176   Записывает в m_currentSortOrder значение config.runOrder()
178 Возвращает m_sortedFunctions
```

<a id="sym-1784025"></a>

## Catch::sortTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 25 · prototype

```
std::vector<TestCaseHandle> Catch::sortTests(IConfig const & config,std::vector<TestCaseHandle> const & unsortedTestCases)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784011)

<a id="sym-1784026"></a>

## Catch::isThrowSafe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 27 · prototype

```
bool Catch::isThrowSafe(TestCaseHandle const & testCase,IConfig const & config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784015)

<a id="sym-1784027"></a>

## Catch::filterTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 29 · prototype

```
std::vector<TestCaseHandle> Catch::filterTests(std::vector<TestCaseHandle> const & testCases,TestSpec const & testSpec,IConfig const & config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784016)

<a id="sym-1784028"></a>

## Catch::getAllTestCasesSorted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 30 · prototype

```
std::vector<TestCaseHandle> const & Catch::getAllTestCasesSorted(IConfig const & config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784017)

<a id="sym-1784029"></a>

## Catch::TestRegistry::registerTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 34 · prototype

```
void Catch::TestRegistry::registerTest(Detail::unique_ptr<TestCaseInfo> testInfo,Detail::unique_ptr<ITestInvoker> testInvoker)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784019)

<a id="sym-1784030"></a>

## Catch::TestRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 36 · prototype

```
std::vector<TestCaseInfo * > const & Catch::TestRegistry::getAllInfos() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784020)

<a id="sym-1784031"></a>

## Catch::TestRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 37 · prototype

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::TestRegistry::getAllGroups() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784021)

<a id="sym-1784032"></a>

## Catch::TestRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 38 · prototype

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTests() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784023)

<a id="sym-1784033"></a>

## Catch::TestRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 39 · prototype

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTestsSorted(IConfig const & config) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784024)

<a id="sym-1784034"></a>

## Catch::TestRegistry::updateAllTestHandles

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_registry_impl.hpp, строка 44 · prototype

```
void Catch::TestRegistry::updateAllTestHandles() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784022)

<a id="sym-1784035"></a>

## Catch::TestCaseTracking::NameAndLocation::NameAndLocation

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 25 · function

```
Catch::TestCaseTracking::NameAndLocation::NameAndLocation(std::string && _name,SourceLineInfo const & _location)
```

AST · строки 25–28

```
26 Инициализирует — : name( CATCH_MOVE(_name) ), location( _location )
28 Пустое тело функции.
```

<a id="sym-1784036"></a>

## Catch::TestCaseTracking::ITracker::~ITracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 31 · prototype

```
Catch::TestCaseTracking::ITracker::~ITracker()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784037"></a>

## Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 33 · function

```
void Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun()
```

Выполняет присваивание m_runState из NeedsAnotherRun. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–35

```
34 Записывает в m_runState значение NeedsAnotherRun
```

<a id="sym-1784038"></a>

## Catch::TestCaseTracking::ITracker::addChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 37 · function

```
void Catch::TestCaseTracking::ITracker::addChild(ITrackerPtr && child)
```

AST · строки 37–39

```
38 Вызывает m_children.push_back( CATCH_MOVE(child) )
```

<a id="sym-1784039"></a>

## Catch::TestCaseTracking::ITracker::findChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 41 · function

```
ITracker * Catch::TestCaseTracking::ITracker::findChild(NameAndLocationRef const & nameAndLocation)
```

AST · строки 41–54

```
42 Объявляет — auto it = std::find_if( m_children.begin(), m_children.end(), [&nameAndLocation]( ITrackerPtr const& tracker ) { auto const& tnameAndLoc = tracker->nameAndLocation(); if ( tnameAndLoc.location.line != nameAndLocation.location.line ) { return false; } return tnameAndLoc == nameAndLocation; } );
53 Возвращает ( it != m_children.end() ) ? it->get() : nullptr
```

<a id="sym-1784040"></a>

## Catch::TestCaseTracking::ITracker::findChild::__anon28a8be090102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 45 · function

```
Catch::TestCaseTracking::ITracker::findChild::__anon28a8be090102( ITrackerPtr const& tracker )
```

Лямбда AST · строки 45–52

```
45 Захват лямбды — [&nameAndLocation]
46 Объявляет — auto const& tnameAndLoc = tracker->nameAndLocation();
47 Если ( tnameAndLoc.location.line != nameAndLocation.location.line )
49   Возвращает false
51 Возвращает tnameAndLoc == nameAndLocation
```

<a id="sym-1784041"></a>

## Catch::TestCaseTracking::ITracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 56 · function

```
bool Catch::TestCaseTracking::ITracker::isSectionTracker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1784042"></a>

## Catch::TestCaseTracking::ITracker::isGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 57 · function

```
bool Catch::TestCaseTracking::ITracker::isGeneratorTracker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1784043"></a>

## Catch::TestCaseTracking::ITracker::isOpen

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 59 · function

```
bool Catch::TestCaseTracking::ITracker::isOpen() const
```

AST · строки 59–61

```
60 Возвращает m_runState != NotStarted && !isComplete()
```

<a id="sym-1784044"></a>

## Catch::TestCaseTracking::ITracker::hasStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 63 · function

```
bool Catch::TestCaseTracking::ITracker::hasStarted() const
```

Результат определяет оператор != для левого операнда m_runState и правого операнда NotStarted.

AST · строки 63–63

```
63 Возвращает m_runState != NotStarted
```

<a id="sym-1784045"></a>

## Catch::TestCaseTracking::ITracker::openChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 65 · function

```
void Catch::TestCaseTracking::ITracker::openChild()
```

AST · строки 65–72

```
66 Если (m_runState != ExecutingChildren)
67   Записывает в m_runState значение ExecutingChildren
68   Если (m_parent)
69     Вызывает m_parent->openChild()
```

<a id="sym-1784046"></a>

## Catch::TestCaseTracking::TrackerContext::startRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 74 · function

```
ITracker & Catch::TestCaseTracking::TrackerContext::startRun()
```

Границы Ctags · строки 74–83

```
75 Объявляет — using namespace std::string_literals;
76 Записывает в m_rootTracker значение Catch::Detail::make_unique<SectionTracker>( NameAndLocation( "{root}"s, CATCH_INTERNAL_LINEINFO ), *this, nullptr )
80 Записывает в m_currentTracker значение nullptr
81 Записывает в m_runState значение Executing
82 Возвращает *m_rootTracker
```

<a id="sym-1784047"></a>

## Catch::TestCaseTracking::TrackerContext::completeCycle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 85 · function

```
void Catch::TestCaseTracking::TrackerContext::completeCycle()
```

Выполняет присваивание m_runState из CompletedCycle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–87

```
86 Записывает в m_runState значение CompletedCycle
```

<a id="sym-1784048"></a>

## Catch::TestCaseTracking::TrackerContext::completedCycle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 89 · function

```
bool Catch::TestCaseTracking::TrackerContext::completedCycle() const
```

Результат определяет оператор == для левого операнда m_runState и правого операнда CompletedCycle.

AST · строки 89–91

```
90 Возвращает m_runState == CompletedCycle
```

<a id="sym-1784049"></a>

## Catch::TestCaseTracking::TrackerContext::setCurrentTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 92 · function

```
void Catch::TestCaseTracking::TrackerContext::setCurrentTracker(ITracker * tracker)
```

Выполняет присваивание m_currentTracker из tracker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–94

```
93 Записывает в m_currentTracker значение tracker
```

<a id="sym-1784050"></a>

## Catch::TestCaseTracking::TrackerBase::TrackerBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 97 · function

```
Catch::TestCaseTracking::TrackerBase::TrackerBase(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

AST · строки 97–100

```
97 Инициализирует — : ITracker(CATCH_MOVE(nameAndLocation), parent), m_ctx( ctx )
100 Пустое тело функции.
```

<a id="sym-1784051"></a>

## Catch::TestCaseTracking::TrackerBase::isComplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 102 · function

```
bool Catch::TestCaseTracking::TrackerBase::isComplete() const
```

AST · строки 102–104

```
103 Возвращает m_runState == CompletedSuccessfully || m_runState == Failed
```

<a id="sym-1784052"></a>

## Catch::TestCaseTracking::TrackerBase::open

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 106 · function

```
void Catch::TestCaseTracking::TrackerBase::open()
```

AST · строки 106–111

```
107 Записывает в m_runState значение Executing
108 Вызывает moveToThis()
109 Если ( m_parent )
110   Вызывает m_parent->openChild()
```

<a id="sym-1784053"></a>

## Catch::TestCaseTracking::TrackerBase::close

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 113 · function

```
void Catch::TestCaseTracking::TrackerBase::close()
```

AST · строки 113–141

```
116 Цикл с условием — while( &m_ctx.currentTracker() != this )
117   Вызывает m_ctx.currentTracker().close()
119 Выбор ветви — switch( m_runState )
120   Ветка NeedsAnotherRun
121     Выходит из ближайшего цикла или switch — break;
123   Ветка Executing
124     Записывает в m_runState значение CompletedSuccessfully
125     Выходит из ближайшего цикла или switch — break;
126   Ветка ExecutingChildren
127     Если ( std::all_of(m_children.begin(), m_children.end(), [](ITrackerPtr const& t){ return t->isComplete(); }) )
128       Записывает в m_runState значение CompletedSuccessfully
129     Выходит из ближайшего цикла или switch — break;
131   Ветка NotStarted
132   Ветка CompletedSuccessfully
133   Ветка Failed
134     Вызывает CATCH_INTERNAL_ERROR( "Illogical state: " << m_runState )
136   Ветка default
137     Вызывает CATCH_INTERNAL_ERROR( "Unknown state: " << m_runState )
139 Вызывает moveToParent()
140 Вызывает m_ctx.completeCycle()
```

<a id="sym-1784054"></a>

## Catch::TestCaseTracking::TrackerBase::close::__anon28a8be090202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 127 · function

```
Catch::TestCaseTracking::TrackerBase::close::__anon28a8be090202(ITrackerPtr const& t)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — []
127 Возвращает t->isComplete()
```

<a id="sym-1784055"></a>

## Catch::TestCaseTracking::TrackerBase::fail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 142 · function

```
void Catch::TestCaseTracking::TrackerBase::fail()
```

AST · строки 142–148

```
143 Записывает в m_runState значение Failed
144 Если ( m_parent )
145   Вызывает m_parent->markAsNeedingAnotherRun()
146 Вызывает moveToParent()
147 Вызывает m_ctx.completeCycle()
```

<a id="sym-1784056"></a>

## Catch::TestCaseTracking::TrackerBase::moveToParent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 150 · function

```
void Catch::TestCaseTracking::TrackerBase::moveToParent()
```

AST · строки 150–153

```
151 Вызывает assert( m_parent )
152 Вызывает m_ctx.setCurrentTracker( m_parent )
```

<a id="sym-1784057"></a>

## Catch::TestCaseTracking::TrackerBase::moveToThis

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 154 · function

```
void Catch::TestCaseTracking::TrackerBase::moveToThis()
```

Передаёт управление m_ctx.setCurrentTracker с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 154–156

```
155 Вызывает m_ctx.setCurrentTracker( this )
```

<a id="sym-1784058"></a>

## Catch::TestCaseTracking::SectionTracker::SectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 158 · function

```
Catch::TestCaseTracking::SectionTracker::SectionTracker(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

AST · строки 158–170

```
159 Инициализирует — : TrackerBase( CATCH_MOVE(nameAndLocation), ctx, parent ), m_trimmed_name(trim(StringRef(ITracker::nameAndLocation().name)))
162 Если ( parent )
163   Цикл с условием — while ( !parent->isSectionTracker() )
164     Записывает в parent значение parent->parent()
167   Объявляет — SectionTracker& parentSection = static_cast<SectionTracker&>( *parent );
168   Вызывает addNextFilters( parentSection.m_filters )
```

<a id="sym-1784059"></a>

## Catch::TestCaseTracking::SectionTracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 172 · function

```
bool Catch::TestCaseTracking::SectionTracker::isComplete() const
```

AST · строки 172–181

```
173 Объявляет — bool complete = true;
175 Если (m_filters.empty() || m_filters[0].empty() || std::find(m_filters.begin(), m_filters.end(), m_trimmed_name) != m_filters.end())
178   Записывает в complete значение TrackerBase::isComplete()
180 Возвращает complete
```

<a id="sym-1784060"></a>

## Catch::TestCaseTracking::SectionTracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 183 · function

```
bool Catch::TestCaseTracking::SectionTracker::isSectionTracker() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 183–183

```
183 Возвращает true
```

<a id="sym-1784061"></a>

## Catch::TestCaseTracking::SectionTracker::acquire

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 185 · function

```
SectionTracker & Catch::TestCaseTracking::SectionTracker::acquire(TrackerContext & ctx,NameAndLocationRef const & nameAndLocation)
```

Границы Ctags · строки 185–209

```
186 Объявляет — SectionTracker* tracker;
188 Объявляет — ITracker& currentTracker = ctx.currentTracker();
189 Если ( ITracker* childTracker = currentTracker.findChild( nameAndLocation ) )
191   Вызывает assert( childTracker )
192   Вызывает assert( childTracker->isSectionTracker() )
193   Записывает в tracker значение static_cast<SectionTracker*>( childTracker )
194 Иначе
195   Объявляет — auto newTracker = Catch::Detail::make_unique<SectionTracker>( NameAndLocation{ static_cast<std::string>(nameAndLocation.name), nameAndLocation.location }, ctx, &currentTracker );
200   Записывает в tracker значение newTracker.get()
201   Вызывает currentTracker.addChild( CATCH_MOVE( newTracker ) )
204 Если ( !ctx.completedCycle() )
205   Вызывает tracker->tryOpen()
208 Возвращает *tracker
```

<a id="sym-1784062"></a>

## Catch::TestCaseTracking::SectionTracker::tryOpen

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 211 · function

```
void Catch::TestCaseTracking::SectionTracker::tryOpen()
```

AST · строки 211–214

```
212 Если ( !isComplete() )
213   Вызывает open()
```

<a id="sym-1784063"></a>

## Catch::TestCaseTracking::SectionTracker::addInitialFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 216 · function

```
void Catch::TestCaseTracking::SectionTracker::addInitialFilters(std::vector<std::string> const & filters)
```

AST · строки 216–223

```
217 Если ( !filters.empty() )
218   Вызывает m_filters.reserve( m_filters.size() + filters.size() + 2 )
219   Вызывает m_filters.emplace_back(StringRef{})
220   Вызывает m_filters.emplace_back(StringRef{})
221   Вызывает m_filters.insert( m_filters.end(), filters.begin(), filters.end() )
```

<a id="sym-1784064"></a>

## Catch::TestCaseTracking::SectionTracker::addNextFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 224 · function

```
void Catch::TestCaseTracking::SectionTracker::addNextFilters(std::vector<StringRef> const & filters)
```

AST · строки 224–227

```
225 Если ( filters.size() > 1 )
226   Вызывает m_filters.insert( m_filters.end(), filters.begin()+1, filters.end() )
```

<a id="sym-1784065"></a>

## Catch::TestCaseTracking::SectionTracker::trimmedName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.cpp, строка 229 · function

```
StringRef Catch::TestCaseTracking::SectionTracker::trimmedName() const
```

AST · строки 229–231

```
230 Возвращает m_trimmed_name
```

<a id="sym-1784066"></a>

## Catch::TestCaseTracking::NameAndLocation::NameAndLocation

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 25 · prototype

```
Catch::TestCaseTracking::NameAndLocation::NameAndLocation(std::string && _name,SourceLineInfo const & _location)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784035)

<a id="sym-1784067"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 26 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocation const & lhs,NameAndLocation const & rhs)
```

AST · строки 26–33

```
31 Если ( lhs.location.line != rhs.location.line )
31   Возвращает false
32 Возвращает lhs.name == rhs.name && lhs.location == rhs.location
```

<a id="sym-1784068"></a>

## Catch::TestCaseTracking::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 34 · function

```
bool Catch::TestCaseTracking::operator !=(NameAndLocation const & lhs,NameAndLocation const & rhs)
```

AST · строки 34–37

```
36 Возвращает !( lhs == rhs )
```

<a id="sym-1784069"></a>

## Catch::TestCaseTracking::NameAndLocationRef::NameAndLocationRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 51 · function

```
Catch::TestCaseTracking::NameAndLocationRef::NameAndLocationRef(StringRef name_,SourceLineInfo location_)
```

AST · строки 51–53

```
52 Инициализирует — : name( name_ ), location( location_ )
53 Пустое тело функции.
```

<a id="sym-1784070"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 55 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocation const & lhs,NameAndLocationRef const & rhs)
```

AST · строки 55–64

```
61 Если ( lhs.location.line != rhs.location.line )
61   Возвращает false
62 Возвращает StringRef( lhs.name ) == rhs.name && lhs.location == rhs.location
```

<a id="sym-1784071"></a>

## Catch::TestCaseTracking::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 65 · function

```
bool Catch::TestCaseTracking::operator ==(NameAndLocationRef const & lhs,NameAndLocation const & rhs)
```

Результат определяет оператор == для левого операнда rhs и правого операнда lhs.

AST · строки 65–68

```
67 Возвращает rhs == lhs
```

<a id="sym-1784072"></a>

## Catch::TestCaseTracking::ITracker::ITracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 95 · function

```
Catch::TestCaseTracking::ITracker::ITracker(NameAndLocation && nameAndLoc,ITracker * parent)
```

AST · строки 95–98

```
95 Инициализирует — : m_nameAndLocation( CATCH_MOVE(nameAndLoc) ), m_parent( parent )
98 Пустое тело функции.
```

<a id="sym-1784073"></a>

## Catch::TestCaseTracking::ITracker::nameAndLocation

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 102 · function

```
NameAndLocation const & Catch::TestCaseTracking::ITracker::nameAndLocation() const
```

Границы Ctags · строки 102–104

```
103 Возвращает m_nameAndLocation
```

<a id="sym-1784074"></a>

## Catch::TestCaseTracking::ITracker::parent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 105 · function

```
ITracker * Catch::TestCaseTracking::ITracker::parent() const
```

AST · строки 105–107

```
106 Возвращает m_parent
```

<a id="sym-1784075"></a>

## Catch::TestCaseTracking::ITracker::~ITracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 109 · prototype

```
Catch::TestCaseTracking::ITracker::~ITracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1784076"></a>

## Catch::TestCaseTracking::ITracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 115 · prototype

```
bool Catch::TestCaseTracking::ITracker::isComplete() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784077"></a>

## Catch::TestCaseTracking::ITracker::isSuccessfullyCompleted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 117 · function

```
bool Catch::TestCaseTracking::ITracker::isSuccessfullyCompleted() const
```

Результат определяет оператор == для левого операнда m_runState и правого операнда CompletedSuccessfully.

AST · строки 117–119

```
118 Возвращает m_runState == CompletedSuccessfully
```

<a id="sym-1784078"></a>

## Catch::TestCaseTracking::ITracker::isOpen

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 121 · prototype

```
bool Catch::TestCaseTracking::ITracker::isOpen() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784043)

Комментарий исходника

```
! Returns true if tracker has started but hasn't been completed
```

<a id="sym-1784079"></a>

## Catch::TestCaseTracking::ITracker::hasStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 123 · prototype

```
bool Catch::TestCaseTracking::ITracker::hasStarted() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784044)

Комментарий исходника

```
! Returns true iff tracker has started
```

<a id="sym-1784080"></a>

## Catch::TestCaseTracking::ITracker::close

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 126 · prototype

```
void Catch::TestCaseTracking::ITracker::close()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784081"></a>

## Catch::TestCaseTracking::ITracker::fail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 127 · prototype

```
void Catch::TestCaseTracking::ITracker::fail()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784082"></a>

## Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 128 · prototype

```
void Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784037)

<a id="sym-1784083"></a>

## Catch::TestCaseTracking::ITracker::addChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 131 · prototype

```
void Catch::TestCaseTracking::ITracker::addChild(ITrackerPtr && child)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784038)

Комментарий исходника

```
! Register a nested ITracker
```

<a id="sym-1784084"></a>

## Catch::TestCaseTracking::ITracker::findChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 137 · prototype

```
ITracker * Catch::TestCaseTracking::ITracker::findChild(NameAndLocationRef const & nameAndLocation)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784039)

Комментарий исходника

```
Returns ptr to specific child if register with this tracker.

Returns nullptr if not found.
```

<a id="sym-1784085"></a>

## Catch::TestCaseTracking::ITracker::hasChildren

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 139 · function

```
bool Catch::TestCaseTracking::ITracker::hasChildren() const
```

AST · строки 139–141

```
140 Возвращает !m_children.empty()
```

<a id="sym-1784086"></a>

## Catch::TestCaseTracking::ITracker::openChild

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 145 · prototype

```
void Catch::TestCaseTracking::ITracker::openChild()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784045)

Комментарий исходника

```
! Marks tracker as executing a child, doing se recursively up the tree
```

<a id="sym-1784087"></a>

## Catch::TestCaseTracking::ITracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 153 · prototype

```
bool Catch::TestCaseTracking::ITracker::isSectionTracker() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784041)

Комментарий исходника

```
Returns true if the instance is a section tracker

Subclasses should override to true if they are, replaces RTTI
for internal debug checks.
```

<a id="sym-1784088"></a>

## Catch::TestCaseTracking::ITracker::isGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 160 · prototype

```
bool Catch::TestCaseTracking::ITracker::isGeneratorTracker() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784042)

Комментарий исходника

```
Returns true if the instance is a generator tracker

Subclasses should override to true if they are, replaces RTTI
for internal debug checks.
```

<a id="sym-1784089"></a>

## Catch::TestCaseTracking::TrackerContext::startRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 177 · prototype

```
ITracker & Catch::TestCaseTracking::TrackerContext::startRun()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784046)

<a id="sym-1784090"></a>

## Catch::TestCaseTracking::TrackerContext::startCycle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 179 · function

```
void Catch::TestCaseTracking::TrackerContext::startCycle()
```

AST · строки 179–182

```
180 Записывает в m_currentTracker значение m_rootTracker.get()
181 Записывает в m_runState значение Executing
```

<a id="sym-1784091"></a>

## Catch::TestCaseTracking::TrackerContext::completeCycle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 183 · prototype

```
void Catch::TestCaseTracking::TrackerContext::completeCycle()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784047)

<a id="sym-1784092"></a>

## Catch::TestCaseTracking::TrackerContext::completedCycle

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 185 · prototype

```
bool Catch::TestCaseTracking::TrackerContext::completedCycle() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784048)

<a id="sym-1784093"></a>

## Catch::TestCaseTracking::TrackerContext::currentTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 186 · function

```
ITracker & Catch::TestCaseTracking::TrackerContext::currentTracker()
```

Границы Ctags · строки 186–186

```
186 Возвращает *m_currentTracker
```

<a id="sym-1784094"></a>

## Catch::TestCaseTracking::TrackerContext::setCurrentTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 187 · prototype

```
void Catch::TestCaseTracking::TrackerContext::setCurrentTracker(ITracker * tracker)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784049)

<a id="sym-1784095"></a>

## Catch::TestCaseTracking::TrackerBase::TrackerBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 196 · prototype

```
Catch::TestCaseTracking::TrackerBase::TrackerBase(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784050)

<a id="sym-1784096"></a>

## Catch::TestCaseTracking::TrackerBase::isComplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 198 · prototype

```
bool Catch::TestCaseTracking::TrackerBase::isComplete() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784051)

<a id="sym-1784097"></a>

## Catch::TestCaseTracking::TrackerBase::open

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 200 · prototype

```
void Catch::TestCaseTracking::TrackerBase::open()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784052)

<a id="sym-1784098"></a>

## Catch::TestCaseTracking::TrackerBase::close

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 202 · prototype

```
void Catch::TestCaseTracking::TrackerBase::close()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784053)

<a id="sym-1784099"></a>

## Catch::TestCaseTracking::TrackerBase::fail

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 203 · prototype

```
void Catch::TestCaseTracking::TrackerBase::fail()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784055)

<a id="sym-1784100"></a>

## Catch::TestCaseTracking::TrackerBase::moveToParent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 206 · prototype

```
void Catch::TestCaseTracking::TrackerBase::moveToParent()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784056)

<a id="sym-1784101"></a>

## Catch::TestCaseTracking::TrackerBase::moveToThis

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 207 · prototype

```
void Catch::TestCaseTracking::TrackerBase::moveToThis()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784057)

<a id="sym-1784102"></a>

## Catch::TestCaseTracking::SectionTracker::SectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 218 · prototype

```
Catch::TestCaseTracking::SectionTracker::SectionTracker(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784058)

<a id="sym-1784103"></a>

## Catch::TestCaseTracking::SectionTracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 220 · prototype

```
bool Catch::TestCaseTracking::SectionTracker::isSectionTracker() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784060)

<a id="sym-1784104"></a>

## Catch::TestCaseTracking::SectionTracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 222 · prototype

```
bool Catch::TestCaseTracking::SectionTracker::isComplete() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784059)

<a id="sym-1784105"></a>

## Catch::TestCaseTracking::SectionTracker::acquire

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 224 · prototype

```
SectionTracker & Catch::TestCaseTracking::SectionTracker::acquire(TrackerContext & ctx,NameAndLocationRef const & nameAndLocation)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784061)

<a id="sym-1784106"></a>

## Catch::TestCaseTracking::SectionTracker::tryOpen

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 226 · prototype

```
void Catch::TestCaseTracking::SectionTracker::tryOpen()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784062)

<a id="sym-1784107"></a>

## Catch::TestCaseTracking::SectionTracker::addInitialFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 228 · prototype

```
void Catch::TestCaseTracking::SectionTracker::addInitialFilters(std::vector<std::string> const & filters)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784063)

<a id="sym-1784108"></a>

## Catch::TestCaseTracking::SectionTracker::addNextFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 229 · prototype

```
void Catch::TestCaseTracking::SectionTracker::addNextFilters(std::vector<StringRef> const & filters)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784064)

<a id="sym-1784109"></a>

## Catch::TestCaseTracking::SectionTracker::getFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 231 · function

```
std::vector<StringRef> const & Catch::TestCaseTracking::SectionTracker::getFilters() const
```

Границы Ctags · строки 231–231

```
231 Возвращает m_filters
```

<a id="sym-1784110"></a>

## Catch::TestCaseTracking::SectionTracker::trimmedName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_case_tracker.hpp, строка 233 · prototype

```
StringRef Catch::TestCaseTracking::SectionTracker::trimmedName() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784065)

Комментарий исходника

```
! Returns whitespace-trimmed name of the tracked section
```

<a id="sym-1784111"></a>

## Catch::throw_test_failure_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_failure_exception.cpp, строка 15 · function

```
void Catch::throw_test_failure_exception()
```

AST · строки 15–21

```
16 Ветка препроцессора — #if !defined( CATCH_CONFIG_DISABLE_EXCEPTIONS )
17   Выбрасывает исключение — throw TestFailureException{};
18   Ветка препроцессора — #else
19     Вызывает CATCH_ERROR( "Test failure requires aborting test!" )
```

<a id="sym-1784112"></a>

## Catch::throw_test_skip_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_failure_exception.cpp, строка 23 · function

```
void Catch::throw_test_skip_exception()
```

AST · строки 23–29

```
24 Ветка препроцессора — #if !defined( CATCH_CONFIG_DISABLE_EXCEPTIONS )
25   Выбрасывает исключение — throw Catch::TestSkipException();
26   Ветка препроцессора — #else
27     Вызывает CATCH_ERROR( "Explicitly skipping tests during runtime requires exceptions" )
```

<a id="sym-1784113"></a>

## Catch::throw_test_failure_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_failure_exception.hpp, строка 23 · prototype

```
void Catch::throw_test_failure_exception()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784111)

Комментарий исходника

```
Outlines throwing of `TestFailureException` into a single TU

Also handles `CATCH_CONFIG_DISABLE_EXCEPTIONS` for callers.
```

<a id="sym-1784114"></a>

## Catch::throw_test_skip_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_failure_exception.hpp, строка 30 · prototype

```
void Catch::throw_test_skip_exception()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784112)

Комментарий исходника

```
Outlines throwing of `TestSkipException` into a single TU

Also handles `CATCH_CONFIG_DISABLE_EXCEPTIONS` for callers.
```

<a id="sym-1784115"></a>

## Catch::TestGroupEventRegistry::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.cpp, строка 12 · function

```
void Catch::TestGroupEventRegistry::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

AST · строки 12–35

```
13 Объявляет — TestGroupHandle* groupHandle = TestGroupHandleFactory::getMutable().getGroupHandle( group );
14 Выбор ветви — switch (stage)
16   Ветка GroupLifecycleStage::BeforeAllTests
17     Вызывает groupHandle->setBeforeAllTestsInvoker(invoker)
18     Выходит из ближайшего цикла или switch — break;
19   Ветка GroupLifecycleStage::AfterAllTests
20     Вызывает groupHandle->setAfterAllTestsInvoker(invoker)
21     Выходит из ближайшего цикла или switch — break;
22   Ветка GroupLifecycleStage::BeforeEachTest
23     Вызывает groupHandle->setBeforeEachTestInvoker(invoker)
24     Выходит из ближайшего цикла или switch — break;
25   Ветка GroupLifecycleStage::AfterEachTest
26     Вызывает groupHandle->setAfterEachTestInvoker(invoker)
27     Выходит из ближайшего цикла или switch — break;
28   Ветка GroupLifecycleStage::BeforeGlobal
29     Вызывает groupHandle->setBeforeAllGlobalInvoker(invoker)
30     Выходит из ближайшего цикла или switch — break;
31   Ветка GroupLifecycleStage::AfterGlobal
32     Вызывает groupHandle->setAfterAllGlobalInvoker(invoker)
33     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1784116"></a>

## Catch::TestGroupEventRegistry::~TestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 22 · prototype

```
Catch::TestGroupEventRegistry::~TestGroupEventRegistry()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784117"></a>

## Catch::TestGroupEventRegistry::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 24 · prototype

```
void Catch::TestGroupEventRegistry::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784115)

<a id="sym-1784118"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::GroupLifecycleEventInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 35 · function

```
Catch::GroupLifecycleEventInvokerAsFunction::GroupLifecycleEventInvokerAsFunction(GroupLifecycleEventType groupLifecycleEventAsFunction,GroupLifecycleStage groupLifecycleStage)
```

AST · строки 35–37

```
35 Инициализирует — : m_groupLifecycleEventAsFunction(groupLifecycleEventAsFunction), m_groupLifecycleStage(groupLifecycleStage)
37 Пустое тело функции.
```

<a id="sym-1784119"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::~GroupLifecycleEventInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 39 · function

```
Catch::GroupLifecycleEventInvokerAsFunction::~GroupLifecycleEventInvokerAsFunction()
```

AST · строки 39–40

```
39 Пустое тело функции.
```

<a id="sym-1784120"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::getStage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 42 · function

```
GroupLifecycleStage Catch::GroupLifecycleEventInvokerAsFunction::getStage() const
```

AST · строки 42–44

```
43 Возвращает m_groupLifecycleStage
```

<a id="sym-1784121"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::wasInvoked

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 46 · function

```
bool Catch::GroupLifecycleEventInvokerAsFunction::wasInvoked() const
```

AST · строки 46–48

```
47 Возвращает m_wasInvoked
```

<a id="sym-1784122"></a>

## Catch::GroupLifecycleEventInvokerAsFunction::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_group_event_registry_impl.hpp, строка 49 · function

```
void Catch::GroupLifecycleEventInvokerAsFunction::invoke()
```

AST · строки 49–52

```
50 Вызывает m_groupLifecycleEventAsFunction()
51 Записывает в m_wasInvoked значение true
```

<a id="sym-1784123"></a>

## Catch::ITestInvoker::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 23 · function

```
void Catch::ITestInvoker::prepareTestCase()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1784124"></a>

## Catch::ITestInvoker::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 24 · function

```
void Catch::ITestInvoker::tearDownTestCase()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1784125"></a>

## Catch::ITestInvoker::~ITestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 25 · prototype

```
Catch::ITestInvoker::~ITestInvoker()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784126"></a>

## Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 26 · prototype

```
Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784127"></a>

## Catch::__anonbcaf45bb0111::extractClassName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 29 · function

```
StringRef Catch::__anonbcaf45bb0111::extractClassName(StringRef classOrMethodName)
```

AST · строки 29–55

```
30 Если ( !startsWith( classOrMethodName, '&' ) )
31   Возвращает classOrMethodName
35 Объявляет — const auto methodName = classOrMethodName.substr( 1, classOrMethodName.size() );
38 Объявляет — auto reverseStart = std::make_reverse_iterator( methodName.end() );
39 Объявляет — auto reverseEnd = std::make_reverse_iterator( methodName.begin() );
45 Объявляет — auto lastColons = std::find( reverseStart, reverseEnd, ':' ) + 1;
46 Объявляет — auto secondLastColons = std::find( lastColons + 1, reverseEnd, ':' );
49 Объявляет — auto const startIdx = reverseEnd - secondLastColons;
50 Объявляет — auto const classNameSize = secondLastColons - lastColons - 1;
52 Возвращает methodName.substr( static_cast<std::size_t>( startIdx ), static_cast<std::size_t>( classNameSize ) )
```

<a id="sym-1784128"></a>

## Catch::__anonbcaf45bb0111::TestInvokerAsFunction::TestInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 62 · function

```
Catch::__anonbcaf45bb0111::TestInvokerAsFunction::TestInvokerAsFunction(TestType testAsFunction)
```

AST · строки 62–63

```
62 Инициализирует — : m_testAsFunction( testAsFunction )
63 Пустое тело функции.
```

<a id="sym-1784129"></a>

## Catch::__anonbcaf45bb0111::TestInvokerAsFunction::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 65 · function

```
void Catch::__anonbcaf45bb0111::TestInvokerAsFunction::invoke() const
```

Передаёт управление m_testAsFunction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает m_testAsFunction()
```

<a id="sym-1784130"></a>

## Catch::makeGroupEventInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 70 · function

```
IGroupLifecycleEventInvoker * Catch::makeGroupEventInvoker(void (* groupEventAsFunction)(),GroupLifecycleStage stage)
```

AST · строки 70–72

```
71 Возвращает new GroupLifecycleEventInvokerAsFunction( groupEventAsFunction, stage )
```

<a id="sym-1784131"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 73 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (* testAsFunction)())
```

AST · строки 73–75

```
74 Возвращает Detail::make_unique<TestInvokerAsFunction>( testAsFunction )
```

<a id="sym-1784132"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 77 · function

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

AST с фрагментами · строки 77–93

```
79 Операция — CATCH_TRY { getMutableRegistryHub() .registerTest( makeTestCaseInfo( extractClassName( classOrMethod ), nameAndTags, lineInfo, Catch::DefaultGroup), CATCH_MOVE(invoker) )
```

<a id="sym-1784133"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 95 · function

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef group,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

AST с фрагментами · строки 95–110

```
96 Операция — CATCH_TRY { getMutableRegistryHub() .registerTest( makeTestCaseInfo( extractClassName( classOrMethod ), nameAndTags, lineInfo, group), CATCH_MOVE(invoker) )
```

<a id="sym-1784134"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.cpp, строка 112 · function

```
Catch::AutoReg::AutoReg(std::string group,GroupLifecycleStage stage,IGroupLifecycleEventInvoker * invoker)
```

AST с фрагментами · строки 112–124

```
113 Операция — CATCH_TRY { getMutableRegistryHub() .registerTestGroupEvent( group, stage, invoker )
```

<a id="sym-1784135"></a>

## Catch::TestInvokerAsMethod::TestInvokerAsMethod

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 37 · function

```
Catch::TestInvokerAsMethod::TestInvokerAsMethod(void (C::* testAsMethod)())
```

AST · строки 37–38

```
37 Инициализирует — : m_testAsMethod( testAsMethod )
38 Пустое тело функции.
```

<a id="sym-1784136"></a>

## Catch::TestInvokerAsMethod::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 40 · function

```
void Catch::TestInvokerAsMethod::invoke() const
```

AST · строки 40–43

```
41 Объявляет — C obj;
42 Вызывает (obj.*m_testAsMethod)()
```

<a id="sym-1784137"></a>

## Catch::makeGroupEventInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 46 · prototype

```
IGroupLifecycleEventInvoker * Catch::makeGroupEventInvoker(void (* groupEventAsFunction)(),GroupLifecycleStage stage)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784130)

<a id="sym-1784138"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 48 · prototype

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (* testAsFunction)())
```

[Разбор связанной реализации](symbols-1785.md#sym-1784131)

<a id="sym-1784139"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 51 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (C::* testAsMethod)())
```

AST · строки 51–53

```
52 Возвращает Detail::make_unique<TestInvokerAsMethod<C>>( testAsMethod )
```

<a id="sym-1784140"></a>

## Catch::TestInvokerFixture::TestInvokerFixture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 61 · function

```
Catch::TestInvokerFixture::TestInvokerFixture(void (C::* testAsMethod)()const)
```

AST · строки 61–62

```
61 Инициализирует — : m_testAsMethod( testAsMethod )
62 Пустое тело функции.
```

<a id="sym-1784141"></a>

## Catch::TestInvokerFixture::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 64 · function

```
void Catch::TestInvokerFixture::prepareTestCase()
```

AST · строки 64–66

```
65 Записывает в m_fixture значение Detail::make_unique<C>()
```

<a id="sym-1784142"></a>

## Catch::TestInvokerFixture::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 68 · function

```
void Catch::TestInvokerFixture::tearDownTestCase()
```

Передаёт управление m_fixture.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает m_fixture.reset()
```

<a id="sym-1784143"></a>

## Catch::TestInvokerFixture::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 72 · function

```
void Catch::TestInvokerFixture::invoke() const
```

AST с фрагментами · строки 72–75

```
73 Объявляет — auto* f = m_fixture.get();
74 Вызывает ( f->*m_testAsMethod )()
```

<a id="sym-1784144"></a>

## Catch::makeTestInvokerFixture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 79 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvokerFixture(void (C::* testAsMethod)()const)
```

AST · строки 79–81

```
80 Возвращает Detail::make_unique<TestInvokerFixture<C>>( testAsMethod )
```

<a id="sym-1784145"></a>

## Catch::NameAndTags::NameAndTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 84 · function

```
Catch::NameAndTags::NameAndTags(StringRef name_=StringRef (),StringRef tags_=StringRef ())
```

AST · строки 84–86

```
85 Инициализирует — : name( name_ ), tags( tags_ )
86 Пустое тело функции.
```

<a id="sym-1784146"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 92 · prototype

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784132)

<a id="sym-1784147"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 93 · prototype

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef group,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784133)

<a id="sym-1784148"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 94 · prototype

```
Catch::AutoReg::AutoReg(std::string group,GroupLifecycleStage stage,IGroupLifecycleEventInvoker * invoker)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784134)

<a id="sym-1784149"></a>

## Catch::Detail::DummyUse::DummyUse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 144 · prototype

```
Catch::Detail::DummyUse::DummyUse(void (*)(int),Catch::NameAndTags const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1784150"></a>

## Catch::Detail::DummyUse::DummyUse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_registry.hpp, строка 145 · prototype

```
Catch::Detail::DummyUse::DummyUse(void (*)(void))
```

Реализация для этой записи пока не установлена.

<a id="sym-1784151"></a>

## Catch::TestSpecParser::TestSpecParser

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 17 · function

```
Catch::TestSpecParser::TestSpecParser(ITagAliasRegistry const & tagAliases)
```

AST · строки 17–17

```
17 Инициализирует — : m_tagAliases( &tagAliases )
17 Пустое тело функции.
```

<a id="sym-1784152"></a>

## Catch::TestSpecParser::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 19 · function

```
TestSpecParser & Catch::TestSpecParser::parse(std::string const & arg)
```

Границы Ctags · строки 19–36

```
20 Записывает в m_mode значение None
21 Записывает в m_exclusion значение false
22 Записывает в m_arg значение m_tagAliases->expandAliases( arg )
23 Вызывает m_escapeChars.clear()
24 Вызывает m_substring.reserve(m_arg.size())
25 Вызывает m_patternName.reserve(m_arg.size())
26 Записывает в m_realPatternPos значение 0
28 Цикл — for( m_pos = 0; m_pos < m_arg.size(); ++m_pos ) //if visitChar fails
30   Если ( !visitChar( m_arg[m_pos] ) )
31     Вызывает m_testSpec.m_invalidSpecs.push_back(arg)
32     Выходит из ближайшего цикла или switch — break;
34 Вызывает endMode()
35 Возвращает *this
```

<a id="sym-1784153"></a>

## Catch::TestSpecParser::testSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 37 · function

```
TestSpec Catch::TestSpecParser::testSpec()
```

AST · строки 37–40

```
38 Вызывает addFilter()
39 Возвращает CATCH_MOVE(m_testSpec)
```

<a id="sym-1784154"></a>

## Catch::TestSpecParser::visitChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 41 · function

```
bool Catch::TestSpecParser::visitChar(char c)
```

AST · строки 41–77

```
42 Если ( (m_mode != EscapedName) && (c == '\\') )
43   Вызывает escape()
44   Вызывает addCharToPattern(c)
45   Возвращает true
46 Иначе
46   Если ((m_mode != EscapedName) && (c == ',') )
47     Возвращает separate()
50 Выбор ветви — switch( m_mode )
51   Ветка None
52     Если ( processNoneChar( c ) )
53       Возвращает true
54     Выходит из ближайшего цикла или switch — break;
55   Ветка Name
56     Вызывает processNameChar( c )
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EscapedName
59     Вызывает endMode()
60     Вызывает addCharToPattern(c)
61     Возвращает true
62   Ветка default
63   Ветка Tag
64   Ветка Group
65   Ветка QuotedName
66     Если ( processOtherChar( c ) )
67       Возвращает true
68     Выходит из ближайшего цикла или switch — break;
71 Обновляет m_substring операцией += с c
72 Если ( !isControlChar( c ) )
73   Обновляет m_patternName операцией += с c
74   Операция — m_realPatternPos++
76 Возвращает true
```

<a id="sym-1784155"></a>

## Catch::TestSpecParser::processNoneChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 80 · function

```
bool Catch::TestSpecParser::processNoneChar(char c)
```

AST · строки 80–100

```
81 Выбор ветви — switch( c )
82   Ветка ' '
83     Возвращает true
84   Ветка '~'
85     Записывает в m_exclusion значение true
86     Возвращает false
87   Ветка '['
88     Вызывает startNewMode( Tag )
89     Возвращает false
90   Ветка '<'
91     Вызывает startNewMode( Group )
92     Возвращает false
93   Ветка '"'
94     Вызывает startNewMode( QuotedName )
95     Возвращает false
96   Ветка default
97     Вызывает startNewMode( Name )
98     Возвращает false
```

<a id="sym-1784156"></a>

## Catch::TestSpecParser::processNameChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 101 · function

```
void Catch::TestSpecParser::processNameChar(char c)
```

AST · строки 101–115

```
102 Если ( c == '[' )
103   Если ( m_substring == "exclude:" )
104     Записывает в m_exclusion значение true
105   Иначе
106     Вызывает endMode()
107   Вызывает startNewMode( Tag )
108 Иначе
108   Если ( c == '<' )
109     Если ( m_substring == "exclude:" )
110       Записывает в m_exclusion значение true
111     Иначе
112       Вызывает endMode()
113     Вызывает startNewMode( Group )
```

<a id="sym-1784157"></a>

## Catch::TestSpecParser::processOtherChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 116 · function

```
bool Catch::TestSpecParser::processOtherChar(char c)
```

AST · строки 116–122

```
117 Если ( !isControlChar( c ) )
118   Возвращает false
119 Обновляет m_substring операцией += с c
120 Вызывает endMode()
121 Возвращает true
```

<a id="sym-1784158"></a>

## Catch::TestSpecParser::startNewMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 123 · function

```
void Catch::TestSpecParser::startNewMode(Mode mode)
```

Выполняет присваивание m_mode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–125

```
124 Записывает в m_mode значение mode
```

<a id="sym-1784159"></a>

## Catch::TestSpecParser::endMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 126 · function

```
void Catch::TestSpecParser::endMode()
```

AST · строки 126–142

```
127 Выбор ветви — switch( m_mode )
128   Ветка Name
129   Ветка QuotedName
130     Возвращает addNamePattern()
131   Ветка Tag
132     Возвращает addTagPattern()
133   Ветка Group
134     Возвращает addGroupPattern()
135   Ветка EscapedName
136     Вызывает revertBackToLastMode()
137     Завершает вызов без значения
138   Ветка None
139   Ветка default
140     Возвращает startNewMode( None )
```

<a id="sym-1784160"></a>

## Catch::TestSpecParser::escape

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 143 · function

```
void Catch::TestSpecParser::escape()
```

AST · строки 143–147

```
144 Вызывает saveLastMode()
145 Записывает в m_mode значение EscapedName
146 Вызывает m_escapeChars.push_back(m_realPatternPos)
```

<a id="sym-1784161"></a>

## Catch::TestSpecParser::isControlChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 148 · function

```
bool Catch::TestSpecParser::isControlChar(char c) const
```

AST · строки 148–165

```
149 Выбор ветви — switch( m_mode )
150   Ветка default
151     Возвращает false
152   Ветка None
153     Возвращает c == '~'
154   Ветка Name
155     Возвращает c == '['
156   Ветка EscapedName
157     Возвращает true
158   Ветка QuotedName
159     Возвращает c == '"'
160   Ветка Tag
161     Возвращает c == '[' || c == ']'
162   Ветка Group
163     Возвращает c == '<' || c == '>'
```

<a id="sym-1784162"></a>

## Catch::TestSpecParser::addFilter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 167 · function

```
void Catch::TestSpecParser::addFilter()
```

AST · строки 167–172

```
168 Если ( !m_currentFilter.m_required.empty() || !m_currentFilter.m_forbidden.empty() )
169   Вызывает m_testSpec.m_filters.push_back( CATCH_MOVE(m_currentFilter) )
170   Записывает в m_currentFilter значение TestSpec::Filter()
```

<a id="sym-1784163"></a>

## Catch::TestSpecParser::saveLastMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 174 · function

```
void Catch::TestSpecParser::saveLastMode()
```

Выполняет присваивание lastMode из m_mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–176

```
175 Записывает в lastMode значение m_mode
```

<a id="sym-1784164"></a>

## Catch::TestSpecParser::revertBackToLastMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 178 · function

```
void Catch::TestSpecParser::revertBackToLastMode()
```

Выполняет присваивание m_mode из lastMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–180

```
179 Записывает в m_mode значение lastMode
```

<a id="sym-1784165"></a>

## Catch::TestSpecParser::separate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 182 · function

```
bool Catch::TestSpecParser::separate()
```

AST · строки 182–195

```
183 Если ( (m_mode==QuotedName) || (m_mode==Tag) || (m_mode==Group) )
185   Записывает в m_mode значение None
186   Записывает в m_pos значение m_arg.size()
187   Вызывает m_substring.clear()
188   Вызывает m_patternName.clear()
189   Записывает в m_realPatternPos значение 0
190   Возвращает false
192 Вызывает endMode()
193 Вызывает addFilter()
194 Возвращает true
```

<a id="sym-1784166"></a>

## Catch::TestSpecParser::preprocessPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 197 · function

```
std::string Catch::TestSpecParser::preprocessPattern()
```

AST · строки 197–211

```
198 Объявляет — std::string token = m_patternName;
199 Цикл — for (std::size_t i = 0; i < m_escapeChars.size(); ++i)
200   Записывает в token значение token.substr(0, m_escapeChars[i] - i) + token.substr(m_escapeChars[i] - i + 1)
201 Вызывает m_escapeChars.clear()
202 Если (startsWith(token, "exclude:"))
203   Записывает в m_exclusion значение true
204   Записывает в token значение token.substr(8)
207 Вызывает m_patternName.clear()
208 Записывает в m_realPatternPos значение 0
210 Возвращает token
```

<a id="sym-1784167"></a>

## Catch::TestSpecParser::addNamePattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 213 · function

```
void Catch::TestSpecParser::addNamePattern()
```

AST · строки 213–226

```
214 Объявляет — auto token = preprocessPattern();
216 Если (!token.empty())
217   Если (m_exclusion)
218     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::NamePattern>(token, m_substring))
219   Иначе
220     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::NamePattern>(token, m_substring))
223 Вызывает m_substring.clear()
224 Записывает в m_exclusion значение false
225 Записывает в m_mode значение None
```

<a id="sym-1784168"></a>

## Catch::TestSpecParser::addTagPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 228 · function

```
void Catch::TestSpecParser::addTagPattern()
```

AST · строки 228–251

```
229 Объявляет — auto token = preprocessPattern();
231 Если (!token.empty())
234   Если (token.size() > 1 && token[0] == '.')
235     Вызывает token.erase(token.begin())
236     Если (m_exclusion)
237       Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::TagPattern>(".", m_substring))
238     Иначе
239       Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::TagPattern>(".", m_substring))
242   Если (m_exclusion)
243     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::TagPattern>(token, m_substring))
244   Иначе
245     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::TagPattern>(token, m_substring))
248 Вызывает m_substring.clear()
249 Записывает в m_exclusion значение false
250 Записывает в m_mode значение None
```

<a id="sym-1784169"></a>

## Catch::TestSpecParser::addGroupPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.cpp, строка 253 · function

```
void Catch::TestSpecParser::addGroupPattern()
```

AST · строки 253–266

```
254 Объявляет — auto token = preprocessPattern();
256 Если (!token.empty())
257   Если (m_exclusion)
258     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::GroupPattern>(token, m_substring))
259   Иначе
260     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::GroupPattern>(token, m_substring))
263 Вызывает m_substring.clear()
264 Записывает в m_exclusion значение false
265 Записывает в m_mode значение None
```

<a id="sym-1784170"></a>

## Catch::TestSpecParser::TestSpecParser

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 41 · prototype

```
Catch::TestSpecParser::TestSpecParser(ITagAliasRegistry const & tagAliases)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784151)

<a id="sym-1784171"></a>

## Catch::TestSpecParser::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 43 · prototype

```
TestSpecParser & Catch::TestSpecParser::parse(std::string const & arg)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784152)

<a id="sym-1784172"></a>

## Catch::TestSpecParser::testSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 44 · prototype

```
TestSpec Catch::TestSpecParser::testSpec()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784153)

<a id="sym-1784173"></a>

## Catch::TestSpecParser::visitChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 47 · prototype

```
bool Catch::TestSpecParser::visitChar(char c)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784154)

<a id="sym-1784174"></a>

## Catch::TestSpecParser::startNewMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 48 · prototype

```
void Catch::TestSpecParser::startNewMode(Mode mode)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784158)

<a id="sym-1784175"></a>

## Catch::TestSpecParser::processNoneChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 49 · prototype

```
bool Catch::TestSpecParser::processNoneChar(char c)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784155)

<a id="sym-1784176"></a>

## Catch::TestSpecParser::processNameChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 50 · prototype

```
void Catch::TestSpecParser::processNameChar(char c)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784156)

<a id="sym-1784177"></a>

## Catch::TestSpecParser::processOtherChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 51 · prototype

```
bool Catch::TestSpecParser::processOtherChar(char c)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784157)

<a id="sym-1784178"></a>

## Catch::TestSpecParser::endMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 52 · prototype

```
void Catch::TestSpecParser::endMode()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784159)

<a id="sym-1784179"></a>

## Catch::TestSpecParser::escape

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 53 · prototype

```
void Catch::TestSpecParser::escape()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784160)

<a id="sym-1784180"></a>

## Catch::TestSpecParser::isControlChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 54 · prototype

```
bool Catch::TestSpecParser::isControlChar(char c) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784161)

<a id="sym-1784181"></a>

## Catch::TestSpecParser::saveLastMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 55 · prototype

```
void Catch::TestSpecParser::saveLastMode()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784163)

<a id="sym-1784182"></a>

## Catch::TestSpecParser::revertBackToLastMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 56 · prototype

```
void Catch::TestSpecParser::revertBackToLastMode()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784164)

<a id="sym-1784183"></a>

## Catch::TestSpecParser::addFilter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 57 · prototype

```
void Catch::TestSpecParser::addFilter()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784162)

<a id="sym-1784184"></a>

## Catch::TestSpecParser::separate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 58 · prototype

```
bool Catch::TestSpecParser::separate()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784165)

<a id="sym-1784185"></a>

## Catch::TestSpecParser::preprocessPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 61 · prototype

```
std::string Catch::TestSpecParser::preprocessPattern()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784166)

Комментарий исходника

```
Handles common preprocessing of the pattern for name/tag patterns
```

<a id="sym-1784186"></a>

## Catch::TestSpecParser::addNamePattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 63 · prototype

```
void Catch::TestSpecParser::addNamePattern()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784167)

Комментарий исходника

```
Adds the current pattern as a test name
```

<a id="sym-1784187"></a>

## Catch::TestSpecParser::addTagPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 65 · prototype

```
void Catch::TestSpecParser::addTagPattern()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784168)

Комментарий исходника

```
Adds the current pattern as a tag
```

<a id="sym-1784188"></a>

## Catch::TestSpecParser::addGroupPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 67 · prototype

```
void Catch::TestSpecParser::addGroupPattern()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784169)

Комментарий исходника

```
Adds the current pattern as a group
```

<a id="sym-1784189"></a>

## Catch::TestSpecParser::addCharToPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_test_spec_parser.hpp, строка 69 · function

```
void Catch::TestSpecParser::addCharToPattern(char c)
```

AST · строки 69–73

```
70 Обновляет m_substring операцией += с c
71 Обновляет m_patternName операцией += с c
72 Операция — m_realPatternPos++
```

<a id="sym-1784190"></a>

## __anon8662e7600111::isWhitespace

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 15 · function

```
bool __anon8662e7600111::isWhitespace(char c)
```

AST · строки 15–17

```
16 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\r'
```

<a id="sym-1784191"></a>

## __anon8662e7600111::isBreakableBefore

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 19 · function

```
bool __anon8662e7600111::isBreakableBefore(char c)
```

AST · строки 19–22

```
20 Объявляет — static const char chars[] = "[({<|";
21 Возвращает std::memchr( chars, c, sizeof( chars ) - 1 ) != nullptr
```

<a id="sym-1784192"></a>

## __anon8662e7600111::isBreakableAfter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 24 · function

```
bool __anon8662e7600111::isBreakableAfter(char c)
```

AST · строки 24–27

```
25 Объявляет — static const char chars[] = "])}>.,:;*+-=&/\\";
26 Возвращает std::memchr( chars, c, sizeof( chars ) - 1 ) != nullptr
```

<a id="sym-1784193"></a>

## Catch::TextFlow::AnsiSkippingString::preprocessString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 33 · function

```
void Catch::TextFlow::AnsiSkippingString::preprocessString()
```

AST · строки 33–57

```
34 Цикл — for ( auto it = m_string.begin(); it != m_string.end(); )
36   Цикл с условием — while ( it != m_string.end() && *it == '\033' && it + 1 != m_string.end() && *( it + 1 ) == '[' )
38     Объявляет — auto cursor = it + 2;
39     Цикл с условием — while ( cursor != m_string.end() && ( isdigit( *cursor ) || *cursor == ';' ) )
41       Операция — ++cursor
43     Если ( cursor == m_string.end() || *cursor != 'm' )
44       Выходит из ближайшего цикла или switch — break;
47     Записывает в *cursor значение AnsiSkippingString::sentinel
50     Записывает в it значение cursor + 1
52   Если ( it != m_string.end() )
53     Операция — ++m_size
54     Операция — ++it
```

<a id="sym-1784194"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 59 · function

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string const & text)
```

AST · строки 59–62

```
59 Инициализирует — : m_string( text )
61 Вызывает preprocessString()
```

<a id="sym-1784195"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 64 · function

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string && text)
```

AST · строки 64–67

```
64 Инициализирует — : m_string( CATCH_MOVE( text ) )
66 Вызывает preprocessString()
```

<a id="sym-1784196"></a>

## Catch::TextFlow::AnsiSkippingString::begin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 69 · function

```
AnsiSkippingString::const_iterator Catch::TextFlow::AnsiSkippingString::begin() const
```

Возвращает результат const_iterator с аргументами  m_string . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–71

```
70 Возвращает const_iterator( m_string )
```

<a id="sym-1784197"></a>

## Catch::TextFlow::AnsiSkippingString::end

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 73 · function

```
AnsiSkippingString::const_iterator Catch::TextFlow::AnsiSkippingString::end() const
```

Возвращает результат const_iterator с аргументами  m_string, const_iterator::EndTag{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–75

```
74 Возвращает const_iterator( m_string, const_iterator::EndTag{} )
```

<a id="sym-1784198"></a>

## Catch::TextFlow::AnsiSkippingString::substring

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 77 · function

```
std::string Catch::TextFlow::AnsiSkippingString::substring(const_iterator begin,const_iterator end) const
```

AST · строки 77–92

```
85 Объявляет — auto str = std::string( begin == this->begin() ? m_string.begin() : begin.m_it, end.m_it );
88 Вызывает std::transform( str.begin(), str.end(), str.begin(), []( char c ) { return c == AnsiSkippingString::sentinel ? 'm' : c; } )
91 Возвращает str
```

<a id="sym-1784199"></a>

## Catch::TextFlow::AnsiSkippingString::substring::__anon8662e7600202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 88 · function

```
Catch::TextFlow::AnsiSkippingString::substring::__anon8662e7600202( char c )
```

Лямбда AST · строки 88–90

```
88 Захват лямбды — []
89 Возвращает c == AnsiSkippingString::sentinel ? 'm' : c
```

<a id="sym-1784200"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 94 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes()
```

Границы Ctags · строки 94–112

```
97 Цикл с условием — while ( m_it != m_string->end() && *m_it == '\033' && m_it + 1 != m_string->end() && *( m_it + 1 ) == '[' )
99   Объявляет — auto cursor = m_it + 2;
100   Цикл с условием — while ( cursor != m_string->end() && ( isdigit( *cursor ) || *cursor == ';' ) )
102     Операция — ++cursor
104   Если ( cursor == m_string->end() || *cursor != AnsiSkippingString::sentinel )
106     Выходит из ближайшего цикла или switch — break;
110   Записывает в m_it значение cursor + 1
```

<a id="sym-1784201"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::advance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 114 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::advance()
```

Границы Ctags · строки 114–118

```
115 Вызывает assert( m_it != m_string->end() )
116 Операция — m_it++
117 Вызывает tryParseAnsiEscapes()
```

<a id="sym-1784202"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 120 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance()
```

Границы Ctags · строки 120–136

```
121 Вызывает assert( m_it != m_string->begin() )
122 Операция — m_it--
125 Цикл с условием — while ( *m_it == AnsiSkippingString::sentinel )
126   Цикл с условием — while ( *m_it != '\033' )
127     Вызывает assert( m_it != m_string->begin() )
128     Операция — m_it--
132   Вызывает assert( m_it != m_string->begin() )
133   Вызывает assert( *m_it == '\033' )
134   Операция — m_it--
```

<a id="sym-1784203"></a>

## Catch::TextFlow::isBoundary

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 138 · function

```
bool Catch::TextFlow::isBoundary(AnsiSkippingString const & line,AnsiSkippingString::const_iterator it)
```

AST · строки 138–145

```
140 Возвращает it == line.end() || ( isWhitespace( *it ) && !isWhitespace( *it.oneBefore() ) ) || isBreakableBefore( *it ) || isBreakableAfter( *it.oneBefore() )
```

<a id="sym-1784204"></a>

## Catch::TextFlow::Column::const_iterator::calcLength

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 147 · function

```
void Catch::TextFlow::Column::const_iterator::calcLength()
```

Границы Ctags · строки 147–196

```
148 Записывает в m_addHyphen значение false
149 Записывает в m_parsedTo значение m_lineStart
150 Объявляет — AnsiSkippingString const& current_line = m_column.m_string;
152 Если ( m_parsedTo == current_line.end() )
153   Записывает в m_lineEnd значение m_parsedTo
154   Завершает вызов без значения
157 Вызывает assert( m_lineStart != current_line.end() )
158 Если ( *m_lineStart == '\n' )
158   Операция — ++m_parsedTo
160 Объявляет — const auto maxLineLength = m_column.m_width - indentSize();
161 Объявляет — std::size_t lineLength = 0;
162 Цикл с условием — while ( m_parsedTo != current_line.end() && lineLength < maxLineLength && *m_parsedTo != '\n' )
164   Операция — ++m_parsedTo
165   Операция — ++lineLength
171 Если ( lineLength < maxLineLength )
172   Записывает в m_lineEnd значение m_parsedTo
173 Иначе
177   Записывает в m_lineEnd значение m_parsedTo
178   Цикл с условием — while ( lineLength > 0 && !isBoundary( current_line, m_lineEnd ) )
180     Операция — --lineLength
181     Операция — --m_lineEnd
183   Цикл с условием — while ( lineLength > 0 && isWhitespace( *m_lineEnd.oneBefore() ) )
185     Операция — --lineLength
186     Операция — --m_lineEnd
191   Если ( lineLength == 0 )
192     Записывает в m_addHyphen значение true
193     Записывает в m_lineEnd значение m_parsedTo.oneBefore()
```

<a id="sym-1784205"></a>

## Catch::TextFlow::Column::const_iterator::indentSize

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 198 · function

```
size_t Catch::TextFlow::Column::const_iterator::indentSize() const
```

Границы Ctags · строки 198–203

```
199 Объявляет — auto initial = m_lineStart == m_column.m_string.begin() ? m_column.m_initialIndent : std::string::npos;
202 Возвращает initial == std::string::npos ? m_column.m_indent : initial
```

<a id="sym-1784206"></a>

## Catch::TextFlow::Column::const_iterator::addIndentAndSuffix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 205 · function

```
std::string Catch::TextFlow::Column::const_iterator::addIndentAndSuffix(AnsiSkippingString::const_iterator start,AnsiSkippingString::const_iterator end) const
```

Границы Ctags · строки 205–217

```
208 Объявляет — std::string ret;
209 Объявляет — const auto desired_indent = indentSize();
211 Вызывает ret.append( desired_indent, ' ' )
213 Обновляет ret операцией += с m_column.m_string.substring( start, end )
214 Если ( m_addHyphen )
214   Вызывает ret.push_back( '-' )
216 Возвращает ret
```

<a id="sym-1784207"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 219 · function

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column)
```

Границы Ctags · строки 219–231

```
224 Вызывает assert( m_column.m_width > m_column.m_indent )
225 Вызывает assert( m_column.m_initialIndent == std::string::npos || m_column.m_width > m_column.m_initialIndent )
227 Вызывает calcLength()
228 Если ( m_lineStart == m_lineEnd )
229   Записывает в m_lineStart значение m_column.m_string.end()
```

<a id="sym-1784208"></a>

## Catch::TextFlow::Column::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 233 · function

```
std::string Catch::TextFlow::Column::const_iterator::operator *() const
```

Границы Ctags · строки 233–236

```
234 Вызывает assert( m_lineStart <= m_parsedTo )
235 Возвращает addIndentAndSuffix( m_lineStart, m_lineEnd )
```

<a id="sym-1784209"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 238 · function

```
Column::const_iterator & Catch::TextFlow::Column::const_iterator::operator ++()
```

Границы Ctags · строки 238–252

```
239 Записывает в m_lineStart значение m_lineEnd
240 Объявляет — AnsiSkippingString const& current_line = m_column.m_string;
241 Если ( m_lineStart != current_line.end() && *m_lineStart == '\n' )
242   Операция — m_lineStart++
243 Иначе
244   Цикл с условием — while ( m_lineStart != current_line.end() && isWhitespace( *m_lineStart ) )
246     Операция — ++m_lineStart
250 Если ( m_lineStart != current_line.end() )
250   Вызывает calcLength()
251 Возвращает *this
```

<a id="sym-1784210"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 254 · function

```
Column::const_iterator Catch::TextFlow::Column::const_iterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 254–258

```
255 Объявляет — const_iterator prev( *this );
256 Фрагмент с неоднозначным синтаксисом — operator++()
256 Операция — ;
257 Возвращает prev
```

<a id="sym-1784211"></a>

## Catch::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 260 · function

```
std::ostream & Catch::TextFlow::operator <<(std::ostream & os,Column const & col)
```

Границы Ctags · строки 260–271

```
261 Объявляет — bool first = true;
262 Перебор — for ( auto line : col )
263   Если ( first )
264     Записывает в first значение false
265   Иначе
266     Операция — os << '\n'
268   Операция — os << line
270 Возвращает os
```

<a id="sym-1784212"></a>

## Catch::TextFlow::Spacer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 273 · function

```
Column Catch::TextFlow::Spacer(size_t spaceWidth)
```

AST · строки 273–277

```
274 Объявляет — Column ret{ "" };
275 Вызывает ret.width( spaceWidth )
276 Возвращает ret
```

<a id="sym-1784213"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 279 · function

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns,EndTag)
```

Границы Ctags · строки 279–286

```
282 Вызывает m_iterators.reserve( m_columns.size() )
283 Перебор — for ( auto const& col : m_columns )
284   Вызывает m_iterators.push_back( col.end() )
```

<a id="sym-1784214"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 288 · function

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns)
```

Границы Ctags · строки 288–296

```
292 Вызывает m_iterators.reserve( m_columns.size() )
293 Перебор — for ( auto const& col : m_columns )
294   Вызывает m_iterators.push_back( col.begin() )
```

<a id="sym-1784215"></a>

## Catch::TextFlow::Columns::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 298 · function

```
std::string Catch::TextFlow::Columns::iterator::operator *() const
```

Границы Ctags · строки 298–317

```
299 Объявляет — std::string row, padding;
301 Цикл — for ( size_t i = 0; i < m_columns.size(); ++i )
302   Объявляет — const auto width = m_columns[i].width();
303   Если ( m_iterators[i] != m_columns[i].end() )
304     Объявляет — std::string col = *m_iterators[i];
305     Обновляет row операцией += с padding
306     Обновляет row операцией += с col
308     Вызывает padding.clear()
309     Если ( col.size() < width )
310       Вызывает padding.append( width - col.size(), ' ' )
312   Иначе
313     Вызывает padding.append( width, ' ' )
316 Возвращает row
```

<a id="sym-1784216"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 319 · function

```
Columns::iterator & Catch::TextFlow::Columns::iterator::operator ++()
```

Границы Ctags · строки 319–326

```
320 Цикл — for ( size_t i = 0; i < m_columns.size(); ++i )
321   Если ( m_iterators[i] != m_columns[i].end() )
322     Операция — ++m_iterators[i]
325 Возвращает *this
```

<a id="sym-1784217"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 328 · function

```
Columns::iterator Catch::TextFlow::Columns::iterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 328–332

```
329 Объявляет — iterator prev( *this );
330 Фрагмент с неоднозначным синтаксисом — operator++()
330 Операция — ;
331 Возвращает prev
```

<a id="sym-1784218"></a>

## Catch::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 334 · function

```
std::ostream & Catch::TextFlow::operator <<(std::ostream & os,Columns const & cols)
```

Границы Ctags · строки 334–345

```
335 Объявляет — bool first = true;
336 Перебор — for ( auto line : cols )
337   Если ( first )
338     Записывает в first значение false
339   Иначе
340     Операция — os << '\n'
342   Операция — os << line
344 Возвращает os
```

<a id="sym-1784219"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 347 · function

```
Columns Catch::TextFlow::operator +(Column const & lhs,Column const & rhs)
```

AST · строки 347–352

```
348 Объявляет — Columns cols;
349 Обновляет cols операцией += с lhs
350 Обновляет cols операцией += с rhs
351 Возвращает cols
```

<a id="sym-1784220"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 353 · function

```
Columns Catch::TextFlow::operator +(Column && lhs,Column && rhs)
```

AST · строки 353–358

```
354 Объявляет — Columns cols;
355 Обновляет cols операцией += с CATCH_MOVE( lhs )
356 Обновляет cols операцией += с CATCH_MOVE( rhs )
357 Возвращает cols
```

<a id="sym-1784221"></a>

## Catch::TextFlow::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 360 · function

```
Columns & Catch::TextFlow::operator +=(Columns & lhs,Column const & rhs)
```

Границы Ctags · строки 360–363

```
361 Вызывает lhs.m_columns.push_back( rhs )
362 Возвращает lhs
```

<a id="sym-1784222"></a>

## Catch::TextFlow::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 364 · function

```
Columns & Catch::TextFlow::operator +=(Columns & lhs,Column && rhs)
```

Границы Ctags · строки 364–367

```
365 Вызывает lhs.m_columns.push_back( CATCH_MOVE( rhs ) )
366 Возвращает lhs
```

<a id="sym-1784223"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 368 · function

```
Columns Catch::TextFlow::operator +(Columns const & lhs,Column const & rhs)
```

AST · строки 368–372

```
369 Объявляет — auto combined( lhs );
370 Обновляет combined операцией += с rhs
371 Возвращает combined
```

<a id="sym-1784224"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.cpp, строка 373 · function

```
Columns Catch::TextFlow::operator +(Columns && lhs,Column && rhs)
```

AST · строки 373–376

```
374 Обновляет lhs операцией += с CATCH_MOVE( rhs )
375 Возвращает CATCH_MOVE( lhs )
```

<a id="sym-1784225"></a>

## Catch::TextFlow::AnsiSkippingString::preprocessString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 40 · prototype

```
void Catch::TextFlow::AnsiSkippingString::preprocessString()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784193)

Комментарий исходника

```
perform 0xff replacement and calculate m_size
```

<a id="sym-1784226"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 49 · prototype

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string const & text)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784194)

<a id="sym-1784227"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 50 · prototype

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string && text)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784195)

<a id="sym-1784228"></a>

## Catch::TextFlow::AnsiSkippingString::begin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 52 · prototype

```
const_iterator Catch::TextFlow::AnsiSkippingString::begin() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784196)

<a id="sym-1784229"></a>

## Catch::TextFlow::AnsiSkippingString::end

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 53 · prototype

```
const_iterator Catch::TextFlow::AnsiSkippingString::end() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784197)

<a id="sym-1784230"></a>

## Catch::TextFlow::AnsiSkippingString::size

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 55 · function

```
size_t Catch::TextFlow::AnsiSkippingString::size() const
```

AST · строки 55–55

```
55 Возвращает m_size
```

<a id="sym-1784231"></a>

## Catch::TextFlow::AnsiSkippingString::substring

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 57 · prototype

```
std::string Catch::TextFlow::AnsiSkippingString::substring(const_iterator begin,const_iterator end) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784198)

<a id="sym-1784232"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 68 · function

```
Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator(const std::string & string,EndTag)
```

AST · строки 68–69

```
68 Инициализирует — : m_string( &string ), m_it( string.end() )
69 Пустое тело функции.
```

<a id="sym-1784233"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 71 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784200)

<a id="sym-1784234"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::advance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 72 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::advance()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784201)

<a id="sym-1784235"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 73 · prototype

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784202)

<a id="sym-1784236"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 82 · function

```
Catch::TextFlow::AnsiSkippingString::const_iterator::const_iterator(const std::string & string)
```

AST · строки 82–85

```
82 Инициализирует — : m_string( &string ), m_it( string.begin() )
84 Вызывает tryParseAnsiEscapes()
```

<a id="sym-1784237"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 87 · function

```
char Catch::TextFlow::AnsiSkippingString::const_iterator::operator *() const
```

AST · строки 87–87

```
87 Возвращает *m_it
```

<a id="sym-1784238"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 89 · function

```
const_iterator & Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++()
```

Границы Ctags · строки 89–92

```
90 Вызывает advance()
91 Возвращает *this
```

<a id="sym-1784239"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 93 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::operator ++(int)
```

AST с фрагментами · строки 93–97

```
94 Объявляет — iterator prev( *this );
95 Фрагмент с неоднозначным синтаксисом — operator++()
95 Операция — ;
96 Возвращает prev
```

<a id="sym-1784240"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator --

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 98 · function

```
const_iterator & Catch::TextFlow::AnsiSkippingString::const_iterator::operator --()
```

Границы Ctags · строки 98–101

```
99 Вызывает unadvance()
100 Возвращает *this
```

<a id="sym-1784241"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator --

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 102 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::operator --(int)
```

AST с фрагментами · строки 102–106

```
103 Объявляет — iterator prev( *this );
104 Фрагмент с неоднозначным синтаксисом — operator--()
104 Операция — ;
105 Возвращает prev
```

<a id="sym-1784242"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 108 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator ==(const_iterator const & other) const
```

Результат определяет оператор == для левого операнда m_it и правого операнда other.m_it.

AST · строки 108–110

```
109 Возвращает m_it == other.m_it
```

<a id="sym-1784243"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 111 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 111–113

```
112 Возвращает !operator==( other )
```

<a id="sym-1784244"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 114 · function

```
bool Catch::TextFlow::AnsiSkippingString::const_iterator::operator <=(const_iterator const & other) const
```

Результат определяет оператор <= для левого операнда m_it и правого операнда other.m_it.

AST · строки 114–116

```
115 Возвращает m_it <= other.m_it
```

<a id="sym-1784245"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::oneBefore

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 118 · function

```
const_iterator Catch::TextFlow::AnsiSkippingString::const_iterator::oneBefore() const
```

AST · строки 118–121

```
119 Объявляет — auto it = *this;
120 Возвращает --it
```

<a id="sym-1784246"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 160 · function

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column,EndTag)
```

AST · строки 160–164

```
160 Инициализирует — : m_column( column ), m_lineStart( m_column.m_string.end() ), m_lineEnd( column.m_string.end() ), m_parsedTo( column.m_string.end() )
164 Пустое тело функции.
```

<a id="sym-1784247"></a>

## Catch::TextFlow::Column::const_iterator::calcLength

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 167 · prototype

```
void Catch::TextFlow::Column::const_iterator::calcLength()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784204)

Комментарий исходника

```
Calculates the length of the current line
```

<a id="sym-1784248"></a>

## Catch::TextFlow::Column::const_iterator::indentSize

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 170 · prototype

```
size_t Catch::TextFlow::Column::const_iterator::indentSize() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784205)

Комментарий исходника

```
Returns current indentation width
```

<a id="sym-1784249"></a>

## Catch::TextFlow::Column::const_iterator::addIndentAndSuffix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 174 · prototype

```
std::string Catch::TextFlow::Column::const_iterator::addIndentAndSuffix(AnsiSkippingString::const_iterator start,AnsiSkippingString::const_iterator end) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784206)

Комментарий исходника

```
Creates an indented and (optionally) suffixed string from
current iterator position, indentation and length.
```

<a id="sym-1784250"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 185 · prototype

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784207)

<a id="sym-1784251"></a>

## Catch::TextFlow::Column::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 187 · prototype

```
std::string Catch::TextFlow::Column::const_iterator::operator *() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784208)

<a id="sym-1784252"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 189 · prototype

```
const_iterator & Catch::TextFlow::Column::const_iterator::operator ++()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784209)

<a id="sym-1784253"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 190 · prototype

```
const_iterator Catch::TextFlow::Column::const_iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784210)

<a id="sym-1784254"></a>

## Catch::TextFlow::Column::const_iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 192 · function

```
bool Catch::TextFlow::Column::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 192–195

```
193 Возвращает m_lineStart == other.m_lineStart && &m_column == &other.m_column
```

<a id="sym-1784255"></a>

## Catch::TextFlow::Column::const_iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 196 · function

```
bool Catch::TextFlow::Column::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 196–198

```
197 Возвращает !operator==( other )
```

<a id="sym-1784256"></a>

## Catch::TextFlow::Column::Column

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 202 · function

```
Catch::TextFlow::Column::Column(std::string const & text)
```

AST · строки 202–202

```
202 Инициализирует — : m_string( text )
202 Пустое тело функции.
```

<a id="sym-1784257"></a>

## Catch::TextFlow::Column::Column

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 203 · function

```
Catch::TextFlow::Column::Column(std::string && text)
```

AST · строки 203–204

```
203 Инициализирует — : m_string( CATCH_MOVE( text ) )
204 Пустое тело функции.
```

<a id="sym-1784258"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 206 · function

```
Column & Catch::TextFlow::Column::width(size_t newWidth)
```

Границы Ctags · строки 206–210

```
207 Вызывает assert( newWidth > 0 )
208 Записывает в m_width значение newWidth
209 Возвращает *this
```

<a id="sym-1784259"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 211 · function

```
Column && Catch::TextFlow::Column::width(size_t newWidth)
```

Границы Ctags · строки 211–215

```
212 Вызывает assert( newWidth > 0 )
213 Записывает в m_width значение newWidth
214 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1784260"></a>

## Catch::TextFlow::Column::indent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 216 · function

```
Column & Catch::TextFlow::Column::indent(size_t newIndent)
```

Границы Ctags · строки 216–219

```
217 Записывает в m_indent значение newIndent
218 Возвращает *this
```

<a id="sym-1784261"></a>

## Catch::TextFlow::Column::indent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 220 · function

```
Column && Catch::TextFlow::Column::indent(size_t newIndent)
```

Границы Ctags · строки 220–223

```
221 Записывает в m_indent значение newIndent
222 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1784262"></a>

## Catch::TextFlow::Column::initialIndent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 224 · function

```
Column & Catch::TextFlow::Column::initialIndent(size_t newIndent)
```

Границы Ctags · строки 224–227

```
225 Записывает в m_initialIndent значение newIndent
226 Возвращает *this
```

<a id="sym-1784263"></a>

## Catch::TextFlow::Column::initialIndent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 228 · function

```
Column && Catch::TextFlow::Column::initialIndent(size_t newIndent)
```

Границы Ctags · строки 228–231

```
229 Записывает в m_initialIndent значение newIndent
230 Возвращает CATCH_MOVE( *this )
```

<a id="sym-1784264"></a>

## Catch::TextFlow::Column::width

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 233 · function

```
size_t Catch::TextFlow::Column::width() const
```

AST · строки 233–233

```
233 Возвращает m_width
```

<a id="sym-1784265"></a>

## Catch::TextFlow::Column::begin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 234 · function

```
const_iterator Catch::TextFlow::Column::begin() const
```

Возвращает результат const_iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает const_iterator( *this )
```

<a id="sym-1784266"></a>

## Catch::TextFlow::Column::end

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 235 · function

```
const_iterator Catch::TextFlow::Column::end() const
```

AST · строки 235–237

```
236 Возвращает { *this, const_iterator::EndTag{} }
```

<a id="sym-1784267"></a>

## Catch::TextFlow::Spacer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 247 · prototype

```
Column Catch::TextFlow::Spacer(size_t spaceWidth)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784212)

Комментарий исходника

```
! Creates a column that serves as an empty space of specific width
```

<a id="sym-1784268"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 261 · prototype

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns,EndTag)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784213)

<a id="sym-1784269"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 270 · prototype

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784214)

<a id="sym-1784270"></a>

## Catch::TextFlow::Columns::iterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 272 · function

```
bool Catch::TextFlow::Columns::iterator::operator ==(iterator const & other) const
```

Результат определяет оператор == для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 272–274

```
273 Возвращает m_iterators == other.m_iterators
```

<a id="sym-1784271"></a>

## Catch::TextFlow::Columns::iterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 275 · function

```
bool Catch::TextFlow::Columns::iterator::operator !=(iterator const & other) const
```

Результат определяет оператор != для левого операнда m_iterators и правого операнда other.m_iterators.

AST · строки 275–277

```
276 Возвращает m_iterators != other.m_iterators
```

<a id="sym-1784272"></a>

## Catch::TextFlow::Columns::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 278 · prototype

```
std::string Catch::TextFlow::Columns::iterator::operator *() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784215)

<a id="sym-1784273"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 279 · prototype

```
iterator & Catch::TextFlow::Columns::iterator::operator ++()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784216)

<a id="sym-1784274"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 280 · prototype

```
iterator Catch::TextFlow::Columns::iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784217)

<a id="sym-1784275"></a>

## Catch::TextFlow::Columns::begin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 284 · function

```
iterator Catch::TextFlow::Columns::begin() const
```

Возвращает результат iterator с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает iterator( *this )
```

<a id="sym-1784276"></a>

## Catch::TextFlow::Columns::end

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_textflow.hpp, строка 285 · function

```
iterator Catch::TextFlow::Columns::end() const
```

AST · строки 285–285

```
285 Возвращает { *this, iterator::EndTag() }
```

<a id="sym-1784277"></a>

## Catch::to_string

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_to_string.hpp, строка 18 · function

```
std::string Catch::to_string(T const & t)
```

AST · строки 18–26

```
19 Ветка препроцессора — #if defined(CATCH_CONFIG_CPP11_TO_STRING)
20   Возвращает std::to_string(t)
21   Ветка препроцессора — #else
22     Объявляет — ReusableStringStream rss;
23     Операция — rss << t
24     Возвращает rss.str()
```

<a id="sym-1784278"></a>

## Catch::uncaught_exceptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uncaught_exceptions.cpp, строка 16 · function

```
bool Catch::uncaught_exceptions()
```

AST · строки 16–24

```
17 Ветка препроцессора — #if defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
18   Возвращает false
19   Ветка препроцессора — #elif defined(CATCH_CONFIG_CPP17_UNCAUGHT_EXCEPTIONS)
20     Возвращает std::uncaught_exceptions() > 0
21     Ветка препроцессора — #else
22       Возвращает std::uncaught_exception()
```

<a id="sym-1784279"></a>

## Catch::uncaught_exceptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uncaught_exceptions.hpp, строка 12 · prototype

```
bool Catch::uncaught_exceptions()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784278)

<a id="sym-1784280"></a>

## Catch::Detail::calculate_max_steps_in_one_go

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 29 · function

```
std::uint64_t Catch::Detail::calculate_max_steps_in_one_go(double gamma)
```

AST · строки 29–32

```
30 Если ( gamma == 1.99584030953472e+292 )
30   Возвращает 9007199254740991
31 Возвращает static_cast<std::uint64_t>( -1 )
```

<a id="sym-1784281"></a>

## Catch::Detail::calculate_max_steps_in_one_go

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 33 · function

```
std::uint32_t Catch::Detail::calculate_max_steps_in_one_go(float gamma)
```

AST · строки 33–36

```
34 Если ( gamma == 2.028241e+31f )
34   Возвращает 16777215
35 Возвращает static_cast<std::uint32_t>( -1 )
```

<a id="sym-1784282"></a>

## Catch::uniform_floating_point_distribution::uniform_floating_point_distribution

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 91 · function

```
Catch::uniform_floating_point_distribution::uniform_floating_point_distribution(FloatType a,FloatType b)
```

AST · строки 91–101

```
91 Инициализирует — : m_a( a ), m_b( b ), m_ulp_magnitude( Detail::gamma( m_a, m_b ) ), m_floats_in_range( Detail::count_equidistant_floats( m_a, m_b, m_ulp_magnitude ) ), m_int_dist(0, m_floats_in_range), m_max_steps_in_one_go( Detail::calculate_max_steps_in_one_go(m_ulp_magnitude)), m_a_has_leq_magnitude(std::fabs(m_a) <= std::fabs(m_b))
100 Вызывает assert( a <= b )
```

<a id="sym-1784283"></a>

## Catch::uniform_floating_point_distribution::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 104 · function

```
result_type Catch::uniform_floating_point_distribution::operator ()(Generator & g)
```

AST · строки 104–123

```
105 Объявляет — WidthType steps = m_int_dist( g );
106 Если ( m_a_has_leq_magnitude )
107   Если ( steps == m_floats_in_range )
107     Возвращает m_a
108   Объявляет — auto b = m_b;
109   Цикл с условием — while (steps > m_max_steps_in_one_go)
110     Обновляет b операцией -= с m_max_steps_in_one_go * m_ulp_magnitude
111     Обновляет steps операцией -= с m_max_steps_in_one_go
113   Возвращает b - steps * m_ulp_magnitude
114 Иначе
115   Если ( steps == m_floats_in_range )
115     Возвращает m_b
116   Объявляет — auto a = m_a;
117   Цикл с условием — while (steps > m_max_steps_in_one_go)
118     Обновляет a операцией += с m_max_steps_in_one_go * m_ulp_magnitude
119     Обновляет steps операцией -= с m_max_steps_in_one_go
121   Возвращает a + steps * m_ulp_magnitude
```

<a id="sym-1784284"></a>

## Catch::uniform_floating_point_distribution::a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 125 · function

```
result_type Catch::uniform_floating_point_distribution::a() const
```

AST · строки 125–125

```
125 Возвращает m_a
```

<a id="sym-1784285"></a>

## Catch::uniform_floating_point_distribution::b

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_floating_point_distribution.hpp, строка 126 · function

```
result_type Catch::uniform_floating_point_distribution::b() const
```

AST · строки 126–126

```
126 Возвращает m_b
```

<a id="sym-1784286"></a>

## Catch::uniform_integer_distribution::computeDistance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 51 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::computeDistance(IntegerType a,IntegerType b)
```

AST · строки 51–55

```
54 Возвращает transposeTo(b) - transposeTo(a) + 1
```

<a id="sym-1784287"></a>

## Catch::uniform_integer_distribution::computeRejectionThreshold

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 57 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::computeRejectionThreshold(UnsignedIntegerType ab_distance)
```

AST · строки 57–62

```
60 Если ( ab_distance == 0 )
60   Возвращает 0
61 Возвращает ( ~ab_distance + 1 ) % ab_distance
```

<a id="sym-1784288"></a>

## Catch::uniform_integer_distribution::transposeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 64 · function

```
UnsignedIntegerType Catch::uniform_integer_distribution::transposeTo(IntegerType in)
```

AST · строки 64–67

```
65 Возвращает Detail::transposeToNaturalOrder<IntegerType>( static_cast<UnsignedIntegerType>( in ) )
```

<a id="sym-1784289"></a>

## Catch::uniform_integer_distribution::transposeBack

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 68 · function

```
IntegerType Catch::uniform_integer_distribution::transposeBack(UnsignedIntegerType in)
```

AST · строки 68–71

```
69 Возвращает static_cast<IntegerType>( Detail::transposeToNaturalOrder<IntegerType>(in) )
```

<a id="sym-1784290"></a>

## Catch::uniform_integer_distribution::uniform_integer_distribution

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 76 · function

```
Catch::uniform_integer_distribution::uniform_integer_distribution(IntegerType a,IntegerType b)
```

AST · строки 76–81

```
76 Инициализирует — : m_a( transposeTo(a) ), m_ab_distance( computeDistance(a, b) ), m_rejection_threshold( computeRejectionThreshold(m_ab_distance) )
80 Вызывает assert( a <= b )
```

<a id="sym-1784291"></a>

## Catch::uniform_integer_distribution::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 84 · function

```
result_type Catch::uniform_integer_distribution::operator ()(Generator & g)
```

AST · строки 84–100

```
86 Если ( m_ab_distance == 0 )
87   Возвращает transposeBack( Detail::fillBitsFrom<UnsignedIntegerType>( g ) )
90 Объявляет — auto random_number = Detail::fillBitsFrom<UnsignedIntegerType>( g );
91 Объявляет — auto emul = Detail::extendedMult( random_number, m_ab_distance );
94 Цикл с условием — while (emul.lower < m_rejection_threshold)
95   Записывает в random_number значение Detail::fillBitsFrom<UnsignedIntegerType>( g )
96   Записывает в emul значение Detail::extendedMult( random_number, m_ab_distance )
99 Возвращает transposeBack(m_a + emul.upper)
```

<a id="sym-1784292"></a>

## Catch::uniform_integer_distribution::a

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 102 · function

```
result_type Catch::uniform_integer_distribution::a() const
```

Возвращает результат transposeBack с аргументами m_a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает transposeBack(m_a)
```

<a id="sym-1784293"></a>

## Catch::uniform_integer_distribution::b

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_uniform_integer_distribution.hpp, строка 103 · function

```
result_type Catch::uniform_integer_distribution::b() const
```

Возвращает результат transposeBack с аргументами m_ab_distance + m_a - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает transposeBack(m_ab_distance + m_a - 1)
```

<a id="sym-1784294"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 27 · function

```
Catch::Detail::unique_ptr::unique_ptr(std::nullptr_t=nullptr)
```

AST · строки 27–29

```
27 Инициализирует — : m_ptr{}
29 Пустое тело функции.
```

<a id="sym-1784295"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 30 · function

```
Catch::Detail::unique_ptr::unique_ptr(T * ptr)
```

AST · строки 30–32

```
30 Инициализирует — : m_ptr(ptr)
32 Пустое тело функции.
```

<a id="sym-1784296"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 35 · function

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr<U> && from)
```

AST · строки 35–37

```
35 Инициализирует — : m_ptr(from.release())
37 Пустое тело функции.
```

<a id="sym-1784297"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 40 · function

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr<U> && from)
```

Границы Ctags · строки 40–44

```
41 Вызывает reset(from.release())
43 Возвращает *this
```

<a id="sym-1784298"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 46 · prototype

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr const &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784299"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 47 · prototype

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr const &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784300"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 49 · function

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr && rhs)
```

AST · строки 49–52

```
49 Инициализирует — : m_ptr(rhs.m_ptr)
51 Записывает в rhs.m_ptr значение nullptr
```

<a id="sym-1784301"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 53 · function

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr && rhs)
```

Границы Ctags · строки 53–57

```
54 Вызывает reset(rhs.release())
56 Возвращает *this
```

<a id="sym-1784302"></a>

## Catch::Detail::unique_ptr::~unique_ptr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 59 · function

```
Catch::Detail::unique_ptr::~unique_ptr()
```

AST · строки 59–61

```
60 Операция — delete m_ptr
```

<a id="sym-1784303"></a>

## Catch::Detail::unique_ptr::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 63 · function

```
T & Catch::Detail::unique_ptr::operator *()
```

Границы Ctags · строки 63–66

```
64 Вызывает assert(m_ptr)
65 Возвращает *m_ptr
```

<a id="sym-1784304"></a>

## Catch::Detail::unique_ptr::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 67 · function

```
T const & Catch::Detail::unique_ptr::operator *() const
```

Границы Ctags · строки 67–70

```
68 Вызывает assert(m_ptr)
69 Возвращает *m_ptr
```

<a id="sym-1784305"></a>

## Catch::Detail::unique_ptr::operator ->

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 71 · function

```
T * Catch::Detail::unique_ptr::operator ->()
```

AST · строки 71–74

```
72 Вызывает assert(m_ptr)
73 Возвращает m_ptr
```

<a id="sym-1784306"></a>

## Catch::Detail::unique_ptr::operator ->

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 75 · function

```
T const * Catch::Detail::unique_ptr::operator ->() const
```

AST · строки 75–78

```
76 Вызывает assert(m_ptr)
77 Возвращает m_ptr
```

<a id="sym-1784307"></a>

## Catch::Detail::unique_ptr::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 80 · function

```
T * Catch::Detail::unique_ptr::get()
```

AST · строки 80–80

```
80 Возвращает m_ptr
```

<a id="sym-1784308"></a>

## Catch::Detail::unique_ptr::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 81 · function

```
T const * Catch::Detail::unique_ptr::get() const
```

AST · строки 81–81

```
81 Возвращает m_ptr
```

<a id="sym-1784309"></a>

## Catch::Detail::unique_ptr::reset

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 83 · function

```
void Catch::Detail::unique_ptr::reset(T * ptr=nullptr)
```

AST · строки 83–86

```
84 Операция — delete m_ptr
85 Записывает в m_ptr значение ptr
```

<a id="sym-1784310"></a>

## Catch::Detail::unique_ptr::release

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 88 · function

```
T * Catch::Detail::unique_ptr::release()
```

AST · строки 88–92

```
89 Объявляет — auto temp = m_ptr;
90 Записывает в m_ptr значение nullptr
91 Возвращает temp
```

<a id="sym-1784311"></a>

## Catch::Detail::unique_ptr::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 94 · function

```
Catch::Detail::unique_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда nullptr.

Границы Ctags · строки 94–96

```
95 Возвращает m_ptr != nullptr
```

<a id="sym-1784312"></a>

## Catch::Detail::swap

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 98 · function

```
void Catch::Detail::swap(unique_ptr & lhs,unique_ptr & rhs)
```

AST · строки 98–102

```
99 Объявляет — auto temp = lhs.m_ptr;
100 Записывает в lhs.m_ptr значение rhs.m_ptr
101 Записывает в rhs.m_ptr значение temp
```

<a id="sym-1784313"></a>

## Catch::Detail::make_unique

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unique_ptr.hpp, строка 110 · function

```
unique_ptr<T> Catch::Detail::make_unique(Args &&...args)
```

AST · строки 110–112

```
111 Возвращает unique_ptr<T>(new T(CATCH_FORWARD(args)...))
```

<a id="sym-1784314"></a>

## Catch::Detail::Unreachable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_unreachable.hpp, строка 36 · function

```
void Catch::Detail::Unreachable()
```

AST · строки 36–49

```
37 Ветка препроцессора — # if defined( NDEBUG )
38   Ветка препроцессора — # if defined( _MSC_VER ) && !defined( __clang__ )
39     Вызывает __assume( false )
40     Ветка препроцессора — # elif defined( __GNUC__ )
41       Вызывает __builtin_unreachable()
42       Ветка препроцессора — # else // vv platform without known optimization hint
43         Вызывает std::terminate()
45   Ветка препроцессора — # else // ^^ NDEBUG
47     Вызывает std::terminate()
```

<a id="sym-1784315"></a>

## Catch::WildcardPattern::WildcardPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.cpp, строка 14 · function

```
Catch::WildcardPattern::WildcardPattern(std::string const & pattern,CaseSensitive caseSensitivity)
```

AST · строки 14–27

```
16 Инициализирует — : m_caseSensitivity( caseSensitivity ), m_pattern( normaliseString( pattern ) )
19 Если ( startsWith( m_pattern, '*' ) )
20   Записывает в m_pattern значение m_pattern.substr( 1 )
21   Записывает в m_wildcard значение WildcardAtStart
23 Если ( endsWith( m_pattern, '*' ) )
24   Записывает в m_pattern значение m_pattern.substr( 0, m_pattern.size()-1 )
25   Записывает в m_wildcard значение static_cast<WildcardPosition>( m_wildcard | WildcardAtEnd )
```

<a id="sym-1784316"></a>

## Catch::WildcardPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.cpp, строка 29 · function

```
bool Catch::WildcardPattern::matches(std::string const & str) const
```

AST · строки 29–42

```
30 Выбор ветви — switch( m_wildcard )
31   Ветка NoWildcard
32     Возвращает m_pattern == normaliseString( str )
33   Ветка WildcardAtStart
34     Возвращает endsWith( normaliseString( str ), m_pattern )
35   Ветка WildcardAtEnd
36     Возвращает startsWith( normaliseString( str ), m_pattern )
37   Ветка WildcardAtBothEnds
38     Возвращает contains( normaliseString( str ), m_pattern )
39   Ветка default
40     Вызывает CATCH_INTERNAL_ERROR( "Unknown enum" )
```

<a id="sym-1784317"></a>

## Catch::WildcardPattern::normaliseString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.cpp, строка 44 · function

```
std::string Catch::WildcardPattern::normaliseString(std::string const & str) const
```

AST · строки 44–46

```
45 Возвращает trim( m_caseSensitivity == CaseSensitive::No ? toLower( str ) : str )
```

<a id="sym-1784318"></a>

## Catch::WildcardPattern::WildcardPattern

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.hpp, строка 27 · prototype

```
Catch::WildcardPattern::WildcardPattern(std::string const & pattern,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784315)

<a id="sym-1784319"></a>

## Catch::WildcardPattern::matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.hpp, строка 28 · prototype

```
bool Catch::WildcardPattern::matches(std::string const & str) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784316)

<a id="sym-1784320"></a>

## Catch::WildcardPattern::normaliseString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_wildcard_pattern.hpp, строка 31 · prototype

```
std::string Catch::WildcardPattern::normaliseString(std::string const & str) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784317)

<a id="sym-1784321"></a>

## Catch::__anonf04575f10111::trailingBytes

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 22 · function

```
size_t Catch::__anonf04575f10111::trailingBytes(unsigned char c)
```

AST · строки 22–33

```
23 Если ((c & 0xE0) == 0xC0)
24   Возвращает 2
26 Если ((c & 0xF0) == 0xE0)
27   Возвращает 3
29 Если ((c & 0xF8) == 0xF0)
30   Возвращает 4
32 Вызывает CATCH_INTERNAL_ERROR("Invalid multibyte utf-8 start byte encountered")
```

<a id="sym-1784322"></a>

## Catch::__anonf04575f10111::headerValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 35 · function

```
uint32_t Catch::__anonf04575f10111::headerValue(unsigned char c)
```

AST · строки 35–46

```
36 Если ((c & 0xE0) == 0xC0)
37   Возвращает c & 0x1F
39 Если ((c & 0xF0) == 0xE0)
40   Возвращает c & 0x0F
42 Если ((c & 0xF8) == 0xF0)
43   Возвращает c & 0x07
45 Вызывает CATCH_INTERNAL_ERROR("Invalid multibyte utf-8 start byte encountered")
```

<a id="sym-1784323"></a>

## Catch::__anonf04575f10111::hexEscapeChar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 48 · function

```
void Catch::__anonf04575f10111::hexEscapeChar(std::ostream & os,unsigned char c)
```

AST · строки 48–54

```
49 Объявляет — std::ios_base::fmtflags f(os.flags());
50 Операция — os << "\\x"_sr << std::uppercase << std::hex << std::setfill('0') << std::setw(2) << static_cast<int>(c)
53 Вызывает os.flags(f)
```

<a id="sym-1784324"></a>

## Catch::__anonf04575f10111::shouldNewline

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 56 · function

```
bool Catch::__anonf04575f10111::shouldNewline(XmlFormatting fmt)
```

AST · строки 56–58

```
57 Возвращает !!(static_cast<std::underlying_type_t<XmlFormatting>>(fmt & XmlFormatting::Newline))
```

<a id="sym-1784325"></a>

## Catch::__anonf04575f10111::shouldIndent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 60 · function

```
bool Catch::__anonf04575f10111::shouldIndent(XmlFormatting fmt)
```

AST · строки 60–62

```
61 Возвращает !!(static_cast<std::underlying_type_t<XmlFormatting>>(fmt & XmlFormatting::Indent))
```

<a id="sym-1784326"></a>

## Catch::XmlEncode::encodeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 66 · function

```
void Catch::XmlEncode::encodeTo(std::ostream & os) const
```

AST · строки 66–174

```
69 Объявляет — size_t last_start = 0;
70 Объявляет — auto write_to = [&]( size_t idx ) { if ( last_start < idx ) { os << m_str.substr( last_start, idx - last_start ); } last_start = idx + 1; };
77 Цикл — for ( std::size_t idx = 0; idx < m_str.size(); ++idx )
78   Объявляет — unsigned char c = static_cast<unsigned char>( m_str[idx] );
79   Выбор ветви — switch ( c )
80     Ветка '<'
81       Вызывает write_to( idx )
82       Операция — os << "&lt;"_sr
83       Выходит из ближайшего цикла или switch — break;
84     Ветка '&'
85       Вызывает write_to( idx )
86       Операция — os << "&amp;"_sr
87       Выходит из ближайшего цикла или switch — break;
89     Ветка '>'
91       Если ( idx > 2 && m_str[idx - 1] == ']' && m_str[idx - 2] == ']' )
92         Вызывает write_to( idx )
93         Операция — os << "&gt;"_sr
95       Выходит из ближайшего цикла или switch — break;
97     Ветка '\"'
98       Если ( m_forWhat == ForAttributes )
99         Вызывает write_to( idx )
100         Операция — os << "&quot;"_sr
102       Выходит из ближайшего цикла или switch — break;
104     Ветка default
110       Если ( c < 0x09 || ( c > 0x0D && c < 0x20 ) || c == 0x7F )
111         Вызывает write_to( idx )
112         Вызывает hexEscapeChar( os, c )
113         Выходит из ближайшего цикла или switch — break;
117       Если ( c < 0x7F )
118         Выходит из ближайшего цикла или switch — break;
127       Если ( c < 0xC0 || c >= 0xF8 )
128         Вызывает write_to( idx )
129         Вызывает hexEscapeChar( os, c )
130         Выходит из ближайшего цикла или switch — break;
133       Объявляет — auto encBytes = trailingBytes( c );
136       Если ( idx + encBytes - 1 >= m_str.size() )
137         Вызывает write_to( idx )
138         Вызывает hexEscapeChar( os, c )
139         Выходит из ближайшего цикла или switch — break;
145       Объявляет — bool valid = true;
146       Объявляет — uint32_t value = headerValue( c );
147       Цикл — for ( std::size_t n = 1; n < encBytes; ++n )
148         Объявляет — unsigned char nc = static_cast<unsigned char>( m_str[idx + n] );
149         Обновляет valid операцией &= с ( ( nc & 0xC0 ) == 0x80 )
150         Записывает в value значение ( value << 6 ) | ( nc & 0x3F )
153       Если ( // Wrong bit pattern of following bytes ( !valid ) || // Overlong encodings ( value < 0x80 ) || ( 0x80 <= value && value < 0x800 && encBytes > 2 ) || ( 0x800 < value && value < 0x10000 && encBytes > 3 ) || // Encoded value out of range ( value >= 0x110000 ) )
162         Вызывает write_to( idx )
163         Вызывает hexEscapeChar( os, c )
164         Выходит из ближайшего цикла или switch — break;
168       Обновляет idx операцией += с encBytes - 1
169       Выходит из ближайшего цикла или switch — break;
173 Вызывает write_to( m_str.size() )
```

<a id="sym-1784327"></a>

## Catch::XmlEncode::encodeTo::__anonf04575f10202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 70 · function

```
Catch::XmlEncode::encodeTo::__anonf04575f10202( size_t idx )
```

Лямбда AST · строки 70–75

```
70 Захват лямбды — [&]
71 Если ( last_start < idx )
72   Операция — os << m_str.substr( last_start, idx - last_start )
74 Записывает в last_start значение idx + 1
```

<a id="sym-1784328"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 176 · function

```
std::ostream & Catch::operator <<(std::ostream & os,XmlEncode const & xmlEncode)
```

Границы Ctags · строки 176–179

```
177 Вызывает xmlEncode.encodeTo( os )
178 Возвращает os
```

<a id="sym-1784329"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 181 · function

```
Catch::XmlWriter::ScopedElement::ScopedElement(XmlWriter * writer,XmlFormatting fmt)
```

Границы Ctags · строки 181–184

```
184 Пустое тело функции.
```

<a id="sym-1784330"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 186 · function

```
Catch::XmlWriter::ScopedElement::ScopedElement(ScopedElement && other)
```

Границы Ctags · строки 186–192

```
190 Записывает в other.m_writer значение nullptr
191 Записывает в other.m_fmt значение XmlFormatting::None
```

<a id="sym-1784331"></a>

## Catch::XmlWriter::ScopedElement::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 193 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::operator =(ScopedElement && other)
```

Границы Ctags · строки 193–202

```
194 Если ( m_writer )
195   Вызывает m_writer->endElement()
197 Записывает в m_writer значение other.m_writer
198 Записывает в other.m_writer значение nullptr
199 Записывает в m_fmt значение other.m_fmt
200 Записывает в other.m_fmt значение XmlFormatting::None
201 Возвращает *this
```

<a id="sym-1784332"></a>

## Catch::XmlWriter::ScopedElement::~ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 205 · function

```
Catch::XmlWriter::ScopedElement::~ScopedElement()
```

Границы Ctags · строки 205–209

```
206 Если (m_writer)
207   Вызывает m_writer->endElement(m_fmt)
```

<a id="sym-1784333"></a>

## Catch::XmlWriter::ScopedElement::writeText

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 212 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::writeText(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 212–215

```
213 Вызывает m_writer->writeText( text, fmt )
214 Возвращает *this
```

<a id="sym-1784334"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 218 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,StringRef attribute)
```

Границы Ctags · строки 218–222

```
220 Вызывает m_writer->writeAttribute( name, attribute )
221 Возвращает *this
```

<a id="sym-1784335"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 225 · function

```
Catch::XmlWriter::XmlWriter(std::ostream & os)
```

AST · строки 225–228

```
225 Инициализирует — : m_os( os )
227 Вызывает writeDeclaration()
```

<a id="sym-1784336"></a>

## Catch::XmlWriter::~XmlWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 230 · function

```
Catch::XmlWriter::~XmlWriter()
```

AST · строки 230–235

```
231 Цикл с условием — while (!m_tags.empty())
232   Вызывает endElement()
234 Вызывает newlineIfNecessary()
```

<a id="sym-1784337"></a>

## Catch::XmlWriter::startElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 237 · function

```
XmlWriter & Catch::XmlWriter::startElement(std::string const & name,XmlFormatting fmt)
```

Границы Ctags · строки 237–249

```
238 Вызывает ensureTagClosed()
239 Вызывает newlineIfNecessary()
240 Если (shouldIndent(fmt))
241   Операция — m_os << m_indent
242   Обновляет m_indent операцией += с "  "
244 Операция — m_os << '<' << name
245 Вызывает m_tags.push_back( name )
246 Записывает в m_tagIsOpen значение true
247 Вызывает applyFormatting(fmt)
248 Возвращает *this
```

<a id="sym-1784338"></a>

## Catch::XmlWriter::scopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 251 · function

```
XmlWriter::ScopedElement Catch::XmlWriter::scopedElement(std::string const & name,XmlFormatting fmt)
```

AST · строки 251–255

```
252 Объявляет — ScopedElement scoped( this, fmt );
253 Вызывает startElement( name, fmt )
254 Возвращает scoped
```

<a id="sym-1784339"></a>

## Catch::XmlWriter::endElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 257 · function

```
XmlWriter & Catch::XmlWriter::endElement(XmlFormatting fmt)
```

Границы Ctags · строки 257–274

```
258 Записывает в m_indent значение m_indent.substr(0, m_indent.size() - 2)
260 Если ( m_tagIsOpen )
261   Операция — m_os << "/>"
262   Записывает в m_tagIsOpen значение false
263 Иначе
264   Вызывает newlineIfNecessary()
265   Если (shouldIndent(fmt))
266     Операция — m_os << m_indent
268   Операция — m_os << "</" << m_tags.back() << '>'
270 Операция — m_os << std::flush
271 Вызывает applyFormatting(fmt)
272 Вызывает m_tags.pop_back()
273 Возвращает *this
```

<a id="sym-1784340"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 276 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,StringRef attribute)
```

Границы Ctags · строки 276–281

```
278 Если ( !name.empty() && !attribute.empty() )
279   Операция — m_os << ' ' << name << "=\"" << XmlEncode( attribute, XmlEncode::ForAttributes ) << '"'
280 Возвращает *this
```

<a id="sym-1784341"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 283 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,bool attribute)
```

Границы Ctags · строки 283–286

```
284 Вызывает writeAttribute(name, (attribute ? "true"_sr : "false"_sr))
285 Возвращает *this
```

<a id="sym-1784342"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 288 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,char const * attribute)
```

Границы Ctags · строки 288–292

```
290 Вызывает writeAttribute( name, StringRef( attribute ) )
291 Возвращает *this
```

<a id="sym-1784343"></a>

## Catch::XmlWriter::writeText

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 294 · function

```
XmlWriter & Catch::XmlWriter::writeText(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 294–306

```
295 Вызывает CATCH_ENFORCE(!m_tags.empty(), "Cannot write text as top level element")
296 Если ( !text.empty() )
297   Объявляет — bool tagWasOpen = m_tagIsOpen;
298   Вызывает ensureTagClosed()
299   Если (tagWasOpen && shouldIndent(fmt))
300     Операция — m_os << m_indent
302   Операция — m_os << XmlEncode( text, XmlEncode::ForTextNodes )
303   Вызывает applyFormatting(fmt)
305 Возвращает *this
```

<a id="sym-1784344"></a>

## Catch::XmlWriter::writeComment

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 308 · function

```
XmlWriter & Catch::XmlWriter::writeComment(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 308–316

```
309 Вызывает ensureTagClosed()
310 Если (shouldIndent(fmt))
311   Операция — m_os << m_indent
313 Операция — m_os << "<!-- " << text << " -->"
314 Вызывает applyFormatting(fmt)
315 Возвращает *this
```

<a id="sym-1784345"></a>

## Catch::XmlWriter::writeStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 318 · function

```
void Catch::XmlWriter::writeStylesheetRef(StringRef url)
```

AST · строки 318–320

```
319 Операция — m_os << R"(<?xml-stylesheet type="text/xsl" href=")" << url << R"("?>)" << '\n'
```

<a id="sym-1784346"></a>

## Catch::XmlWriter::ensureTagClosed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 322 · function

```
void Catch::XmlWriter::ensureTagClosed()
```

AST · строки 322–328

```
323 Если ( m_tagIsOpen )
324   Операция — m_os << '>' << std::flush
325   Вызывает newlineIfNecessary()
326   Записывает в m_tagIsOpen значение false
```

<a id="sym-1784347"></a>

## Catch::XmlWriter::applyFormatting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 330 · function

```
void Catch::XmlWriter::applyFormatting(XmlFormatting fmt)
```

AST · строки 330–332

```
331 Записывает в m_needsNewline значение shouldNewline(fmt)
```

<a id="sym-1784348"></a>

## Catch::XmlWriter::writeDeclaration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 334 · function

```
void Catch::XmlWriter::writeDeclaration()
```

AST · строки 334–336

```
335 Операция — m_os << R"(<?xml version="1.0" encoding="UTF-8"?>)" << '\n'
```

<a id="sym-1784349"></a>

## Catch::XmlWriter::newlineIfNecessary

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.cpp, строка 338 · function

```
void Catch::XmlWriter::newlineIfNecessary()
```

AST · строки 338–343

```
339 Если ( m_needsNewline )
340   Операция — m_os << '\n' << std::flush
341   Записывает в m_needsNewline значение false
```

<a id="sym-1784350"></a>

## Catch::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 25 · function

```
XmlFormatting Catch::operator |(XmlFormatting lhs,XmlFormatting rhs)
```

AST · строки 25–28

```
26 Возвращает static_cast<XmlFormatting>( static_cast<std::uint8_t>( lhs ) | static_cast<std::uint8_t>( rhs ) )
```

<a id="sym-1784351"></a>

## Catch::operator &

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 30 · function

```
XmlFormatting Catch::operator &(XmlFormatting lhs,XmlFormatting rhs)
```

AST · строки 30–33

```
31 Возвращает static_cast<XmlFormatting>( static_cast<std::uint8_t>( lhs ) & static_cast<std::uint8_t>( rhs ) )
```

<a id="sym-1784352"></a>

## Catch::XmlEncode::XmlEncode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 46 · function

```
Catch::XmlEncode::XmlEncode(StringRef str,ForWhat forWhat=ForTextNodes)
```

AST · строки 46–47

```
46 Инициализирует — : m_str( str ), m_forWhat( forWhat )
47 Пустое тело функции.
```

<a id="sym-1784353"></a>

## Catch::XmlEncode::encodeTo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 50 · prototype

```
void Catch::XmlEncode::encodeTo(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784326)

<a id="sym-1784354"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 64 · prototype

```
Catch::XmlWriter::ScopedElement::ScopedElement(XmlWriter * writer,XmlFormatting fmt)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784329)

<a id="sym-1784355"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 66 · prototype

```
Catch::XmlWriter::ScopedElement::ScopedElement(ScopedElement && other)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784330)

<a id="sym-1784356"></a>

## Catch::XmlWriter::ScopedElement::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 67 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::operator =(ScopedElement && other)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784331)

<a id="sym-1784357"></a>

## Catch::XmlWriter::ScopedElement::~ScopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 69 · prototype

```
Catch::XmlWriter::ScopedElement::~ScopedElement()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784332)

<a id="sym-1784358"></a>

## Catch::XmlWriter::ScopedElement::writeText

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 72 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeText(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784333)

<a id="sym-1784359"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 76 · prototype

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,StringRef attribute)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784334)

<a id="sym-1784360"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 85 · function

```
ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,T const & attribute)
```

Границы Ctags · строки 85–89

```
87 Вызывает m_writer->writeAttribute( name, attribute )
88 Возвращает *this
```

<a id="sym-1784361"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 96 · prototype

```
Catch::XmlWriter::XmlWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784335)

<a id="sym-1784362"></a>

## Catch::XmlWriter::~XmlWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 97 · prototype

```
Catch::XmlWriter::~XmlWriter()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784336)

<a id="sym-1784363"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 99 · prototype

```
Catch::XmlWriter::XmlWriter(XmlWriter const &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784364"></a>

## Catch::XmlWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 100 · prototype

```
XmlWriter & Catch::XmlWriter::operator =(XmlWriter const &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784365"></a>

## Catch::XmlWriter::startElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 102 · prototype

```
XmlWriter & Catch::XmlWriter::startElement(std::string const & name,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784337)

<a id="sym-1784366"></a>

## Catch::XmlWriter::scopedElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 104 · prototype

```
ScopedElement Catch::XmlWriter::scopedElement(std::string const & name,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784338)

<a id="sym-1784367"></a>

## Catch::XmlWriter::endElement

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 106 · prototype

```
XmlWriter & Catch::XmlWriter::endElement(XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784339)

<a id="sym-1784368"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 109 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,StringRef attribute)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784340)

Комментарий исходника

```
! The attribute content is XML-encoded
```

<a id="sym-1784369"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 112 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,bool attribute)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784341)

Комментарий исходника

```
! Writes the attribute as "true/false"
```

<a id="sym-1784370"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 115 · prototype

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,char const * attribute)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784342)

Комментарий исходника

```
! The attribute content is XML-encoded
```

<a id="sym-1784371"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 126 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,T const & attribute)
```

Границы Ctags · строки 126–130

```
127 Объявляет — ReusableStringStream rss;
128 Операция — rss << attribute
129 Возвращает writeAttribute( name, rss.str() )
```

<a id="sym-1784372"></a>

## Catch::XmlWriter::writeText

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 133 · prototype

```
XmlWriter & Catch::XmlWriter::writeText(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784343)

Комментарий исходника

```
! Writes escaped `text` in a element
```

<a id="sym-1784373"></a>

## Catch::XmlWriter::writeComment

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 138 · prototype

```
XmlWriter & Catch::XmlWriter::writeComment(StringRef text,XmlFormatting fmt=XmlFormatting::Newline|XmlFormatting::Indent)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784344)

Комментарий исходника

```
! Writes XML comment as "<!-- text -->"
```

<a id="sym-1784374"></a>

## Catch::XmlWriter::writeStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 142 · prototype

```
void Catch::XmlWriter::writeStylesheetRef(StringRef url)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784345)

<a id="sym-1784375"></a>

## Catch::XmlWriter::ensureTagClosed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 144 · prototype

```
void Catch::XmlWriter::ensureTagClosed()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784346)

<a id="sym-1784376"></a>

## Catch::XmlWriter::applyFormatting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 148 · prototype

```
void Catch::XmlWriter::applyFormatting(XmlFormatting fmt)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784347)

<a id="sym-1784377"></a>

## Catch::XmlWriter::writeDeclaration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 150 · prototype

```
void Catch::XmlWriter::writeDeclaration()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784348)

<a id="sym-1784378"></a>

## Catch::XmlWriter::newlineIfNecessary

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_xmlwriter.hpp, строка 152 · prototype

```
void Catch::XmlWriter::newlineIfNecessary()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784349)

<a id="sym-1784379"></a>

## Catch::Matchers::MatcherUntypedBase::toString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.cpp, строка 15 · function

```
std::string Catch::Matchers::MatcherUntypedBase::toString() const
```

AST · строки 15–20

```
16 Если (m_cachedToString.empty())
17   Записывает в m_cachedToString значение describe()
19 Возвращает m_cachedToString
```

<a id="sym-1784380"></a>

## Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.cpp, строка 22 · prototype

```
Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784381"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 22 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784382"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 24 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase(MatcherUntypedBase const &)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784383"></a>

## Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 25 · prototype

```
Catch::Matchers::MatcherUntypedBase::MatcherUntypedBase(MatcherUntypedBase &&)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784384"></a>

## Catch::Matchers::MatcherUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 27 · prototype

```
MatcherUntypedBase & Catch::Matchers::MatcherUntypedBase::operator =(MatcherUntypedBase const &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784385"></a>

## Catch::Matchers::MatcherUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 28 · prototype

```
MatcherUntypedBase & Catch::Matchers::MatcherUntypedBase::operator =(MatcherUntypedBase &&)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784386"></a>

## Catch::Matchers::MatcherUntypedBase::toString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 30 · prototype

```
std::string Catch::Matchers::MatcherUntypedBase::toString() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784379)

<a id="sym-1784387"></a>

## Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 33 · prototype

```
Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1784388"></a>

## Catch::Matchers::MatcherUntypedBase::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 34 · prototype

```
std::string Catch::Matchers::MatcherUntypedBase::describe() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784389"></a>

## Catch::Matchers::MatcherBase::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 42 · prototype

```
bool Catch::Matchers::MatcherBase::match(T const & arg) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784390"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 52 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784391"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 53 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf(MatchAllOf const &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784392"></a>

## Catch::Matchers::Detail::MatchAllOf::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 54 · prototype

```
MatchAllOf & Catch::Matchers::Detail::MatchAllOf::operator =(MatchAllOf const &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784393"></a>

## Catch::Matchers::Detail::MatchAllOf::MatchAllOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 55 · prototype

```
Catch::Matchers::Detail::MatchAllOf::MatchAllOf(MatchAllOf &&)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784394"></a>

## Catch::Matchers::Detail::MatchAllOf::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 56 · prototype

```
MatchAllOf & Catch::Matchers::Detail::MatchAllOf::operator =(MatchAllOf &&)
```

Явное объявление · строки 56–56

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1784395"></a>

## Catch::Matchers::Detail::MatchAllOf::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 59 · function

```
bool Catch::Matchers::Detail::MatchAllOf::match(ArgT const & arg) const
```

AST · строки 59–65

```
60 Перебор — for( auto matcher : m_matchers )
61   Если (!matcher->match(arg))
62     Возвращает false
64 Возвращает true
```

<a id="sym-1784396"></a>

## Catch::Matchers::Detail::MatchAllOf::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 66 · function

```
std::string Catch::Matchers::Detail::MatchAllOf::describe() const
```

AST · строки 66–80

```
67 Объявляет — std::string description;
68 Вызывает description.reserve( 4 + m_matchers.size()*32 )
69 Обновляет description операцией += с "( "
70 Объявляет — bool first = true;
71 Перебор — for( auto matcher : m_matchers )
72   Если ( first )
73     Записывает в first значение false
74   Иначе
75     Обновляет description операцией += с " and "
76   Обновляет description операцией += с matcher->toString()
78 Обновляет description операцией += с " )"
79 Возвращает description
```

<a id="sym-1784397"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 82 · function

```
MatchAllOf Catch::Matchers::Detail::operator &&(MatchAllOf && lhs,MatcherBase<ArgT> const & rhs)
```

AST · строки 82–85

```
83 Вызывает lhs.m_matchers.push_back(&rhs)
84 Возвращает CATCH_MOVE(lhs)
```

<a id="sym-1784398"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 86 · function

```
MatchAllOf Catch::Matchers::Detail::operator &&(MatcherBase<ArgT> const & lhs,MatchAllOf && rhs)
```

AST · строки 86–89

```
87 Вызывает rhs.m_matchers.insert(rhs.m_matchers.begin(), &lhs)
88 Возвращает CATCH_MOVE(rhs)
```

<a id="sym-1784399"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 95 · prototype

```
MatchAllOf<ArgT> Catch::Matchers::Detail::operator &&(MatchAllOf<ArgT> const & lhs,MatcherBase<ArgT> const & rhs)
```

Явное объявление · строки 95–95

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784400"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 99 · prototype

```
MatchAllOf<ArgT> Catch::Matchers::Detail::operator &&(MatcherBase<ArgT> const & lhs,MatchAllOf<ArgT> const & rhs)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784401"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 105 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784402"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 106 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf(MatchAnyOf const &)
```

Явное объявление · строки 106–106

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784403"></a>

## Catch::Matchers::Detail::MatchAnyOf::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 107 · prototype

```
MatchAnyOf & Catch::Matchers::Detail::MatchAnyOf::operator =(MatchAnyOf const &)
```

Явное объявление · строки 107–107

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784404"></a>

## Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 108 · prototype

```
Catch::Matchers::Detail::MatchAnyOf::MatchAnyOf(MatchAnyOf &&)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784405"></a>

## Catch::Matchers::Detail::MatchAnyOf::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 109 · prototype

```
MatchAnyOf & Catch::Matchers::Detail::MatchAnyOf::operator =(MatchAnyOf &&)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1784406"></a>

## Catch::Matchers::Detail::MatchAnyOf::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 111 · function

```
bool Catch::Matchers::Detail::MatchAnyOf::match(ArgT const & arg) const
```

AST · строки 111–117

```
112 Перебор — for( auto matcher : m_matchers )
113   Если (matcher->match(arg))
114     Возвращает true
116 Возвращает false
```

<a id="sym-1784407"></a>

## Catch::Matchers::Detail::MatchAnyOf::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 118 · function

```
std::string Catch::Matchers::Detail::MatchAnyOf::describe() const
```

AST · строки 118–132

```
119 Объявляет — std::string description;
120 Вызывает description.reserve( 4 + m_matchers.size()*32 )
121 Обновляет description операцией += с "( "
122 Объявляет — bool first = true;
123 Перебор — for( auto matcher : m_matchers )
124   Если ( first )
125     Записывает в first значение false
126   Иначе
127     Обновляет description операцией += с " or "
128   Обновляет description операцией += с matcher->toString()
130 Обновляет description операцией += с " )"
131 Возвращает description
```

<a id="sym-1784408"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 134 · function

```
MatchAnyOf Catch::Matchers::Detail::operator ||(MatchAnyOf && lhs,MatcherBase<ArgT> const & rhs)
```

AST · строки 134–137

```
135 Вызывает lhs.m_matchers.push_back(&rhs)
136 Возвращает CATCH_MOVE(lhs)
```

<a id="sym-1784409"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 138 · function

```
MatchAnyOf Catch::Matchers::Detail::operator ||(MatcherBase<ArgT> const & lhs,MatchAnyOf && rhs)
```

AST · строки 138–141

```
139 Вызывает rhs.m_matchers.insert(rhs.m_matchers.begin(), &lhs)
140 Возвращает CATCH_MOVE(rhs)
```

<a id="sym-1784410"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 147 · prototype

```
MatchAnyOf<ArgT> Catch::Matchers::Detail::operator ||(MatchAnyOf<ArgT> const & lhs,MatcherBase<ArgT> const & rhs)
```

Явное объявление · строки 147–147

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784411"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 151 · prototype

```
MatchAnyOf<ArgT> Catch::Matchers::Detail::operator ||(MatcherBase<ArgT> const & lhs,MatchAnyOf<ArgT> const & rhs)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784412"></a>

## Catch::Matchers::Detail::MatchNotOf::MatchNotOf

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 158 · function

```
Catch::Matchers::Detail::MatchNotOf::MatchNotOf(MatcherBase<ArgT> const & underlyingMatcher)
```

AST · строки 158–160

```
158 Инициализирует — : m_underlyingMatcher( underlyingMatcher )
160 Пустое тело функции.
```

<a id="sym-1784413"></a>

## Catch::Matchers::Detail::MatchNotOf::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 162 · function

```
bool Catch::Matchers::Detail::MatchNotOf::match(ArgT const & arg) const
```

AST · строки 162–164

```
163 Возвращает !m_underlyingMatcher.match( arg )
```

<a id="sym-1784414"></a>

## Catch::Matchers::Detail::MatchNotOf::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 166 · function

```
std::string Catch::Matchers::Detail::MatchNotOf::describe() const
```

AST · строки 166–168

```
167 Возвращает "not " + m_underlyingMatcher.toString()
```

<a id="sym-1784415"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 174 · function

```
Detail::MatchAllOf<T> Catch::Matchers::operator &&(MatcherBase<T> const & lhs,MatcherBase<T> const & rhs)
```

AST · строки 174–176

```
175 Возвращает Detail::MatchAllOf<T>{} && lhs && rhs
```

<a id="sym-1784416"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 178 · function

```
Detail::MatchAnyOf<T> Catch::Matchers::operator ||(MatcherBase<T> const & lhs,MatcherBase<T> const & rhs)
```

AST · строки 178–180

```
179 Возвращает Detail::MatchAnyOf<T>{} || lhs || rhs
```

<a id="sym-1784417"></a>

## Catch::Matchers::operator !

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers.hpp, строка 183 · function

```
Detail::MatchNotOf<T> Catch::Matchers::operator !(MatcherBase<T> const & matcher)
```

AST · строки 183–185

```
184 Возвращает Detail::MatchNotOf<T>{ matcher }
```

<a id="sym-1784418"></a>

## Catch::Matchers::IsEmptyMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.cpp, строка 15 · function

```
std::string Catch::Matchers::IsEmptyMatcher::describe() const
```

AST · строки 15–17

```
16 Возвращает "is empty"
```

<a id="sym-1784419"></a>

## Catch::Matchers::HasSizeMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.cpp, строка 19 · function

```
std::string Catch::Matchers::HasSizeMatcher::describe() const
```

AST · строки 19–23

```
20 Объявляет — ReusableStringStream sstr;
21 Операция — sstr << "has size == " << m_target_size
22 Возвращает sstr.str()
```

<a id="sym-1784420"></a>

## Catch::Matchers::IsEmpty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.cpp, строка 25 · function

```
IsEmptyMatcher Catch::Matchers::IsEmpty()
```

AST · строки 25–27

```
26 Возвращает {}
```

<a id="sym-1784421"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.cpp, строка 29 · function

```
HasSizeMatcher Catch::Matchers::SizeIs(std::size_t sz)
```

AST · строки 29–31

```
30 Возвращает HasSizeMatcher{ sz }
```

<a id="sym-1784422"></a>

## Catch::Matchers::IsEmptyMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 21 · function

```
bool Catch::Matchers::IsEmptyMatcher::match(RangeLike && rng) const
```

AST · строки 21–28

```
22 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
23   Объявляет — using Catch::Detail::empty;
24   Ветка препроцессора — #else
25     Объявляет — using std::empty;
27 Возвращает empty(rng)
```

<a id="sym-1784423"></a>

## Catch::Matchers::IsEmptyMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 30 · prototype

```
std::string Catch::Matchers::IsEmptyMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784418)

<a id="sym-1784424"></a>

## Catch::Matchers::HasSizeMatcher::HasSizeMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 36 · function

```
Catch::Matchers::HasSizeMatcher::HasSizeMatcher(std::size_t target_size)
```

AST · строки 36–38

```
36 Инициализирует — : m_target_size(target_size)
38 Пустое тело функции.
```

<a id="sym-1784425"></a>

## Catch::Matchers::HasSizeMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 41 · function

```
bool Catch::Matchers::HasSizeMatcher::match(RangeLike && rng) const
```

AST · строки 41–48

```
42 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
43   Объявляет — using Catch::Detail::size;
44   Ветка препроцессора — #else
45     Объявляет — using std::size;
47 Возвращает size(rng) == m_target_size
```

<a id="sym-1784426"></a>

## Catch::Matchers::HasSizeMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 50 · prototype

```
std::string Catch::Matchers::HasSizeMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784419)

<a id="sym-1784427"></a>

## Catch::Matchers::SizeMatchesMatcher::SizeMatchesMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 57 · function

```
Catch::Matchers::SizeMatchesMatcher::SizeMatchesMatcher(Matcher m)
```

AST · строки 57–59

```
57 Инициализирует — : m_matcher(CATCH_MOVE(m))
59 Пустое тело функции.
```

<a id="sym-1784428"></a>

## Catch::Matchers::SizeMatchesMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 62 · function

```
bool Catch::Matchers::SizeMatchesMatcher::match(RangeLike && rng) const
```

AST · строки 62–69

```
63 Ветка препроцессора — #if defined(CATCH_CONFIG_POLYFILL_NONMEMBER_CONTAINER_ACCESS)
64   Объявляет — using Catch::Detail::size;
65   Ветка препроцессора — #else
66     Объявляет — using std::size;
68 Возвращает m_matcher.match(size(rng))
```

<a id="sym-1784429"></a>

## Catch::Matchers::SizeMatchesMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 71 · function

```
std::string Catch::Matchers::SizeMatchesMatcher::describe() const
```

AST · строки 71–73

```
72 Возвращает "size matches " + m_matcher.describe()
```

<a id="sym-1784430"></a>

## Catch::Matchers::IsEmpty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 78 · prototype

```
IsEmptyMatcher Catch::Matchers::IsEmpty()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784420)

Комментарий исходника

```
! Creates a matcher that accepts empty ranges/containers
```

<a id="sym-1784431"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 80 · prototype

```
HasSizeMatcher Catch::Matchers::SizeIs(std::size_t sz)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784421)

Комментарий исходника

```
! Creates a matcher that accepts ranges/containers with specific size
```

<a id="sym-1784432"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_container_properties.hpp, строка 83 · function

```
std::enable_if_t<Detail::is_matcher_v<Matcher>,SizeMatchesMatcher<Matcher>> Catch::Matchers::SizeIs(Matcher && m)
```

Границы Ctags · строки 83–85

```
84 Возвращает SizeMatchesMatcher<Matcher>{CATCH_FORWARD(m)}
```

<a id="sym-1784433"></a>

## Catch::Matchers::ContainsElementMatcher::ContainsElementMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 26 · function

```
Catch::Matchers::ContainsElementMatcher::ContainsElementMatcher(T2 && target,Equality2 && predicate)
```

AST · строки 26–29

```
26 Инициализирует — : m_desired(CATCH_FORWARD(target)), m_eq(CATCH_FORWARD(predicate))
29 Пустое тело функции.
```

<a id="sym-1784434"></a>

## Catch::Matchers::ContainsElementMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 31 · function

```
std::string Catch::Matchers::ContainsElementMatcher::describe() const
```

AST · строки 31–33

```
32 Возвращает "contains element " + Catch::Detail::stringify(m_desired)
```

<a id="sym-1784435"></a>

## Catch::Matchers::ContainsElementMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 36 · function

```
bool Catch::Matchers::ContainsElementMatcher::match(RangeLike && rng) const
```

AST · строки 36–41

```
37 Перебор — for ( auto&& elem : rng )
38   Если ( m_eq( elem, m_desired ) )
38     Возвращает true
40 Возвращает false
```

<a id="sym-1784436"></a>

## Catch::Matchers::ContainsMatcherMatcher::ContainsMatcherMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 52 · function

```
Catch::Matchers::ContainsMatcherMatcher::ContainsMatcherMatcher(Matcher matcher)
```

AST · строки 52–54

```
52 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
54 Пустое тело функции.
```

<a id="sym-1784437"></a>

## Catch::Matchers::ContainsMatcherMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 57 · function

```
bool Catch::Matchers::ContainsMatcherMatcher::match(RangeLike && rng) const
```

AST · строки 57–64

```
58 Перебор — for (auto&& elem : rng)
59   Если (m_matcher.match(elem))
60     Возвращает true
63 Возвращает false
```

<a id="sym-1784438"></a>

## Catch::Matchers::ContainsMatcherMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 66 · function

```
std::string Catch::Matchers::ContainsMatcherMatcher::describe() const
```

AST · строки 66–68

```
67 Возвращает "contains element matching " + m_matcher.describe()
```

<a id="sym-1784439"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 78 · function

```
std::enable_if_t<!Detail::is_matcher_v<T>,ContainsElementMatcher<T,std::equal_to<>>> Catch::Matchers::Contains(T && elem)
```

Границы Ctags · строки 78–80

```
79 Возвращает { CATCH_FORWARD(elem), std::equal_to<>{} }
```

<a id="sym-1784440"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 85 · function

```
std::enable_if_t<Detail::is_matcher_v<Matcher>,ContainsMatcherMatcher<Matcher>> Catch::Matchers::Contains(Matcher && matcher)
```

Границы Ctags · строки 85–87

```
86 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1784441"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_contains.hpp, строка 95 · function

```
ContainsElementMatcher<T,Equality> Catch::Matchers::Contains(T && elem,Equality && eq)
```

AST · строки 95–97

```
96 Возвращает { CATCH_FORWARD(elem), CATCH_FORWARD(eq) }
```

<a id="sym-1784442"></a>

## Catch::Matchers::ExceptionMessageMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.cpp, строка 13 · function

```
bool Catch::Matchers::ExceptionMessageMatcher::match(std::exception const & ex) const
```

AST · строки 13–15

```
14 Возвращает ex.what() == m_message
```

<a id="sym-1784443"></a>

## Catch::Matchers::ExceptionMessageMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.cpp, строка 17 · function

```
std::string Catch::Matchers::ExceptionMessageMatcher::describe() const
```

AST · строки 17–19

```
18 Возвращает "exception message matches \"" + m_message + '"'
```

<a id="sym-1784444"></a>

## Catch::Matchers::Message

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.cpp, строка 21 · function

```
ExceptionMessageMatcher Catch::Matchers::Message(std::string const & message)
```

Возвращает результат ExceptionMessageMatcher с аргументами message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает ExceptionMessageMatcher(message)
```

<a id="sym-1784445"></a>

## Catch::Matchers::ExceptionMessageMatcher::ExceptionMessageMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 20 · function

```
Catch::Matchers::ExceptionMessageMatcher::ExceptionMessageMatcher(std::string const & message)
```

AST · строки 20–22

```
20 Инициализирует — : m_message(message)
22 Пустое тело функции.
```

<a id="sym-1784446"></a>

## Catch::Matchers::ExceptionMessageMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 24 · prototype

```
bool Catch::Matchers::ExceptionMessageMatcher::match(std::exception const & ex) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784442)

<a id="sym-1784447"></a>

## Catch::Matchers::ExceptionMessageMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 26 · prototype

```
std::string Catch::Matchers::ExceptionMessageMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784443)

<a id="sym-1784448"></a>

## Catch::Matchers::Message

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 30 · prototype

```
ExceptionMessageMatcher Catch::Matchers::Message(std::string const & message)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784444)

Комментарий исходника

```
! Creates a matcher that checks whether a std derived exception has the provided message
```

<a id="sym-1784449"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::ExceptionMessageMatchesMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 38 · function

```
Catch::Matchers::ExceptionMessageMatchesMatcher::ExceptionMessageMatchesMatcher(StringMatcherType matcher)
```

AST · строки 38–39

```
38 Инициализирует — : m_matcher( CATCH_MOVE( matcher ) )
39 Пустое тело функции.
```

<a id="sym-1784450"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 41 · function

```
bool Catch::Matchers::ExceptionMessageMatchesMatcher::match(std::exception const & ex) const
```

AST · строки 41–43

```
42 Возвращает m_matcher.match( ex.what() )
```

<a id="sym-1784451"></a>

## Catch::Matchers::ExceptionMessageMatchesMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 45 · function

```
std::string Catch::Matchers::ExceptionMessageMatchesMatcher::describe() const
```

AST · строки 45–47

```
46 Возвращает " matches \"" + m_matcher.describe() + '"'
```

<a id="sym-1784452"></a>

## Catch::Matchers::MessageMatches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_exception.hpp, строка 54 · function

```
ExceptionMessageMatchesMatcher<StringMatcherType> Catch::Matchers::MessageMatches(StringMatcherType && matcher)
```

AST · строки 54–56

```
55 Возвращает { CATCH_FORWARD( matcher ) }
```

<a id="sym-1784453"></a>

## Catch::__anon14a7e9d00111::almostEqualUlps

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 28 · function

```
bool Catch::__anon14a7e9d00111::almostEqualUlps(FP lhs,FP rhs,uint64_t maxUlpDiff)
```

AST · строки 28–39

```
31 Если (Catch::isnan(lhs) || Catch::isnan(rhs))
32   Возвращает false
36 Объявляет — const auto ulpDist = ulpDistance(lhs, rhs);
38 Возвращает ulpDist <= maxUlpDiff
```

<a id="sym-1784454"></a>

## Catch::__anon14a7e9d00111::step

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 43 · function

```
FP Catch::__anon14a7e9d00111::step(FP start,FP direction,uint64_t steps)
```

AST · строки 43–48

```
44 Цикл — for (uint64_t i = 0; i < steps; ++i)
45   Записывает в start значение Catch::nextafter(start, direction)
47 Возвращает start
```

<a id="sym-1784455"></a>

## Catch::__anon14a7e9d00111::marginComparison

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 52 · function

```
bool Catch::__anon14a7e9d00111::marginComparison(double lhs,double rhs,double margin)
```

AST · строки 52–54

```
53 Возвращает (lhs + margin >= rhs) && (rhs + margin >= lhs)
```

<a id="sym-1784456"></a>

## Catch::__anon14a7e9d00111::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 57 · function

```
void Catch::__anon14a7e9d00111::write(std::ostream & out,FloatingPoint num)
```

AST · строки 57–61

```
58 Операция — out << std::scientific << std::setprecision(std::numeric_limits<FloatingPoint>::max_digits10 - 1) << num
```

<a id="sym-1784457"></a>

## Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 76 · function

```
Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher(double target,double margin)
```

AST · строки 76–80

```
77 Инициализирует — :m_target{ target }, m_margin{ margin }
78 Вызывает CATCH_ENFORCE(margin >= 0, "Invalid margin: " << margin << '.' << " Margin has to be non-negative.")
```

<a id="sym-1784458"></a>

## Catch::Matchers::WithinAbsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 84 · function

```
bool Catch::Matchers::WithinAbsMatcher::match(double const & matchee) const
```

AST · строки 84–86

```
85 Возвращает (matchee + m_margin >= m_target) && (m_target + m_margin >= matchee)
```

<a id="sym-1784459"></a>

## Catch::Matchers::WithinAbsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 88 · function

```
std::string Catch::Matchers::WithinAbsMatcher::describe() const
```

AST · строки 88–90

```
89 Возвращает "is within " + ::Catch::Detail::stringify(m_margin) + " of " + ::Catch::Detail::stringify(m_target)
```

<a id="sym-1784460"></a>

## Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 93 · function

```
Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher(double target,uint64_t ulps,Detail::FloatingPointKind baseType)
```

AST · строки 93–101

```
94 Инициализирует — :m_target{ target }, m_ulps{ ulps }, m_type{ baseType }
95 Вызывает CATCH_ENFORCE(m_type == Detail::FloatingPointKind::Double || m_ulps < (std::numeric_limits<uint32_t>::max)(), "Provided ULP is impossibly large for a float comparison.")
98 Вызывает CATCH_ENFORCE( std::numeric_limits<double>::is_iec559, "WithinUlp matcher only supports platforms with " "IEEE-754 compatible floating point representation" )
```

<a id="sym-1784461"></a>

## Catch::Matchers::WithinUlpsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 109 · function

```
bool Catch::Matchers::WithinUlpsMatcher::match(double const & matchee) const
```

AST · строки 109–118

```
110 Выбор ветви — switch (m_type)
111   Ветка Detail::FloatingPointKind::Float
112     Возвращает almostEqualUlps<float>(static_cast<float>(matchee), static_cast<float>(m_target), m_ulps)
113   Ветка Detail::FloatingPointKind::Double
114     Возвращает almostEqualUlps<double>(matchee, m_target, m_ulps)
115   Ветка default
116     Вызывает CATCH_INTERNAL_ERROR( "Unknown Detail::FloatingPointKind value" )
```

<a id="sym-1784462"></a>

## Catch::Matchers::WithinUlpsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 124 · function

```
std::string Catch::Matchers::WithinUlpsMatcher::describe() const
```

AST · строки 124–162

```
125 Объявляет — std::stringstream ret;
127 Операция — ret << "is within " << m_ulps << " ULPs of "
129 Если (m_type == Detail::FloatingPointKind::Float)
130   Вызывает write(ret, static_cast<float>(m_target))
131   Операция — ret << 'f'
132 Иначе
133   Вызывает write(ret, m_target)
136 Операция — ret << " (["
137 Если (m_type == Detail::FloatingPointKind::Double)
138   Вызывает write( ret, step( m_target, -std::numeric_limits<double>::infinity(), m_ulps ) )
142   Операция — ret << ", "
143   Вызывает write( ret, step( m_target, std::numeric_limits<double>::infinity(), m_ulps ) )
147 Иначе
149   Вызывает write( ret, step( static_cast<float>( m_target ), -std::numeric_limits<float>::infinity(), m_ulps ) )
153   Операция — ret << ", "
154   Вызывает write( ret, step( static_cast<float>( m_target ), std::numeric_limits<float>::infinity(), m_ulps ) )
159 Операция — ret << "])"
161 Возвращает ret.str()
```

<a id="sym-1784463"></a>

## Catch::Matchers::WithinRelMatcher::WithinRelMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 164 · function

```
Catch::Matchers::WithinRelMatcher::WithinRelMatcher(double target,double epsilon)
```

AST · строки 164–169

```
164 Инициализирует — : m_target(target), m_epsilon(epsilon)
167 Вызывает CATCH_ENFORCE(m_epsilon >= 0., "Relative comparison with epsilon <  0 does not make sense.")
168 Вызывает CATCH_ENFORCE(m_epsilon < 1., "Relative comparison with epsilon >= 1 does not make sense.")
```

<a id="sym-1784464"></a>

## Catch::Matchers::WithinRelMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 171 · function

```
bool Catch::Matchers::WithinRelMatcher::match(double const & matchee) const
```

AST · строки 171–175

```
172 Объявляет — const auto relMargin = m_epsilon * (std::max)(std::fabs(matchee), std::fabs(m_target));
173 Возвращает marginComparison(matchee, m_target, std::isinf(relMargin)? 0 : relMargin)
```

<a id="sym-1784465"></a>

## Catch::Matchers::WithinRelMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 177 · function

```
std::string Catch::Matchers::WithinRelMatcher::describe() const
```

AST · строки 177–181

```
178 Объявляет — Catch::ReusableStringStream sstr;
179 Операция — sstr << "and " << ::Catch::Detail::stringify(m_target) << " are within " << m_epsilon * 100. << "% of each other"
180 Возвращает sstr.str()
```

<a id="sym-1784466"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 184 · function

```
WithinUlpsMatcher Catch::Matchers::WithinULP(double target,uint64_t maxUlpDiff)
```

Возвращает результат WithinUlpsMatcher с аргументами target, maxUlpDiff, Detail::FloatingPointKind::Double. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает WithinUlpsMatcher(target, maxUlpDiff, Detail::FloatingPointKind::Double)
```

<a id="sym-1784467"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 188 · function

```
WithinUlpsMatcher Catch::Matchers::WithinULP(float target,uint64_t maxUlpDiff)
```

Возвращает результат WithinUlpsMatcher с аргументами target, maxUlpDiff, Detail::FloatingPointKind::Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–190

```
189 Возвращает WithinUlpsMatcher(target, maxUlpDiff, Detail::FloatingPointKind::Float)
```

<a id="sym-1784468"></a>

## Catch::Matchers::WithinAbs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 192 · function

```
WithinAbsMatcher Catch::Matchers::WithinAbs(double target,double margin)
```

Возвращает результат WithinAbsMatcher с аргументами target, margin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–194

```
193 Возвращает WithinAbsMatcher(target, margin)
```

<a id="sym-1784469"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 196 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(double target,double eps)
```

Возвращает результат WithinRelMatcher с аргументами target, eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–198

```
197 Возвращает WithinRelMatcher(target, eps)
```

<a id="sym-1784470"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 200 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(double target)
```

AST · строки 200–202

```
201 Возвращает WithinRelMatcher(target, std::numeric_limits<double>::epsilon() * 100)
```

<a id="sym-1784471"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 204 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(float target,float eps)
```

Возвращает результат WithinRelMatcher с аргументами target, eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–206

```
205 Возвращает WithinRelMatcher(target, eps)
```

<a id="sym-1784472"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 208 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(float target)
```

AST · строки 208–210

```
209 Возвращает WithinRelMatcher(target, std::numeric_limits<float>::epsilon() * 100)
```

<a id="sym-1784473"></a>

## Catch::Matchers::IsNaNMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 214 · function

```
bool Catch::Matchers::IsNaNMatcher::match(double const & matchee) const
```

Возвращает результат std::isnan с аргументами  matchee . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает std::isnan( matchee )
```

<a id="sym-1784474"></a>

## Catch::Matchers::IsNaNMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 218 · function

```
std::string Catch::Matchers::IsNaNMatcher::describe() const
```

AST · строки 218–221

```
219 Объявляет — using namespace std::string_literals;
220 Возвращает "is NaN"s
```

<a id="sym-1784475"></a>

## Catch::Matchers::IsNaN

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.cpp, строка 223 · function

```
IsNaNMatcher Catch::Matchers::IsNaN()
```

Возвращает результат IsNaNMatcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает IsNaNMatcher()
```

<a id="sym-1784476"></a>

## Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 22 · prototype

```
Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher(double target,double margin)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784457)

<a id="sym-1784477"></a>

## Catch::Matchers::WithinAbsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 23 · prototype

```
bool Catch::Matchers::WithinAbsMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784458)

<a id="sym-1784478"></a>

## Catch::Matchers::WithinAbsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 24 · prototype

```
std::string Catch::Matchers::WithinAbsMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784459)

<a id="sym-1784479"></a>

## Catch::Matchers::WithinAbs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 31 · prototype

```
WithinAbsMatcher Catch::Matchers::WithinAbs(double target,double margin)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784468)

Комментарий исходника

```
! Creates a matcher that accepts numbers within certain range of target
```

<a id="sym-1784480"></a>

## Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 37 · prototype

```
Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher(double target,uint64_t ulps,Detail::FloatingPointKind baseType)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784460)

<a id="sym-1784481"></a>

## Catch::Matchers::WithinUlpsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 40 · prototype

```
bool Catch::Matchers::WithinUlpsMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784461)

<a id="sym-1784482"></a>

## Catch::Matchers::WithinUlpsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 41 · prototype

```
std::string Catch::Matchers::WithinUlpsMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784462)

<a id="sym-1784483"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 49 · prototype

```
WithinUlpsMatcher Catch::Matchers::WithinULP(double target,uint64_t maxUlpDiff)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784466)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain ULP range of target
```

<a id="sym-1784484"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 51 · prototype

```
WithinUlpsMatcher Catch::Matchers::WithinULP(float target,uint64_t maxUlpDiff)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784467)

Комментарий исходника

```
! Creates a matcher that accepts floats within certain ULP range of target
```

<a id="sym-1784485"></a>

## Catch::Matchers::WithinRelMatcher::WithinRelMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 63 · prototype

```
Catch::Matchers::WithinRelMatcher::WithinRelMatcher(double target,double epsilon)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784463)

<a id="sym-1784486"></a>

## Catch::Matchers::WithinRelMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 64 · prototype

```
bool Catch::Matchers::WithinRelMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784464)

<a id="sym-1784487"></a>

## Catch::Matchers::WithinRelMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 65 · prototype

```
std::string Catch::Matchers::WithinRelMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784465)

<a id="sym-1784488"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 72 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(double target,double eps)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784469)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain relative range of target
```

<a id="sym-1784489"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 74 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(double target)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784470)

Комментарий исходника

```
! Creates a matcher that accepts doubles within 100*DBL_EPS relative range of target
```

<a id="sym-1784490"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 76 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(float target,float eps)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784471)

Комментарий исходника

```
! Creates a matcher that accepts doubles within certain relative range of target
```

<a id="sym-1784491"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 78 · prototype

```
WithinRelMatcher Catch::Matchers::WithinRel(float target)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784472)

Комментарий исходника

```
! Creates a matcher that accepts floats within 100*FLT_EPS relative range of target
```

<a id="sym-1784492"></a>

## Catch::Matchers::IsNaNMatcher::IsNaNMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 84 · prototype

```
Catch::Matchers::IsNaNMatcher::IsNaNMatcher()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784493"></a>

## Catch::Matchers::IsNaNMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 85 · prototype

```
bool Catch::Matchers::IsNaNMatcher::match(double const & matchee) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784473)

<a id="sym-1784494"></a>

## Catch::Matchers::IsNaNMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 86 · prototype

```
std::string Catch::Matchers::IsNaNMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784474)

<a id="sym-1784495"></a>

## Catch::Matchers::IsNaN

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_floating_point.hpp, строка 89 · prototype

```
IsNaNMatcher Catch::Matchers::IsNaN()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784475)

<a id="sym-1784496"></a>

## Catch::Matchers::Detail::finalizeDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.cpp, строка 11 · function

```
std::string Catch::Matchers::Detail::finalizeDescription(const std::string & desc)
```

Границы Ctags · строки 11–17

```
12 Если (desc.empty())
13   Возвращает "matches undescribed predicate"
14 Иначе
15   Возвращает "matches predicate: \"" + desc + '"'
```

<a id="sym-1784497"></a>

## Catch::Matchers::Detail::finalizeDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.hpp, строка 21 · prototype

```
std::string Catch::Matchers::Detail::finalizeDescription(const std::string & desc)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784496)

<a id="sym-1784498"></a>

## Catch::Matchers::PredicateMatcher::PredicateMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.hpp, строка 30 · function

```
Catch::Matchers::PredicateMatcher::PredicateMatcher(Predicate && elem,std::string const & descr)
```

AST · строки 30–33

```
31 Инициализирует — :m_predicate(CATCH_FORWARD(elem)), m_description(Detail::finalizeDescription(descr))
33 Пустое тело функции.
```

<a id="sym-1784499"></a>

## Catch::Matchers::PredicateMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.hpp, строка 35 · function

```
bool Catch::Matchers::PredicateMatcher::match(T const & item) const
```

Возвращает результат m_predicate с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–37

```
36 Возвращает m_predicate(item)
```

<a id="sym-1784500"></a>

## Catch::Matchers::PredicateMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.hpp, строка 39 · function

```
std::string Catch::Matchers::PredicateMatcher::describe() const
```

AST · строки 39–41

```
40 Возвращает m_description
```

<a id="sym-1784501"></a>

## Catch::Matchers::Predicate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_predicate.hpp, строка 50 · function

```
PredicateMatcher<T,Pred> Catch::Matchers::Predicate(Pred && predicate,std::string const & description="")
```

AST · строки 50–54

```
51 Операция — static_assert(is_callable<Pred(T)>::value, "Predicate not callable with argument T");
52 Операция — static_assert(std::is_same<bool, FunctionReturnType<Pred, T>>::value, "Predicate does not return bool");
53 Возвращает PredicateMatcher<T, Pred>(CATCH_FORWARD(predicate), description)
```

<a id="sym-1784502"></a>

## Catch::Matchers::AllTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 12 · function

```
std::string Catch::Matchers::AllTrueMatcher::describe() const
```

AST · строки 12–12

```
12 Возвращает "contains only true"
```

<a id="sym-1784503"></a>

## Catch::Matchers::AllTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 14 · function

```
AllTrueMatcher Catch::Matchers::AllTrue()
```

AST · строки 14–14

```
14 Возвращает AllTrueMatcher{}
```

<a id="sym-1784504"></a>

## Catch::Matchers::NoneTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 16 · function

```
std::string Catch::Matchers::NoneTrueMatcher::describe() const
```

AST · строки 16–16

```
16 Возвращает "contains no true"
```

<a id="sym-1784505"></a>

## Catch::Matchers::NoneTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 18 · function

```
NoneTrueMatcher Catch::Matchers::NoneTrue()
```

AST · строки 18–18

```
18 Возвращает NoneTrueMatcher{}
```

<a id="sym-1784506"></a>

## Catch::Matchers::AnyTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 20 · function

```
std::string Catch::Matchers::AnyTrueMatcher::describe() const
```

AST · строки 20–20

```
20 Возвращает "contains at least one true"
```

<a id="sym-1784507"></a>

## Catch::Matchers::AnyTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.cpp, строка 22 · function

```
AnyTrueMatcher Catch::Matchers::AnyTrue()
```

AST · строки 22–22

```
22 Возвращает AnyTrueMatcher{}
```

<a id="sym-1784508"></a>

## Catch::Matchers::AllMatchMatcher::AllMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 21 · function

```
Catch::Matchers::AllMatchMatcher::AllMatchMatcher(Matcher matcher)
```

AST · строки 21–23

```
21 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
23 Пустое тело функции.
```

<a id="sym-1784509"></a>

## Catch::Matchers::AllMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 25 · function

```
std::string Catch::Matchers::AllMatchMatcher::describe() const
```

AST · строки 25–27

```
26 Возвращает "all match " + m_matcher.describe()
```

<a id="sym-1784510"></a>

## Catch::Matchers::AllMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 30 · function

```
bool Catch::Matchers::AllMatchMatcher::match(RangeLike && rng) const
```

AST · строки 30–37

```
31 Перебор — for (auto&& elem : rng)
32   Если (!m_matcher.match(elem))
33     Возвращает false
36 Возвращает true
```

<a id="sym-1784511"></a>

## Catch::Matchers::NoneMatchMatcher::NoneMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 45 · function

```
Catch::Matchers::NoneMatchMatcher::NoneMatchMatcher(Matcher matcher)
```

AST · строки 45–47

```
45 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
47 Пустое тело функции.
```

<a id="sym-1784512"></a>

## Catch::Matchers::NoneMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 49 · function

```
std::string Catch::Matchers::NoneMatchMatcher::describe() const
```

AST · строки 49–51

```
50 Возвращает "none match " + m_matcher.describe()
```

<a id="sym-1784513"></a>

## Catch::Matchers::NoneMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 54 · function

```
bool Catch::Matchers::NoneMatchMatcher::match(RangeLike && rng) const
```

AST · строки 54–61

```
55 Перебор — for (auto&& elem : rng)
56   Если (m_matcher.match(elem))
57     Возвращает false
60 Возвращает true
```

<a id="sym-1784514"></a>

## Catch::Matchers::AnyMatchMatcher::AnyMatchMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 69 · function

```
Catch::Matchers::AnyMatchMatcher::AnyMatchMatcher(Matcher matcher)
```

AST · строки 69–71

```
69 Инициализирует — : m_matcher(CATCH_MOVE(matcher))
71 Пустое тело функции.
```

<a id="sym-1784515"></a>

## Catch::Matchers::AnyMatchMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 73 · function

```
std::string Catch::Matchers::AnyMatchMatcher::describe() const
```

AST · строки 73–75

```
74 Возвращает "any match " + m_matcher.describe()
```

<a id="sym-1784516"></a>

## Catch::Matchers::AnyMatchMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 78 · function

```
bool Catch::Matchers::AnyMatchMatcher::match(RangeLike && rng) const
```

AST · строки 78–85

```
79 Перебор — for (auto&& elem : rng)
80   Если (m_matcher.match(elem))
81     Возвращает true
84 Возвращает false
```

<a id="sym-1784517"></a>

## Catch::Matchers::AllTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 91 · prototype

```
std::string Catch::Matchers::AllTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784502)

<a id="sym-1784518"></a>

## Catch::Matchers::AllTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 94 · function

```
bool Catch::Matchers::AllTrueMatcher::match(RangeLike && rng) const
```

AST · строки 94–101

```
95 Перебор — for (auto&& elem : rng)
96   Если (!elem)
97     Возвращает false
100 Возвращает true
```

<a id="sym-1784519"></a>

## Catch::Matchers::NoneTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 107 · prototype

```
std::string Catch::Matchers::NoneTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784504)

<a id="sym-1784520"></a>

## Catch::Matchers::NoneTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 110 · function

```
bool Catch::Matchers::NoneTrueMatcher::match(RangeLike && rng) const
```

AST · строки 110–117

```
111 Перебор — for (auto&& elem : rng)
112   Если (elem)
113     Возвращает false
116 Возвращает true
```

<a id="sym-1784521"></a>

## Catch::Matchers::AnyTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 123 · prototype

```
std::string Catch::Matchers::AnyTrueMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784506)

<a id="sym-1784522"></a>

## Catch::Matchers::AnyTrueMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 126 · function

```
bool Catch::Matchers::AnyTrueMatcher::match(RangeLike && rng) const
```

AST · строки 126–133

```
127 Перебор — for (auto&& elem : rng)
128   Если (elem)
129     Возвращает true
132 Возвращает false
```

<a id="sym-1784523"></a>

## Catch::Matchers::AllMatch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 138 · function

```
AllMatchMatcher<Matcher> Catch::Matchers::AllMatch(Matcher && matcher)
```

AST · строки 138–140

```
139 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1784524"></a>

## Catch::Matchers::NoneMatch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 144 · function

```
NoneMatchMatcher<Matcher> Catch::Matchers::NoneMatch(Matcher && matcher)
```

AST · строки 144–146

```
145 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1784525"></a>

## Catch::Matchers::AnyMatch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 150 · function

```
AnyMatchMatcher<Matcher> Catch::Matchers::AnyMatch(Matcher && matcher)
```

AST · строки 150–152

```
151 Возвращает { CATCH_FORWARD(matcher) }
```

<a id="sym-1784526"></a>

## Catch::Matchers::AllTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 155 · prototype

```
AllTrueMatcher Catch::Matchers::AllTrue()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784503)

Комментарий исходника

```
Creates a matcher that checks whether all elements in a range are true
```

<a id="sym-1784527"></a>

## Catch::Matchers::NoneTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 158 · prototype

```
NoneTrueMatcher Catch::Matchers::NoneTrue()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784505)

Комментарий исходника

```
Creates a matcher that checks whether no element in a range is true
```

<a id="sym-1784528"></a>

## Catch::Matchers::AnyTrue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_quantifiers.hpp, строка 161 · prototype

```
AnyTrueMatcher Catch::Matchers::AnyTrue()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784507)

Комментарий исходника

```
Creates a matcher that checks whether any element in a range is true
```

<a id="sym-1784529"></a>

## Catch::Matchers::RangeEqualsMatcher::RangeEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 31 · function

```
Catch::Matchers::RangeEqualsMatcher::RangeEqualsMatcher(TargetRangeLike2 && range,Equality2 && predicate)
```

AST · строки 31–34

```
32 Инициализирует — : m_desired( CATCH_FORWARD( range ) ), m_predicate( CATCH_FORWARD( predicate ) )
34 Пустое тело функции.
```

<a id="sym-1784530"></a>

## Catch::Matchers::RangeEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 38 · function

```
bool Catch::Matchers::RangeEqualsMatcher::match(RangeLike && rng) const
```

AST · строки 38–52

```
39 Объявляет — auto rng_start = begin( rng );
40 Объявляет — const auto rng_end = end( rng );
41 Объявляет — auto target_start = begin( m_desired );
42 Объявляет — const auto target_end = end( m_desired );
44 Цикл с условием — while (rng_start != rng_end && target_start != target_end)
45   Если (!m_predicate(*rng_start, *target_start))
46     Возвращает false
48   Операция — ++rng_start
49   Операция — ++target_start
51 Возвращает rng_start == rng_end && target_start == target_end
```

<a id="sym-1784531"></a>

## Catch::Matchers::RangeEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 54 · function

```
std::string Catch::Matchers::RangeEqualsMatcher::describe() const
```

AST · строки 54–56

```
55 Возвращает "elements are " + Catch::Detail::stringify( m_desired )
```

<a id="sym-1784532"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::UnorderedRangeEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 71 · function

```
Catch::Matchers::UnorderedRangeEqualsMatcher::UnorderedRangeEqualsMatcher(TargetRangeLike2 && range,Equality2 && predicate)
```

AST · строки 71–74

```
72 Инициализирует — : m_desired( CATCH_FORWARD( range ) ), m_predicate( CATCH_FORWARD( predicate ) )
74 Пустое тело функции.
```

<a id="sym-1784533"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 78 · function

```
bool Catch::Matchers::UnorderedRangeEqualsMatcher::match(RangeLike && rng) const
```

AST · строки 78–86

```
79 Объявляет — using std::begin;
80 Объявляет — using std::end;
81 Возвращает Catch::Detail::is_permutation( begin( m_desired ), end( m_desired ), begin( rng ), end( rng ), m_predicate )
```

<a id="sym-1784534"></a>

## Catch::Matchers::UnorderedRangeEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 88 · function

```
std::string Catch::Matchers::UnorderedRangeEqualsMatcher::describe() const
```

AST · строки 88–91

```
89 Возвращает "unordered elements are " + ::Catch::Detail::stringify( m_desired )
```

<a id="sym-1784535"></a>

## Catch::Matchers::RangeEquals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 105 · function

```
RangeEqualsMatcher<RangeLike,Equality> Catch::Matchers::RangeEquals(RangeLike && range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 105–108

```
107 Возвращает { CATCH_FORWARD( range ), CATCH_FORWARD( predicate ) }
```

<a id="sym-1784536"></a>

## Catch::Matchers::RangeEquals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 121 · function

```
RangeEqualsMatcher<std::initializer_list<T>,Equality> Catch::Matchers::RangeEquals(std::initializer_list<T> range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 121–124

```
123 Возвращает { range, CATCH_FORWARD( predicate ) }
```

<a id="sym-1784537"></a>

## Catch::Matchers::UnorderedRangeEquals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 137 · function

```
UnorderedRangeEqualsMatcher<RangeLike,Equality> Catch::Matchers::UnorderedRangeEquals(RangeLike && range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 137–140

```
139 Возвращает { CATCH_FORWARD( range ), CATCH_FORWARD( predicate ) }
```

<a id="sym-1784538"></a>

## Catch::Matchers::UnorderedRangeEquals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_range_equals.hpp, строка 153 · function

```
UnorderedRangeEqualsMatcher<std::initializer_list<T>,Equality> Catch::Matchers::UnorderedRangeEquals(std::initializer_list<T> range,Equality && predicate=std::equal_to<>{} )
```

AST · строки 153–156

```
155 Возвращает { range, CATCH_FORWARD( predicate ) }
```

<a id="sym-1784539"></a>

## Catch::Matchers::CasedString::CasedString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 18 · function

```
Catch::Matchers::CasedString::CasedString(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 18–21

```
19 Инициализирует — : m_caseSensitivity( caseSensitivity ), m_str( adjustString( str ) )
21 Пустое тело функции.
```

<a id="sym-1784540"></a>

## Catch::Matchers::CasedString::adjustString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 22 · function

```
std::string Catch::Matchers::CasedString::adjustString(std::string const & str) const
```

AST · строки 22–26

```
23 Возвращает m_caseSensitivity == CaseSensitive::No ? toLower( str ) : str
```

<a id="sym-1784541"></a>

## Catch::Matchers::CasedString::caseSensitivitySuffix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 27 · function

```
StringRef Catch::Matchers::CasedString::caseSensitivitySuffix() const
```

AST · строки 27–31

```
28 Возвращает m_caseSensitivity == CaseSensitive::Yes ? StringRef() : " (case insensitive)"_sr
```

<a id="sym-1784542"></a>

## Catch::Matchers::StringMatcherBase::StringMatcherBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 34 · function

```
Catch::Matchers::StringMatcherBase::StringMatcherBase(StringRef operation,CasedString const & comparator)
```

AST · строки 34–37

```
35 Инициализирует — : m_comparator( comparator ), m_operation( operation )
36 Пустое тело функции.
```

<a id="sym-1784543"></a>

## Catch::Matchers::StringMatcherBase::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 39 · function

```
std::string Catch::Matchers::StringMatcherBase::describe() const
```

AST · строки 39–49

```
40 Объявляет — std::string description;
41 Вызывает description.reserve(5 + m_operation.size() + m_comparator.m_str.size() + m_comparator.caseSensitivitySuffix().size())
43 Обновляет description операцией += с m_operation
44 Обновляет description операцией += с ": \""
45 Обновляет description операцией += с m_comparator.m_str
46 Обновляет description операцией += с '"'
47 Обновляет description операцией += с m_comparator.caseSensitivitySuffix()
48 Возвращает description
```

<a id="sym-1784544"></a>

## Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 51 · function

```
Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher(CasedString const & comparator)
```

AST · строки 51–51

```
51 Инициализирует — : StringMatcherBase( "equals"_sr, comparator )
51 Пустое тело функции.
```

<a id="sym-1784545"></a>

## Catch::Matchers::StringEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 53 · function

```
bool Catch::Matchers::StringEqualsMatcher::match(std::string const & source) const
```

AST · строки 53–55

```
54 Возвращает m_comparator.adjustString( source ) == m_comparator.m_str
```

<a id="sym-1784546"></a>

## Catch::Matchers::StringContainsMatcher::StringContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 58 · function

```
Catch::Matchers::StringContainsMatcher::StringContainsMatcher(CasedString const & comparator)
```

AST · строки 58–58

```
58 Инициализирует — : StringMatcherBase( "contains"_sr, comparator )
58 Пустое тело функции.
```

<a id="sym-1784547"></a>

## Catch::Matchers::StringContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 60 · function

```
bool Catch::Matchers::StringContainsMatcher::match(std::string const & source) const
```

AST · строки 60–62

```
61 Возвращает contains( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1784548"></a>

## Catch::Matchers::StartsWithMatcher::StartsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 65 · function

```
Catch::Matchers::StartsWithMatcher::StartsWithMatcher(CasedString const & comparator)
```

AST · строки 65–65

```
65 Инициализирует — : StringMatcherBase( "starts with"_sr, comparator )
65 Пустое тело функции.
```

<a id="sym-1784549"></a>

## Catch::Matchers::StartsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 67 · function

```
bool Catch::Matchers::StartsWithMatcher::match(std::string const & source) const
```

AST · строки 67–69

```
68 Возвращает startsWith( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1784550"></a>

## Catch::Matchers::EndsWithMatcher::EndsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 72 · function

```
Catch::Matchers::EndsWithMatcher::EndsWithMatcher(CasedString const & comparator)
```

AST · строки 72–72

```
72 Инициализирует — : StringMatcherBase( "ends with"_sr, comparator )
72 Пустое тело функции.
```

<a id="sym-1784551"></a>

## Catch::Matchers::EndsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 74 · function

```
bool Catch::Matchers::EndsWithMatcher::match(std::string const & source) const
```

AST · строки 74–76

```
75 Возвращает endsWith( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1784552"></a>

## Catch::Matchers::RegexMatcher::RegexMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 80 · function

```
Catch::Matchers::RegexMatcher::RegexMatcher(std::string regex,CaseSensitive caseSensitivity)
```

AST · строки 80–80

```
80 Инициализирует — : m_regex(CATCH_MOVE(regex)), m_caseSensitivity(caseSensitivity)
80 Пустое тело функции.
```

<a id="sym-1784553"></a>

## Catch::Matchers::RegexMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 82 · function

```
bool Catch::Matchers::RegexMatcher::match(std::string const & matchee) const
```

AST · строки 82–89

```
83 Объявляет — auto flags = std::regex::ECMAScript;
84 Если (m_caseSensitivity == CaseSensitive::No)
85   Обновляет flags операцией |= с std::regex::icase
87 Объявляет — auto reg = std::regex(m_regex, flags);
88 Возвращает std::regex_match(matchee, reg)
```

<a id="sym-1784554"></a>

## Catch::Matchers::RegexMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 91 · function

```
std::string Catch::Matchers::RegexMatcher::describe() const
```

AST · строки 91–93

```
92 Возвращает "matches " + ::Catch::Detail::stringify(m_regex) + ((m_caseSensitivity == CaseSensitive::Yes)? " case sensitively" : " case insensitively")
```

<a id="sym-1784555"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 96 · function

```
StringEqualsMatcher Catch::Matchers::Equals(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 96–98

```
97 Возвращает StringEqualsMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1784556"></a>

## Catch::Matchers::ContainsSubstring

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 99 · function

```
StringContainsMatcher Catch::Matchers::ContainsSubstring(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 99–101

```
100 Возвращает StringContainsMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1784557"></a>

## Catch::Matchers::EndsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 102 · function

```
EndsWithMatcher Catch::Matchers::EndsWith(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 102–104

```
103 Возвращает EndsWithMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1784558"></a>

## Catch::Matchers::StartsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 105 · function

```
StartsWithMatcher Catch::Matchers::StartsWith(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 105–107

```
106 Возвращает StartsWithMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1784559"></a>

## Catch::Matchers::Matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.cpp, строка 109 · function

```
RegexMatcher Catch::Matchers::Matches(std::string const & regex,CaseSensitive caseSensitivity)
```

Возвращает результат RegexMatcher с аргументами regex, caseSensitivity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–111

```
110 Возвращает RegexMatcher(regex, caseSensitivity)
```

<a id="sym-1784560"></a>

## Catch::Matchers::CasedString::CasedString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 21 · prototype

```
Catch::Matchers::CasedString::CasedString(std::string const & str,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784539)

<a id="sym-1784561"></a>

## Catch::Matchers::CasedString::adjustString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 22 · prototype

```
std::string Catch::Matchers::CasedString::adjustString(std::string const & str) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784540)

<a id="sym-1784562"></a>

## Catch::Matchers::CasedString::caseSensitivitySuffix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 23 · prototype

```
StringRef Catch::Matchers::CasedString::caseSensitivitySuffix() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784541)

<a id="sym-1784563"></a>

## Catch::Matchers::StringMatcherBase::StringMatcherBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 35 · prototype

```
Catch::Matchers::StringMatcherBase::StringMatcherBase(StringRef operation,CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784542)

<a id="sym-1784564"></a>

## Catch::Matchers::StringMatcherBase::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 37 · prototype

```
std::string Catch::Matchers::StringMatcherBase::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784543)

<a id="sym-1784565"></a>

## Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 42 · prototype

```
Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784544)

<a id="sym-1784566"></a>

## Catch::Matchers::StringEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 43 · prototype

```
bool Catch::Matchers::StringEqualsMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784545)

<a id="sym-1784567"></a>

## Catch::Matchers::StringContainsMatcher::StringContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 47 · prototype

```
Catch::Matchers::StringContainsMatcher::StringContainsMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784546)

<a id="sym-1784568"></a>

## Catch::Matchers::StringContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 48 · prototype

```
bool Catch::Matchers::StringContainsMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784547)

<a id="sym-1784569"></a>

## Catch::Matchers::StartsWithMatcher::StartsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 52 · prototype

```
Catch::Matchers::StartsWithMatcher::StartsWithMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784548)

<a id="sym-1784570"></a>

## Catch::Matchers::StartsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 53 · prototype

```
bool Catch::Matchers::StartsWithMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784549)

<a id="sym-1784571"></a>

## Catch::Matchers::EndsWithMatcher::EndsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 57 · prototype

```
Catch::Matchers::EndsWithMatcher::EndsWithMatcher(CasedString const & comparator)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784550)

<a id="sym-1784572"></a>

## Catch::Matchers::EndsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 58 · prototype

```
bool Catch::Matchers::EndsWithMatcher::match(std::string const & source) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784551)

<a id="sym-1784573"></a>

## Catch::Matchers::RegexMatcher::RegexMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 66 · prototype

```
Catch::Matchers::RegexMatcher::RegexMatcher(std::string regex,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784552)

<a id="sym-1784574"></a>

## Catch::Matchers::RegexMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 67 · prototype

```
bool Catch::Matchers::RegexMatcher::match(std::string const & matchee) const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784553)

<a id="sym-1784575"></a>

## Catch::Matchers::RegexMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 68 · prototype

```
std::string Catch::Matchers::RegexMatcher::describe() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784554)

<a id="sym-1784576"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 72 · prototype

```
StringEqualsMatcher Catch::Matchers::Equals(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784555)

Комментарий исходника

```
! Creates matcher that accepts strings that are exactly equal to `str`
```

<a id="sym-1784577"></a>

## Catch::Matchers::ContainsSubstring

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 74 · prototype

```
StringContainsMatcher Catch::Matchers::ContainsSubstring(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784556)

Комментарий исходника

```
! Creates matcher that accepts strings that contain `str`
```

<a id="sym-1784578"></a>

## Catch::Matchers::EndsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 76 · prototype

```
EndsWithMatcher Catch::Matchers::EndsWith(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784557)

Комментарий исходника

```
! Creates matcher that accepts strings that _end_ with `str`
```

<a id="sym-1784579"></a>

## Catch::Matchers::StartsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 78 · prototype

```
StartsWithMatcher Catch::Matchers::StartsWith(std::string const & str,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784558)

Комментарий исходника

```
! Creates matcher that accepts strings that _start_ with `str`
```

<a id="sym-1784580"></a>

## Catch::Matchers::Matches

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_string.hpp, строка 80 · prototype

```
RegexMatcher Catch::Matchers::Matches(std::string const & regex,CaseSensitive caseSensitivity=CaseSensitive::Yes)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784559)

Комментарий исходника

```
! Creates matcher that accepts strings matching `regex`
```

<a id="sym-1784581"></a>

## Catch::Matchers::MatcherGenericBase::~MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.cpp, строка 12 · prototype

```
Catch::Matchers::MatcherGenericBase::~MatcherGenericBase()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784582"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.cpp, строка 16 · function

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::string const * descriptions_begin,std::string const * descriptions_end)
```

AST · строки 16–37

```
17 Объявляет — std::string description;
18 Объявляет — std::size_t combined_size = 4;
19 Цикл — for ( auto desc = descriptions_begin; desc != descriptions_end; ++desc )
20   Обновляет combined_size операцией += с desc->size()
22 Обновляет combined_size операцией += с static_cast<size_t>(descriptions_end - descriptions_begin - 1) * combine.size()
24 Вызывает description.reserve(combined_size)
26 Обновляет description операцией += с "( "
27 Объявляет — bool first = true;
28 Цикл — for( auto desc = descriptions_begin; desc != descriptions_end; ++desc )
29   Если ( first )
30     Записывает в first значение false
31   Иначе
32     Обновляет description операцией += с combine
33   Обновляет description операцией += с *desc
35 Обновляет description операцией += с " )"
36 Возвращает description
```

<a id="sym-1784583"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 25 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784584"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 28 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase(MatcherGenericBase const &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784585"></a>

## Catch::Matchers::MatcherGenericBase::MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 29 · prototype

```
Catch::Matchers::MatcherGenericBase::MatcherGenericBase(MatcherGenericBase &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784586"></a>

## Catch::Matchers::MatcherGenericBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 31 · prototype

```
MatcherGenericBase & Catch::Matchers::MatcherGenericBase::operator =(MatcherGenericBase const &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784587"></a>

## Catch::Matchers::MatcherGenericBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 32 · prototype

```
MatcherGenericBase & Catch::Matchers::MatcherGenericBase::operator =(MatcherGenericBase &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784588"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 38 · function

```
std::array<void const *,N+M> Catch::Matchers::Detail::array_cat(std::array<void const *,N> && lhs,std::array<void const *,M> && rhs)
```

AST · строки 38–43

```
39 Объявляет — std::array<void const*, N + M> arr{};
40 Вызывает std::copy_n(lhs.begin(), N, arr.begin())
41 Вызывает std::copy_n(rhs.begin(), M, arr.begin() + N)
42 Возвращает arr
```

<a id="sym-1784589"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 46 · function

```
std::array<void const *,N+1> Catch::Matchers::Detail::array_cat(std::array<void const *,N> && lhs,void const * rhs)
```

AST · строки 46–51

```
47 Объявляет — std::array<void const*, N+1> arr{};
48 Вызывает std::copy_n(lhs.begin(), N, arr.begin())
49 Записывает в arr[N] значение rhs
50 Возвращает arr
```

<a id="sym-1784590"></a>

## Catch::Matchers::Detail::array_cat

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 54 · function

```
std::array<void const *,N+1> Catch::Matchers::Detail::array_cat(void const * lhs,std::array<void const *,N> && rhs)
```

AST · строки 54–58

```
55 Объявляет — std::array<void const*, N + 1> arr{ {lhs} };
56 Вызывает std::copy_n(rhs.begin(), N, arr.begin() + 1)
57 Возвращает arr
```

<a id="sym-1784591"></a>

## Catch::Matchers::Detail::match_all_of

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 77 · function

```
bool Catch::Matchers::Detail::match_all_of(Arg &&,std::array<void const *,N> const &,std::index_sequence<>)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–79

```
78 Возвращает true
```

<a id="sym-1784592"></a>

## Catch::Matchers::Detail::match_all_of

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 82 · function

```
bool Catch::Matchers::Detail::match_all_of(Arg && arg,std::array<void const *,N> const & matchers,std::index_sequence<Idx,Indices...>)
```

AST · строки 82–84

```
83 Возвращает static_cast<T const*>(matchers[Idx])->match(arg) && match_all_of<MatcherTs...>(arg, matchers, std::index_sequence<Indices...>{})
```

<a id="sym-1784593"></a>

## Catch::Matchers::Detail::match_any_of

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 88 · function

```
bool Catch::Matchers::Detail::match_any_of(Arg &&,std::array<void const *,N> const &,std::index_sequence<>)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–90

```
89 Возвращает false
```

<a id="sym-1784594"></a>

## Catch::Matchers::Detail::match_any_of

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 93 · function

```
bool Catch::Matchers::Detail::match_any_of(Arg && arg,std::array<void const *,N> const & matchers,std::index_sequence<Idx,Indices...>)
```

AST · строки 93–95

```
94 Возвращает static_cast<T const*>(matchers[Idx])->match(arg) || match_any_of<MatcherTs...>(arg, matchers, std::index_sequence<Indices...>{})
```

<a id="sym-1784595"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 97 · prototype

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::string const * descriptions_begin,std::string const * descriptions_end)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784582)

<a id="sym-1784596"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 100 · function

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::array<void const *,sizeof...(MatcherTs)> const & matchers,std::index_sequence<Idx...>)
```

AST · строки 100–106

```
101 Объявляет — std::array<std::string, sizeof...(MatcherTs)> descriptions {{ static_cast<MatcherTs const*>(matchers[Idx])->toString()... }};
105 Возвращает describe_multi_matcher(combine, descriptions.data(), descriptions.data() + descriptions.size())
```

<a id="sym-1784597"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 112 · prototype

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatchAllOfGeneric const &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784598"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 113 · prototype

```
MatchAllOfGeneric & Catch::Matchers::Detail::MatchAllOfGeneric::operator =(MatchAllOfGeneric const &)
```

Явное объявление · строки 113–113

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784599"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 114 · prototype

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatchAllOfGeneric &&)
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784600"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 115 · prototype

```
MatchAllOfGeneric & Catch::Matchers::Detail::MatchAllOfGeneric::operator =(MatchAllOfGeneric &&)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1784601"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 117 · function

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(MatcherTs const &...matchers)
```

AST · строки 117–117

```
117 Инициализирует — : m_matchers{ {std::addressof(matchers)...} }
117 Пустое тело функции.
```

<a id="sym-1784602"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 118 · function

```
Catch::Matchers::Detail::MatchAllOfGeneric::MatchAllOfGeneric(std::array<void const *,sizeof...(MatcherTs)> matchers)
```

AST · строки 118–118

```
118 Инициализирует — : m_matchers{matchers}
118 Пустое тело функции.
```

<a id="sym-1784603"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 121 · function

```
bool Catch::Matchers::Detail::MatchAllOfGeneric::match(Arg && arg) const
```

AST · строки 121–123

```
122 Возвращает match_all_of<MatcherTs...>(arg, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1784604"></a>

## Catch::Matchers::Detail::MatchAllOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 125 · function

```
std::string Catch::Matchers::Detail::MatchAllOfGeneric::describe() const
```

AST · строки 125–127

```
126 Возвращает describe_multi_matcher<MatcherTs...>(" and "_sr, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1784605"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 138 · function

```
MatchAllOfGeneric<MatcherTs...,MatchersRHS...> Catch::Matchers::Detail::operator &&(MatchAllOfGeneric<MatcherTs...> && lhs,MatchAllOfGeneric<MatchersRHS...> && rhs)
```

AST · строки 138–142

```
141 Возвращает MatchAllOfGeneric<MatcherTs..., MatchersRHS...>{array_cat(CATCH_MOVE(lhs.m_matchers), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1784606"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 147 · function

```
std::enable_if_t<is_matcher_v<MatcherRHS>,MatchAllOfGeneric<MatcherTs...,MatcherRHS>> Catch::Matchers::Detail::operator &&(MatchAllOfGeneric<MatcherTs...> && lhs,MatcherRHS const & rhs)
```

Границы Ctags · строки 147–151

```
150 Возвращает MatchAllOfGeneric<MatcherTs..., MatcherRHS>{array_cat(CATCH_MOVE(lhs.m_matchers), static_cast<void const*>(&rhs))}
```

<a id="sym-1784607"></a>

## Catch::Matchers::Detail::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 156 · function

```
std::enable_if_t<is_matcher_v<MatcherLHS>,MatchAllOfGeneric<MatcherLHS,MatcherTs...>> Catch::Matchers::Detail::operator &&(MatcherLHS const & lhs,MatchAllOfGeneric<MatcherTs...> && rhs)
```

Границы Ctags · строки 156–160

```
159 Возвращает MatchAllOfGeneric<MatcherLHS, MatcherTs...>{array_cat(static_cast<void const*>(std::addressof(lhs)), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1784608"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 167 · prototype

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatchAnyOfGeneric const &)
```

Явное объявление · строки 167–167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784609"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 168 · prototype

```
MatchAnyOfGeneric & Catch::Matchers::Detail::MatchAnyOfGeneric::operator =(MatchAnyOfGeneric const &)
```

Явное объявление · строки 168–168

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784610"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 169 · prototype

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatchAnyOfGeneric &&)
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784611"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 170 · prototype

```
MatchAnyOfGeneric & Catch::Matchers::Detail::MatchAnyOfGeneric::operator =(MatchAnyOfGeneric &&)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1784612"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 172 · function

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(MatcherTs const &...matchers)
```

AST · строки 172–172

```
172 Инициализирует — : m_matchers{ {std::addressof(matchers)...} }
172 Пустое тело функции.
```

<a id="sym-1784613"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 173 · function

```
Catch::Matchers::Detail::MatchAnyOfGeneric::MatchAnyOfGeneric(std::array<void const *,sizeof...(MatcherTs)> matchers)
```

AST · строки 173–173

```
173 Инициализирует — : m_matchers{matchers}
173 Пустое тело функции.
```

<a id="sym-1784614"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 176 · function

```
bool Catch::Matchers::Detail::MatchAnyOfGeneric::match(Arg && arg) const
```

AST · строки 176–178

```
177 Возвращает match_any_of<MatcherTs...>(arg, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1784615"></a>

## Catch::Matchers::Detail::MatchAnyOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 180 · function

```
std::string Catch::Matchers::Detail::MatchAnyOfGeneric::describe() const
```

AST · строки 180–182

```
181 Возвращает describe_multi_matcher<MatcherTs...>(" or "_sr, m_matchers, std::index_sequence_for<MatcherTs...>{})
```

<a id="sym-1784616"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 192 · function

```
MatchAnyOfGeneric<MatcherTs...,MatchersRHS...> Catch::Matchers::Detail::operator ||(MatchAnyOfGeneric<MatcherTs...> && lhs,MatchAnyOfGeneric<MatchersRHS...> && rhs)
```

AST · строки 192–196

```
195 Возвращает MatchAnyOfGeneric<MatcherTs..., MatchersRHS...>{array_cat(CATCH_MOVE(lhs.m_matchers), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1784617"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 201 · function

```
std::enable_if_t<is_matcher_v<MatcherRHS>,MatchAnyOfGeneric<MatcherTs...,MatcherRHS>> Catch::Matchers::Detail::operator ||(MatchAnyOfGeneric<MatcherTs...> && lhs,MatcherRHS const & rhs)
```

Границы Ctags · строки 201–205

```
204 Возвращает MatchAnyOfGeneric<MatcherTs..., MatcherRHS>{array_cat(CATCH_MOVE(lhs.m_matchers), static_cast<void const*>(std::addressof(rhs)))}
```

<a id="sym-1784618"></a>

## Catch::Matchers::Detail::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 210 · function

```
std::enable_if_t<is_matcher_v<MatcherLHS>,MatchAnyOfGeneric<MatcherLHS,MatcherTs...>> Catch::Matchers::Detail::operator ||(MatcherLHS const & lhs,MatchAnyOfGeneric<MatcherTs...> && rhs)
```

Границы Ctags · строки 210–214

```
213 Возвращает MatchAnyOfGeneric<MatcherLHS, MatcherTs...>{array_cat(static_cast<void const*>(std::addressof(lhs)), CATCH_MOVE(rhs.m_matchers))}
```

<a id="sym-1784619"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 223 · prototype

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatchNotOfGeneric const &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784620"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 224 · prototype

```
MatchNotOfGeneric & Catch::Matchers::Detail::MatchNotOfGeneric::operator =(MatchNotOfGeneric const &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784621"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 225 · prototype

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatchNotOfGeneric &&)
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784622"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 226 · prototype

```
MatchNotOfGeneric & Catch::Matchers::Detail::MatchNotOfGeneric::operator =(MatchNotOfGeneric &&)
```

Явное объявление · строки 226–226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1784623"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 228 · function

```
Catch::Matchers::Detail::MatchNotOfGeneric::MatchNotOfGeneric(MatcherT const & matcher)
```

AST · строки 228–228

```
228 Инициализирует — : m_matcher{matcher}
228 Пустое тело функции.
```

<a id="sym-1784624"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 231 · function

```
bool Catch::Matchers::Detail::MatchNotOfGeneric::match(Arg && arg) const
```

AST · строки 231–233

```
232 Возвращает !m_matcher.match(arg)
```

<a id="sym-1784625"></a>

## Catch::Matchers::Detail::MatchNotOfGeneric::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 235 · function

```
std::string Catch::Matchers::Detail::MatchNotOfGeneric::describe() const
```

AST · строки 235–237

```
236 Возвращает "not " + m_matcher.toString()
```

<a id="sym-1784626"></a>

## Catch::Matchers::Detail::operator !

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 240 · function

```
MatcherT const & Catch::Matchers::Detail::operator !(MatchNotOfGeneric<MatcherT> const & matcher)
```

Границы Ctags · строки 240–242

```
241 Возвращает matcher.m_matcher
```

<a id="sym-1784627"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 250 · function

```
std::enable_if_t<Detail::are_generic_matchers_v<MatcherLHS,MatcherRHS>,Detail::MatchAllOfGeneric<MatcherLHS,MatcherRHS>> Catch::Matchers::operator &&(MatcherLHS const & lhs,MatcherRHS const & rhs)
```

AST · строки 250–252

```
251 Возвращает { lhs, rhs }
```

<a id="sym-1784628"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 256 · function

```
std::enable_if_t<Detail::are_generic_matchers_v<MatcherLHS,MatcherRHS>,Detail::MatchAnyOfGeneric<MatcherLHS,MatcherRHS>> Catch::Matchers::operator ||(MatcherLHS const & lhs,MatcherRHS const & rhs)
```

AST · строки 256–258

```
257 Возвращает { lhs, rhs }
```

<a id="sym-1784629"></a>

## Catch::Matchers::operator !

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 263 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherT>,Detail::MatchNotOfGeneric<MatcherT>> Catch::Matchers::operator !(MatcherT const & matcher)
```

AST · строки 263–265

```
264 Возвращает Detail::MatchNotOfGeneric<MatcherT>{matcher}
```

<a id="sym-1784630"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 271 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherLHS>,Detail::MatchAllOfGeneric<MatcherLHS,MatcherBase<ArgRHS>>> Catch::Matchers::operator &&(MatcherLHS const & lhs,MatcherBase<ArgRHS> const & rhs)
```

AST · строки 271–273

```
272 Возвращает { lhs, rhs }
```

<a id="sym-1784631"></a>

## Catch::Matchers::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 277 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherRHS>,Detail::MatchAllOfGeneric<MatcherBase<ArgLHS>,MatcherRHS>> Catch::Matchers::operator &&(MatcherBase<ArgLHS> const & lhs,MatcherRHS const & rhs)
```

AST · строки 277–279

```
278 Возвращает { lhs, rhs }
```

<a id="sym-1784632"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 283 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherLHS>,Detail::MatchAnyOfGeneric<MatcherLHS,MatcherBase<ArgRHS>>> Catch::Matchers::operator ||(MatcherLHS const & lhs,MatcherBase<ArgRHS> const & rhs)
```

AST · строки 283–285

```
284 Возвращает { lhs, rhs }
```

<a id="sym-1784633"></a>

## Catch::Matchers::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_templated.hpp, строка 289 · function

```
std::enable_if_t<Detail::is_generic_matcher_v<MatcherRHS>,Detail::MatchAnyOfGeneric<MatcherBase<ArgLHS>,MatcherRHS>> Catch::Matchers::operator ||(MatcherBase<ArgLHS> const & lhs,MatcherRHS const & rhs)
```

AST · строки 289–291

```
290 Возвращает { lhs, rhs }
```

<a id="sym-1784634"></a>

## Catch::Matchers::VectorContainsElementMatcher::VectorContainsElementMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 24 · function

```
Catch::Matchers::VectorContainsElementMatcher::VectorContainsElementMatcher(T const & comparator)
```

AST · строки 24–26

```
24 Инициализирует — : m_comparator(comparator)
26 Пустое тело функции.
```

<a id="sym-1784635"></a>

## Catch::Matchers::VectorContainsElementMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 28 · function

```
bool Catch::Matchers::VectorContainsElementMatcher::match(std::vector<T,Alloc> const & v) const
```

AST · строки 28–35

```
29 Перебор — for (auto const& el : v)
30   Если (el == m_comparator)
31     Возвращает true
34 Возвращает false
```

<a id="sym-1784636"></a>

## Catch::Matchers::VectorContainsElementMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 37 · function

```
std::string Catch::Matchers::VectorContainsElementMatcher::describe() const
```

AST · строки 37–39

```
38 Возвращает "Contains: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1784637"></a>

## Catch::Matchers::ContainsMatcher::ContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 47 · function

```
Catch::Matchers::ContainsMatcher::ContainsMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 47–49

```
47 Инициализирует — : m_comparator( comparator )
49 Пустое тело функции.
```

<a id="sym-1784638"></a>

## Catch::Matchers::ContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 51 · function

```
bool Catch::Matchers::ContainsMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 51–68

```
53 Если (m_comparator.size() > v.size())
54   Возвращает false
55 Перебор — for (auto const& comparator : m_comparator)
56   Объявляет — auto present = false;
57   Перебор — for (const auto& el : v)
58     Если (el == comparator)
59       Записывает в present значение true
60       Выходит из ближайшего цикла или switch — break;
63   Если (!present)
64     Возвращает false
67 Возвращает true
```

<a id="sym-1784639"></a>

## Catch::Matchers::ContainsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 69 · function

```
std::string Catch::Matchers::ContainsMatcher::describe() const
```

AST · строки 69–71

```
70 Возвращает "Contains: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1784640"></a>

## Catch::Matchers::EqualsMatcher::EqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 79 · function

```
Catch::Matchers::EqualsMatcher::EqualsMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 79–81

```
79 Инициализирует — : m_comparator( comparator )
81 Пустое тело функции.
```

<a id="sym-1784641"></a>

## Catch::Matchers::EqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 83 · function

```
bool Catch::Matchers::EqualsMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 83–93

```
88 Если ( m_comparator.size() != v.size() )
88   Возвращает false
89 Цикл — for ( std::size_t i = 0; i < v.size(); ++i )
90   Если ( !( m_comparator[i] == v[i] ) )
90     Возвращает false
92 Возвращает true
```

<a id="sym-1784642"></a>

## Catch::Matchers::EqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 94 · function

```
std::string Catch::Matchers::EqualsMatcher::describe() const
```

AST · строки 94–96

```
95 Возвращает "Equals: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1784643"></a>

## Catch::Matchers::ApproxMatcher::ApproxMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 105 · function

```
Catch::Matchers::ApproxMatcher::ApproxMatcher(std::vector<T,AllocComp> const & comparator)
```

AST · строки 105–107

```
105 Инициализирует — : m_comparator( comparator )
107 Пустое тело функции.
```

<a id="sym-1784644"></a>

## Catch::Matchers::ApproxMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 109 · function

```
bool Catch::Matchers::ApproxMatcher::match(std::vector<T,AllocMatch> const & v) const
```

AST · строки 109–116

```
110 Если (m_comparator.size() != v.size())
111   Возвращает false
112 Цикл — for (std::size_t i = 0; i < v.size(); ++i)
113   Если (m_comparator[i] != approx(v[i]))
114     Возвращает false
115 Возвращает true
```

<a id="sym-1784645"></a>

## Catch::Matchers::ApproxMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 117 · function

```
std::string Catch::Matchers::ApproxMatcher::describe() const
```

AST · строки 117–119

```
118 Возвращает "is approx: " + ::Catch::Detail::stringify( m_comparator )
```

<a id="sym-1784646"></a>

## Catch::Matchers::ApproxMatcher::epsilon

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 121 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::epsilon(T const & newEpsilon)
```

Границы Ctags · строки 121–124

```
122 Вызывает approx.epsilon(static_cast<double>(newEpsilon))
123 Возвращает *this
```

<a id="sym-1784647"></a>

## Catch::Matchers::ApproxMatcher::margin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 126 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::margin(T const & newMargin)
```

Границы Ctags · строки 126–129

```
127 Вызывает approx.margin(static_cast<double>(newMargin))
128 Возвращает *this
```

<a id="sym-1784648"></a>

## Catch::Matchers::ApproxMatcher::scale

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 131 · function

```
ApproxMatcher & Catch::Matchers::ApproxMatcher::scale(T const & newScale)
```

Границы Ctags · строки 131–134

```
132 Вызывает approx.scale(static_cast<double>(newScale))
133 Возвращает *this
```

<a id="sym-1784649"></a>

## Catch::Matchers::UnorderedEqualsMatcher::UnorderedEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 142 · function

```
Catch::Matchers::UnorderedEqualsMatcher::UnorderedEqualsMatcher(std::vector<T,AllocComp> const & target)
```

AST · строки 142–144

```
142 Инициализирует — : m_target(target)
144 Пустое тело функции.
```

<a id="sym-1784650"></a>

## Catch::Matchers::UnorderedEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 145 · function

```
bool Catch::Matchers::UnorderedEqualsMatcher::match(std::vector<T,AllocMatch> const & vec) const
```

AST · строки 145–150

```
146 Если (m_target.size() != vec.size())
147   Возвращает false
149 Возвращает std::is_permutation(m_target.begin(), m_target.end(), vec.begin())
```

<a id="sym-1784651"></a>

## Catch::Matchers::UnorderedEqualsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 152 · function

```
std::string Catch::Matchers::UnorderedEqualsMatcher::describe() const
```

AST · строки 152–154

```
153 Возвращает "UnorderedEquals: " + ::Catch::Detail::stringify(m_target)
```

<a id="sym-1784652"></a>

## Catch::Matchers::Contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 163 · function

```
ContainsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Contains(std::vector<T,AllocComp> const & comparator)
```

AST · строки 163–165

```
164 Возвращает ContainsMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1784653"></a>

## Catch::Matchers::VectorContains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 169 · function

```
VectorContainsElementMatcher<T,Alloc> Catch::Matchers::VectorContains(T const & comparator)
```

AST · строки 169–171

```
170 Возвращает VectorContainsElementMatcher<T, Alloc>(comparator)
```

<a id="sym-1784654"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 175 · function

```
EqualsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Equals(std::vector<T,AllocComp> const & comparator)
```

AST · строки 175–177

```
176 Возвращает EqualsMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1784655"></a>

## Catch::Matchers::Approx

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 181 · function

```
ApproxMatcher<T,AllocComp,AllocMatch> Catch::Matchers::Approx(std::vector<T,AllocComp> const & comparator)
```

AST · строки 181–183

```
182 Возвращает ApproxMatcher<T, AllocComp, AllocMatch>(comparator)
```

<a id="sym-1784656"></a>

## Catch::Matchers::UnorderedEquals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/catch_matchers_vector.hpp, строка 187 · function

```
UnorderedEqualsMatcher<T,AllocComp,AllocMatch> Catch::Matchers::UnorderedEquals(std::vector<T,AllocComp> const & target)
```

AST · строки 187–189

```
188 Возвращает UnorderedEqualsMatcher<T, AllocComp, AllocMatch>(target)
```

<a id="sym-1784657"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/internal/catch_matchers_impl.cpp, строка 19 · function

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,StringMatcher const & matcher)
```

AST · строки 19–23

```
20 Объявляет — std::string exceptionMessage = Catch::translateActiveException();
21 Объявляет — MatchExpr<std::string, StringMatcher const&> expr( CATCH_MOVE(exceptionMessage), matcher );
22 Вызывает handler.handleExpr( expr )
```

<a id="sym-1784658"></a>

## Catch::MatchExpr::MatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/internal/catch_matchers_impl.hpp, строка 36 · function

```
Catch::MatchExpr::MatchExpr(ArgT && arg,MatcherT const & matcher)
```

AST · строки 36–40

```
37 Инициализирует — : ITransientExpression{ true, matcher.match( arg ) }, // not forwarding arg here on purpose m_arg( CATCH_FORWARD(arg) ), m_matcher( matcher )
40 Пустое тело функции.
```

<a id="sym-1784659"></a>

## Catch::MatchExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/internal/catch_matchers_impl.hpp, строка 42 · function

```
void Catch::MatchExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 42–46

```
43 Операция — os << Catch::Detail::stringify( m_arg ) << ' ' << m_matcher.toString()
```

<a id="sym-1784660"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/internal/catch_matchers_impl.hpp, строка 63 · prototype

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,StringMatcher const & matcher)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784657)

<a id="sym-1784661"></a>

## Catch::makeMatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/matchers/internal/catch_matchers_impl.hpp, строка 67 · function

```
MatchExpr<ArgT,MatcherT> Catch::makeMatchExpr(ArgT && arg,MatcherT const & matcher)
```

AST · строки 67–69

```
68 Возвращает MatchExpr<ArgT, MatcherT>( CATCH_FORWARD(arg), matcher )
```

<a id="sym-1784662"></a>

## Catch::AutomakeReporter::~AutomakeReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.cpp, строка 15 · prototype

```
Catch::AutomakeReporter::~AutomakeReporter()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784663"></a>

## Catch::AutomakeReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.cpp, строка 17 · function

```
void Catch::AutomakeReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

AST · строки 17–31

```
19 Операция — m_stream << ":test-result: "
20 Если ( _testCaseStats.totals.testCases.skipped > 0 )
21   Операция — m_stream << "SKIP"
22 Иначе
22   Если (_testCaseStats.totals.assertions.allPassed())
23     Операция — m_stream << "PASS"
24   Иначе
24     Если (_testCaseStats.totals.assertions.allOk())
25       Операция — m_stream << "XFAIL"
26     Иначе
27       Операция — m_stream << "FAIL"
29 Операция — m_stream << ' ' << _testCaseStats.testInfo->name << '\n'
30 Вызывает StreamingReporterBase::testCaseEnded(_testCaseStats)
```

<a id="sym-1784664"></a>

## Catch::AutomakeReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.cpp, строка 33 · function

```
void Catch::AutomakeReporter::skipTest(TestCaseInfo const & testInfo)
```

AST · строки 33–35

```
34 Операция — m_stream << ":test-result: SKIP " << testInfo.name << '\n'
```

<a id="sym-1784665"></a>

## Catch::AutomakeReporter::AutomakeReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.hpp, строка 22 · function

```
Catch::AutomakeReporter::AutomakeReporter(ReporterConfig && _config)
```

AST · строки 22–25

```
22 Инициализирует — : StreamingReporterBase( CATCH_MOVE( _config ) )
24 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1784666"></a>

## Catch::AutomakeReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.hpp, строка 29 · function

```
std::string Catch::AutomakeReporter::getDescription()
```

AST · строки 29–32

```
30 Объявляет — using namespace std::string_literals;
31 Возвращает "Reports test results in the format of Automake .trs files"s
```

<a id="sym-1784667"></a>

## Catch::AutomakeReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.hpp, строка 34 · prototype

```
void Catch::AutomakeReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784663)

<a id="sym-1784668"></a>

## Catch::AutomakeReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_automake.hpp, строка 35 · prototype

```
void Catch::AutomakeReporter::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784664)

<a id="sym-1784669"></a>

## Catch::ReporterBase::ReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 17 · function

```
Catch::ReporterBase::ReporterBase(ReporterConfig && config)
```

AST · строки 17–23

```
17 Инициализирует — : IEventListener( config.fullConfig() ), m_wrapped_stream( CATCH_MOVE(config).takeStream() ), m_stream( m_wrapped_stream->stream() ), m_colour( makeColourImpl( config.colourMode(), m_wrapped_stream.get() ) ), m_customOptions( config.customOptions() )
23 Пустое тело функции.
```

<a id="sym-1784670"></a>

## Catch::ReporterBase::~ReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 25 · prototype

```
Catch::ReporterBase::~ReporterBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784671"></a>

## Catch::ReporterBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 27 · function

```
void Catch::ReporterBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 27–30

```
29 Вызывает defaultListReporters(m_stream, descriptions, m_config->verbosity())
```

<a id="sym-1784672"></a>

## Catch::ReporterBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 32 · function

```
void Catch::ReporterBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

Передаёт управление defaultListListeners с аргументами  m_stream, descriptions . Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает defaultListListeners( m_stream, descriptions )
```

<a id="sym-1784673"></a>

## Catch::ReporterBase::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 37 · function

```
void Catch::ReporterBase::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 37–43

```
38 Вызывает defaultListTests(m_stream, m_colour.get(), tests, m_config->hasTestFilters(), m_config->verbosity())
```

<a id="sym-1784674"></a>

## Catch::ReporterBase::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.cpp, строка 45 · function

```
void Catch::ReporterBase::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 45–47

```
46 Вызывает defaultListTags( m_stream, tags, m_config->hasTestFilters() )
```

<a id="sym-1784675"></a>

## Catch::ReporterBase::ReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.hpp, строка 42 · prototype

```
Catch::ReporterBase::ReporterBase(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784669)

<a id="sym-1784676"></a>

## Catch::ReporterBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.hpp, строка 51 · prototype

```
void Catch::ReporterBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784671)

Комментарий исходника

```
Provides a simple default listing of reporters.

Should look roughly like the reporter listing in v2 and earlier
versions of Catch2.
```

<a id="sym-1784677"></a>

## Catch::ReporterBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.hpp, строка 59 · prototype

```
void Catch::ReporterBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784672)

Комментарий исходника

```
Provides a simple default listing of listeners

Looks similarly to listing of reporters, but with listener type
instead of reporter name.
```

<a id="sym-1784678"></a>

## Catch::ReporterBase::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.hpp, строка 68 · prototype

```
void Catch::ReporterBase::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784673)

Комментарий исходника

```
Provides a simple default listing of tests.

Should look roughly like the test listing in v2 and earlier versions
of Catch2. Especially supports low-verbosity listing that mimics the
old `--list-test-names-only` output.
```

<a id="sym-1784679"></a>

## Catch::ReporterBase::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_common_base.hpp, строка 75 · prototype

```
void Catch::ReporterBase::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784674)

Комментарий исходника

```
Provides a simple default listing of tags.

Should look roughly like the tag listing in v2 and earlier versions
of Catch2.
```

<a id="sym-1784680"></a>

## Catch::__anon060694e50111::AssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 38 · prototype

```
AssertionPrinter & Catch::__anon060694e50111::AssertionPrinter::operator =(AssertionPrinter const &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784681"></a>

## Catch::__anon060694e50111::AssertionPrinter::AssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 39 · prototype

```
Catch::__anon060694e50111::AssertionPrinter::AssertionPrinter(AssertionPrinter const &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784682"></a>

## Catch::__anon060694e50111::AssertionPrinter::AssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 40 · function

```
Catch::__anon060694e50111::AssertionPrinter::AssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,bool _printInfoMessages,ColourImpl * colourImpl_)
```

AST · строки 40–47

```
41 Инициализирует — : stream(_stream) , result(_stats.assertionResult) , messages(_stats.infoMessages) , itMessage(_stats.infoMessages.begin()) , printInfoMessages(_printInfoMessages) , colourImpl(colourImpl_)
47 Пустое тело функции.
```

<a id="sym-1784683"></a>

## Catch::__anon060694e50111::AssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 49 · function

```
void Catch::__anon060694e50111::AssertionPrinter::print()
```

AST · строки 49–120

```
50 Вызывает printSourceInfo()
52 Записывает в itMessage значение messages.begin()
54 Выбор ветви — switch (result.getResultType())
55   Ветка ResultWas::Ok
56     Вызывает printResultType(Colour::ResultSuccess, compactPassedString)
57     Вызывает printOriginalExpression()
58     Вызывает printReconstructedExpression()
59     Если (!result.hasExpression())
60       Вызывает printRemainingMessages(Colour::None)
61     Иначе
62       Вызывает printRemainingMessages()
63     Выходит из ближайшего цикла или switch — break;
64   Ветка ResultWas::ExpressionFailed
65     Если (result.isOk())
66       Вызывает printResultType(Colour::ResultSuccess, compactFailedString + " - but was ok"_sr)
67     Иначе
68       Вызывает printResultType(Colour::Error, compactFailedString)
69     Вызывает printOriginalExpression()
70     Вызывает printReconstructedExpression()
71     Вызывает printRemainingMessages()
72     Выходит из ближайшего цикла или switch — break;
73   Ветка ResultWas::ThrewException
74     Вызывает printResultType(Colour::Error, compactFailedString)
75     Вызывает printIssue("unexpected exception with message:")
76     Вызывает printMessage()
77     Вызывает printExpressionWas()
78     Вызывает printRemainingMessages()
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ResultWas::FatalErrorCondition
81     Вызывает printResultType(Colour::Error, compactFailedString)
82     Вызывает printIssue("fatal error condition with message:")
83     Вызывает printMessage()
84     Вызывает printExpressionWas()
85     Вызывает printRemainingMessages()
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ResultWas::DidntThrowException
88     Вызывает printResultType(Colour::Error, compactFailedString)
89     Вызывает printIssue("expected exception, got none")
90     Вызывает printExpressionWas()
91     Вызывает printRemainingMessages()
92     Выходит из ближайшего цикла или switch — break;
93   Ветка ResultWas::Info
94     Вызывает printResultType(Colour::None, "info"_sr)
95     Вызывает printMessage()
96     Вызывает printRemainingMessages()
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ResultWas::Warning
99     Вызывает printResultType(Colour::None, "warning"_sr)
100     Вызывает printMessage()
101     Вызывает printRemainingMessages()
102     Выходит из ближайшего цикла или switch — break;
103   Ветка ResultWas::ExplicitFailure
104     Вызывает printResultType(Colour::Error, compactFailedString)
105     Вызывает printIssue("explicitly")
106     Вызывает printRemainingMessages(Colour::None)
107     Выходит из ближайшего цикла или switch — break;
108   Ветка ResultWas::ExplicitSkip
109     Вызывает printResultType(Colour::Skip, "skipped"_sr)
110     Вызывает printMessage()
111     Вызывает printRemainingMessages()
112     Выходит из ближайшего цикла или switch — break;
114   Ветка ResultWas::Unknown
115   Ветка ResultWas::FailureBit
116   Ветка ResultWas::Exception
117     Вызывает printResultType(Colour::Error, "** internal error **")
118     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1784684"></a>

## Catch::__anon060694e50111::AssertionPrinter::printSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 123 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printSourceInfo() const
```

AST · строки 123–126

```
124 Операция — stream << colourImpl->guardColour( Colour::FileName ) << result.getSourceInfo() << ':'
```

<a id="sym-1784685"></a>

## Catch::__anon060694e50111::AssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 128 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printResultType(Colour::Code colour,StringRef passOrFail) const
```

AST · строки 128–133

```
129 Если (!passOrFail.empty())
130   Операция — stream << colourImpl->guardColour(colour) << ' ' << passOrFail
131   Операция — stream << ':'
```

<a id="sym-1784686"></a>

## Catch::__anon060694e50111::AssertionPrinter::printIssue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 135 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printIssue(char const * issue) const
```

AST · строки 135–137

```
136 Операция — stream << ' ' << issue
```

<a id="sym-1784687"></a>

## Catch::__anon060694e50111::AssertionPrinter::printExpressionWas

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 139 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printExpressionWas()
```

AST · строки 139–147

```
140 Если (result.hasExpression())
141   Операция — stream << ';'
143   Операция — stream << colourImpl->guardColour(compactDimColour) << " expression was:"
145   Вызывает printOriginalExpression()
```

<a id="sym-1784688"></a>

## Catch::__anon060694e50111::AssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 149 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printOriginalExpression() const
```

AST · строки 149–153

```
150 Если (result.hasExpression())
151   Операция — stream << ' ' << result.getExpression()
```

<a id="sym-1784689"></a>

## Catch::__anon060694e50111::AssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 155 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printReconstructedExpression() const
```

AST · строки 155–160

```
156 Если (result.hasExpandedExpression())
157   Операция — stream << colourImpl->guardColour(compactDimColour) << " for: "
158   Операция — stream << result.getExpandedExpression()
```

<a id="sym-1784690"></a>

## Catch::__anon060694e50111::AssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 162 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printMessage()
```

AST · строки 162–167

```
163 Если (itMessage != messages.end())
164   Операция — stream << " '" << itMessage->message << '\''
165   Операция — ++itMessage
```

<a id="sym-1784691"></a>

## Catch::__anon060694e50111::AssertionPrinter::printRemainingMessages

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 169 · function

```
void Catch::__anon060694e50111::AssertionPrinter::printRemainingMessages(Colour::Code colour=compactDimColour)
```

AST · строки 169–190

```
170 Если (itMessage == messages.end())
171   Завершает вызов без значения
173 Объявляет — const auto itEnd = messages.cend();
174 Объявляет — const auto N = static_cast<std::size_t>(itEnd - itMessage);
176 Операция — stream << colourImpl->guardColour( colour ) << " with " << pluralise( N, "message"_sr ) << ':'
179 Цикл с условием — while (itMessage != itEnd)
181   Если (printInfoMessages || itMessage->type != ResultWas::Info)
182     Вызывает printMessage()
183     Если (itMessage != itEnd)
184       Операция — stream << colourImpl->guardColour(compactDimColour) << " and"
186     Переходит к следующей итерации — continue;
188   Операция — ++itMessage
```

<a id="sym-1784692"></a>

## Catch::CompactReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 203 · function

```
std::string Catch::CompactReporter::getDescription()
```

AST · строки 203–205

```
204 Возвращает "Reports test results on a single line, suitable for IDEs"
```

<a id="sym-1784693"></a>

## Catch::CompactReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 207 · function

```
void Catch::CompactReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 207–209

```
208 Операция — m_stream << "No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1784694"></a>

## Catch::CompactReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 211 · function

```
void Catch::CompactReporter::testRunStarting(TestRunInfo const &)
```

AST · строки 211–220

```
212 Если ( m_config->testSpec().hasFilters() )
213   Операция — m_stream << m_colour->guardColour( Colour::BrightYellow ) << "Filters: " << m_config->testSpec() << '\n'
218 Операция — m_stream << "RNG seed: " << getSeed() << '\n' << std::flush
```

<a id="sym-1784695"></a>

## Catch::CompactReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 222 · function

```
void Catch::CompactReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 222–238

```
223 Объявляет — AssertionResult const& result = _assertionStats.assertionResult;
225 Объявляет — bool printInfoMessages = true;
228 Если ( !m_config->includeSuccessfulResults() && result.isOk() )
229   Если ( result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip )
230     Завершает вызов без значения
231   Записывает в printInfoMessages значение false
234 Объявляет — AssertionPrinter printer( m_stream, _assertionStats, printInfoMessages, m_colour.get() );
235 Вызывает printer.print()
237 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1784696"></a>

## Catch::CompactReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 240 · function

```
void Catch::CompactReporter::sectionEnded(SectionStats const & _sectionStats)
```

AST · строки 240–245

```
241 Объявляет — double dur = _sectionStats.durationInSeconds;
242 Если ( shouldShowDuration( *m_config, dur ) )
243   Операция — m_stream << getFormattedDuration( dur ) << " s: " << _sectionStats.sectionInfo.name << '\n' << std::flush
```

<a id="sym-1784697"></a>

## Catch::CompactReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 247 · function

```
void Catch::CompactReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 247–251

```
248 Вызывает printTestRunTotals( m_stream, *m_colour, _testRunStats.totals )
249 Операция — m_stream << "\n\n" << std::flush
250 Вызывает StreamingReporterBase::testRunEnded( _testRunStats )
```

<a id="sym-1784698"></a>

## Catch::CompactReporter::~CompactReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.cpp, строка 253 · prototype

```
Catch::CompactReporter::~CompactReporter()
```

Явное объявление · строки 253–253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784699"></a>

## Catch::CompactReporter::CompactReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 19 · function

```
Catch::CompactReporter::CompactReporter(ReporterConfig && _config)
```

AST · строки 19–22

```
19 Инициализирует — : StreamingReporterBase( CATCH_MOVE( _config ) )
21 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1784700"></a>

## Catch::CompactReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 26 · prototype

```
std::string Catch::CompactReporter::getDescription()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784692)

<a id="sym-1784701"></a>

## Catch::CompactReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 28 · prototype

```
void Catch::CompactReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784693)

<a id="sym-1784702"></a>

## Catch::CompactReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 30 · prototype

```
void Catch::CompactReporter::testRunStarting(TestRunInfo const & _testInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784694)

<a id="sym-1784703"></a>

## Catch::CompactReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 32 · prototype

```
void Catch::CompactReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784695)

<a id="sym-1784704"></a>

## Catch::CompactReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 34 · prototype

```
void Catch::CompactReporter::sectionEnded(SectionStats const & _sectionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784696)

<a id="sym-1784705"></a>

## Catch::CompactReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_compact.hpp, строка 36 · prototype

```
void Catch::CompactReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784697)

<a id="sym-1784706"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 47 · prototype

```
ConsoleAssertionPrinter & Catch::__anon88e6d5310111::ConsoleAssertionPrinter::operator =(ConsoleAssertionPrinter const &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784707"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::ConsoleAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 48 · prototype

```
Catch::__anon88e6d5310111::ConsoleAssertionPrinter::ConsoleAssertionPrinter(ConsoleAssertionPrinter const &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1784708"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::ConsoleAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 49 · function

```
Catch::__anon88e6d5310111::ConsoleAssertionPrinter::ConsoleAssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,ColourImpl * colourImpl_,bool _printInfoMessages)
```

AST · строки 49–135

```
50 Инициализирует — : stream(_stream), stats(_stats), result(_stats.assertionResult), colour(Colour::None), messages(_stats.infoMessages), colourImpl(colourImpl_), printInfoMessages(_printInfoMessages)
57 Выбор ветви — switch (result.getResultType())
58   Ветка ResultWas::Ok
59     Записывает в colour значение Colour::Success
60     Записывает в passOrFail значение "PASSED"_sr
62     Если (messages.size() == 1)
63       Записывает в messageLabel значение "with message"_sr
64     Если (messages.size() > 1)
65       Записывает в messageLabel значение "with messages"_sr
66     Выходит из ближайшего цикла или switch — break;
67   Ветка ResultWas::ExpressionFailed
68     Если (result.isOk())
69       Записывает в colour значение Colour::Success
70       Записывает в passOrFail значение "FAILED - but was ok"_sr
71     Иначе
72       Записывает в colour значение Colour::Error
73       Записывает в passOrFail значение "FAILED"_sr
75     Если (messages.size() == 1)
76       Записывает в messageLabel значение "with message"_sr
77     Если (messages.size() > 1)
78       Записывает в messageLabel значение "with messages"_sr
79     Выходит из ближайшего цикла или switch — break;
80   Ветка ResultWas::ThrewException
81     Записывает в colour значение Colour::Error
82     Записывает в passOrFail значение "FAILED"_sr
84     Выбор ветви — switch (messages.size())
84       Ветка 0
85         Записывает в messageLabel значение "due to unexpected exception with "_sr
86         Выходит из ближайшего цикла или switch — break;
87       Ветка 1
88         Записывает в messageLabel значение "due to unexpected exception with message"_sr
89         Выходит из ближайшего цикла или switch — break;
90       Ветка default
91         Записывает в messageLabel значение "due to unexpected exception with messages"_sr
92         Выходит из ближайшего цикла или switch — break;
94     Выходит из ближайшего цикла или switch — break;
95   Ветка ResultWas::FatalErrorCondition
96     Записывает в colour значение Colour::Error
97     Записывает в passOrFail значение "FAILED"_sr
98     Записывает в messageLabel значение "due to a fatal error condition"_sr
99     Выходит из ближайшего цикла или switch — break;
100   Ветка ResultWas::DidntThrowException
101     Записывает в colour значение Colour::Error
102     Записывает в passOrFail значение "FAILED"_sr
103     Записывает в messageLabel значение "because no exception was thrown where one was expected"_sr
104     Выходит из ближайшего цикла или switch — break;
105   Ветка ResultWas::Info
106     Записывает в messageLabel значение "info"_sr
107     Выходит из ближайшего цикла или switch — break;
108   Ветка ResultWas::Warning
109     Записывает в messageLabel значение "warning"_sr
110     Выходит из ближайшего цикла или switch — break;
111   Ветка ResultWas::ExplicitFailure
112     Записывает в passOrFail значение "FAILED"_sr
113     Записывает в colour значение Colour::Error
114     Если (messages.size() == 1)
115       Записывает в messageLabel значение "explicitly with message"_sr
116     Если (messages.size() > 1)
117       Записывает в messageLabel значение "explicitly with messages"_sr
118     Выходит из ближайшего цикла или switch — break;
119   Ветка ResultWas::ExplicitSkip
120     Записывает в colour значение Colour::Skip
121     Записывает в passOrFail значение "SKIPPED"_sr
122     Если (messages.size() == 1)
123       Записывает в messageLabel значение "explicitly with message"_sr
124     Если (messages.size() > 1)
125       Записывает в messageLabel значение "explicitly with messages"_sr
126     Выходит из ближайшего цикла или switch — break;
128   Ветка ResultWas::Unknown
129   Ветка ResultWas::FailureBit
130   Ветка ResultWas::Exception
131     Записывает в passOrFail значение "** internal error **"_sr
132     Записывает в colour значение Colour::Error
133     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1784709"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 137 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::print() const
```

AST · строки 137–147

```
138 Вызывает printSourceInfo()
139 Если (stats.totals.assertions.total() > 0)
140   Вызывает printResultType()
141   Вызывает printOriginalExpression()
142   Вызывает printReconstructedExpression()
143 Иначе
144   Операция — stream << '\n'
146 Вызывает printMessage()
```

<a id="sym-1784710"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 150 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printResultType() const
```

AST · строки 150–154

```
151 Если (!passOrFail.empty())
152   Операция — stream << colourImpl->guardColour(colour) << passOrFail << ":\n"
```

<a id="sym-1784711"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 155 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printOriginalExpression() const
```

AST · строки 155–160

```
156 Если (result.hasExpression())
157   Операция — stream << colourImpl->guardColour( Colour::OriginalExpression ) << "  " << result.getExpressionInMacro() << '\n'
```

<a id="sym-1784712"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 161 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printReconstructedExpression() const
```

AST · строки 161–169

```
162 Если (result.hasExpandedExpression())
163   Операция — stream << "with expansion:\n"
164   Операция — stream << colourImpl->guardColour( Colour::ReconstructedExpression ) << TextFlow::Column( result.getExpandedExpression() ) .indent( 2 ) << '\n'
```

<a id="sym-1784713"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 170 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printMessage() const
```

AST · строки 170–178

```
171 Если (!messageLabel.empty())
172   Операция — stream << messageLabel << ':' << '\n'
173 Перебор — for (auto const& msg : messages)
175   Если (printInfoMessages || msg.type != ResultWas::Info)
176     Операция — stream << TextFlow::Column(msg.message).indent(2) << '\n'
```

<a id="sym-1784714"></a>

## Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 179 · function

```
void Catch::__anon88e6d5310111::ConsoleAssertionPrinter::printSourceInfo() const
```

AST · строки 179–182

```
180 Операция — stream << colourImpl->guardColour( Colour::FileName ) << result.getSourceInfo() << ": "
```

<a id="sym-1784715"></a>

## Catch::__anon88e6d5310111::makeRatio

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 195 · function

```
std::size_t Catch::__anon88e6d5310111::makeRatio(std::uint64_t number,std::uint64_t total)
```

AST · строки 195–198

```
196 Объявляет — const auto ratio = total > 0 ? CATCH_CONFIG_CONSOLE_WIDTH * number / total : 0;
197 Возвращает (ratio == 0 && number > 0) ? 1 : static_cast<std::size_t>(ratio)
```

<a id="sym-1784716"></a>

## Catch::__anon88e6d5310111::findMax

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 201 · function

```
std::size_t & Catch::__anon88e6d5310111::findMax(std::size_t & i,std::size_t & j,std::size_t & k,std::size_t & l)
```

AST · строки 201–210

```
202 Если (i > j && i > k && i > l)
203   Возвращает i
204 Иначе
204   Если (j > k && j > l)
205     Возвращает j
206   Иначе
206     Если (k > l)
207       Возвращает k
208     Иначе
209       Возвращает l
```

<a id="sym-1784717"></a>

## Catch::__anon88e6d5310111::Duration::Duration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 234 · function

```
Catch::__anon88e6d5310111::Duration::Duration(double inNanoseconds,Unit units=Unit::Auto)
```

AST · строки 234–250

```
235 Инициализирует — : m_inNanoseconds(inNanoseconds), m_units(units)
237 Если (m_units == Unit::Auto)
238   Если (m_inNanoseconds < s_nanosecondsInAMicrosecond)
239     Записывает в m_units значение Unit::Nanoseconds
240   Иначе
240     Если (m_inNanoseconds < s_nanosecondsInAMillisecond)
241       Записывает в m_units значение Unit::Microseconds
242     Иначе
242       Если (m_inNanoseconds < s_nanosecondsInASecond)
243         Записывает в m_units значение Unit::Milliseconds
244       Иначе
244         Если (m_inNanoseconds < s_nanosecondsInAMinute)
245           Записывает в m_units значение Unit::Seconds
246         Иначе
247           Записывает в m_units значение Unit::Minutes
```

<a id="sym-1784718"></a>

## Catch::__anon88e6d5310111::Duration::value

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 252 · function

```
double Catch::__anon88e6d5310111::Duration::value() const
```

AST · строки 252–265

```
253 Выбор ветви — switch (m_units)
254   Ветка Unit::Microseconds
255     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMicrosecond)
256   Ветка Unit::Milliseconds
257     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMillisecond)
258   Ветка Unit::Seconds
259     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInASecond)
260   Ветка Unit::Minutes
261     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMinute)
262   Ветка default
263     Возвращает m_inNanoseconds
```

<a id="sym-1784719"></a>

## Catch::__anon88e6d5310111::Duration::unitsAsString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 266 · function

```
StringRef Catch::__anon88e6d5310111::Duration::unitsAsString() const
```

AST · строки 266–282

```
267 Выбор ветви — switch (m_units)
268   Ветка Unit::Nanoseconds
269     Возвращает "ns"_sr
270   Ветка Unit::Microseconds
271     Возвращает "us"_sr
272   Ветка Unit::Milliseconds
273     Возвращает "ms"_sr
274   Ветка Unit::Seconds
275     Возвращает "s"_sr
276   Ветка Unit::Minutes
277     Возвращает "m"_sr
278   Ветка default
279     Возвращает "** internal error **"_sr
```

<a id="sym-1784720"></a>

## Catch::__anon88e6d5310111::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 283 · function

```
std::ostream & Catch::__anon88e6d5310111::operator <<(std::ostream & os,Duration const & duration)
```

AST · строки 283–285

```
284 Возвращает os << duration.value() << ' ' << duration.unitsAsString()
```

<a id="sym-1784721"></a>

## Catch::TablePrinter::TablePrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 308 · function

```
Catch::TablePrinter::TablePrinter(std::ostream & os,std::vector<ColumnInfo> columnInfos)
```

AST · строки 308–310

```
309 Инициализирует — : m_os( os ), m_columnInfos( CATCH_MOVE( columnInfos ) )
310 Пустое тело функции.
```

<a id="sym-1784722"></a>

## Catch::TablePrinter::columnInfos

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 312 · function

```
std::vector<ColumnInfo> const & Catch::TablePrinter::columnInfos() const
```

AST · строки 312–314

```
313 Возвращает m_columnInfos
```

<a id="sym-1784723"></a>

## Catch::TablePrinter::open

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 316 · function

```
void Catch::TablePrinter::open()
```

AST · строки 316–331

```
317 Если (!m_isOpen)
318   Записывает в m_isOpen значение true
319   Операция — *this << RowBreak()
321   Объявляет — TextFlow::Columns headerCols;
322   Перебор — for (auto const& info : m_columnInfos)
323     Вызывает assert(info.width > 2)
324     Обновляет headerCols операцией += с TextFlow::Column(info.name).width(info.width - 2)
325     Обновляет headerCols операцией += с TextFlow::Spacer( 2 )
327   Операция — m_os << headerCols << '\n'
329   Операция — m_os << lineOfChars('-') << '\n'
```

<a id="sym-1784724"></a>

## Catch::TablePrinter::close

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 332 · function

```
void Catch::TablePrinter::close()
```

AST · строки 332–338

```
333 Если (m_isOpen)
334   Операция — *this << RowBreak()
335   Операция — m_os << '\n' << std::flush
336   Записывает в m_isOpen значение false
```

<a id="sym-1784725"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 341 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,T const & value)
```

Границы Ctags · строки 341–344

```
342 Операция — tp.m_oss << value
343 Возвращает tp
```

<a id="sym-1784726"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 346 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,ColumnBreak)
```

Границы Ctags · строки 346–366

```
347 Объявляет — auto colStr = tp.m_oss.str();
348 Объявляет — const auto strSize = colStr.size();
349 Вызывает tp.m_oss.str("")
350 Вызывает tp.open()
351 Если (tp.m_currentColumn == static_cast<int>(tp.m_columnInfos.size() - 1))
352   Записывает в tp.m_currentColumn значение -1
353   Операция — tp.m_os << '\n'
355 Операция — tp.m_currentColumn++
357 Объявляет — auto colInfo = tp.m_columnInfos[tp.m_currentColumn];
358 Объявляет — auto padding = (strSize + 1 < colInfo.width) ? std::string(colInfo.width - (strSize + 1), ' ') : std::string();
361 Если (colInfo.justification == Justification::Left)
362   Операция — tp.m_os << colStr << padding << ' '
363 Иначе
364   Операция — tp.m_os << padding << colStr << ' '
365 Возвращает tp
```

<a id="sym-1784727"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 368 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,RowBreak)
```

Границы Ctags · строки 368–374

```
369 Если (tp.m_currentColumn > 0)
370   Операция — tp.m_os << '\n'
371   Записывает в tp.m_currentColumn значение -1
373 Возвращает tp
```

<a id="sym-1784728"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 376 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,OutputFlush)
```

Границы Ctags · строки 376–379

```
377 Операция — tp.m_os << std::flush
378 Возвращает tp
```

<a id="sym-1784729"></a>

## Catch::__anon88e6d5310202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 385 · function

```
std::vector<ColumnInfo> Catch::__anon88e6d5310202()
```

Лямбда AST · строки 385–404

```
385 Захват лямбды — [&config]
386 Если (config.fullConfig()->benchmarkNoAnalysis())
388   Возвращает { { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "     samples", 14, Justification::Right }, { "  iterations", 14, Justification::Right }, { "        mean", 14, Justification::Right } }
395 Иначе
397   Возвращает { { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "samples      mean       std dev", 14, Justification::Right }, { "iterations   low mean   low std dev", 14, Justification::Right }, { "est run time high mean  high std dev", 14, Justification::Right } }
```

<a id="sym-1784730"></a>

## Catch::ConsoleReporter::ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 382 · function

```
Catch::ConsoleReporter::ConsoleReporter(ReporterConfig && config)
```

AST · строки 382–406

```
382 Инициализирует — : StreamingReporterBase( CATCH_MOVE( config ) ), m_tablePrinter(Detail::make_unique<TablePrinter>(m_stream, [&config]() -> std::vector<ColumnInfo> { if (config.fullConfig()->benchmarkNoAnalysis()) { return{ { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "     samples", 14, Justification::Right }, { "  iterations", 14, Justification::Right }, { "        mean", 14, Justification::Right } }; } else { return{ { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "samples      mean       std dev", 14, Justification::Right }, { "iterations   low mean   low std dev", 14, Justification::Right }, { "est run time high mean  high std dev", 14, Justification::Right } }; } }()))
405 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1784731"></a>

## Catch::ConsoleReporter::~ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 408 · prototype

```
Catch::ConsoleReporter::~ConsoleReporter()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784732"></a>

## Catch::ConsoleReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 410 · function

```
std::string Catch::ConsoleReporter::getDescription()
```

AST · строки 410–412

```
411 Возвращает "Reports test results as plain lines of text"
```

<a id="sym-1784733"></a>

## Catch::ConsoleReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 414 · function

```
void Catch::ConsoleReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 414–416

```
415 Операция — m_stream << "No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1784734"></a>

## Catch::ConsoleReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 418 · function

```
void Catch::ConsoleReporter::reportInvalidTestSpec(StringRef arg)
```

AST · строки 418–420

```
419 Операция — m_stream << "Invalid Filter: " << arg << '\n'
```

<a id="sym-1784735"></a>

## Catch::ConsoleReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 422 · function

```
void Catch::ConsoleReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 422–437

```
423 Объявляет — AssertionResult const& result = _assertionStats.assertionResult;
425 Объявляет — bool includeResults = m_config->includeSuccessfulResults() || !result.isOk();
429 Если (!includeResults && result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip)
430   Завершает вызов без значения
432 Вызывает lazyPrint()
434 Объявляет — ConsoleAssertionPrinter printer(m_stream, _assertionStats, m_colour.get(), includeResults);
435 Вызывает printer.print()
436 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1784736"></a>

## Catch::ConsoleReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 439 · function

```
void Catch::ConsoleReporter::sectionStarting(SectionInfo const & _sectionInfo)
```

AST · строки 439–443

```
440 Вызывает m_tablePrinter->close()
441 Записывает в m_headerPrinted значение false
442 Вызывает StreamingReporterBase::sectionStarting(_sectionInfo)
```

<a id="sym-1784737"></a>

## Catch::ConsoleReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 444 · function

```
void Catch::ConsoleReporter::sectionEnded(SectionStats const & _sectionStats)
```

AST · строки 444–464

```
445 Вызывает m_tablePrinter->close()
446 Если (_sectionStats.missingAssertions)
447   Вызывает lazyPrint()
448   Объявляет — auto guard = m_colour->guardColour( Colour::ResultError ).engage( m_stream );
450   Если (m_sectionStack.size() > 1)
451     Операция — m_stream << "\nNo assertions in section"
452   Иначе
453     Операция — m_stream << "\nNo assertions in test case"
454   Операция — m_stream << " '" << _sectionStats.sectionInfo.name << "'\n\n" << std::flush
456 Объявляет — double dur = _sectionStats.durationInSeconds;
457 Если (shouldShowDuration(*m_config, dur))
458   Операция — m_stream << getFormattedDuration(dur) << " s: " << _sectionStats.sectionInfo.name << '\n' << std::flush
460 Если (m_headerPrinted)
461   Записывает в m_headerPrinted значение false
463 Вызывает StreamingReporterBase::sectionEnded(_sectionStats)
```

<a id="sym-1784738"></a>

## Catch::ConsoleReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 466 · function

```
void Catch::ConsoleReporter::benchmarkPreparing(StringRef name)
```

AST · строки 466–481

```
467 Вызывает lazyPrintWithoutClosingBenchmarkTable()
469 Объявляет — auto nameCol = TextFlow::Column( static_cast<std::string>( name ) ) .width( m_tablePrinter->columnInfos()[0].width - 2 );
472 Объявляет — bool firstLine = true;
473 Перебор — for (auto line : nameCol)
474   Если (!firstLine)
475     Операция — (*m_tablePrinter) << ColumnBreak() << ColumnBreak() << ColumnBreak()
476   Иначе
477     Записывает в firstLine значение false
479   Операция — (*m_tablePrinter) << line << ColumnBreak()
```

<a id="sym-1784739"></a>

## Catch::ConsoleReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 483 · function

```
void Catch::ConsoleReporter::benchmarkStarting(BenchmarkInfo const & info)
```

AST · строки 483–491

```
484 Операция — (*m_tablePrinter) << info.samples << ColumnBreak() << info.iterations << ColumnBreak()
486 Если ( !m_config->benchmarkNoAnalysis() )
487   Операция — ( *m_tablePrinter ) << Duration( info.estimatedDuration ) << ColumnBreak()
490 Операция — ( *m_tablePrinter ) << OutputFlush{}
```

<a id="sym-1784740"></a>

## Catch::ConsoleReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 492 · function

```
void Catch::ConsoleReporter::benchmarkEnded(BenchmarkStats<> const & stats)
```

AST · строки 492–507

```
493 Если (m_config->benchmarkNoAnalysis())
495   Операция — (*m_tablePrinter) << Duration(stats.mean.point.count()) << ColumnBreak()
497 Иначе
499   Операция — (*m_tablePrinter) << ColumnBreak() << Duration(stats.mean.point.count()) << ColumnBreak() << Duration(stats.mean.lower_bound.count()) << ColumnBreak() << Duration(stats.mean.upper_bound.count()) << ColumnBreak() << ColumnBreak() << Duration(stats.standardDeviation.point.count()) << ColumnBreak() << Duration(stats.standardDeviation.lower_bound.count()) << ColumnBreak() << Duration(stats.standardDeviation.upper_bound.count()) << ColumnBreak() << ColumnBreak() << ColumnBreak() << ColumnBreak() << ColumnBreak()
```

<a id="sym-1784741"></a>

## Catch::ConsoleReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 509 · function

```
void Catch::ConsoleReporter::benchmarkFailed(StringRef error)
```

AST · строки 509–514

```
510 Объявляет — auto guard = m_colour->guardColour( Colour::Red ).engage( m_stream );
511 Операция — (*m_tablePrinter) << "Benchmark failed (" << error << ')' << ColumnBreak() << RowBreak()
```

<a id="sym-1784742"></a>

## Catch::ConsoleReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 516 · function

```
void Catch::ConsoleReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

AST · строки 516–520

```
517 Вызывает m_tablePrinter->close()
518 Вызывает StreamingReporterBase::testCaseEnded(_testCaseStats)
519 Записывает в m_headerPrinted значение false
```

<a id="sym-1784743"></a>

## Catch::ConsoleReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 521 · function

```
void Catch::ConsoleReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 521–526

```
522 Вызывает printTotalsDivider(_testRunStats.totals)
523 Вызывает printTestRunTotals( m_stream, *m_colour, _testRunStats.totals )
524 Операция — m_stream << '\n' << std::flush
525 Вызывает StreamingReporterBase::testRunEnded(_testRunStats)
```

<a id="sym-1784744"></a>

## Catch::ConsoleReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 527 · function

```
void Catch::ConsoleReporter::testRunStarting(TestRunInfo const & _testRunInfo)
```

AST · строки 527–535

```
528 Вызывает StreamingReporterBase::testRunStarting(_testRunInfo)
529 Если ( m_config->testSpec().hasFilters() )
530   Операция — m_stream << m_colour->guardColour( Colour::BrightYellow ) << "Filters: " << m_config->testSpec() << '\n'
533 Операция — m_stream << "Randomness seeded to: " << getSeed() << '\n' << std::flush
```

<a id="sym-1784745"></a>

## Catch::ConsoleReporter::lazyPrint

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 537 · function

```
void Catch::ConsoleReporter::lazyPrint()
```

AST · строки 537–541

```
539 Вызывает m_tablePrinter->close()
540 Вызывает lazyPrintWithoutClosingBenchmarkTable()
```

<a id="sym-1784746"></a>

## Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 543 · function

```
void Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable()
```

AST · строки 543–552

```
545 Если ( !m_testRunInfoPrinted )
546   Вызывает lazyPrintRunInfo()
548 Если (!m_headerPrinted)
549   Вызывает printTestCaseAndSectionHeader()
550   Записывает в m_headerPrinted значение true
```

<a id="sym-1784747"></a>

## Catch::ConsoleReporter::lazyPrintRunInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 553 · function

```
void Catch::ConsoleReporter::lazyPrintRunInfo()
```

AST · строки 553–562

```
554 Операция — m_stream << '\n' << lineOfChars( '~' ) << '\n' << m_colour->guardColour( Colour::SecondaryText ) << currentTestRunInfo.name << " is a Catch2 v" << libraryVersion() << " host application.\n" << "Run with -? for options\n\n"
561 Записывает в m_testRunInfoPrinted значение true
```

<a id="sym-1784748"></a>

## Catch::ConsoleReporter::printTestCaseAndSectionHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 563 · function

```
void Catch::ConsoleReporter::printTestCaseAndSectionHeader()
```

AST · строки 563–584

```
564 Вызывает assert(!m_sectionStack.empty())
565 Вызывает printOpenHeader(currentTestCaseInfo->name)
567 Если (m_sectionStack.size() > 1)
568   Объявляет — auto guard = m_colour->guardColour( Colour::Headers ).engage( m_stream );
570   Объявляет — auto it = m_sectionStack.begin() + 1, // Skip first section (test case) itEnd = m_sectionStack.end();
573   Цикл — for (; it != itEnd; ++it)
574     Вызывает printHeaderString(it->name, 2)
577 Объявляет — SourceLineInfo lineInfo = m_sectionStack.back().lineInfo;
580 Операция — m_stream << lineOfChars( '-' ) << '\n' << m_colour->guardColour( Colour::FileName ) << lineInfo << '\n' << lineOfChars( '.' ) << "\n\n" << std::flush
```

<a id="sym-1784749"></a>

## Catch::ConsoleReporter::printClosedHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 586 · function

```
void Catch::ConsoleReporter::printClosedHeader(std::string const & _name)
```

AST · строки 586–589

```
587 Вызывает printOpenHeader(_name)
588 Операция — m_stream << lineOfChars('.') << '\n'
```

<a id="sym-1784750"></a>

## Catch::ConsoleReporter::printOpenHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 590 · function

```
void Catch::ConsoleReporter::printOpenHeader(std::string const & _name)
```

AST · строки 590–596

```
591 Операция — m_stream << lineOfChars('-') << '\n'
593 Объявляет — auto guard = m_colour->guardColour( Colour::Headers ).engage( m_stream );
594 Вызывает printHeaderString(_name)
```

<a id="sym-1784751"></a>

## Catch::ConsoleReporter::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 598 · function

```
void Catch::ConsoleReporter::printHeaderString(std::string const & _string,std::size_t indent)
```

AST · строки 598–629

```
619 Объявляет — std::size_t idx = _string.find( ": " );
620 Если ( idx != std::string::npos && idx < CATCH_CONFIG_CONSOLE_WIDTH / 4 )
621   Обновляет idx операцией += с 2
622 Иначе
623   Записывает в idx значение 0
625 Операция — m_stream << TextFlow::Column( _string ) .indent( indent + idx ) .initialIndent( indent ) << '\n'
```

<a id="sym-1784752"></a>

## Catch::ConsoleReporter::printTotalsDivider

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.cpp, строка 631 · function

```
void Catch::ConsoleReporter::printTotalsDivider(Totals const & totals)
```

AST · строки 631–660

```
632 Если (totals.testCases.total() > 0)
633   Объявляет — std::size_t failedRatio = makeRatio(totals.testCases.failed, totals.testCases.total());
634   Объявляет — std::size_t failedButOkRatio = makeRatio(totals.testCases.failedButOk, totals.testCases.total());
635   Объявляет — std::size_t passedRatio = makeRatio(totals.testCases.passed, totals.testCases.total());
636   Объявляет — std::size_t skippedRatio = makeRatio(totals.testCases.skipped, totals.testCases.total());
637   Цикл с условием — while (failedRatio + failedButOkRatio + passedRatio + skippedRatio < CATCH_CONFIG_CONSOLE_WIDTH - 1)
638     Операция — findMax(failedRatio, failedButOkRatio, passedRatio, skippedRatio)++
639   Цикл с условием — while (failedRatio + failedButOkRatio + passedRatio > CATCH_CONFIG_CONSOLE_WIDTH - 1)
640     Операция — findMax(failedRatio, failedButOkRatio, passedRatio, skippedRatio)--
642   Операция — m_stream << m_colour->guardColour( Colour::Error ) << std::string( failedRatio, '=' ) << m_colour->guardColour( Colour::ResultExpectedFailure ) << std::string( failedButOkRatio, '=' )
646   Если ( totals.testCases.allPassed() )
647     Операция — m_stream << m_colour->guardColour( Colour::ResultSuccess ) << std::string( passedRatio, '=' )
649   Иначе
650     Операция — m_stream << m_colour->guardColour( Colour::Success ) << std::string( passedRatio, '=' )
653   Операция — m_stream << m_colour->guardColour( Colour::Skip ) << std::string( skippedRatio, '=' )
655 Иначе
656   Операция — m_stream << m_colour->guardColour( Colour::Warning ) << std::string( CATCH_CONFIG_CONSOLE_WIDTH - 1, '=' )
659 Операция — m_stream << '\n'
```

<a id="sym-1784753"></a>

## Catch::ConsoleReporter::ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 22 · prototype

```
Catch::ConsoleReporter::ConsoleReporter(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784730)

<a id="sym-1784754"></a>

## Catch::ConsoleReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 24 · prototype

```
std::string Catch::ConsoleReporter::getDescription()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784732)

<a id="sym-1784755"></a>

## Catch::ConsoleReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 26 · prototype

```
void Catch::ConsoleReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784733)

<a id="sym-1784756"></a>

## Catch::ConsoleReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 27 · prototype

```
void Catch::ConsoleReporter::reportInvalidTestSpec(StringRef arg)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784734)

<a id="sym-1784757"></a>

## Catch::ConsoleReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 29 · prototype

```
void Catch::ConsoleReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784735)

<a id="sym-1784758"></a>

## Catch::ConsoleReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 31 · prototype

```
void Catch::ConsoleReporter::sectionStarting(SectionInfo const & _sectionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784736)

<a id="sym-1784759"></a>

## Catch::ConsoleReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 32 · prototype

```
void Catch::ConsoleReporter::sectionEnded(SectionStats const & _sectionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784737)

<a id="sym-1784760"></a>

## Catch::ConsoleReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 34 · prototype

```
void Catch::ConsoleReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784738)

<a id="sym-1784761"></a>

## Catch::ConsoleReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 35 · prototype

```
void Catch::ConsoleReporter::benchmarkStarting(BenchmarkInfo const & info)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784739)

<a id="sym-1784762"></a>

## Catch::ConsoleReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 36 · prototype

```
void Catch::ConsoleReporter::benchmarkEnded(BenchmarkStats<> const & stats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784740)

<a id="sym-1784763"></a>

## Catch::ConsoleReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 37 · prototype

```
void Catch::ConsoleReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784741)

<a id="sym-1784764"></a>

## Catch::ConsoleReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 39 · prototype

```
void Catch::ConsoleReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784742)

<a id="sym-1784765"></a>

## Catch::ConsoleReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 40 · prototype

```
void Catch::ConsoleReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784743)

<a id="sym-1784766"></a>

## Catch::ConsoleReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 41 · prototype

```
void Catch::ConsoleReporter::testRunStarting(TestRunInfo const & _testRunInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784744)

<a id="sym-1784767"></a>

## Catch::ConsoleReporter::lazyPrint

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 44 · prototype

```
void Catch::ConsoleReporter::lazyPrint()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784745)

<a id="sym-1784768"></a>

## Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 46 · prototype

```
void Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784746)

<a id="sym-1784769"></a>

## Catch::ConsoleReporter::lazyPrintRunInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 47 · prototype

```
void Catch::ConsoleReporter::lazyPrintRunInfo()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784747)

<a id="sym-1784770"></a>

## Catch::ConsoleReporter::printTestCaseAndSectionHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 48 · prototype

```
void Catch::ConsoleReporter::printTestCaseAndSectionHeader()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784748)

<a id="sym-1784771"></a>

## Catch::ConsoleReporter::printClosedHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 50 · prototype

```
void Catch::ConsoleReporter::printClosedHeader(std::string const & _name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784749)

<a id="sym-1784772"></a>

## Catch::ConsoleReporter::printOpenHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 51 · prototype

```
void Catch::ConsoleReporter::printOpenHeader(std::string const & _name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784750)

<a id="sym-1784773"></a>

## Catch::ConsoleReporter::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 55 · prototype

```
void Catch::ConsoleReporter::printHeaderString(std::string const & _string,std::size_t indent=0)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784751)

Комментарий исходника

```
if string has a : in first line will set indent to follow it on
subsequent lines
```

<a id="sym-1784774"></a>

## Catch::ConsoleReporter::printTotalsDivider

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_console.hpp, строка 57 · prototype

```
void Catch::ConsoleReporter::printTotalsDivider(Totals const & totals)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784752)

<a id="sym-1784775"></a>

## Catch::__anon24900fb70111::BySectionInfo::BySectionInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 18 · function

```
Catch::__anon24900fb70111::BySectionInfo::BySectionInfo(SectionInfo const & other)
```

AST · строки 18–18

```
18 Инициализирует — : m_other( other )
18 Пустое тело функции.
```

<a id="sym-1784776"></a>

## Catch::__anon24900fb70111::BySectionInfo::BySectionInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 19 · prototype

```
Catch::__anon24900fb70111::BySectionInfo::BySectionInfo(BySectionInfo const & other)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784777"></a>

## Catch::__anon24900fb70111::BySectionInfo::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 20 · function

```
bool Catch::__anon24900fb70111::BySectionInfo::operator ()(Detail::unique_ptr<CumulativeReporterBase::SectionNode> const & node) const
```

AST · строки 20–26

```
23 Возвращает ( ( node->stats.sectionInfo.name == m_other.name ) && ( node->stats.sectionInfo.lineInfo == m_other.lineInfo ) )
```

<a id="sym-1784778"></a>

## Catch::__anon24900fb70111::BySectionInfo::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 27 · prototype

```
void Catch::__anon24900fb70111::BySectionInfo::operator =(BySectionInfo const &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1784779"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 36 · function

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(AssertionStats const & assertion)
```

AST · строки 36–38

```
37 Инициализирует — : m_assertion( assertion )
38 Пустое тело функции.
```

<a id="sym-1784780"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 40 · function

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(BenchmarkStats<> const & benchmark)
```

AST · строки 40–42

```
41 Инициализирует — : m_benchmark( benchmark )
42 Пустое тело функции.
```

<a id="sym-1784781"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 44 · function

```
bool Catch::Detail::AssertionOrBenchmarkResult::isAssertion() const
```

Возвращает результат m_assertion.some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает m_assertion.some()
```

<a id="sym-1784782"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isBenchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 47 · function

```
bool Catch::Detail::AssertionOrBenchmarkResult::isBenchmark() const
```

Возвращает результат m_benchmark.some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает m_benchmark.some()
```

<a id="sym-1784783"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 51 · function

```
AssertionStats const & Catch::Detail::AssertionOrBenchmarkResult::asAssertion() const
```

Границы Ctags · строки 51–55

```
52 Вызывает assert(m_assertion.some())
54 Возвращает *m_assertion
```

<a id="sym-1784784"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asBenchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 56 · function

```
BenchmarkStats<> const & Catch::Detail::AssertionOrBenchmarkResult::asBenchmark() const
```

Границы Ctags · строки 56–60

```
57 Вызывает assert(m_benchmark.some())
59 Возвращает *m_benchmark
```

<a id="sym-1784785"></a>

## Catch::CumulativeReporterBase::~CumulativeReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 64 · prototype

```
Catch::CumulativeReporterBase::~CumulativeReporterBase()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784786"></a>

## Catch::CumulativeReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 66 · function

```
void Catch::CumulativeReporterBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 66–68

```
67 Вызывает m_sectionStack.back()->assertionsAndBenchmarks.emplace_back(benchmarkStats)
```

<a id="sym-1784787"></a>

## Catch::CumulativeReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 71 · function

```
void Catch::CumulativeReporterBase::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 71–98

```
73 Объявляет — SectionStats incompleteStats( SectionInfo(sectionInfo), Counts(), 0, false );
74 Объявляет — SectionNode* node;
75 Если ( m_sectionStack.empty() )
76   Если ( !m_rootSection )
77     Записывает в m_rootSection значение Detail::make_unique<SectionNode>( incompleteStats )
80   Записывает в node значение m_rootSection.get()
81 Иначе
82   Объявляет — SectionNode& parentNode = *m_sectionStack.back();
83   Объявляет — auto it = std::find_if( parentNode.childSections.begin(), parentNode.childSections.end(), BySectionInfo( sectionInfo ) );
86   Если ( it == parentNode.childSections.end() )
87     Объявляет — auto newNode = Detail::make_unique<SectionNode>( incompleteStats );
89     Записывает в node значение newNode.get()
90     Вызывает parentNode.childSections.push_back( CATCH_MOVE( newNode ) )
91   Иначе
92     Записывает в node значение it->get()
96 Записывает в m_deepestSection значение node
97 Вызывает m_sectionStack.push_back( node )
```

<a id="sym-1784788"></a>

## Catch::CumulativeReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 100 · function

```
void Catch::CumulativeReporterBase::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 100–120

```
102 Вызывает assert( !m_sectionStack.empty() )
108 Если ( m_shouldStoreFailedAssertions && !assertionStats.assertionResult.isOk() )
110   Вызывает static_cast<void>( assertionStats.assertionResult.getExpandedExpression() )
113 Если ( m_shouldStoreSuccesfulAssertions && assertionStats.assertionResult.isOk() )
115   Вызывает static_cast<void>( assertionStats.assertionResult.getExpandedExpression() )
118 Объявляет — SectionNode& sectionNode = *m_sectionStack.back();
119 Вызывает sectionNode.assertionsAndBenchmarks.emplace_back( assertionStats )
```

<a id="sym-1784789"></a>

## Catch::CumulativeReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 122 · function

```
void Catch::CumulativeReporterBase::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 122–127

```
123 Вызывает assert( !m_sectionStack.empty() )
124 Объявляет — SectionNode& node = *m_sectionStack.back();
125 Записывает в node.stats значение sectionStats
126 Вызывает m_sectionStack.pop_back()
```

<a id="sym-1784790"></a>

## Catch::CumulativeReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 129 · function

```
void Catch::CumulativeReporterBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 129–139

```
131 Объявляет — auto node = Detail::make_unique<TestCaseNode>( testCaseStats );
132 Вызывает assert( m_sectionStack.size() == 0 )
133 Вызывает node->children.push_back( CATCH_MOVE(m_rootSection) )
134 Вызывает m_testCases.push_back( CATCH_MOVE(node) )
136 Вызывает assert( m_deepestSection )
137 Записывает в m_deepestSection->stdOut значение testCaseStats.stdOut
138 Записывает в m_deepestSection->stdErr значение testCaseStats.stdErr
```

<a id="sym-1784791"></a>

## Catch::CumulativeReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 142 · function

```
void Catch::CumulativeReporterBase::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 142–147

```
143 Вызывает assert(!m_testRun && "CumulativeReporterBase assumes there can only be one test run")
144 Записывает в m_testRun значение Detail::make_unique<TestRunNode>( testRunStats )
145 Вызывает m_testRun->children.swap( m_testCases )
146 Вызывает testRunEndedCumulative()
```

<a id="sym-1784792"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 149 · function

```
bool Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions() const
```

Границы Ctags · строки 149–156

```
150 Возвращает std::any_of( assertionsAndBenchmarks.begin(), assertionsAndBenchmarks.end(), []( Detail::AssertionOrBenchmarkResult const& res ) { return res.isAssertion(); } )
```

<a id="sym-1784793"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions::__anon24900fb70202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.cpp, строка 153 · function

```
Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions::__anon24900fb70202( Detail::AssertionOrBenchmarkResult const& res )
```

Лямбда AST · строки 153–155

```
153 Захват лямбды — []
154 Возвращает res.isAssertion()
```

<a id="sym-1784794"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 31 · prototype

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(AssertionStats const & assertion)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784779)

<a id="sym-1784795"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 32 · prototype

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(BenchmarkStats<> const & benchmark)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784780)

<a id="sym-1784796"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 34 · prototype

```
bool Catch::Detail::AssertionOrBenchmarkResult::isAssertion() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784781)

<a id="sym-1784797"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isBenchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 35 · prototype

```
bool Catch::Detail::AssertionOrBenchmarkResult::isBenchmark() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784782)

<a id="sym-1784798"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 37 · prototype

```
AssertionStats const & Catch::Detail::AssertionOrBenchmarkResult::asAssertion() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784783)

<a id="sym-1784799"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asBenchmark

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 38 · prototype

```
BenchmarkStats<> const & Catch::Detail::AssertionOrBenchmarkResult::asBenchmark() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784784)

<a id="sym-1784800"></a>

## Catch::CumulativeReporterBase::Node::Node

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 66 · function

```
Catch::CumulativeReporterBase::Node::Node(T const & _value)
```

AST · строки 66–66

```
66 Инициализирует — : value( _value )
66 Пустое тело функции.
```

<a id="sym-1784801"></a>

## Catch::CumulativeReporterBase::SectionNode::SectionNode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 73 · function

```
Catch::CumulativeReporterBase::SectionNode::SectionNode(SectionStats const & _stats)
```

AST · строки 73–73

```
73 Инициализирует — : stats(_stats)
73 Пустое тело функции.
```

<a id="sym-1784802"></a>

## Catch::CumulativeReporterBase::SectionNode::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 75 · function

```
bool Catch::CumulativeReporterBase::SectionNode::operator ==(SectionNode const & other) const
```

Результат определяет оператор == для левого операнда stats.sectionInfo.lineInfo и правого операнда other.stats.sectionInfo.lineInfo.

AST · строки 75–77

```
76 Возвращает stats.sectionInfo.lineInfo == other.stats.sectionInfo.lineInfo
```

<a id="sym-1784803"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 79 · prototype

```
bool Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions() const
```

[Разбор связанной реализации](symbols-1785.md#sym-1784792)

<a id="sym-1784804"></a>

## Catch::CumulativeReporterBase::CumulativeReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 94 · function

```
Catch::CumulativeReporterBase::CumulativeReporterBase(ReporterConfig && _config)
```

AST · строки 94–96

```
94 Инициализирует — : ReporterBase(CATCH_MOVE(_config))
96 Пустое тело функции.
```

<a id="sym-1784805"></a>

## Catch::CumulativeReporterBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 99 · function

```
void Catch::CumulativeReporterBase::benchmarkPreparing(StringRef)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1784806"></a>

## Catch::CumulativeReporterBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 100 · function

```
void Catch::CumulativeReporterBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1784807"></a>

## Catch::CumulativeReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 101 · prototype

```
void Catch::CumulativeReporterBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784786)

<a id="sym-1784808"></a>

## Catch::CumulativeReporterBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 102 · function

```
void Catch::CumulativeReporterBase::benchmarkFailed(StringRef)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1784809"></a>

## Catch::CumulativeReporterBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 104 · function

```
void Catch::CumulativeReporterBase::noMatchingTestCases(StringRef)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1784810"></a>

## Catch::CumulativeReporterBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 105 · function

```
void Catch::CumulativeReporterBase::reportInvalidTestSpec(StringRef)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1784811"></a>

## Catch::CumulativeReporterBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 106 · function

```
void Catch::CumulativeReporterBase::fatalErrorEncountered(StringRef)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1784812"></a>

## Catch::CumulativeReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 108 · function

```
void Catch::CumulativeReporterBase::testRunStarting(TestRunInfo const &)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1784813"></a>

## Catch::CumulativeReporterBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 110 · function

```
void Catch::CumulativeReporterBase::testCaseStarting(TestCaseInfo const &)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1784814"></a>

## Catch::CumulativeReporterBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 111 · function

```
void Catch::CumulativeReporterBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1784815"></a>

## Catch::CumulativeReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 112 · prototype

```
void Catch::CumulativeReporterBase::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784787)

<a id="sym-1784816"></a>

## Catch::CumulativeReporterBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 114 · function

```
void Catch::CumulativeReporterBase::assertionStarting(AssertionInfo const &)
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1784817"></a>

## Catch::CumulativeReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 116 · prototype

```
void Catch::CumulativeReporterBase::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784788)

<a id="sym-1784818"></a>

## Catch::CumulativeReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 117 · prototype

```
void Catch::CumulativeReporterBase::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784789)

<a id="sym-1784819"></a>

## Catch::CumulativeReporterBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 118 · function

```
void Catch::CumulativeReporterBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1784820"></a>

## Catch::CumulativeReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 119 · prototype

```
void Catch::CumulativeReporterBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784790)

<a id="sym-1784821"></a>

## Catch::CumulativeReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 120 · prototype

```
void Catch::CumulativeReporterBase::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784791)

<a id="sym-1784822"></a>

## Catch::CumulativeReporterBase::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 122 · prototype

```
void Catch::CumulativeReporterBase::testRunEndedCumulative()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1784823"></a>

## Catch::CumulativeReporterBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_cumulative_base.hpp, строка 124 · function

```
void Catch::CumulativeReporterBase::skipTest(TestCaseInfo const &)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1784824"></a>

## Catch::EventListenerBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 13 · function

```
void Catch::EventListenerBase::fatalErrorEncountered(StringRef)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1784825"></a>

## Catch::EventListenerBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 15 · function

```
void Catch::EventListenerBase::benchmarkPreparing(StringRef)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1784826"></a>

## Catch::EventListenerBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 16 · function

```
void Catch::EventListenerBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1784827"></a>

## Catch::EventListenerBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 17 · function

```
void Catch::EventListenerBase::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1784828"></a>

## Catch::EventListenerBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 18 · function

```
void Catch::EventListenerBase::benchmarkFailed(StringRef)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1784829"></a>

## Catch::EventListenerBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 20 · function

```
void Catch::EventListenerBase::assertionStarting(AssertionInfo const &)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1784830"></a>

## Catch::EventListenerBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 22 · function

```
void Catch::EventListenerBase::assertionEnded(AssertionStats const &)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1784831"></a>

## Catch::EventListenerBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 23 · function

```
void Catch::EventListenerBase::listReporters(std::vector<ReporterDescription> const &)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-1784832"></a>

## Catch::EventListenerBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 25 · function

```
void Catch::EventListenerBase::listListeners(std::vector<ListenerDescription> const &)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1784833"></a>

## Catch::EventListenerBase::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 27 · function

```
void Catch::EventListenerBase::listTests(std::vector<TestCaseHandle> const &)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1784834"></a>

## Catch::EventListenerBase::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 28 · function

```
void Catch::EventListenerBase::listTags(std::vector<TagInfo> const &)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1784835"></a>

## Catch::EventListenerBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 29 · function

```
void Catch::EventListenerBase::noMatchingTestCases(StringRef)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1784836"></a>

## Catch::EventListenerBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 30 · function

```
void Catch::EventListenerBase::reportInvalidTestSpec(StringRef)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1784837"></a>

## Catch::EventListenerBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 31 · function

```
void Catch::EventListenerBase::testRunStarting(TestRunInfo const &)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1784838"></a>

## Catch::EventListenerBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 32 · function

```
void Catch::EventListenerBase::testCaseStarting(TestCaseInfo const &)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1784839"></a>

## Catch::EventListenerBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 33 · function

```
void Catch::EventListenerBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1784840"></a>

## Catch::EventListenerBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 34 · function

```
void Catch::EventListenerBase::sectionStarting(SectionInfo const &)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1784841"></a>

## Catch::EventListenerBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 35 · function

```
void Catch::EventListenerBase::sectionEnded(SectionStats const &)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1784842"></a>

## Catch::EventListenerBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 36 · function

```
void Catch::EventListenerBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1784843"></a>

## Catch::EventListenerBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 37 · function

```
void Catch::EventListenerBase::testCaseEnded(TestCaseStats const &)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1784844"></a>

## Catch::EventListenerBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 38 · function

```
void Catch::EventListenerBase::testRunEnded(TestRunStats const &)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1784845"></a>

## Catch::EventListenerBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.cpp, строка 39 · function

```
void Catch::EventListenerBase::skipTest(TestCaseInfo const &)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1784846"></a>

## Catch::EventListenerBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 26 · prototype

```
void Catch::EventListenerBase::reportInvalidTestSpec(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784836)

<a id="sym-1784847"></a>

## Catch::EventListenerBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 27 · prototype

```
void Catch::EventListenerBase::fatalErrorEncountered(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784824)

<a id="sym-1784848"></a>

## Catch::EventListenerBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 29 · prototype

```
void Catch::EventListenerBase::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784825)

<a id="sym-1784849"></a>

## Catch::EventListenerBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 30 · prototype

```
void Catch::EventListenerBase::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784826)

<a id="sym-1784850"></a>

## Catch::EventListenerBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 31 · prototype

```
void Catch::EventListenerBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784827)

<a id="sym-1784851"></a>

## Catch::EventListenerBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 32 · prototype

```
void Catch::EventListenerBase::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784828)

<a id="sym-1784852"></a>

## Catch::EventListenerBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 34 · prototype

```
void Catch::EventListenerBase::assertionStarting(AssertionInfo const & assertionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784829)

<a id="sym-1784853"></a>

## Catch::EventListenerBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 35 · prototype

```
void Catch::EventListenerBase::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784830)

<a id="sym-1784854"></a>

## Catch::EventListenerBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 37 · prototype

```
void Catch::EventListenerBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784831)

<a id="sym-1784855"></a>

## Catch::EventListenerBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 39 · prototype

```
void Catch::EventListenerBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784832)

<a id="sym-1784856"></a>

## Catch::EventListenerBase::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 41 · prototype

```
void Catch::EventListenerBase::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784833)

<a id="sym-1784857"></a>

## Catch::EventListenerBase::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 42 · prototype

```
void Catch::EventListenerBase::listTags(std::vector<TagInfo> const & tagInfos)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784834)

<a id="sym-1784858"></a>

## Catch::EventListenerBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 44 · prototype

```
void Catch::EventListenerBase::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784835)

<a id="sym-1784859"></a>

## Catch::EventListenerBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 45 · prototype

```
void Catch::EventListenerBase::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784837)

<a id="sym-1784860"></a>

## Catch::EventListenerBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 46 · prototype

```
void Catch::EventListenerBase::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784838)

<a id="sym-1784861"></a>

## Catch::EventListenerBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 47 · prototype

```
void Catch::EventListenerBase::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784839)

<a id="sym-1784862"></a>

## Catch::EventListenerBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 49 · prototype

```
void Catch::EventListenerBase::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784840)

<a id="sym-1784863"></a>

## Catch::EventListenerBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 50 · prototype

```
void Catch::EventListenerBase::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784841)

<a id="sym-1784864"></a>

## Catch::EventListenerBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 51 · prototype

```
void Catch::EventListenerBase::testCasePartialEnded(TestCaseStats const & testCaseStats,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784842)

<a id="sym-1784865"></a>

## Catch::EventListenerBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 53 · prototype

```
void Catch::EventListenerBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784843)

<a id="sym-1784866"></a>

## Catch::EventListenerBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 54 · prototype

```
void Catch::EventListenerBase::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784844)

<a id="sym-1784867"></a>

## Catch::EventListenerBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_event_listener.hpp, строка 55 · prototype

```
void Catch::EventListenerBase::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784845)

<a id="sym-1784868"></a>

## Catch::__anon5ac43ed10111::listTestNamesOnly

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 30 · function

```
void Catch::__anon5ac43ed10111::listTestNamesOnly(std::ostream & out,std::vector<TestCaseHandle> const & tests)
```

AST · строки 30–44

```
32 Перебор — for (auto const& test : tests)
33   Объявляет — auto const& testCaseInfo = test.getTestCaseInfo();
35   Если (startsWith(testCaseInfo.name, '#'))
36     Операция — out << '"' << testCaseInfo.name << '"'
37   Иначе
38     Операция — out << testCaseInfo.name
41   Операция — out << '\n'
43 Операция — out << std::flush
```

<a id="sym-1784869"></a>

## Catch::getFormattedDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 51 · function

```
std::string Catch::getFormattedDuration(double duration)
```

AST · строки 51–69

```
56 Объявляет — const std::size_t maxDoubleSize = DBL_MAX_10_EXP + 1 + 1 + 3 + 1;
57 Объявляет — char buffer[maxDoubleSize];
60 Объявляет — ErrnoGuard guard;
61 Ветка препроцессора — #ifdef _MSC_VER
62   Объявляет — size_t printedLength = static_cast<size_t>( sprintf_s( buffer, "%.3f", duration ) );
64   Ветка препроцессора — #else
65     Объявляет — size_t printedLength = static_cast<size_t>( std::snprintf( buffer, maxDoubleSize, "%.3f", duration ) );
68 Возвращает std::string( buffer, printedLength )
```

<a id="sym-1784870"></a>

## Catch::shouldShowDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 71 · function

```
bool Catch::shouldShowDuration(IConfig const & config,double duration)
```

AST · строки 71–80

```
72 Если ( config.showDurations() == ShowDurations::Always )
73   Возвращает true
75 Если ( config.showDurations() == ShowDurations::Never )
76   Возвращает false
78 Объявляет — const double min = config.minDuration();
79 Возвращает min >= 0 && duration >= min
```

<a id="sym-1784871"></a>

## Catch::serializeFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 82 · function

```
std::string Catch::serializeFilters(std::vector<std::string> const & filters)
```

AST · строки 82–102

```
84 Объявляет — size_t serialized_size = filters.size() - 1;
85 Перебор — for (auto const& filter : filters)
86   Обновляет serialized_size операцией += с filter.size()
89 Объявляет — std::string serialized;
90 Вызывает serialized.reserve(serialized_size)
91 Объявляет — bool first = true;
93 Перебор — for (auto const& filter : filters)
94   Если (!first)
95     Вызывает serialized.push_back(' ')
97   Записывает в first значение false
98   Вызывает serialized.append(filter)
101 Возвращает serialized
```

<a id="sym-1784872"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 104 · function

```
std::ostream & Catch::operator <<(std::ostream & out,lineOfChars value)
```

Границы Ctags · строки 104–109

```
105 Цикл — for ( size_t idx = 0; idx < CATCH_CONFIG_CONSOLE_WIDTH - 1; ++idx )
106   Вызывает out.put( value.c )
108 Возвращает out
```

<a id="sym-1784873"></a>

## Catch::defaultListReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 112 · function

```
void Catch::defaultListReporters(std::ostream & out,std::vector<ReporterDescription> const & descriptions,Verbosity verbosity)
```

AST · строки 112–143

```
115 Операция — out << "Available reporters:\n"
116 Объявляет — const auto maxNameLen = std::max_element( descriptions.begin(), descriptions.end(), []( ReporterDescription const& lhs, ReporterDescription const& rhs ) { return lhs.name.size() < rhs.name.size(); } ) ->name.size();
125 Перебор — for ( auto const& desc : descriptions )
126   Если ( verbosity == Verbosity::Quiet )
127     Операция — out << TextFlow::Column( desc.name ) .indent( 2 ) .width( 5 + maxNameLen ) << '\n'
131   Иначе
132     Операция — out << TextFlow::Column( desc.name + ':' ) .indent( 2 ) .width( 5 + maxNameLen ) + TextFlow::Column( desc.description ) .initialIndent( 0 ) .indent( 2 ) .width( CATCH_CONFIG_CONSOLE_WIDTH - maxNameLen - 8 ) << '\n'
142 Операция — out << '\n' << std::flush
```

<a id="sym-1784874"></a>

## Catch::defaultListReporters::__anon5ac43ed10202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 120 · function

```
Catch::defaultListReporters::__anon5ac43ed10202( ReporterDescription const& lhs, ReporterDescription const& rhs )
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает lhs.name.size() < rhs.name.size()
```

<a id="sym-1784875"></a>

## Catch::defaultListListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 145 · function

```
void Catch::defaultListListeners(std::ostream & out,std::vector<ListenerDescription> const & descriptions)
```

AST · строки 145–175

```
147 Операция — out << "Registered listeners:\n"
149 Если (descriptions.empty())
150   Завершает вызов без значения
153 Объявляет — const auto maxNameLen = std::max_element( descriptions.begin(), descriptions.end(), []( ListenerDescription const& lhs, ListenerDescription const& rhs ) { return lhs.name.size() < rhs.name.size(); } ) ->name.size();
162 Перебор — for ( auto const& desc : descriptions )
163   Операция — out << TextFlow::Column( static_cast<std::string>( desc.name ) + ':' ) .indent( 2 ) .width( maxNameLen + 5 ) + TextFlow::Column( desc.description ) .initialIndent( 0 ) .indent( 2 ) .width( CATCH_CONFIG_CONSOLE_WIDTH - maxNameLen - 8 ) << '\n'
174 Операция — out << '\n' << std::flush
```

<a id="sym-1784876"></a>

## Catch::defaultListListeners::__anon5ac43ed10302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 157 · function

```
Catch::defaultListListeners::__anon5ac43ed10302( ListenerDescription const& lhs, ListenerDescription const& rhs )
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — []
158 Возвращает lhs.name.size() < rhs.name.size()
```

<a id="sym-1784877"></a>

## Catch::defaultListTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 177 · function

```
void Catch::defaultListTags(std::ostream & out,std::vector<TagInfo> const & tags,bool isFiltered)
```

AST · строки 177–217

```
180 Если ( isFiltered )
181   Операция — out << "Tags for matching test cases:\n"
182 Иначе
183   Операция — out << "All available tags:\n"
187 Объявляет — size_t maxTagCountLen = 2;
190 Если ( ! tags.empty() )
191   Объявляет — const auto maxTagCount = std::max_element( tags.begin(), tags.end(), []( auto const& lhs, auto const& rhs ) { return lhs.count < rhs.count; } ) ->count;
200   Если (maxTagCount >= 100)
201     Объявляет — auto numDigits = 1 + std::floor( std::log10( maxTagCount ) );
202     Записывает в maxTagCountLen значение static_cast<size_t>( numDigits )
206 Перебор — for ( auto const& tagCount : tags )
207   Объявляет — ReusableStringStream rss;
208   Операция — rss << "  " << std::setw( maxTagCountLen ) << tagCount.count << "  "
209   Объявляет — auto str = rss.str();
210   Объявляет — auto wrapper = TextFlow::Column( tagCount.all() ) .initialIndent( 0 ) .indent( str.size() ) .width( CATCH_CONFIG_CONSOLE_WIDTH - 10 );
214   Операция — out << str << wrapper << '\n'
216 Операция — out << pluralise(tags.size(), "tag"_sr) << "\n\n" << std::flush
```

<a id="sym-1784878"></a>

## Catch::defaultListTags::__anon5ac43ed10402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 194 · function

```
Catch::defaultListTags::__anon5ac43ed10402( auto const& lhs, auto const& rhs )
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — []
195 Возвращает lhs.count < rhs.count
```

<a id="sym-1784879"></a>

## Catch::defaultListTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 219 · function

```
void Catch::defaultListTests(std::ostream & out,ColourImpl * streamColour,std::vector<TestCaseHandle> const & tests,bool isFiltered,Verbosity verbosity)
```

AST · строки 219–257

```
223 Если (verbosity == Verbosity::Quiet)
224   Вызывает listTestNamesOnly(out, tests)
225   Завершает вызов без значения
228 Если (isFiltered)
229   Операция — out << "Matching test cases:\n"
230 Иначе
231   Операция — out << "All available test cases:\n"
234 Перебор — for (auto const& test : tests)
235   Объявляет — auto const& testCaseInfo = test.getTestCaseInfo();
236   Объявляет — Colour::Code colour = testCaseInfo.isHidden() ? Colour::SecondaryText : Colour::None;
239   Объявляет — auto colourGuard = streamColour->guardColour( colour ).engage( out );
241   Операция — out << TextFlow::Column(testCaseInfo.name).indent(2) << '\n'
242   Если (verbosity >= Verbosity::High)
243     Операция — out << TextFlow::Column(Catch::Detail::stringify(testCaseInfo.lineInfo)).indent(4) << '\n'
245   Если (!testCaseInfo.tags.empty() && verbosity > Verbosity::Quiet)
247     Операция — out << TextFlow::Column(testCaseInfo.tagsAsString()).indent(6) << '\n'
251 Если (isFiltered)
252   Операция — out << pluralise(tests.size(), "matching test case"_sr)
253 Иначе
254   Операция — out << pluralise(tests.size(), "test case"_sr)
256 Операция — out << "\n\n" << std::flush
```

<a id="sym-1784880"></a>

## Catch::__anon5ac43ed10511::SummaryColumn::SummaryColumn

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 262 · function

```
Catch::__anon5ac43ed10511::SummaryColumn::SummaryColumn(std::string suffix,Colour::Code colour)
```

AST · строки 262–263

```
262 Инициализирует — : m_suffix( CATCH_MOVE( suffix ) ), m_colour( colour )
263 Пустое тело функции.
```

<a id="sym-1784881"></a>

## Catch::__anon5ac43ed10511::SummaryColumn::addRow

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 265 · function

```
SummaryColumn && Catch::__anon5ac43ed10511::SummaryColumn::addRow(std::uint64_t count)
```

Границы Ctags · строки 265–278

```
266 Объявляет — std::string row = std::to_string(count);
267 Объявляет — auto const new_width = std::max( m_width, row.size() );
268 Если ( new_width > m_width )
269   Перебор — for ( auto& oldRow : m_rows )
270     Вызывает oldRow.insert( 0, new_width - m_width, ' ' )
272 Иначе
273   Вызывает row.insert( 0, m_width - row.size(), ' ' )
275 Записывает в m_width значение new_width
276 Вызывает m_rows.push_back( row )
277 Возвращает std::move( *this )
```

<a id="sym-1784882"></a>

## Catch::__anon5ac43ed10511::SummaryColumn::getSuffix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 280 · function

```
std::string const & Catch::__anon5ac43ed10511::SummaryColumn::getSuffix() const
```

Границы Ctags · строки 280–280

```
280 Возвращает m_suffix
```

<a id="sym-1784883"></a>

## Catch::__anon5ac43ed10511::SummaryColumn::getColour

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 281 · function

```
Colour::Code Catch::__anon5ac43ed10511::SummaryColumn::getColour() const
```

AST · строки 281–281

```
281 Возвращает m_colour
```

<a id="sym-1784884"></a>

## Catch::__anon5ac43ed10511::SummaryColumn::getRow

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 282 · function

```
std::string const & Catch::__anon5ac43ed10511::SummaryColumn::getRow(std::size_t index) const
```

Возвращает результат индексирования m_rows значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_rows.

Границы Ctags · строки 282–284

```
283 Возвращает m_rows[index]
```

<a id="sym-1784885"></a>

## Catch::__anon5ac43ed10511::printSummaryRow

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 293 · function

```
void Catch::__anon5ac43ed10511::printSummaryRow(std::ostream & stream,ColourImpl & colour,StringRef label,std::vector<SummaryColumn> const & cols,std::size_t row)
```

AST · строки 293–316

```
298 Перебор — for ( auto const& col : cols )
299   Объявляет — auto const& value = col.getRow( row );
300   Объявляет — auto const& suffix = col.getSuffix();
301   Если ( suffix.empty() )
302     Операция — stream << label << ": "
303     Если ( value != "0" )
304       Операция — stream << value
305     Иначе
306       Операция — stream << colour.guardColour( Colour::Warning ) << "- none -"
309   Иначе
309     Если ( value != "0" )
310       Операция — stream << colour.guardColour( Colour::LightGrey ) << " | " << colour.guardColour( col.getColour() ) << value << ' ' << suffix
315 Операция — stream << '\n'
```

<a id="sym-1784886"></a>

## Catch::printTestRunTotals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.cpp, строка 319 · function

```
void Catch::printTestRunTotals(std::ostream & stream,ColourImpl & streamColour,Totals const & totals)
```

AST · строки 319–362

```
322 Если ( totals.testCases.total() == 0 )
323   Операция — stream << streamColour.guardColour( Colour::Warning ) << "No tests ran\n"
325   Завершает вызов без значения
328 Если ( totals.assertions.total() > 0 && totals.testCases.allPassed() )
329   Операция — stream << streamColour.guardColour( Colour::ResultSuccess ) << "All tests passed"
331   Операция — stream << " (" << pluralise( totals.assertions.passed, "assertion"_sr ) << " in " << pluralise( totals.testCases.passed, "test case"_sr ) << ')' << '\n'
336   Завершает вызов без значения
339 Объявляет — std::vector<SummaryColumn> columns;
341 Объявляет — const auto totalAssertionCount = totals.assertions.total() - totals.assertions.skipped;
343 Вызывает columns.push_back( SummaryColumn( "", Colour::None ) .addRow( totals.testCases.total() ) .addRow( totalAssertionCount ) )
346 Вызывает columns.push_back( SummaryColumn( "passed", Colour::Success ) .addRow( totals.testCases.passed ) .addRow( totals.assertions.passed ) )
349 Вызывает columns.push_back( SummaryColumn( "failed", Colour::ResultError ) .addRow( totals.testCases.failed ) .addRow( totals.assertions.failed ) )
352 Вызывает columns.push_back( SummaryColumn( "skipped", Colour::Skip ) .addRow( totals.testCases.skipped ) // Don't print "skipped assertions" .addRow( 0 ) )
356 Вызывает columns.push_back( SummaryColumn( "failed as expected", Colour::ResultExpectedFailure ) .addRow( totals.testCases.failedButOk ) .addRow( totals.assertions.failedButOk ) )
360 Вызывает printSummaryRow( stream, streamColour, "test cases"_sr, columns, 0 )
361 Вызывает printSummaryRow( stream, streamColour, "assertions"_sr, columns, 1 )
```

<a id="sym-1784887"></a>

## Catch::getFormattedDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 26 · prototype

```
std::string Catch::getFormattedDuration(double duration)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784869)

Комментарий исходника

```
Returns double formatted as %.3f (format expected on output)
```

<a id="sym-1784888"></a>

## Catch::shouldShowDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 29 · prototype

```
bool Catch::shouldShowDuration(IConfig const & config,double duration)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784870)

Комментарий исходника

```
! Should the reporter show duration of test given current configuration?
```

<a id="sym-1784889"></a>

## Catch::serializeFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 31 · prototype

```
std::string Catch::serializeFilters(std::vector<std::string> const & filters)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784871)

<a id="sym-1784890"></a>

## Catch::lineOfChars::lineOfChars

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 35 · function

```
Catch::lineOfChars::lineOfChars(char c_)
```

AST · строки 35–35

```
35 Инициализирует — : c( c_ )
35 Пустое тело функции.
```

<a id="sym-1784891"></a>

## Catch::defaultListReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 49 · prototype

```
void Catch::defaultListReporters(std::ostream & out,std::vector<ReporterDescription> const & descriptions,Verbosity verbosity)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784873)

<a id="sym-1784892"></a>

## Catch::defaultListListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 57 · prototype

```
void Catch::defaultListListeners(std::ostream & out,std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784875)

Комментарий исходника

```
Lists listeners descriptions to the provided stream in user-friendly
format
```

<a id="sym-1784893"></a>

## Catch::defaultListTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 67 · prototype

```
void Catch::defaultListTags(std::ostream & out,std::vector<TagInfo> const & tags,bool isFiltered)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784877)

Комментарий исходника

```
Lists tag information to the provided stream in user-friendly format

Used as the default listing implementation by the first party reporter
bases. The output should be backwards compatible with the output of
Catch2 v2 binaries.
```

<a id="sym-1784894"></a>

## Catch::defaultListTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 78 · prototype

```
void Catch::defaultListTests(std::ostream & out,ColourImpl * streamColour,std::vector<TestCaseHandle> const & tests,bool isFiltered,Verbosity verbosity)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784879)

Комментарий исходника

```
Lists test case information to the provided stream in user-friendly
format

Used as the default listing implementation by the first party reporter
bases. The output is backwards compatible with the output of Catch2
v2 binaries, and also supports the format specific to the old
`--list-test-names-only` option, for people who used it in integrations.
```

<a id="sym-1784895"></a>

## Catch::printTestRunTotals

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_helpers.hpp, строка 89 · prototype

```
void Catch::printTestRunTotals(std::ostream & stream,ColourImpl & streamColour,Totals const & totals)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784886)

Комментарий исходника

```
Prints test run totals to the provided stream in user-friendly format

Used by the console and compact reporters.
```

<a id="sym-1784896"></a>

## Catch::__anon42dba9f80111::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 19 · function

```
void Catch::__anon42dba9f80111::writeSourceInfo(JsonObjectWriter & writer,SourceLineInfo const & sourceInfo)
```

AST · строки 19–26

```
21 Объявляет — auto source_location_writer = writer.write( "source-location"_sr ).writeObject();
23 Вызывает source_location_writer.write( "filename"_sr ) .write( sourceInfo.file )
25 Вызывает source_location_writer.write( "line"_sr ).write( sourceInfo.line )
```

<a id="sym-1784897"></a>

## Catch::__anon42dba9f80111::writeTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 28 · function

```
void Catch::__anon42dba9f80111::writeTags(JsonArrayWriter writer,std::vector<Tag> const & tags)
```

AST · строки 28–32

```
29 Перебор — for ( auto const& tag : tags )
30   Вызывает writer.write( tag.original )
```

<a id="sym-1784898"></a>

## Catch::__anon42dba9f80111::writeProperties

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 34 · function

```
void Catch::__anon42dba9f80111::writeProperties(JsonArrayWriter writer,TestCaseInfo const & info)
```

AST · строки 34–42

```
36 Если ( info.isHidden() )
36   Вызывает writer.write( "is-hidden"_sr )
37 Если ( info.okToFail() )
37   Вызывает writer.write( "ok-to-fail"_sr )
38 Если ( info.expectedToFail() )
39   Вызывает writer.write( "expected-to-fail"_sr )
41 Если ( info.throws() )
41   Вызывает writer.write( "throws"_sr )
```

<a id="sym-1784899"></a>

## Catch::JsonReporter::JsonReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 46 · function

```
Catch::JsonReporter::JsonReporter(ReporterConfig && config)
```

AST · строки 46–74

```
46 Инициализирует — : StreamingReporterBase{ CATCH_MOVE( config ) }
49 Записывает в m_preferences.shouldRedirectStdOut значение true
53 Записывает в m_preferences.shouldReportAllAssertions значение true
55 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
57 Вызывает m_objectWriters.emplace( m_stream )
58 Вызывает m_writers.emplace( Writer::Object )
59 Объявляет — auto& writer = m_objectWriters.top();
61 Вызывает writer.write( "version"_sr ).write( 1 )
64 Объявляет — auto metadata_writer = writer.write( "metadata"_sr ).writeObject();
65 Вызывает metadata_writer.write( "name"_sr ).write( m_config->name() )
66 Вызывает metadata_writer.write( "rng-seed"_sr ).write( m_config->rngSeed() )
67 Вызывает metadata_writer.write( "catch2-version"_sr ) .write( libraryVersion() )
69 Если ( m_config->testSpec().hasFilters() )
70   Вызывает metadata_writer.write( "filters"_sr ) .write( m_config->testSpec() )
```

<a id="sym-1784900"></a>

## Catch::JsonReporter::~JsonReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 76 · function

```
Catch::JsonReporter::~JsonReporter()
```

AST · строки 76–84

```
77 Вызывает endListing()
79 Вызывает assert( m_writers.size() == 1 && "Only the top level object should be open" )
80 Вызывает assert( m_writers.top() == Writer::Object )
81 Вызывает endObject()
82 Операция — m_stream << '\n' << std::flush
83 Вызывает assert( m_writers.empty() )
```

<a id="sym-1784901"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 86 · function

```
JsonArrayWriter & Catch::JsonReporter::startArray()
```

Границы Ctags · строки 86–90

```
87 Вызывает m_arrayWriters.emplace( m_arrayWriters.top().writeArray() )
88 Вызывает m_writers.emplace( Writer::Array )
89 Возвращает m_arrayWriters.top()
```

<a id="sym-1784902"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 91 · function

```
JsonArrayWriter & Catch::JsonReporter::startArray(StringRef key)
```

Границы Ctags · строки 91–96

```
92 Вызывает m_arrayWriters.emplace( m_objectWriters.top().write( key ).writeArray() )
94 Вызывает m_writers.emplace( Writer::Array )
95 Возвращает m_arrayWriters.top()
```

<a id="sym-1784903"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 98 · function

```
JsonObjectWriter & Catch::JsonReporter::startObject()
```

Границы Ctags · строки 98–102

```
99 Вызывает m_objectWriters.emplace( m_arrayWriters.top().writeObject() )
100 Вызывает m_writers.emplace( Writer::Object )
101 Возвращает m_objectWriters.top()
```

<a id="sym-1784904"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 103 · function

```
JsonObjectWriter & Catch::JsonReporter::startObject(StringRef key)
```

Границы Ctags · строки 103–108

```
104 Вызывает m_objectWriters.emplace( m_objectWriters.top().write( key ).writeObject() )
106 Вызывает m_writers.emplace( Writer::Object )
107 Возвращает m_objectWriters.top()
```

<a id="sym-1784905"></a>

## Catch::JsonReporter::endObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 110 · function

```
void Catch::JsonReporter::endObject()
```

AST · строки 110–114

```
111 Вызывает assert( isInside( Writer::Object ) )
112 Вызывает m_objectWriters.pop()
113 Вызывает m_writers.pop()
```

<a id="sym-1784906"></a>

## Catch::JsonReporter::endArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 115 · function

```
void Catch::JsonReporter::endArray()
```

AST · строки 115–119

```
116 Вызывает assert( isInside( Writer::Array ) )
117 Вызывает m_arrayWriters.pop()
118 Вызывает m_writers.pop()
```

<a id="sym-1784907"></a>

## Catch::JsonReporter::isInside

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 121 · function

```
bool Catch::JsonReporter::isInside(Writer writer)
```

AST · строки 121–123

```
122 Возвращает !m_writers.empty() && m_writers.top() == writer
```

<a id="sym-1784908"></a>

## Catch::JsonReporter::startListing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 125 · function

```
void Catch::JsonReporter::startListing()
```

AST · строки 125–128

```
126 Если ( !m_startedListing )
126   Вызывает startObject( "listings"_sr )
127 Записывает в m_startedListing значение true
```

<a id="sym-1784909"></a>

## Catch::JsonReporter::endListing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 129 · function

```
void Catch::JsonReporter::endListing()
```

AST · строки 129–132

```
130 Если ( m_startedListing )
130   Вызывает endObject()
131 Записывает в m_startedListing значение false
```

<a id="sym-1784910"></a>

## Catch::JsonReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 134 · function

```
std::string Catch::JsonReporter::getDescription()
```

AST · строки 134–136

```
135 Возвращает "Outputs listings as JSON. Test listing is Work-in-Progress!"
```

<a id="sym-1784911"></a>

## Catch::JsonReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 138 · function

```
void Catch::JsonReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 138–145

```
139 Вызывает StreamingReporterBase::testRunStarting( runInfo )
140 Вызывает endListing()
142 Вызывает assert( isInside( Writer::Object ) )
143 Вызывает startObject( "test-run"_sr )
144 Вызывает startArray( "test-cases"_sr )
```

<a id="sym-1784912"></a>

## Catch::writeCounts

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 147 · function

```
void Catch::writeCounts(JsonObjectWriter && writer,Counts const & counts)
```

AST · строки 147–152

```
148 Вызывает writer.write( "passed"_sr ).write( counts.passed )
149 Вызывает writer.write( "failed"_sr ).write( counts.failed )
150 Вызывает writer.write( "fail-but-ok"_sr ).write( counts.failedButOk )
151 Вызывает writer.write( "skipped"_sr ).write( counts.skipped )
```

<a id="sym-1784913"></a>

## Catch::JsonReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 154 · function

```
void Catch::JsonReporter::testRunEnded(TestRunStats const & runStats)
```

AST · строки 154–170

```
155 Вызывает assert( isInside( Writer::Array ) )
157 Вызывает endArray()
160 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
162 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), runStats.totals.assertions )
164 Вызывает writeCounts( totals.write( "test-cases"_sr ).writeObject(), runStats.totals.testCases )
169 Вызывает endObject()
```

<a id="sym-1784914"></a>

## Catch::JsonReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 172 · function

```
void Catch::JsonReporter::testCaseStarting(TestCaseInfo const & tcInfo)
```

AST · строки 172–193

```
173 Вызывает StreamingReporterBase::testCaseStarting( tcInfo )
175 Вызывает assert( isInside( Writer::Array ) && "We should be in the 'test-cases' array" )
177 Вызывает startObject()
180 Объявляет — auto testInfo = m_objectWriters.top().write( "test-info"_sr ).writeObject();
183 Вызывает testInfo.write( "name"_sr ).write( tcInfo.name )
184 Вызывает writeSourceInfo(testInfo, tcInfo.lineInfo)
185 Вызывает writeTags( testInfo.write( "tags"_sr ).writeArray(), tcInfo.tags )
186 Вызывает writeProperties( testInfo.write( "properties"_sr ).writeArray(), tcInfo )
192 Вызывает startArray( "runs"_sr )
```

<a id="sym-1784915"></a>

## Catch::JsonReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 195 · function

```
void Catch::JsonReporter::testCaseEnded(TestCaseStats const & tcStats)
```

AST · строки 195–217

```
196 Вызывает StreamingReporterBase::testCaseEnded( tcStats )
199 Вызывает assert( isInside( Writer::Array ) )
200 Вызывает endArray()
203 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
205 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), tcStats.totals.assertions )
215 Вызывает assert( isInside( Writer::Object ) )
216 Вызывает endObject()
```

<a id="sym-1784916"></a>

## Catch::JsonReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 219 · function

```
void Catch::JsonReporter::testCasePartialStarting(TestCaseInfo const &,uint64_t index)
```

AST · строки 219–226

```
221 Вызывает startObject()
222 Вызывает m_objectWriters.top().write( "run-idx"_sr ).write( index )
223 Вызывает startArray( "path"_sr )
```

<a id="sym-1784917"></a>

## Catch::JsonReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 228 · function

```
void Catch::JsonReporter::testCasePartialEnded(TestCaseStats const & tcStats,uint64_t)
```

AST · строки 228–256

```
232 Вызывает endArray()
233 Если ( !tcStats.stdOut.empty() )
234   Вызывает m_objectWriters.top() .write( "captured-stdout"_sr ) .write( tcStats.stdOut )
238 Если ( !tcStats.stdErr.empty() )
239   Вызывает m_objectWriters.top() .write( "captured-stderr"_sr ) .write( tcStats.stdErr )
244 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
246 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), tcStats.totals.assertions )
255 Вызывает endObject()
```

<a id="sym-1784918"></a>

## Catch::JsonReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 258 · function

```
void Catch::JsonReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 258–274

```
259 Вызывает assert( isInside( Writer::Array ) && "Section should always start inside an object" )
263 Объявляет — auto& sectionObject = startObject();
264 Вызывает sectionObject.write( "kind"_sr ).write( "section"_sr )
265 Вызывает sectionObject.write( "name"_sr ).write( sectionInfo.name )
266 Вызывает writeSourceInfo( m_objectWriters.top(), sectionInfo.lineInfo )
273 Вызывает startArray( "path"_sr )
```

<a id="sym-1784919"></a>

## Catch::JsonReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 275 · function

```
void Catch::JsonReporter::sectionEnded(SectionStats const &)
```

AST · строки 275–283

```
277 Вызывает endArray()
282 Вызывает endObject()
```

<a id="sym-1784920"></a>

## Catch::JsonReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 285 · function

```
void Catch::JsonReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 285–304

```
293 Вызывает assert( isInside( Writer::Array ) )
294 Объявляет — auto assertionObject = m_arrayWriters.top().writeObject();
296 Вызывает assertionObject.write( "kind"_sr ).write( "assertion"_sr )
297 Вызывает writeSourceInfo( assertionObject, assertionStats.assertionResult.getSourceInfo() )
299 Вызывает assertionObject.write( "status"_sr ) .write( assertionStats.assertionResult.isOk() )
```

<a id="sym-1784921"></a>

## Catch::JsonReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 307 · function

```
void Catch::JsonReporter::benchmarkPreparing(StringRef name)
```

AST · строки 307–307

```
307 Операция — (void)name
```

<a id="sym-1784922"></a>

## Catch::JsonReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 308 · function

```
void Catch::JsonReporter::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 308–308

```
308 Пустое тело функции.
```

<a id="sym-1784923"></a>

## Catch::JsonReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 309 · function

```
void Catch::JsonReporter::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1784924"></a>

## Catch::JsonReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 310 · function

```
void Catch::JsonReporter::benchmarkFailed(StringRef error)
```

AST · строки 310–310

```
310 Операция — (void)error
```

<a id="sym-1784925"></a>

## Catch::JsonReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 312 · function

```
void Catch::JsonReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 312–323

```
314 Вызывает startListing()
316 Объявляет — auto writer = m_objectWriters.top().write( "reporters"_sr ).writeArray();
318 Перебор — for ( auto const& desc : descriptions )
319   Объявляет — auto desc_writer = writer.writeObject();
320   Вызывает desc_writer.write( "name"_sr ).write( desc.name )
321   Вызывает desc_writer.write( "description"_sr ).write( desc.description )
```

<a id="sym-1784926"></a>

## Catch::JsonReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 324 · function

```
void Catch::JsonReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 324–336

```
326 Вызывает startListing()
328 Объявляет — auto writer = m_objectWriters.top().write( "listeners"_sr ).writeArray();
331 Перебор — for ( auto const& desc : descriptions )
332   Объявляет — auto desc_writer = writer.writeObject();
333   Вызывает desc_writer.write( "name"_sr ).write( desc.name )
334   Вызывает desc_writer.write( "description"_sr ).write( desc.description )
```

<a id="sym-1784927"></a>

## Catch::JsonReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 337 · function

```
void Catch::JsonReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 337–356

```
338 Вызывает startListing()
340 Объявляет — auto writer = m_objectWriters.top().write( "tests"_sr ).writeArray();
342 Перебор — for ( auto const& test : tests )
343   Объявляет — auto desc_writer = writer.writeObject();
344   Объявляет — auto const& info = test.getTestCaseInfo();
346   Вызывает desc_writer.write( "name"_sr ).write( info.name )
347   Вызывает desc_writer.write( "class-name"_sr ).write( info.className )
349   Объявляет — auto tag_writer = desc_writer.write( "tags"_sr ).writeArray();
350   Перебор — for ( auto const& tag : info.tags )
351     Вызывает tag_writer.write( tag.original )
354   Вызывает writeSourceInfo( desc_writer, info.lineInfo )
```

<a id="sym-1784928"></a>

## Catch::JsonReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.cpp, строка 357 · function

```
void Catch::JsonReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 357–372

```
358 Вызывает startListing()
360 Объявляет — auto writer = m_objectWriters.top().write( "tags"_sr ).writeArray();
361 Перебор — for ( auto const& tag : tags )
362   Объявляет — auto tag_writer = writer.writeObject();
364   Объявляет — auto aliases_writer = tag_writer.write( "aliases"_sr ).writeArray();
366   Перебор — for ( auto alias : tag.spellings )
367     Вызывает aliases_writer.write( alias )
370   Вызывает tag_writer.write( "count"_sr ).write( tag.count )
```

<a id="sym-1784929"></a>

## Catch::JsonReporter::JsonReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 21 · prototype

```
Catch::JsonReporter::JsonReporter(ReporterConfig && config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784899)

<a id="sym-1784930"></a>

## Catch::JsonReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 25 · prototype

```
std::string Catch::JsonReporter::getDescription()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784910)

<a id="sym-1784931"></a>

## Catch::JsonReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 28 · prototype

```
void Catch::JsonReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784911)

<a id="sym-1784932"></a>

## Catch::JsonReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 29 · prototype

```
void Catch::JsonReporter::testRunEnded(TestRunStats const & runStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784913)

<a id="sym-1784933"></a>

## Catch::JsonReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 31 · prototype

```
void Catch::JsonReporter::testCaseStarting(TestCaseInfo const & tcInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784914)

<a id="sym-1784934"></a>

## Catch::JsonReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 32 · prototype

```
void Catch::JsonReporter::testCaseEnded(TestCaseStats const & tcStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784915)

<a id="sym-1784935"></a>

## Catch::JsonReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 34 · prototype

```
void Catch::JsonReporter::testCasePartialStarting(TestCaseInfo const & tcInfo,uint64_t index)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784916)

<a id="sym-1784936"></a>

## Catch::JsonReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 36 · prototype

```
void Catch::JsonReporter::testCasePartialEnded(TestCaseStats const & tcStats,uint64_t index)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784917)

<a id="sym-1784937"></a>

## Catch::JsonReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 39 · prototype

```
void Catch::JsonReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784918)

<a id="sym-1784938"></a>

## Catch::JsonReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 40 · prototype

```
void Catch::JsonReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784919)

<a id="sym-1784939"></a>

## Catch::JsonReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 42 · prototype

```
void Catch::JsonReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784920)

<a id="sym-1784940"></a>

## Catch::JsonReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 46 · prototype

```
void Catch::JsonReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784921)

<a id="sym-1784941"></a>

## Catch::JsonReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 47 · prototype

```
void Catch::JsonReporter::benchmarkStarting(BenchmarkInfo const &)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784922)

<a id="sym-1784942"></a>

## Catch::JsonReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 48 · prototype

```
void Catch::JsonReporter::benchmarkEnded(BenchmarkStats<> const &)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784923)

<a id="sym-1784943"></a>

## Catch::JsonReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 49 · prototype

```
void Catch::JsonReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784924)

<a id="sym-1784944"></a>

## Catch::JsonReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 51 · prototype

```
void Catch::JsonReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784925)

<a id="sym-1784945"></a>

## Catch::JsonReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 53 · prototype

```
void Catch::JsonReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784926)

<a id="sym-1784946"></a>

## Catch::JsonReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 55 · prototype

```
void Catch::JsonReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784927)

<a id="sym-1784947"></a>

## Catch::JsonReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 56 · prototype

```
void Catch::JsonReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784928)

<a id="sym-1784948"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 65 · prototype

```
JsonArrayWriter & Catch::JsonReporter::startArray()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784901)

<a id="sym-1784949"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 66 · prototype

```
JsonArrayWriter & Catch::JsonReporter::startArray(StringRef key)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784902)

<a id="sym-1784950"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 68 · prototype

```
JsonObjectWriter & Catch::JsonReporter::startObject()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784903)

<a id="sym-1784951"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 69 · prototype

```
JsonObjectWriter & Catch::JsonReporter::startObject(StringRef key)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784904)

<a id="sym-1784952"></a>

## Catch::JsonReporter::endObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 71 · prototype

```
void Catch::JsonReporter::endObject()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784905)

<a id="sym-1784953"></a>

## Catch::JsonReporter::endArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 72 · prototype

```
void Catch::JsonReporter::endArray()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784906)

<a id="sym-1784954"></a>

## Catch::JsonReporter::isInside

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 74 · prototype

```
bool Catch::JsonReporter::isInside(Writer writer)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784907)

<a id="sym-1784955"></a>

## Catch::JsonReporter::startListing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 76 · prototype

```
void Catch::JsonReporter::startListing()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784908)

<a id="sym-1784956"></a>

## Catch::JsonReporter::endListing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_json.hpp, строка 77 · prototype

```
void Catch::JsonReporter::endListing()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784909)

<a id="sym-1784957"></a>

## Catch::__anon2305f7280111::getCurrentTimestamp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 27 · function

```
std::string Catch::__anon2305f7280111::getCurrentTimestamp()
```

AST · строки 27–49

```
28 Объявляет — time_t rawtime;
29 Вызывает std::time(&rawtime)
31 Объявляет — std::tm timeInfo = {};
32 Ветка препроцессора — #if defined (CATCH_USE_STD_GMTIME) || defined (__IAR_SYSTEMS_ICC__)
33   Записывает в timeInfo значение *std::gmtime(&rawtime)
34   Ветка препроцессора — #elif defined (_MSC_VER) || defined (__MINGW32__)
35     Вызывает gmtime_s(&timeInfo, &rawtime)
36     Ветка препроцессора — #elif defined (CATCH_PLATFORM_PLAYSTATION)
37       Вызывает gmtime_s(&rawtime, &timeInfo)
38       Ветка препроцессора — #else
39         Вызывает gmtime_r(&rawtime, &timeInfo)
42 Объявляет — auto const timeStampSize = sizeof("2017-01-16T17:06:45Z");
43 Объявляет — char timeStamp[timeStampSize];
44 Объявляет — const char * const fmt = "%Y-%m-%dT%H:%M:%SZ";
46 Вызывает std::strftime(timeStamp, timeStampSize, fmt, &timeInfo)
48 Возвращает std::string(timeStamp, timeStampSize - 1)
```

<a id="sym-1784958"></a>

## Catch::__anon2305f7280111::fileNameTag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 51 · function

```
std::string Catch::__anon2305f7280111::fileNameTag(std::vector<Tag> const & tags)
```

AST · строки 51–63

```
52 Объявляет — auto it = std::find_if(begin(tags), end(tags), [] (Tag const& tag) { return tag.original.size() > 0 && tag.original[0] == '#'; });
57 Если (it != tags.end())
58   Возвращает static_cast<std::string>( it->original.substr(1, it->original.size() - 1) )
62 Возвращает std::string()
```

<a id="sym-1784959"></a>

## Catch::__anon2305f7280111::fileNameTag::__anon2305f7280202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 54 · function

```
Catch::__anon2305f7280111::fileNameTag::__anon2305f7280202(Tag const& tag)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает tag.original.size() > 0 && tag.original[0] == '#'
```

<a id="sym-1784960"></a>

## Catch::__anon2305f7280111::formatDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 69 · function

```
std::string Catch::__anon2305f7280111::formatDuration(double seconds)
```

AST · строки 69–73

```
70 Объявляет — ReusableStringStream rss;
71 Операция — rss << std::fixed << std::setprecision( 3 ) << seconds
72 Возвращает rss.str()
```

<a id="sym-1784961"></a>

## Catch::__anon2305f7280111::normalizeNamespaceMarkers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 75 · function

```
void Catch::__anon2305f7280111::normalizeNamespaceMarkers(std::string & str)
```

AST · строки 75–82

```
76 Объявляет — std::size_t pos = str.find( "::" );
77 Цикл с условием — while ( pos != std::string::npos )
78   Вызывает str.replace( pos, 2, "." )
79   Обновляет pos операцией += с 1
80   Записывает в pos значение str.find( "::", pos )
```

<a id="sym-1784962"></a>

## Catch::JunitReporter::JunitReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 86 · function

```
Catch::JunitReporter::JunitReporter(ReporterConfig && _config)
```

AST · строки 86–94

```
87 Инициализирует — : CumulativeReporterBase( CATCH_MOVE(_config) ), xml( m_stream )
90 Записывает в m_preferences.shouldRedirectStdOut значение true
91 Записывает в m_preferences.shouldReportAllAssertions значение false
92 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
93 Записывает в m_shouldStoreSuccesfulAssertions значение false
```

<a id="sym-1784963"></a>

## Catch::JunitReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 96 · function

```
std::string Catch::JunitReporter::getDescription()
```

AST · строки 96–98

```
97 Возвращает "Reports test results in an XML format that looks like Ant's junitreport target"
```

<a id="sym-1784964"></a>

## Catch::JunitReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 100 · function

```
void Catch::JunitReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 100–107

```
101 Вызывает CumulativeReporterBase::testRunStarting( runInfo )
102 Вызывает xml.startElement( "testsuites" )
103 Вызывает suiteTimer.start()
104 Вызывает stdOutForSuite.clear()
105 Вызывает stdErrForSuite.clear()
106 Записывает в unexpectedExceptions значение 0
```

<a id="sym-1784965"></a>

## Catch::JunitReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 109 · function

```
void Catch::JunitReporter::testCaseStarting(TestCaseInfo const & testCaseInfo)
```

AST · строки 109–111

```
110 Записывает в m_okToFail значение testCaseInfo.okToFail()
```

<a id="sym-1784966"></a>

## Catch::JunitReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 113 · function

```
void Catch::JunitReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 113–117

```
114 Если ( assertionStats.assertionResult.getResultType() == ResultWas::ThrewException && !m_okToFail )
115   Операция — unexpectedExceptions++
116 Вызывает CumulativeReporterBase::assertionEnded( assertionStats )
```

<a id="sym-1784967"></a>

## Catch::JunitReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 119 · function

```
void Catch::JunitReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 119–123

```
120 Обновляет stdOutForSuite операцией += с testCaseStats.stdOut
121 Обновляет stdErrForSuite операцией += с testCaseStats.stdErr
122 Вызывает CumulativeReporterBase::testCaseEnded( testCaseStats )
```

<a id="sym-1784968"></a>

## Catch::JunitReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 125 · function

```
void Catch::JunitReporter::testRunEndedCumulative()
```

AST · строки 125–129

```
126 Объявляет — const auto suiteTime = suiteTimer.getElapsedSeconds();
127 Вызывает writeRun( *m_testRun, suiteTime )
128 Вызывает xml.endElement()
```

<a id="sym-1784969"></a>

## Catch::JunitReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 131 · function

```
void Catch::JunitReporter::writeRun(TestRunNode const & testRunNode,double suiteTime)
```

AST · строки 131–166

```
132 Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( "testsuite" );
134 Объявляет — TestRunStats const& stats = testRunNode.value;
135 Вызывает xml.writeAttribute( "name"_sr, stats.runInfo.name )
136 Вызывает xml.writeAttribute( "errors"_sr, unexpectedExceptions )
137 Вызывает xml.writeAttribute( "failures"_sr, stats.totals.assertions.failed-unexpectedExceptions )
138 Вызывает xml.writeAttribute( "skipped"_sr, stats.totals.assertions.skipped )
139 Вызывает xml.writeAttribute( "tests"_sr, stats.totals.assertions.total() )
140 Вызывает xml.writeAttribute( "hostname"_sr, "tbd"_sr )
141 Если ( m_config->showDurations() == ShowDurations::Never )
142   Вызывает xml.writeAttribute( "time"_sr, ""_sr )
143 Иначе
144   Вызывает xml.writeAttribute( "time"_sr, formatDuration( suiteTime ) )
145 Вызывает xml.writeAttribute( "timestamp"_sr, getCurrentTimestamp() )
149 Объявляет — auto properties = xml.scopedElement("properties");
150 Вызывает xml.scopedElement("property") .writeAttribute("name"_sr, "random-seed"_sr) .writeAttribute("value"_sr, m_config->rngSeed())
153 Если (m_config->testSpec().hasFilters())
154   Вызывает xml.scopedElement("property") .writeAttribute("name"_sr, "filters"_sr) .writeAttribute("value"_sr, m_config->testSpec())
161 Перебор — for( auto const& child : testRunNode.children )
162   Вызывает writeTestCase( *child )
164 Вызывает xml.scopedElement( "system-out" ).writeText( trim( stdOutForSuite ), XmlFormatting::Newline )
165 Вызывает xml.scopedElement( "system-err" ).writeText( trim( stdErrForSuite ), XmlFormatting::Newline )
```

<a id="sym-1784970"></a>

## Catch::JunitReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 168 · function

```
void Catch::JunitReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

AST · строки 168–192

```
169 Объявляет — TestCaseStats const& stats = testCaseNode.value;
173 Вызывает assert( testCaseNode.children.size() == 1 )
174 Объявляет — SectionNode const& rootSection = *testCaseNode.children.front();
176 Объявляет — std::string className = static_cast<std::string>( stats.testInfo->className );
179 Если ( className.empty() )
180   Записывает в className значение fileNameTag(stats.testInfo->tags)
181   Если ( className.empty() )
182     Записывает в className значение "global"
186 Если ( !m_config->name().empty() )
187   Записывает в className значение static_cast<std::string>(m_config->name()) + '.' + className
189 Вызывает normalizeNamespaceMarkers(className)
191 Вызывает writeSection( className, "", rootSection, stats.testInfo->okToFail() )
```

<a id="sym-1784971"></a>

## Catch::JunitReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 194 · function

```
void Catch::JunitReporter::writeSection(std::string const & className,std::string const & rootName,SectionNode const & sectionNode,bool testOkToFail)
```

AST · строки 194–239

```
198 Объявляет — std::string name = trim( sectionNode.stats.sectionInfo.name );
199 Если ( !rootName.empty() )
200   Записывает в name значение rootName + '/' + name
202 Если ( sectionNode.stats.assertions.total() > 0 || !sectionNode.stdOut.empty() || !sectionNode.stdErr.empty() )
205   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( "testcase" );
206   Если ( className.empty() )
207     Вызывает xml.writeAttribute( "classname"_sr, name )
208     Вызывает xml.writeAttribute( "name"_sr, "root"_sr )
210   Иначе
211     Вызывает xml.writeAttribute( "classname"_sr, className )
212     Вызывает xml.writeAttribute( "name"_sr, name )
214   Вызывает xml.writeAttribute( "time"_sr, formatDuration( sectionNode.stats.durationInSeconds ) )
219   Вызывает xml.writeAttribute( "status"_sr, "run"_sr )
221   Если (sectionNode.stats.assertions.failedButOk)
222     Вызывает xml.scopedElement("skipped") .writeAttribute("message", "TEST_CASE tagged with !mayfail")
226   Вызывает writeAssertions( sectionNode )
229   Если ( !sectionNode.stdOut.empty() )
230     Вызывает xml.scopedElement( "system-out" ).writeText( trim( sectionNode.stdOut ), XmlFormatting::Newline )
231   Если ( !sectionNode.stdErr.empty() )
232     Вызывает xml.scopedElement( "system-err" ).writeText( trim( sectionNode.stdErr ), XmlFormatting::Newline )
234 Перебор — for( auto const& childNode : sectionNode.childSections )
235   Если ( className.empty() )
236     Вызывает writeSection( name, "", *childNode, testOkToFail )
237   Иначе
238     Вызывает writeSection( className, name, *childNode, testOkToFail )
```

<a id="sym-1784972"></a>

## Catch::JunitReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 241 · function

```
void Catch::JunitReporter::writeAssertions(SectionNode const & sectionNode)
```

AST · строки 241–247

```
242 Перебор — for (auto const& assertionOrBenchmark : sectionNode.assertionsAndBenchmarks)
243   Если (assertionOrBenchmark.isAssertion())
244     Вызывает writeAssertion(assertionOrBenchmark.asAssertion())
```

<a id="sym-1784973"></a>

## Catch::JunitReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.cpp, строка 249 · function

```
void Catch::JunitReporter::writeAssertion(AssertionStats const & stats)
```

AST · строки 249–308

```
250 Объявляет — AssertionResult const& result = stats.assertionResult;
251 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
253   Объявляет — std::string elementName;
254   Выбор ветви — switch( result.getResultType() )
255     Ветка ResultWas::ThrewException
256     Ветка ResultWas::FatalErrorCondition
257       Записывает в elementName значение "error"
258       Выходит из ближайшего цикла или switch — break;
259     Ветка ResultWas::ExplicitFailure
260     Ветка ResultWas::ExpressionFailed
261     Ветка ResultWas::DidntThrowException
262       Записывает в elementName значение "failure"
263       Выходит из ближайшего цикла или switch — break;
264     Ветка ResultWas::ExplicitSkip
265       Записывает в elementName значение "skipped"
266       Выходит из ближайшего цикла или switch — break;
268     Ветка ResultWas::Info
269     Ветка ResultWas::Warning
270     Ветка ResultWas::Ok
271     Ветка ResultWas::Unknown
272     Ветка ResultWas::FailureBit
273     Ветка ResultWas::Exception
274       Записывает в elementName значение "internalError"
275       Выходит из ближайшего цикла или switch — break;
278   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( elementName );
280   Вызывает xml.writeAttribute( "message"_sr, result.getExpression() )
281   Вызывает xml.writeAttribute( "type"_sr, result.getTestMacroName() )
283   Объявляет — ReusableStringStream rss;
284   Если ( result.getResultType() == ResultWas::ExplicitSkip )
285     Операция — rss << "SKIPPED\n"
286   Иначе
287     Операция — rss << "FAILED" << ":\n"
288     Если (result.hasExpression())
289       Операция — rss << "  "
290       Операция — rss << result.getExpressionInMacro()
291       Операция — rss << '\n'
293     Если (result.hasExpandedExpression())
294       Операция — rss << "with expansion:\n"
295       Операция — rss << TextFlow::Column(result.getExpandedExpression()).indent(2) << '\n'
299   Если ( result.hasMessage() )
300     Операция — rss << result.getMessage() << '\n'
301   Перебор — for( auto const& msg : stats.infoMessages )
302     Если ( msg.type == ResultWas::Info )
303       Операция — rss << msg.message << '\n'
305   Операция — rss << "at " << result.getSourceInfo()
306   Вызывает xml.writeText( rss.str(), XmlFormatting::Newline )
```

<a id="sym-1784974"></a>

## Catch::JunitReporter::JunitReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 20 · prototype

```
Catch::JunitReporter::JunitReporter(ReporterConfig && _config)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784962)

<a id="sym-1784975"></a>

## Catch::JunitReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 22 · prototype

```
std::string Catch::JunitReporter::getDescription()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784963)

<a id="sym-1784976"></a>

## Catch::JunitReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 24 · prototype

```
void Catch::JunitReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784964)

<a id="sym-1784977"></a>

## Catch::JunitReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 26 · prototype

```
void Catch::JunitReporter::testCaseStarting(TestCaseInfo const & testCaseInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784965)

<a id="sym-1784978"></a>

## Catch::JunitReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 27 · prototype

```
void Catch::JunitReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784966)

<a id="sym-1784979"></a>

## Catch::JunitReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 29 · prototype

```
void Catch::JunitReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784967)

<a id="sym-1784980"></a>

## Catch::JunitReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 31 · prototype

```
void Catch::JunitReporter::testRunEndedCumulative()
```

[Разбор связанной реализации](symbols-1785.md#sym-1784968)

<a id="sym-1784981"></a>

## Catch::JunitReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 34 · prototype

```
void Catch::JunitReporter::writeRun(TestRunNode const & testRunNode,double suiteTime)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784969)

<a id="sym-1784982"></a>

## Catch::JunitReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 36 · prototype

```
void Catch::JunitReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784970)

<a id="sym-1784983"></a>

## Catch::JunitReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 38 · prototype

```
void Catch::JunitReporter::writeSection(std::string const & className,std::string const & rootName,SectionNode const & sectionNode,bool testOkToFail)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784971)

<a id="sym-1784984"></a>

## Catch::JunitReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 43 · prototype

```
void Catch::JunitReporter::writeAssertions(SectionNode const & sectionNode)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784972)

<a id="sym-1784985"></a>

## Catch::JunitReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_junit.hpp, строка 44 · prototype

```
void Catch::JunitReporter::writeAssertion(AssertionStats const & stats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784973)

<a id="sym-1784986"></a>

## Catch::MultiReporter::updatePreferences

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 17 · function

```
void Catch::MultiReporter::updatePreferences(IEventListener const & reporterish)
```

AST · строки 17–24

```
18 Обновляет m_preferences.shouldRedirectStdOut операцией |= с reporterish.getPreferences().shouldRedirectStdOut
20 Обновляет m_preferences.shouldReportAllAssertions операцией |= с reporterish.getPreferences().shouldReportAllAssertions
22 Обновляет m_preferences.shouldReportAllAssertionStarts операцией |= с reporterish.getPreferences().shouldReportAllAssertionStarts
```

<a id="sym-1784987"></a>

## Catch::MultiReporter::addListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 26 · function

```
void Catch::MultiReporter::addListener(IEventListenerPtr && listener)
```

AST · строки 26–30

```
27 Вызывает updatePreferences(*listener)
28 Вызывает m_reporterLikes.insert(m_reporterLikes.begin() + m_insertedListeners, CATCH_MOVE(listener) )
29 Операция — ++m_insertedListeners
```

<a id="sym-1784988"></a>

## Catch::MultiReporter::addReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 32 · function

```
void Catch::MultiReporter::addReporter(IEventListenerPtr && reporter)
```

AST · строки 32–45

```
33 Вызывает updatePreferences(*reporter)
40 Обновляет m_haveNoncapturingReporters операцией |= с !reporter->getPreferences().shouldRedirectStdOut
44 Вызывает m_reporterLikes.push_back( CATCH_MOVE( reporter ) )
```

<a id="sym-1784989"></a>

## Catch::MultiReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 47 · function

```
void Catch::MultiReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 47–51

```
48 Перебор — for ( auto& reporterish : m_reporterLikes )
49   Вызывает reporterish->noMatchingTestCases( unmatchedSpec )
```

<a id="sym-1784990"></a>

## Catch::MultiReporter::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 53 · function

```
void Catch::MultiReporter::fatalErrorEncountered(StringRef error)
```

AST · строки 53–57

```
54 Перебор — for ( auto& reporterish : m_reporterLikes )
55   Вызывает reporterish->fatalErrorEncountered( error )
```

<a id="sym-1784991"></a>

## Catch::MultiReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 59 · function

```
void Catch::MultiReporter::reportInvalidTestSpec(StringRef arg)
```

AST · строки 59–63

```
60 Перебор — for ( auto& reporterish : m_reporterLikes )
61   Вызывает reporterish->reportInvalidTestSpec( arg )
```

<a id="sym-1784992"></a>

## Catch::MultiReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 65 · function

```
void Catch::MultiReporter::benchmarkPreparing(StringRef name)
```

AST · строки 65–69

```
66 Перебор — for (auto& reporterish : m_reporterLikes)
67   Вызывает reporterish->benchmarkPreparing(name)
```

<a id="sym-1784993"></a>

## Catch::MultiReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 70 · function

```
void Catch::MultiReporter::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

AST · строки 70–74

```
71 Перебор — for ( auto& reporterish : m_reporterLikes )
72   Вызывает reporterish->benchmarkStarting( benchmarkInfo )
```

<a id="sym-1784994"></a>

## Catch::MultiReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 75 · function

```
void Catch::MultiReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 75–79

```
76 Перебор — for ( auto& reporterish : m_reporterLikes )
77   Вызывает reporterish->benchmarkEnded( benchmarkStats )
```

<a id="sym-1784995"></a>

## Catch::MultiReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 81 · function

```
void Catch::MultiReporter::benchmarkFailed(StringRef error)
```

AST · строки 81–85

```
82 Перебор — for (auto& reporterish : m_reporterLikes)
83   Вызывает reporterish->benchmarkFailed(error)
```

<a id="sym-1784996"></a>

## Catch::MultiReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 87 · function

```
void Catch::MultiReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

AST · строки 87–91

```
88 Перебор — for ( auto& reporterish : m_reporterLikes )
89   Вызывает reporterish->testRunStarting( testRunInfo )
```

<a id="sym-1784997"></a>

## Catch::MultiReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 93 · function

```
void Catch::MultiReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 93–97

```
94 Перебор — for ( auto& reporterish : m_reporterLikes )
95   Вызывает reporterish->testCaseStarting( testInfo )
```

<a id="sym-1784998"></a>

## Catch::MultiReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 100 · function

```
void Catch::MultiReporter::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

AST · строки 100–105

```
102 Перебор — for ( auto& reporterish : m_reporterLikes )
103   Вызывает reporterish->testCasePartialStarting( testInfo, partNumber )
```

<a id="sym-1784999"></a>

## Catch::MultiReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 107 · function

```
void Catch::MultiReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 107–111

```
108 Перебор — for ( auto& reporterish : m_reporterLikes )
109   Вызывает reporterish->sectionStarting( sectionInfo )
```

<a id="sym-1785000"></a>

## Catch::MultiReporter::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 113 · function

```
void Catch::MultiReporter::assertionStarting(AssertionInfo const & assertionInfo)
```

AST · строки 113–117

```
114 Перебор — for ( auto& reporterish : m_reporterLikes )
115   Вызывает reporterish->assertionStarting( assertionInfo )
```

