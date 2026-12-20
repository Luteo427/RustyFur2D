# Записи 1785001–1786000

[По модулям](README.md) · [Предыдущий том](symbols-1785.md) · [Следующий том](symbols-1787.md)

<a id="sym-1785001"></a>

## Catch::MultiReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 119 · function

```
void Catch::MultiReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 119–130

```
120 Объявляет — const bool reportByDefault = assertionStats.assertionResult.getResultType() != ResultWas::Ok || m_config->includeSuccessfulResults();
124 Перебор — for ( auto & reporterish : m_reporterLikes )
125   Если ( reportByDefault || reporterish->getPreferences().shouldReportAllAssertions )
127     Вызывает reporterish->assertionEnded( assertionStats )
```

<a id="sym-1785002"></a>

## Catch::MultiReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 132 · function

```
void Catch::MultiReporter::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 132–136

```
133 Перебор — for ( auto& reporterish : m_reporterLikes )
134   Вызывает reporterish->sectionEnded( sectionStats )
```

<a id="sym-1785003"></a>

## Catch::MultiReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 138 · function

```
void Catch::MultiReporter::testCasePartialEnded(TestCaseStats const & testStats,uint64_t partNumber)
```

AST · строки 138–153

```
140 Если ( m_preferences.shouldRedirectStdOut && m_haveNoncapturingReporters )
142   Если ( !testStats.stdOut.empty() )
143     Операция — Catch::cout() << testStats.stdOut << std::flush
145   Если ( !testStats.stdErr.empty() )
146     Операция — Catch::cerr() << testStats.stdErr << std::flush
150 Перебор — for ( auto& reporterish : m_reporterLikes )
151   Вызывает reporterish->testCasePartialEnded( testStats, partNumber )
```

<a id="sym-1785004"></a>

## Catch::MultiReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 155 · function

```
void Catch::MultiReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 155–159

```
156 Перебор — for ( auto& reporterish : m_reporterLikes )
157   Вызывает reporterish->testCaseEnded( testCaseStats )
```

<a id="sym-1785005"></a>

## Catch::MultiReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 161 · function

```
void Catch::MultiReporter::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 161–165

```
162 Перебор — for ( auto& reporterish : m_reporterLikes )
163   Вызывает reporterish->testRunEnded( testRunStats )
```

<a id="sym-1785006"></a>

## Catch::MultiReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 168 · function

```
void Catch::MultiReporter::skipTest(TestCaseInfo const & testInfo)
```

AST · строки 168–172

```
169 Перебор — for ( auto& reporterish : m_reporterLikes )
170   Вызывает reporterish->skipTest( testInfo )
```

<a id="sym-1785007"></a>

## Catch::MultiReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 174 · function

```
void Catch::MultiReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 174–178

```
175 Перебор — for (auto& reporterish : m_reporterLikes)
176   Вызывает reporterish->listReporters(descriptions)
```

<a id="sym-1785008"></a>

## Catch::MultiReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 180 · function

```
void Catch::MultiReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 180–185

```
182 Перебор — for ( auto& reporterish : m_reporterLikes )
183   Вызывает reporterish->listListeners( descriptions )
```

<a id="sym-1785009"></a>

## Catch::MultiReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 187 · function

```
void Catch::MultiReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 187–191

```
188 Перебор — for (auto& reporterish : m_reporterLikes)
189   Вызывает reporterish->listTests(tests)
```

<a id="sym-1785010"></a>

## Catch::MultiReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.cpp, строка 193 · function

```
void Catch::MultiReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 193–197

```
194 Перебор — for (auto& reporterish : m_reporterLikes)
195   Вызывает reporterish->listTags(tags)
```

<a id="sym-1785011"></a>

## Catch::MultiReporter::updatePreferences

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 29 · prototype

```
void Catch::MultiReporter::updatePreferences(IEventListener const & reporterish)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784986)

<a id="sym-1785012"></a>

## Catch::MultiReporter::MultiReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 32 · function

```
Catch::MultiReporter::MultiReporter(IConfig const * config)
```

AST · строки 32–35

```
32 Инициализирует — : IEventListener( config )
34 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1785013"></a>

## Catch::MultiReporter::addListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 39 · prototype

```
void Catch::MultiReporter::addListener(IEventListenerPtr && listener)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784987)

<a id="sym-1785014"></a>

## Catch::MultiReporter::addReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 40 · prototype

```
void Catch::MultiReporter::addReporter(IEventListenerPtr && reporter)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784988)

<a id="sym-1785015"></a>

## Catch::MultiReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 44 · prototype

```
void Catch::MultiReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784989)

<a id="sym-1785016"></a>

## Catch::MultiReporter::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 45 · prototype

```
void Catch::MultiReporter::fatalErrorEncountered(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784990)

<a id="sym-1785017"></a>

## Catch::MultiReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 46 · prototype

```
void Catch::MultiReporter::reportInvalidTestSpec(StringRef arg)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784991)

<a id="sym-1785018"></a>

## Catch::MultiReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 48 · prototype

```
void Catch::MultiReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784992)

<a id="sym-1785019"></a>

## Catch::MultiReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 49 · prototype

```
void Catch::MultiReporter::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784993)

<a id="sym-1785020"></a>

## Catch::MultiReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 50 · prototype

```
void Catch::MultiReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784994)

<a id="sym-1785021"></a>

## Catch::MultiReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 51 · prototype

```
void Catch::MultiReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784995)

<a id="sym-1785022"></a>

## Catch::MultiReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 53 · prototype

```
void Catch::MultiReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784996)

<a id="sym-1785023"></a>

## Catch::MultiReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 54 · prototype

```
void Catch::MultiReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784997)

<a id="sym-1785024"></a>

## Catch::MultiReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 55 · prototype

```
void Catch::MultiReporter::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784998)

<a id="sym-1785025"></a>

## Catch::MultiReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 56 · prototype

```
void Catch::MultiReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1784999)

<a id="sym-1785026"></a>

## Catch::MultiReporter::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 57 · prototype

```
void Catch::MultiReporter::assertionStarting(AssertionInfo const & assertionInfo)
```

[Разбор связанной реализации](symbols-1785.md#sym-1785000)

<a id="sym-1785027"></a>

## Catch::MultiReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 59 · prototype

```
void Catch::MultiReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785001)

<a id="sym-1785028"></a>

## Catch::MultiReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 60 · prototype

```
void Catch::MultiReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785002)

<a id="sym-1785029"></a>

## Catch::MultiReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 61 · prototype

```
void Catch::MultiReporter::testCasePartialEnded(TestCaseStats const & testStats,uint64_t partNumber)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785003)

<a id="sym-1785030"></a>

## Catch::MultiReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 62 · prototype

```
void Catch::MultiReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785004)

<a id="sym-1785031"></a>

## Catch::MultiReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 63 · prototype

```
void Catch::MultiReporter::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785005)

<a id="sym-1785032"></a>

## Catch::MultiReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 65 · prototype

```
void Catch::MultiReporter::skipTest(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785006)

<a id="sym-1785033"></a>

## Catch::MultiReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 67 · prototype

```
void Catch::MultiReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785007)

<a id="sym-1785034"></a>

## Catch::MultiReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 68 · prototype

```
void Catch::MultiReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785008)

<a id="sym-1785035"></a>

## Catch::MultiReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 69 · prototype

```
void Catch::MultiReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785009)

<a id="sym-1785036"></a>

## Catch::MultiReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_multi.hpp, строка 70 · prototype

```
void Catch::MultiReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785010)

<a id="sym-1785037"></a>

## Catch::Detail::registerReporterImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.cpp, строка 17 · function

```
void Catch::Detail::registerReporterImpl(std::string const & name,IReporterFactoryPtr reporterPtr)
```

AST с фрагментами · строки 17–28

```
19 Операция — CATCH_TRY { getMutableRegistryHub().registerReporter( name, CATCH_MOVE( reporterPtr ) )
```

<a id="sym-1785038"></a>

## Catch::Detail::registerListenerImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.cpp, строка 30 · function

```
void Catch::Detail::registerListenerImpl(Detail::unique_ptr<EventListenerFactory> listenerFactory)
```

AST · строки 30–32

```
31 Вызывает getMutableRegistryHub().registerListener( CATCH_MOVE(listenerFactory) )
```

<a id="sym-1785039"></a>

## Catch::Detail::registerReporterImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 35 · prototype

```
void Catch::Detail::registerReporterImpl(std::string const & name,IReporterFactoryPtr reporterPtr)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785037)

Комментарий исходника

```
! Indirection for reporter registration, so that the error handling is
! independent on the reporter's concrete type
```

<a id="sym-1785040"></a>

## Catch::Detail::registerListenerImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 38 · prototype

```
void Catch::Detail::registerListenerImpl(Detail::unique_ptr<EventListenerFactory> listenerFactory)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785038)

Комментарий исходника

```
! Actually registers the factory, independent on listener's concrete type
```

<a id="sym-1785041"></a>

## Catch::ReporterFactory::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 47 · function

```
IEventListenerPtr Catch::ReporterFactory::create(ReporterConfig && config) const
```

AST · строки 47–49

```
48 Возвращает Detail::make_unique<T>( CATCH_MOVE(config) )
```

<a id="sym-1785042"></a>

## Catch::ReporterFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 51 · function

```
std::string Catch::ReporterFactory::getDescription() const
```

Возвращает результат T::getDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–53

```
52 Возвращает T::getDescription()
```

<a id="sym-1785043"></a>

## Catch::ReporterRegistrar::ReporterRegistrar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 60 · function

```
Catch::ReporterRegistrar::ReporterRegistrar(std::string const & name)
```

AST · строки 60–63

```
61 Вызывает registerReporterImpl( name, Detail::make_unique<ReporterFactory<T>>() )
```

<a id="sym-1785044"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 72 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl(std::true_type) const
```

Возвращает результат T::getDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает T::getDescription()
```

<a id="sym-1785045"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 76 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescriptionImpl(std::false_type) const
```

AST · строки 76–78

```
77 Возвращает "(No description provided)"
```

<a id="sym-1785046"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::TypedListenerFactory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 81 · function

```
Catch::ListenerRegistrar::TypedListenerFactory::TypedListenerFactory(StringRef listenerName)
```

AST · строки 81–82

```
81 Инициализирует — : m_listenerName( listenerName )
82 Пустое тело функции.
```

<a id="sym-1785047"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 84 · function

```
IEventListenerPtr Catch::ListenerRegistrar::TypedListenerFactory::create(IConfig const * config) const
```

AST · строки 84–86

```
85 Возвращает Detail::make_unique<T>( config )
```

<a id="sym-1785048"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 88 · function

```
StringRef Catch::ListenerRegistrar::TypedListenerFactory::getName() const
```

AST · строки 88–90

```
89 Возвращает m_listenerName
```

<a id="sym-1785049"></a>

## Catch::ListenerRegistrar::TypedListenerFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 92 · function

```
std::string Catch::ListenerRegistrar::TypedListenerFactory::getDescription() const
```

Возвращает результат getDescriptionImpl с аргументами  Detail::has_description<T>{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает getDescriptionImpl( Detail::has_description<T>{} )
```

<a id="sym-1785050"></a>

## Catch::ListenerRegistrar::ListenerRegistrar

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_registrars.hpp, строка 98 · function

```
Catch::ListenerRegistrar::ListenerRegistrar(StringRef listenerName)
```

AST · строки 98–100

```
99 Вызывает registerListenerImpl( Detail::make_unique<TypedListenerFactory>(listenerName) )
```

<a id="sym-1785051"></a>

## Catch::__anon4ed1a8ee0111::createMetadataString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 22 · function

```
std::string Catch::__anon4ed1a8ee0111::createMetadataString(IConfig const & config)
```

AST · строки 22–31

```
23 Объявляет — ReusableStringStream sstr;
24 Если ( config.testSpec().hasFilters() )
25   Операция — sstr << "filters='" << config.testSpec() << "' "
29 Операция — sstr << "rng-seed=" << config.rngSeed()
30 Возвращает sstr.str()
```

<a id="sym-1785052"></a>

## Catch::SonarQubeReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 34 · function

```
void Catch::SonarQubeReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

AST · строки 34–40

```
35 Вызывает CumulativeReporterBase::testRunStarting(testRunInfo)
37 Вызывает xml.writeComment( createMetadataString( *m_config ) )
38 Вызывает xml.startElement("testExecutions")
39 Вызывает xml.writeAttribute("version"_sr, '1')
```

<a id="sym-1785053"></a>

## Catch::SonarQubeReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 42 · function

```
void Catch::SonarQubeReporter::writeRun(TestRunNode const & runNode)
```

AST · строки 42–53

```
43 Объявляет — std::map<StringRef, std::vector<TestCaseNode const*>> testsPerFile;
45 Перебор — for ( auto const& child : runNode.children )
46   Вызывает testsPerFile[child->value.testInfo->lineInfo.file].push_back( child.get() )
50 Перебор — for ( auto const& kv : testsPerFile )
51   Вызывает writeTestFile( kv.first, kv.second )
```

<a id="sym-1785054"></a>

## Catch::SonarQubeReporter::writeTestFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 55 · function

```
void Catch::SonarQubeReporter::writeTestFile(StringRef filename,std::vector<TestCaseNode const * > const & testCaseNodes)
```

AST · строки 55–61

```
56 Объявляет — XmlWriter::ScopedElement e = xml.scopedElement("file");
57 Вызывает xml.writeAttribute("path"_sr, filename)
59 Перебор — for (auto const& child : testCaseNodes)
60   Вызывает writeTestCase(*child)
```

<a id="sym-1785055"></a>

## Catch::SonarQubeReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 63 · function

```
void Catch::SonarQubeReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

AST · строки 63–69

```
66 Вызывает assert(testCaseNode.children.size() == 1)
67 Объявляет — SectionNode const& rootSection = *testCaseNode.children.front();
68 Вызывает writeSection("", rootSection, testCaseNode.value.testInfo->okToFail())
```

<a id="sym-1785056"></a>

## Catch::SonarQubeReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 71 · function

```
void Catch::SonarQubeReporter::writeSection(std::string const & rootName,SectionNode const & sectionNode,bool okToFail)
```

AST · строки 71–88

```
72 Объявляет — std::string name = trim(sectionNode.stats.sectionInfo.name);
73 Если (!rootName.empty())
74   Записывает в name значение rootName + '/' + name
76 Если ( sectionNode.stats.assertions.total() > 0 || !sectionNode.stdOut.empty() || !sectionNode.stdErr.empty() )
79   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement("testCase");
80   Вызывает xml.writeAttribute("name"_sr, name)
81   Вызывает xml.writeAttribute("duration"_sr, static_cast<long>(sectionNode.stats.durationInSeconds * 1000))
83   Вызывает writeAssertions(sectionNode, okToFail)
86 Перебор — for (auto const& childNode : sectionNode.childSections)
87   Вызывает writeSection(name, *childNode, okToFail)
```

<a id="sym-1785057"></a>

## Catch::SonarQubeReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 90 · function

```
void Catch::SonarQubeReporter::writeAssertions(SectionNode const & sectionNode,bool okToFail)
```

AST · строки 90–96

```
91 Перебор — for (auto const& assertionOrBenchmark : sectionNode.assertionsAndBenchmarks)
92   Если (assertionOrBenchmark.isAssertion())
93     Вызывает writeAssertion(assertionOrBenchmark.asAssertion(), okToFail)
```

<a id="sym-1785058"></a>

## Catch::SonarQubeReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.cpp, строка 98 · function

```
void Catch::SonarQubeReporter::writeAssertion(AssertionStats const & stats,bool okToFail)
```

AST · строки 98–160

```
99 Объявляет — AssertionResult const& result = stats.assertionResult;
100 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
102   Объявляет — std::string elementName;
103   Если (okToFail)
104     Записывает в elementName значение "skipped"
105   Иначе
106     Выбор ветви — switch (result.getResultType())
107       Ветка ResultWas::ThrewException
108       Ветка ResultWas::FatalErrorCondition
109         Записывает в elementName значение "error"
110         Выходит из ближайшего цикла или switch — break;
111       Ветка ResultWas::ExplicitFailure
112       Ветка ResultWas::ExpressionFailed
113       Ветка ResultWas::DidntThrowException
114         Записывает в elementName значение "failure"
115         Выходит из ближайшего цикла или switch — break;
116       Ветка ResultWas::ExplicitSkip
117         Записывает в elementName значение "skipped"
118         Выходит из ближайшего цикла или switch — break;
120       Ветка ResultWas::Info
121       Ветка ResultWas::Warning
122       Ветка ResultWas::Ok
123       Ветка ResultWas::Unknown
124       Ветка ResultWas::FailureBit
125       Ветка ResultWas::Exception
126         Записывает в elementName значение "internalError"
127         Выходит из ближайшего цикла или switch — break;
131   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement(elementName);
133   Объявляет — ReusableStringStream messageRss;
134   Операция — messageRss << result.getTestMacroName() << '(' << result.getExpression() << ')'
135   Вызывает xml.writeAttribute("message"_sr, messageRss.str())
137   Объявляет — ReusableStringStream textRss;
138   Если ( result.getResultType() == ResultWas::ExplicitSkip )
139     Операция — textRss << "SKIPPED\n"
140   Иначе
141     Операция — textRss << "FAILED:\n"
142     Если (result.hasExpression())
143       Операция — textRss << '\t' << result.getExpressionInMacro() << '\n'
145     Если (result.hasExpandedExpression())
146       Операция — textRss << "with expansion:\n\t" << result.getExpandedExpression() << '\n'
150   Если (result.hasMessage())
151     Операция — textRss << result.getMessage() << '\n'
153   Перебор — for (auto const& msg : stats.infoMessages)
154     Если (msg.type == ResultWas::Info)
155       Операция — textRss << msg.message << '\n'
157   Операция — textRss << "at " << result.getSourceInfo()
158   Вызывает xml.writeText(textRss.str(), XmlFormatting::Newline)
```

<a id="sym-1785059"></a>

## Catch::SonarQubeReporter::SonarQubeReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 20 · function

```
Catch::SonarQubeReporter::SonarQubeReporter(ReporterConfig && config)
```

AST · строки 20–27

```
21 Инициализирует — : CumulativeReporterBase(CATCH_MOVE(config)) , xml(m_stream)
23 Записывает в m_preferences.shouldRedirectStdOut значение true
24 Записывает в m_preferences.shouldReportAllAssertions значение false
25 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
26 Записывает в m_shouldStoreSuccesfulAssertions значение false
```

<a id="sym-1785060"></a>

## Catch::SonarQubeReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 29 · function

```
std::string Catch::SonarQubeReporter::getDescription()
```

AST · строки 29–32

```
30 Объявляет — using namespace std::string_literals;
31 Возвращает "Reports test results in the Generic Test Data SonarQube XML format"s
```

<a id="sym-1785061"></a>

## Catch::SonarQubeReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 34 · prototype

```
void Catch::SonarQubeReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785052)

<a id="sym-1785062"></a>

## Catch::SonarQubeReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 36 · function

```
void Catch::SonarQubeReporter::testRunEndedCumulative()
```

AST · строки 36–39

```
37 Вызывает writeRun( *m_testRun )
38 Вызывает xml.endElement()
```

<a id="sym-1785063"></a>

## Catch::SonarQubeReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 41 · prototype

```
void Catch::SonarQubeReporter::writeRun(TestRunNode const & runNode)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785053)

<a id="sym-1785064"></a>

## Catch::SonarQubeReporter::writeTestFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 43 · prototype

```
void Catch::SonarQubeReporter::writeTestFile(StringRef filename,std::vector<TestCaseNode const * > const & testCaseNodes)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785054)

<a id="sym-1785065"></a>

## Catch::SonarQubeReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 45 · prototype

```
void Catch::SonarQubeReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785055)

<a id="sym-1785066"></a>

## Catch::SonarQubeReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 47 · prototype

```
void Catch::SonarQubeReporter::writeSection(std::string const & rootName,SectionNode const & sectionNode,bool okToFail)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785056)

<a id="sym-1785067"></a>

## Catch::SonarQubeReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 49 · prototype

```
void Catch::SonarQubeReporter::writeAssertions(SectionNode const & sectionNode,bool okToFail)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785057)

<a id="sym-1785068"></a>

## Catch::SonarQubeReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_sonarqube.hpp, строка 51 · prototype

```
void Catch::SonarQubeReporter::writeAssertion(AssertionStats const & stats,bool okToFail)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785058)

<a id="sym-1785069"></a>

## Catch::StreamingReporterBase::~StreamingReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.cpp, строка 12 · prototype

```
Catch::StreamingReporterBase::~StreamingReporterBase()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785070"></a>

## Catch::StreamingReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.cpp, строка 15 · function

```
void Catch::StreamingReporterBase::testRunStarting(TestRunInfo const & _testRunInfo)
```

Выполняет присваивание currentTestRunInfo из _testRunInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–17

```
16 Записывает в currentTestRunInfo значение _testRunInfo
```

<a id="sym-1785071"></a>

## Catch::StreamingReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.cpp, строка 19 · function

```
void Catch::StreamingReporterBase::testRunEnded(TestRunStats const &)
```

Выполняет присваивание currentTestCaseInfo из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–21

```
20 Записывает в currentTestCaseInfo значение nullptr
```

<a id="sym-1785072"></a>

## Catch::StreamingReporterBase::StreamingReporterBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 22 · function

```
Catch::StreamingReporterBase::StreamingReporterBase(ReporterConfig && _config)
```

AST · строки 22–24

```
22 Инициализирует — : ReporterBase(CATCH_MOVE(_config))
24 Пустое тело функции.
```

<a id="sym-1785073"></a>

## Catch::StreamingReporterBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 27 · function

```
void Catch::StreamingReporterBase::benchmarkPreparing(StringRef)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1785074"></a>

## Catch::StreamingReporterBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 28 · function

```
void Catch::StreamingReporterBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1785075"></a>

## Catch::StreamingReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 29 · function

```
void Catch::StreamingReporterBase::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1785076"></a>

## Catch::StreamingReporterBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 30 · function

```
void Catch::StreamingReporterBase::benchmarkFailed(StringRef)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1785077"></a>

## Catch::StreamingReporterBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 32 · function

```
void Catch::StreamingReporterBase::fatalErrorEncountered(StringRef)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1785078"></a>

## Catch::StreamingReporterBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 33 · function

```
void Catch::StreamingReporterBase::noMatchingTestCases(StringRef)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1785079"></a>

## Catch::StreamingReporterBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 34 · function

```
void Catch::StreamingReporterBase::reportInvalidTestSpec(StringRef)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1785080"></a>

## Catch::StreamingReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 36 · prototype

```
void Catch::StreamingReporterBase::testRunStarting(TestRunInfo const & _testRunInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785070)

<a id="sym-1785081"></a>

## Catch::StreamingReporterBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 38 · function

```
void Catch::StreamingReporterBase::testCaseStarting(TestCaseInfo const & _testInfo)
```

AST · строки 38–40

```
39 Записывает в currentTestCaseInfo значение &_testInfo
```

<a id="sym-1785082"></a>

## Catch::StreamingReporterBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 41 · function

```
void Catch::StreamingReporterBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1785083"></a>

## Catch::StreamingReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 42 · function

```
void Catch::StreamingReporterBase::sectionStarting(SectionInfo const & _sectionInfo)
```

Передаёт управление m_sectionStack.push_back с аргументами _sectionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает m_sectionStack.push_back(_sectionInfo)
```

<a id="sym-1785084"></a>

## Catch::StreamingReporterBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 46 · function

```
void Catch::StreamingReporterBase::assertionStarting(AssertionInfo const &)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1785085"></a>

## Catch::StreamingReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 47 · function

```
void Catch::StreamingReporterBase::assertionEnded(AssertionStats const &)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1785086"></a>

## Catch::StreamingReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 49 · function

```
void Catch::StreamingReporterBase::sectionEnded(SectionStats const &)
```

Передаёт управление m_sectionStack.pop_back без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–51

```
50 Вызывает m_sectionStack.pop_back()
```

<a id="sym-1785087"></a>

## Catch::StreamingReporterBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 52 · function

```
void Catch::StreamingReporterBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1785088"></a>

## Catch::StreamingReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 53 · function

```
void Catch::StreamingReporterBase::testCaseEnded(TestCaseStats const &)
```

Выполняет присваивание currentTestCaseInfo из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–55

```
54 Записывает в currentTestCaseInfo значение nullptr
```

<a id="sym-1785089"></a>

## Catch::StreamingReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 56 · prototype

```
void Catch::StreamingReporterBase::testRunEnded(TestRunStats const &)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785071)

<a id="sym-1785090"></a>

## Catch::StreamingReporterBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_streaming_base.hpp, строка 58 · function

```
void Catch::StreamingReporterBase::skipTest(TestCaseInfo const &)
```

AST · строки 58–61

```
58 Пустое тело функции.
```

<a id="sym-1785091"></a>

## Catch::__anone18200230111::TapAssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 30 · prototype

```
TapAssertionPrinter & Catch::__anone18200230111::TapAssertionPrinter::operator =(TapAssertionPrinter const &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1785092"></a>

## Catch::__anone18200230111::TapAssertionPrinter::TapAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 31 · prototype

```
Catch::__anone18200230111::TapAssertionPrinter::TapAssertionPrinter(TapAssertionPrinter const &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1785093"></a>

## Catch::__anone18200230111::TapAssertionPrinter::TapAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 32 · function

```
Catch::__anone18200230111::TapAssertionPrinter::TapAssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,std::size_t _counter,ColourImpl * colour_)
```

AST · строки 32–39

```
33 Инициализирует — : stream(_stream) , result(_stats.assertionResult) , messages(_stats.infoMessages) , itMessage(_stats.infoMessages.begin()) , printInfoMessages(true) , counter(_counter) , colourImpl( colour_ )
39 Пустое тело функции.
```

<a id="sym-1785094"></a>

## Catch::__anone18200230111::TapAssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 41 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::print()
```

AST · строки 41–115

```
42 Записывает в itMessage значение messages.begin()
44 Выбор ветви — switch (result.getResultType())
45   Ветка ResultWas::Ok
46     Вызывает printResultType(tapPassedString)
47     Вызывает printOriginalExpression()
48     Вызывает printReconstructedExpression()
49     Если (!result.hasExpression())
50       Вызывает printRemainingMessages(Colour::None)
51     Иначе
52       Вызывает printRemainingMessages()
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ResultWas::ExpressionFailed
55     Если (result.isOk())
56       Вызывает printResultType(tapPassedString)
57     Иначе
58       Вызывает printResultType(tapFailedString)
60     Вызывает printOriginalExpression()
61     Вызывает printReconstructedExpression()
62     Если (result.isOk())
63       Вызывает printIssue(" # TODO")
65     Вызывает printRemainingMessages()
66     Выходит из ближайшего цикла или switch — break;
67   Ветка ResultWas::ThrewException
68     Вызывает printResultType(tapFailedString)
69     Вызывает printIssue("unexpected exception with message:"_sr)
70     Вызывает printMessage()
71     Вызывает printExpressionWas()
72     Вызывает printRemainingMessages()
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ResultWas::FatalErrorCondition
75     Вызывает printResultType(tapFailedString)
76     Вызывает printIssue("fatal error condition with message:"_sr)
77     Вызывает printMessage()
78     Вызывает printExpressionWas()
79     Вызывает printRemainingMessages()
80     Выходит из ближайшего цикла или switch — break;
81   Ветка ResultWas::DidntThrowException
82     Вызывает printResultType(tapFailedString)
83     Вызывает printIssue("expected exception, got none"_sr)
84     Вызывает printExpressionWas()
85     Вызывает printRemainingMessages()
86     Выходит из ближайшего цикла или switch — break;
87   Ветка ResultWas::Info
88     Вызывает printResultType("info"_sr)
89     Вызывает printMessage()
90     Вызывает printRemainingMessages()
91     Выходит из ближайшего цикла или switch — break;
92   Ветка ResultWas::Warning
93     Вызывает printResultType("warning"_sr)
94     Вызывает printMessage()
95     Вызывает printRemainingMessages()
96     Выходит из ближайшего цикла или switch — break;
97   Ветка ResultWas::ExplicitFailure
98     Вызывает printResultType(tapFailedString)
99     Вызывает printIssue("explicitly"_sr)
100     Вызывает printRemainingMessages(Colour::None)
101     Выходит из ближайшего цикла или switch — break;
102   Ветка ResultWas::ExplicitSkip
103     Вызывает printResultType(tapPassedString)
104     Вызывает printIssue(" # SKIP"_sr)
105     Вызывает printMessage()
106     Вызывает printRemainingMessages()
107     Выходит из ближайшего цикла или switch — break;
109   Ветка ResultWas::Unknown
110   Ветка ResultWas::FailureBit
111   Ветка ResultWas::Exception
112     Вызывает printResultType("** internal error **"_sr)
113     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1785095"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 118 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printResultType(StringRef passOrFail) const
```

AST · строки 118–122

```
119 Если (!passOrFail.empty())
120   Операция — stream << passOrFail << ' ' << counter << " -"
```

<a id="sym-1785096"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printIssue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 124 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printIssue(StringRef issue) const
```

AST · строки 124–126

```
125 Операция — stream << ' ' << issue
```

<a id="sym-1785097"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printExpressionWas

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 128 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printExpressionWas()
```

AST · строки 128–135

```
129 Если (result.hasExpression())
130   Операция — stream << ';'
131   Операция — stream << colourImpl->guardColour( tapDimColour ) << " expression was:"
133   Вызывает printOriginalExpression()
```

<a id="sym-1785098"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 137 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printOriginalExpression() const
```

AST · строки 137–141

```
138 Если (result.hasExpression())
139   Операция — stream << ' ' << result.getExpression()
```

<a id="sym-1785099"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 143 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printReconstructedExpression() const
```

AST · строки 143–151

```
144 Если (result.hasExpandedExpression())
145   Операция — stream << colourImpl->guardColour( tapDimColour ) << " for: "
147   Объявляет — std::string expr = result.getExpandedExpression();
148   Вызывает std::replace(expr.begin(), expr.end(), '\n', ' ')
149   Операция — stream << expr
```

<a id="sym-1785100"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 153 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printMessage()
```

AST · строки 153–158

```
154 Если (itMessage != messages.end())
155   Операция — stream << " '" << itMessage->message << '\''
156   Операция — ++itMessage
```

<a id="sym-1785101"></a>

## Catch::__anone18200230111::TapAssertionPrinter::printRemainingMessages

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 160 · function

```
void Catch::__anone18200230111::TapAssertionPrinter::printRemainingMessages(Colour::Code colour=tapDimColour)
```

AST · строки 160–181

```
161 Если (itMessage == messages.end())
162   Завершает вызов без значения
166 Объявляет — std::vector<MessageInfo>::const_iterator itEnd = messages.end();
167 Объявляет — const std::size_t N = static_cast<std::size_t>(itEnd - itMessage);
169 Операция — stream << colourImpl->guardColour( colour ) << " with " << pluralise( N, "message"_sr ) << ':'
172 Цикл — for (; itMessage != itEnd; )
174   Если (printInfoMessages || itMessage->type != ResultWas::Info)
175     Операция — stream << " '" << itMessage->message << '\''
176     Если (++itMessage != itEnd)
177       Операция — stream << colourImpl->guardColour(tapDimColour) << " and"
```

<a id="sym-1785102"></a>

## Catch::TAPReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 195 · function

```
void Catch::TAPReporter::testRunStarting(TestRunInfo const &)
```

AST · строки 195–201

```
196 Если ( m_config->testSpec().hasFilters() )
197   Операция — m_stream << "# filters: " << m_config->testSpec() << '\n'
199 Операция — m_stream << "# rng-seed: " << m_config->rngSeed() << '\n' << std::flush
```

<a id="sym-1785103"></a>

## Catch::TAPReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 203 · function

```
void Catch::TAPReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 203–205

```
204 Операция — m_stream << "# No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1785104"></a>

## Catch::TAPReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 207 · function

```
void Catch::TAPReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 207–215

```
208 Операция — ++counter
210 Операция — m_stream << "# " << currentTestCaseInfo->name << '\n'
211 Объявляет — TapAssertionPrinter printer(m_stream, _assertionStats, counter, m_colour.get());
212 Вызывает printer.print()
214 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1785105"></a>

## Catch::TAPReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.cpp, строка 217 · function

```
void Catch::TAPReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 217–224

```
218 Операция — m_stream << "1.." << _testRunStats.totals.assertions.total()
219 Если (_testRunStats.totals.testCases.total() == 0)
220   Операция — m_stream << " # Skipped: No tests ran."
222 Операция — m_stream << "\n\n" << std::flush
223 Вызывает StreamingReporterBase::testRunEnded(_testRunStats)
```

<a id="sym-1785106"></a>

## Catch::TAPReporter::TAPReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 18 · function

```
Catch::TAPReporter::TAPReporter(ReporterConfig && config)
```

AST · строки 18–22

```
18 Инициализирует — : StreamingReporterBase( CATCH_MOVE(config) )
20 Записывает в m_preferences.shouldReportAllAssertions значение true
21 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1785107"></a>

## Catch::TAPReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 24 · function

```
std::string Catch::TAPReporter::getDescription()
```

AST · строки 24–27

```
25 Объявляет — using namespace std::string_literals;
26 Возвращает "Reports test results in TAP format, suitable for test harnesses"s
```

<a id="sym-1785108"></a>

## Catch::TAPReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 29 · prototype

```
void Catch::TAPReporter::testRunStarting(TestRunInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785102)

<a id="sym-1785109"></a>

## Catch::TAPReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 31 · prototype

```
void Catch::TAPReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785103)

<a id="sym-1785110"></a>

## Catch::TAPReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 33 · prototype

```
void Catch::TAPReporter::assertionEnded(AssertionStats const & _assertionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785104)

<a id="sym-1785111"></a>

## Catch::TAPReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_tap.hpp, строка 35 · prototype

```
void Catch::TAPReporter::testRunEnded(TestRunStats const & _testRunStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785105)

<a id="sym-1785112"></a>

## Catch::__anonef002cfe0111::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 24 · function

```
void Catch::__anonef002cfe0111::printHeaderString(std::ostream & os,std::string const & _string,std::size_t indent=0)
```

AST · строки 24–33

```
25 Объявляет — std::size_t i = _string.find(": ");
26 Если (i != std::string::npos)
27   Обновляет i операцией += с 2
28 Иначе
29   Записывает в i значение 0
30 Операция — os << TextFlow::Column(_string) .indent(indent + i) .initialIndent(indent) << '\n'
```

<a id="sym-1785113"></a>

## Catch::__anonef002cfe0111::escape

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 35 · function

```
std::string Catch::__anonef002cfe0111::escape(StringRef str)
```

AST · строки 35–44

```
36 Объявляет — std::string escaped = static_cast<std::string>(str);
37 Вызывает replaceInPlace(escaped, "|", "||")
38 Вызывает replaceInPlace(escaped, "'", "|'")
39 Вызывает replaceInPlace(escaped, "\n", "|n")
40 Вызывает replaceInPlace(escaped, "\r", "|r")
41 Вызывает replaceInPlace(escaped, "[", "|[")
42 Вызывает replaceInPlace(escaped, "]", "|]")
43 Возвращает escaped
```

<a id="sym-1785114"></a>

## Catch::TeamCityReporter::~TeamCityReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 48 · prototype

```
Catch::TeamCityReporter::~TeamCityReporter()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785115"></a>

## Catch::TeamCityReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 50 · function

```
void Catch::TeamCityReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 50–53

```
51 Операция — m_stream << "##teamcity[testSuiteStarted name='" << escape( runInfo.name ) << "']\n"
```

<a id="sym-1785116"></a>

## Catch::TeamCityReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 55 · function

```
void Catch::TeamCityReporter::testRunEnded(TestRunStats const & runStats)
```

AST · строки 55–58

```
56 Операция — m_stream << "##teamcity[testSuiteFinished name='" << escape( runStats.runInfo.name ) << "']\n"
```

<a id="sym-1785117"></a>

## Catch::TeamCityReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 60 · function

```
void Catch::TeamCityReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 60–130

```
61 Объявляет — AssertionResult const& result = assertionStats.assertionResult;
62 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
65   Объявляет — ReusableStringStream msg;
66   Если (!m_headerPrintedForThisSection)
67     Вызывает printSectionHeader(msg.get())
68   Записывает в m_headerPrintedForThisSection значение true
70   Операция — msg << result.getSourceInfo() << '\n'
72   Выбор ветви — switch (result.getResultType())
73     Ветка ResultWas::ExpressionFailed
74       Операция — msg << "expression failed"
75       Выходит из ближайшего цикла или switch — break;
76     Ветка ResultWas::ThrewException
77       Операция — msg << "unexpected exception"
78       Выходит из ближайшего цикла или switch — break;
79     Ветка ResultWas::FatalErrorCondition
80       Операция — msg << "fatal error condition"
81       Выходит из ближайшего цикла или switch — break;
82     Ветка ResultWas::DidntThrowException
83       Операция — msg << "no exception was thrown where one was expected"
84       Выходит из ближайшего цикла или switch — break;
85     Ветка ResultWas::ExplicitFailure
86       Операция — msg << "explicit failure"
87       Выходит из ближайшего цикла или switch — break;
88     Ветка ResultWas::ExplicitSkip
89       Операция — msg << "explicit skip"
90       Выходит из ближайшего цикла или switch — break;
93     Ветка ResultWas::Ok
94     Ветка ResultWas::Info
95     Ветка ResultWas::Warning
96       Вызывает CATCH_ERROR("Internal error in TeamCity reporter")
98     Ветка ResultWas::Unknown
99     Ветка ResultWas::FailureBit
100     Ветка ResultWas::Exception
101       Вызывает CATCH_ERROR("Not implemented")
103   Если (assertionStats.infoMessages.size() == 1)
104     Операция — msg << " with message:"
105   Если (assertionStats.infoMessages.size() > 1)
106     Операция — msg << " with messages:"
107   Перебор — for (auto const& messageInfo : assertionStats.infoMessages)
108     Операция — msg << "\n  \"" << messageInfo.message << '"'
111   Если (result.hasExpression())
112     Операция — msg << "\n  " << result.getExpressionInMacro() << "\n" "with expansion:\n" "  " << result.getExpandedExpression() << '\n'
118   Если ( result.getResultType() == ResultWas::ExplicitSkip )
119     Операция — m_stream << "##teamcity[testIgnored"
120   Иначе
120     Если ( currentTestCaseInfo->okToFail() )
121       Операция — msg << "- failure ignore as test marked as 'ok to fail'\n"
122       Операция — m_stream << "##teamcity[testIgnored"
123     Иначе
124       Операция — m_stream << "##teamcity[testFailed"
126   Операция — m_stream << " name='" << escape( currentTestCaseInfo->name ) << '\'' << " message='" << escape( msg.str() ) << '\'' << "]\n"
129 Вызывает m_stream.flush()
```

<a id="sym-1785118"></a>

## Catch::TeamCityReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 132 · function

```
void Catch::TeamCityReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 132–138

```
133 Вызывает m_testTimer.start()
134 Вызывает StreamingReporterBase::testCaseStarting(testInfo)
135 Операция — m_stream << "##teamcity[testStarted name='" << escape(testInfo.name) << "']\n"
137 Вызывает m_stream.flush()
```

<a id="sym-1785119"></a>

## Catch::TeamCityReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 140 · function

```
void Catch::TeamCityReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 140–155

```
141 Вызывает StreamingReporterBase::testCaseEnded(testCaseStats)
142 Объявляет — auto const& testCaseInfo = *testCaseStats.testInfo;
143 Если (!testCaseStats.stdOut.empty())
144   Операция — m_stream << "##teamcity[testStdOut name='" << escape(testCaseInfo.name) << "' out='" << escape(testCaseStats.stdOut) << "']\n"
147 Если (!testCaseStats.stdErr.empty())
148   Операция — m_stream << "##teamcity[testStdErr name='" << escape(testCaseInfo.name) << "' out='" << escape(testCaseStats.stdErr) << "']\n"
151 Операция — m_stream << "##teamcity[testFinished name='" << escape(testCaseInfo.name) << "' duration='" << m_testTimer.getElapsedMilliseconds() << "']\n"
154 Вызывает m_stream.flush()
```

<a id="sym-1785120"></a>

## Catch::TeamCityReporter::printSectionHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.cpp, строка 157 · function

```
void Catch::TeamCityReporter::printSectionHeader(std::ostream & os)
```

AST · строки 157–175

```
158 Вызывает assert(!m_sectionStack.empty())
160 Если (m_sectionStack.size() > 1)
161   Операция — os << lineOfChars('-') << '\n'
163   Объявляет — std::vector<SectionInfo>::const_iterator it = m_sectionStack.begin() + 1, // Skip first section (test case) itEnd = m_sectionStack.end();
166   Цикл — for (; it != itEnd; ++it)
167     Вызывает printHeaderString(os, it->name)
168   Операция — os << lineOfChars('-') << '\n'
171 Объявляет — SourceLineInfo lineInfo = m_sectionStack.front().lineInfo;
173 Операция — os << lineInfo << '\n'
174 Операция — os << lineOfChars('.') << "\n\n"
```

<a id="sym-1785121"></a>

## Catch::TeamCityReporter::TeamCityReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 25 · function

```
Catch::TeamCityReporter::TeamCityReporter(ReporterConfig && _config)
```

AST · строки 25–30

```
26 Инициализирует — : StreamingReporterBase( CATCH_MOVE(_config) )
28 Записывает в m_preferences.shouldRedirectStdOut значение true
29 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1785122"></a>

## Catch::TeamCityReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 34 · function

```
std::string Catch::TeamCityReporter::getDescription()
```

AST · строки 34–37

```
35 Объявляет — using namespace std::string_literals;
36 Возвращает "Reports test results as TeamCity service messages"s
```

<a id="sym-1785123"></a>

## Catch::TeamCityReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 39 · prototype

```
void Catch::TeamCityReporter::testRunStarting(TestRunInfo const & runInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785115)

<a id="sym-1785124"></a>

## Catch::TeamCityReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 40 · prototype

```
void Catch::TeamCityReporter::testRunEnded(TestRunStats const & runStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785116)

<a id="sym-1785125"></a>

## Catch::TeamCityReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 43 · prototype

```
void Catch::TeamCityReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785117)

<a id="sym-1785126"></a>

## Catch::TeamCityReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 45 · function

```
void Catch::TeamCityReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 45–48

```
46 Записывает в m_headerPrintedForThisSection значение false
47 Вызывает StreamingReporterBase::sectionStarting( sectionInfo )
```

<a id="sym-1785127"></a>

## Catch::TeamCityReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 50 · prototype

```
void Catch::TeamCityReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785118)

<a id="sym-1785128"></a>

## Catch::TeamCityReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 52 · prototype

```
void Catch::TeamCityReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785119)

<a id="sym-1785129"></a>

## Catch::TeamCityReporter::printSectionHeader

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_teamcity.hpp, строка 55 · prototype

```
void Catch::TeamCityReporter::printSectionHeader(std::ostream & os)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785120)

<a id="sym-1785130"></a>

## Catch::XmlReporter::XmlReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 27 · function

```
Catch::XmlReporter::XmlReporter(ReporterConfig && _config)
```

AST · строки 27–34

```
28 Инициализирует — : StreamingReporterBase( CATCH_MOVE(_config) ), m_xml(m_stream)
31 Записывает в m_preferences.shouldRedirectStdOut значение true
32 Записывает в m_preferences.shouldReportAllAssertions значение true
33 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1785131"></a>

## Catch::XmlReporter::~XmlReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 36 · prototype

```
Catch::XmlReporter::~XmlReporter()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785132"></a>

## Catch::XmlReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 38 · function

```
std::string Catch::XmlReporter::getDescription()
```

AST · строки 38–40

```
39 Возвращает "Reports test results as an XML document"
```

<a id="sym-1785133"></a>

## Catch::XmlReporter::getStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 42 · function

```
std::string Catch::XmlReporter::getStylesheetRef() const
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает std::string()
```

<a id="sym-1785134"></a>

## Catch::XmlReporter::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 46 · function

```
void Catch::XmlReporter::writeSourceInfo(SourceLineInfo const & sourceInfo)
```

AST · строки 46–50

```
47 Вызывает m_xml .writeAttribute( "filename"_sr, sourceInfo.file ) .writeAttribute( "line"_sr, sourceInfo.line )
```

<a id="sym-1785135"></a>

## Catch::XmlReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 52 · function

```
void Catch::XmlReporter::testRunStarting(TestRunInfo const & testInfo)
```

AST · строки 52–65

```
53 Вызывает StreamingReporterBase::testRunStarting( testInfo )
54 Объявляет — std::string stylesheetRef = getStylesheetRef();
55 Если ( !stylesheetRef.empty() )
56   Вызывает m_xml.writeStylesheetRef( stylesheetRef )
57 Вызывает m_xml.startElement("Catch2TestRun") .writeAttribute("name"_sr, m_config->name()) .writeAttribute("rng-seed"_sr, m_config->rngSeed()) .writeAttribute("xml-format-version"_sr, 3) .writeAttribute("catch2-version"_sr, libraryVersion())
62 Если ( m_config->testSpec().hasFilters() )
63   Вызывает m_xml.writeAttribute( "filters"_sr, m_config->testSpec() )
```

<a id="sym-1785136"></a>

## Catch::XmlReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 67 · function

```
void Catch::XmlReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 67–78

```
68 Вызывает StreamingReporterBase::testCaseStarting(testInfo)
69 Вызывает m_xml.startElement( "TestCase" ) .writeAttribute( "name"_sr, trim( StringRef(testInfo.name) ) ) .writeAttribute( "tags"_sr, testInfo.tagsAsString() )
73 Вызывает writeSourceInfo( testInfo.lineInfo )
75 Если ( m_config->showDurations() == ShowDurations::Always )
76   Вызывает m_testCaseTimer.start()
77 Вызывает m_xml.ensureTagClosed()
```

<a id="sym-1785137"></a>

## Catch::XmlReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 80 · function

```
void Catch::XmlReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 80–88

```
81 Вызывает StreamingReporterBase::sectionStarting( sectionInfo )
82 Если ( m_sectionDepth++ > 0 )
83   Вызывает m_xml.startElement( "Section" ) .writeAttribute( "name"_sr, trim( StringRef(sectionInfo.name) ) )
85   Вызывает writeSourceInfo( sectionInfo.lineInfo )
86   Вызывает m_xml.ensureTagClosed()
```

<a id="sym-1785138"></a>

## Catch::XmlReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 90 · function

```
void Catch::XmlReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 90–170

```
92 Объявляет — AssertionResult const& result = assertionStats.assertionResult;
94 Объявляет — bool includeResults = m_config->includeSuccessfulResults() || !result.isOk();
96 Если ( includeResults || result.getResultType() == ResultWas::Warning )
98   Перебор — for( auto const& msg : assertionStats.infoMessages )
99     Если ( msg.type == ResultWas::Info && includeResults )
100       Объявляет — auto t = m_xml.scopedElement( "Info" );
101       Вызывает writeSourceInfo( msg.lineInfo )
102       Вызывает t.writeText( msg.message )
103     Иначе
103       Если ( msg.type == ResultWas::Warning )
104         Объявляет — auto t = m_xml.scopedElement( "Warning" );
105         Вызывает writeSourceInfo( msg.lineInfo )
106         Вызывает t.writeText( msg.message )
112 Если ( !includeResults && result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip )
114   Завершает вызов без значения
118 Если ( result.hasExpression() )
119   Вызывает m_xml.startElement( "Expression" ) .writeAttribute( "success"_sr, result.succeeded() ) .writeAttribute( "type"_sr, result.getTestMacroName() )
123   Вызывает writeSourceInfo( result.getSourceInfo() )
125   Вызывает m_xml.scopedElement( "Original" ) .writeText( result.getExpression() )
127   Вызывает m_xml.scopedElement( "Expanded" ) .writeText( result.getExpandedExpression() )
132 Выбор ветви — switch( result.getResultType() )
133   Ветка ResultWas::ThrewException
134     Вызывает m_xml.startElement( "Exception" )
135     Вызывает writeSourceInfo( result.getSourceInfo() )
136     Вызывает m_xml.writeText( result.getMessage() )
137     Вызывает m_xml.endElement()
138     Выходит из ближайшего цикла или switch — break;
139   Ветка ResultWas::FatalErrorCondition
140     Вызывает m_xml.startElement( "FatalErrorCondition" )
141     Вызывает writeSourceInfo( result.getSourceInfo() )
142     Вызывает m_xml.writeText( result.getMessage() )
143     Вызывает m_xml.endElement()
144     Выходит из ближайшего цикла или switch — break;
145   Ветка ResultWas::Info
146     Вызывает m_xml.scopedElement( "Info" ) .writeText( result.getMessage() )
148     Выходит из ближайшего цикла или switch — break;
149   Ветка ResultWas::Warning
151     Выходит из ближайшего цикла или switch — break;
152   Ветка ResultWas::ExplicitFailure
153     Вызывает m_xml.startElement( "Failure" )
154     Вызывает writeSourceInfo( result.getSourceInfo() )
155     Вызывает m_xml.writeText( result.getMessage() )
156     Вызывает m_xml.endElement()
157     Выходит из ближайшего цикла или switch — break;
158   Ветка ResultWas::ExplicitSkip
159     Вызывает m_xml.startElement( "Skip" )
160     Вызывает writeSourceInfo( result.getSourceInfo() )
161     Вызывает m_xml.writeText( result.getMessage() )
162     Вызывает m_xml.endElement()
163     Выходит из ближайшего цикла или switch — break;
164   Ветка default
165     Выходит из ближайшего цикла или switch — break;
168 Если ( result.hasExpression() )
169   Вызывает m_xml.endElement()
```

<a id="sym-1785139"></a>

## Catch::XmlReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 172 · function

```
void Catch::XmlReporter::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 172–188

```
173 Вызывает StreamingReporterBase::sectionEnded( sectionStats )
174 Если ( --m_sectionDepth > 0 )
176   Объявляет — XmlWriter::ScopedElement e = m_xml.scopedElement( "OverallResults" );
177   Вызывает e.writeAttribute( "successes"_sr, sectionStats.assertions.passed )
178   Вызывает e.writeAttribute( "failures"_sr, sectionStats.assertions.failed )
179   Вызывает e.writeAttribute( "expectedFailures"_sr, sectionStats.assertions.failedButOk )
180   Вызывает e.writeAttribute( "skipped"_sr, sectionStats.assertions.skipped > 0 )
182   Если ( m_config->showDurations() == ShowDurations::Always )
183     Вызывает e.writeAttribute( "durationInSeconds"_sr, sectionStats.durationInSeconds )
186   Вызывает m_xml.endElement()
```

<a id="sym-1785140"></a>

## Catch::XmlReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 190 · function

```
void Catch::XmlReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 190–204

```
191 Вызывает StreamingReporterBase::testCaseEnded( testCaseStats )
192 Объявляет — XmlWriter::ScopedElement e = m_xml.scopedElement( "OverallResult" );
193 Вызывает e.writeAttribute( "success"_sr, testCaseStats.totals.assertions.allOk() )
194 Вызывает e.writeAttribute( "skips"_sr, testCaseStats.totals.assertions.skipped )
196 Если ( m_config->showDurations() == ShowDurations::Always )
197   Вызывает e.writeAttribute( "durationInSeconds"_sr, m_testCaseTimer.getElapsedSeconds() )
198 Если ( !testCaseStats.stdOut.empty() )
199   Вызывает m_xml.scopedElement( "StdOut" ).writeText( trim( StringRef(testCaseStats.stdOut) ), XmlFormatting::Newline )
200 Если ( !testCaseStats.stdErr.empty() )
201   Вызывает m_xml.scopedElement( "StdErr" ).writeText( trim( StringRef(testCaseStats.stdErr) ), XmlFormatting::Newline )
203 Вызывает m_xml.endElement()
```

<a id="sym-1785141"></a>

## Catch::XmlReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 206 · function

```
void Catch::XmlReporter::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 206–219

```
207 Вызывает StreamingReporterBase::testRunEnded( testRunStats )
208 Вызывает m_xml.scopedElement( "OverallResults" ) .writeAttribute( "successes"_sr, testRunStats.totals.assertions.passed ) .writeAttribute( "failures"_sr, testRunStats.totals.assertions.failed ) .writeAttribute( "expectedFailures"_sr, testRunStats.totals.assertions.failedButOk ) .writeAttribute( "skips"_sr, testRunStats.totals.assertions.skipped )
213 Вызывает m_xml.scopedElement( "OverallResultsCases") .writeAttribute( "successes"_sr, testRunStats.totals.testCases.passed ) .writeAttribute( "failures"_sr, testRunStats.totals.testCases.failed ) .writeAttribute( "expectedFailures"_sr, testRunStats.totals.testCases.failedButOk ) .writeAttribute( "skips"_sr, testRunStats.totals.testCases.skipped )
218 Вызывает m_xml.endElement()
```

<a id="sym-1785142"></a>

## Catch::XmlReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 221 · function

```
void Catch::XmlReporter::benchmarkPreparing(StringRef name)
```

AST · строки 221–224

```
222 Вызывает m_xml.startElement("BenchmarkResults") .writeAttribute("name"_sr, name)
```

<a id="sym-1785143"></a>

## Catch::XmlReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 226 · function

```
void Catch::XmlReporter::benchmarkStarting(BenchmarkInfo const & info)
```

AST · строки 226–233

```
227 Вызывает m_xml.writeAttribute("samples"_sr, info.samples) .writeAttribute("resamples"_sr, info.resamples) .writeAttribute("iterations"_sr, info.iterations) .writeAttribute("clockResolution"_sr, info.clockResolution) .writeAttribute("estimatedDuration"_sr, info.estimatedDuration) .writeComment("All values in nano seconds"_sr)
```

<a id="sym-1785144"></a>

## Catch::XmlReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 235 · function

```
void Catch::XmlReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 235–253

```
236 Вызывает m_xml.scopedElement("mean") .writeAttribute("value"_sr, benchmarkStats.mean.point.count()) .writeAttribute("lowerBound"_sr, benchmarkStats.mean.lower_bound.count()) .writeAttribute("upperBound"_sr, benchmarkStats.mean.upper_bound.count()) .writeAttribute("ci"_sr, benchmarkStats.mean.confidence_interval)
241 Вызывает m_xml.scopedElement("standardDeviation") .writeAttribute("value"_sr, benchmarkStats.standardDeviation.point.count()) .writeAttribute("lowerBound"_sr, benchmarkStats.standardDeviation.lower_bound.count()) .writeAttribute("upperBound"_sr, benchmarkStats.standardDeviation.upper_bound.count()) .writeAttribute("ci"_sr, benchmarkStats.standardDeviation.confidence_interval)
246 Вызывает m_xml.scopedElement("outliers") .writeAttribute("variance"_sr, benchmarkStats.outlierVariance) .writeAttribute("lowMild"_sr, benchmarkStats.outliers.low_mild) .writeAttribute("lowSevere"_sr, benchmarkStats.outliers.low_severe) .writeAttribute("highMild"_sr, benchmarkStats.outliers.high_mild) .writeAttribute("highSevere"_sr, benchmarkStats.outliers.high_severe)
252 Вызывает m_xml.endElement()
```

<a id="sym-1785145"></a>

## Catch::XmlReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 255 · function

```
void Catch::XmlReporter::benchmarkFailed(StringRef error)
```

AST · строки 255–259

```
256 Вызывает m_xml.scopedElement("failed"). writeAttribute("message"_sr, error)
258 Вызывает m_xml.endElement()
```

<a id="sym-1785146"></a>

## Catch::XmlReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 261 · function

```
void Catch::XmlReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 261–272

```
262 Объявляет — auto outerTag = m_xml.scopedElement("AvailableReporters");
263 Перебор — for (auto const& reporter : descriptions)
264   Объявляет — auto inner = m_xml.scopedElement("Reporter");
265   Вызывает m_xml.startElement("Name", XmlFormatting::Indent) .writeText(reporter.name, XmlFormatting::None) .endElement(XmlFormatting::Newline)
268   Вызывает m_xml.startElement("Description", XmlFormatting::Indent) .writeText(reporter.description, XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1785147"></a>

## Catch::XmlReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 274 · function

```
void Catch::XmlReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 274–285

```
275 Объявляет — auto outerTag = m_xml.scopedElement( "RegisteredListeners" );
276 Перебор — for ( auto const& listener : descriptions )
277   Объявляет — auto inner = m_xml.scopedElement( "Listener" );
278   Вызывает m_xml.startElement( "Name", XmlFormatting::Indent ) .writeText( listener.name, XmlFormatting::None ) .endElement( XmlFormatting::Newline )
281   Вызывает m_xml.startElement( "Description", XmlFormatting::Indent ) .writeText( listener.description, XmlFormatting::None ) .endElement( XmlFormatting::Newline )
```

<a id="sym-1785148"></a>

## Catch::XmlReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 287 · function

```
void Catch::XmlReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 287–310

```
288 Объявляет — auto outerTag = m_xml.scopedElement("MatchingTests");
289 Перебор — for (auto const& test : tests)
290   Объявляет — auto innerTag = m_xml.scopedElement("TestCase");
291   Объявляет — auto const& testInfo = test.getTestCaseInfo();
292   Вызывает m_xml.startElement("Name", XmlFormatting::Indent) .writeText(testInfo.name, XmlFormatting::None) .endElement(XmlFormatting::Newline)
295   Вызывает m_xml.startElement("ClassName", XmlFormatting::Indent) .writeText(testInfo.className, XmlFormatting::None) .endElement(XmlFormatting::Newline)
298   Вызывает m_xml.startElement("Tags", XmlFormatting::Indent) .writeText(testInfo.tagsAsString(), XmlFormatting::None) .endElement(XmlFormatting::Newline)
302   Объявляет — auto sourceTag = m_xml.scopedElement("SourceInfo");
303   Вызывает m_xml.startElement("File", XmlFormatting::Indent) .writeText(testInfo.lineInfo.file, XmlFormatting::None) .endElement(XmlFormatting::Newline)
306   Вызывает m_xml.startElement("Line", XmlFormatting::Indent) .writeText(std::to_string(testInfo.lineInfo.line), XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1785149"></a>

## Catch::XmlReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.cpp, строка 312 · function

```
void Catch::XmlReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 312–326

```
313 Объявляет — auto outerTag = m_xml.scopedElement("TagsFromMatchingTests");
314 Перебор — for (auto const& tag : tags)
315   Объявляет — auto innerTag = m_xml.scopedElement("Tag");
316   Вызывает m_xml.startElement("Count", XmlFormatting::Indent) .writeText(std::to_string(tag.count), XmlFormatting::None) .endElement(XmlFormatting::Newline)
319   Объявляет — auto aliasTag = m_xml.scopedElement("Aliases");
320   Перебор — for (auto const& alias : tag.spellings)
321     Вызывает m_xml.startElement("Alias", XmlFormatting::Indent) .writeText(alias, XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1785150"></a>

## Catch::XmlReporter::XmlReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 20 · prototype

```
Catch::XmlReporter::XmlReporter(ReporterConfig && _config)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785130)

<a id="sym-1785151"></a>

## Catch::XmlReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 24 · prototype

```
std::string Catch::XmlReporter::getDescription()
```

[Разбор связанной реализации](symbols-1786.md#sym-1785132)

<a id="sym-1785152"></a>

## Catch::XmlReporter::getStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 26 · prototype

```
std::string Catch::XmlReporter::getStylesheetRef() const
```

[Разбор связанной реализации](symbols-1786.md#sym-1785133)

<a id="sym-1785153"></a>

## Catch::XmlReporter::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 28 · prototype

```
void Catch::XmlReporter::writeSourceInfo(SourceLineInfo const & sourceInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785134)

<a id="sym-1785154"></a>

## Catch::XmlReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 32 · prototype

```
void Catch::XmlReporter::testRunStarting(TestRunInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785135)

<a id="sym-1785155"></a>

## Catch::XmlReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 34 · prototype

```
void Catch::XmlReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785136)

<a id="sym-1785156"></a>

## Catch::XmlReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 36 · prototype

```
void Catch::XmlReporter::sectionStarting(SectionInfo const & sectionInfo)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785137)

<a id="sym-1785157"></a>

## Catch::XmlReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 38 · prototype

```
void Catch::XmlReporter::assertionEnded(AssertionStats const & assertionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785138)

<a id="sym-1785158"></a>

## Catch::XmlReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 40 · prototype

```
void Catch::XmlReporter::sectionEnded(SectionStats const & sectionStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785139)

<a id="sym-1785159"></a>

## Catch::XmlReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 42 · prototype

```
void Catch::XmlReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785140)

<a id="sym-1785160"></a>

## Catch::XmlReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 44 · prototype

```
void Catch::XmlReporter::testRunEnded(TestRunStats const & testRunStats)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785141)

<a id="sym-1785161"></a>

## Catch::XmlReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 46 · prototype

```
void Catch::XmlReporter::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785142)

<a id="sym-1785162"></a>

## Catch::XmlReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 47 · prototype

```
void Catch::XmlReporter::benchmarkStarting(BenchmarkInfo const &)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785143)

<a id="sym-1785163"></a>

## Catch::XmlReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 48 · prototype

```
void Catch::XmlReporter::benchmarkEnded(BenchmarkStats<> const &)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785144)

<a id="sym-1785164"></a>

## Catch::XmlReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 49 · prototype

```
void Catch::XmlReporter::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785145)

<a id="sym-1785165"></a>

## Catch::XmlReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 51 · prototype

```
void Catch::XmlReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785146)

<a id="sym-1785166"></a>

## Catch::XmlReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 52 · prototype

```
void Catch::XmlReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785147)

<a id="sym-1785167"></a>

## Catch::XmlReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 53 · prototype

```
void Catch::XmlReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785148)

<a id="sym-1785168"></a>

## Catch::XmlReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/reporters/catch_reporter_xml.hpp, строка 54 · prototype

```
void Catch::XmlReporter::listTags(std::vector<TagInfo> const & tags)
```

[Разбор связанной реализации](symbols-1786.md#sym-1785149)

<a id="sym-1785169"></a>

## __anon250163240111::this_throws

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 26 · function

```
void __anon250163240111::this_throws()
```

AST · строки 26–28

```
27 Выбрасывает исключение — throw std::runtime_error("Some msg");
```

<a id="sym-1785170"></a>

## __anon250163240111::this_doesnt_throw

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 29 · function

```
void __anon250163240111::this_doesnt_throw()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1785171"></a>

## CATCH_REQUIRE_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 38 · prototype

```
CATCH_REQUIRE_THROWS(this_throws ())
```

[Одноимённые определения макроса](macros.md#macro-166)

<a id="sym-1785172"></a>

## CATCH_REQUIRE_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 39 · prototype

```
CATCH_REQUIRE_THROWS_AS(this_throws (),std::runtime_error)
```

[Одноимённые определения макроса](macros.md#macro-167)

<a id="sym-1785173"></a>

## this_throws

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 40 · prototype

```
CATCH_REQUIRE_THROWS_WITH (,"Some msg") this_throws()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785174"></a>

## __anon250163240202

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 41 · function

```
__anon250163240202(std::runtime_error const&)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Возвращает true
```

<a id="sym-1785175"></a>

## this_throws

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 41 · prototype

```
CATCH_REQUIRE_THROWS_MATCHES (,std::runtime_error,Predicate<std::runtime_error> ([](std::runtime_error const &){})) this_throws()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785176"></a>

## CATCH_REQUIRE_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 42 · prototype

```
CATCH_REQUIRE_NOTHROW(this_doesnt_throw ())
```

[Одноимённые определения макроса](macros.md#macro-165)

<a id="sym-1785177"></a>

## CATCH_CHECK_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 54 · prototype

```
CATCH_CHECK_THROWS(this_throws ())
```

[Одноимённые определения макроса](macros.md#macro-162)

<a id="sym-1785178"></a>

## CATCH_CHECK_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 55 · prototype

```
CATCH_CHECK_THROWS_AS(this_throws (),std::runtime_error)
```

[Одноимённые определения макроса](macros.md#macro-163)

<a id="sym-1785179"></a>

## this_throws

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 56 · prototype

```
CATCH_CHECK_THROWS_WITH (,"Some msg") this_throws()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785180"></a>

## __anon250163240302

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 57 · function

```
__anon250163240302(std::runtime_error const&)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает true
```

<a id="sym-1785181"></a>

## this_throws

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 57 · prototype

```
CATCH_CHECK_THROWS_MATCHES (,std::runtime_error,Predicate<std::runtime_error> ([](std::runtime_error const &){})) this_throws()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785182"></a>

## CATCH_CHECK_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 58 · prototype

```
CATCH_CHECK_NOTHROW(this_doesnt_throw ())
```

[Одноимённые определения макроса](macros.md#macro-161)

<a id="sym-1785183"></a>

## CATCH_CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 68 · prototype

```
CATCH_CAPTURE(i)
```

[Одноимённые определения макроса](macros.md#macro-160)

<a id="sym-1785184"></a>

## CATCH_STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 75 · prototype

```
CATCH_STATIC_REQUIRE(std::is_void<void>::value)
```

[Одноимённые определения макроса](macros.md#macro-170)

<a id="sym-1785185"></a>

## CATCH_STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 76 · prototype

```
CATCH_STATIC_REQUIRE_FALSE(std::is_void<int>::value)
```

[Одноимённые определения макроса](macros.md#macro-171)

<a id="sym-1785186"></a>

## CATCH_STATIC_CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 77 · prototype

```
CATCH_STATIC_CHECK(std::is_void<void>::value)
```

[Одноимённые определения макроса](macros.md#macro-168)

<a id="sym-1785187"></a>

## CATCH_STATIC_CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X01-PrefixedMacros.cpp, строка 78 · prototype

```
CATCH_STATIC_CHECK_FALSE(std::is_void<int>::value)
```

[Одноимённые определения макроса](macros.md#macro-169)

<a id="sym-1785188"></a>

## foo::foo

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 22 · function

```
foo::foo()
```

AST · строки 22–22

```
22 Вызывает REQUIRE_NOTHROW( print() )
```

<a id="sym-1785189"></a>

## foo::print

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 23 · function

```
void foo::print() const
```

AST · строки 23–23

```
23 Операция — std::cout << "This should not happen\n"
```

<a id="sym-1785190"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 43 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785191"></a>

## __anonc1c2ee060102

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 53 · function

```
__anonc1c2ee060102( int )
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает false
```

<a id="sym-1785192"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 63 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785193"></a>

## __anonc1c2ee060202

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X02-DisabledMacros.cpp, строка 73 · function

```
__anonc1c2ee060202( int )
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — []
73 Возвращает false
```

<a id="sym-1785194"></a>

## __anon3377f1540102

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X03-DisabledExceptions-DefaultHandler.cpp, строка 27 · function

```
__anon3377f1540102()
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Вызывает exit(1)
```

<a id="sym-1785195"></a>

## __anon3377f1540202

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X03-DisabledExceptions-DefaultHandler.cpp, строка 38 · function

```
__anon3377f1540202( int i )
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает i == 1
```

<a id="sym-1785196"></a>

## Catch::throw_exception

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X04-DisabledExceptions-CustomHandler.cpp, строка 15 · function

```
void Catch::throw_exception(std::exception const & e)
```

AST · строки 15–21

```
16 Операция — std::cerr << "====== CUSTOM HANDLER ====== run terminates because an exception was thrown.\n" << "The message was: " << e.what() << '\n'
20 Вызывает exit(1)
```

<a id="sym-1785197"></a>

## fallbackStringifier

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X10-FallbackStringifier.cpp, строка 21 · function

```
std::string fallbackStringifier(T const &)
```

AST · строки 21–23

```
22 Возвращает "{ !!! }"
```

<a id="sym-1785198"></a>

## foo::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X10-FallbackStringifier.cpp, строка 28 · function

```
foo::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 28–30

```
29 Возвращает true
```

<a id="sym-1785199"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X10-FallbackStringifier.cpp, строка 34 · prototype

```
REQUIRE(foo{})
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785200"></a>

## __anonabd50dea0111::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X11-DisableStringification.cpp, строка 22 · function

```
bool __anonabd50dea0111::operator ==(Hidden,Hidden)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1785201"></a>

## custom_debug_break

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X12-CustomDebugBreakMacro.cpp, строка 15 · function

```
void custom_debug_break()
```

AST · строки 15–17

```
16 Операция — std::cerr << "Pretty please, break into debugger\n"
```

<a id="sym-1785202"></a>

## __anond990ec7f0111::AssertionStartingListener::AssertionStartingListener

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 27 · function

```
__anond990ec7f0111::AssertionStartingListener::AssertionStartingListener(Catch::IConfig const * config)
```

AST · строки 27–28

```
27 Инициализирует — : EventListenerBase( config )
28 Пустое тело функции.
```

<a id="sym-1785203"></a>

## __anond990ec7f0111::AssertionStartingListener::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 30 · function

```
void __anond990ec7f0111::AssertionStartingListener::assertionStarting(Catch::AssertionInfo const &)
```

AST · строки 30–32

```
31 Операция — ++assertion_starting_events_seen
```

<a id="sym-1785204"></a>

## __anond990ec7f0111::f1

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 35 · function

```
bool __anond990ec7f0111::f1()
```

Результат определяет оператор == для левого операнда assertion_starting_events_seen и правого операнда 1.

AST · строки 35–37

```
36 Возвращает assertion_starting_events_seen == 1
```

<a id="sym-1785205"></a>

## __anond990ec7f0111::f2

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 39 · function

```
void __anond990ec7f0111::f2()
```

AST · строки 39–41

```
40 Если ( assertion_starting_events_seen != 2 )
40   Выбрасывает исключение — throw 1;
```

<a id="sym-1785206"></a>

## __anond990ec7f0111::f3

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 43 · function

```
void __anond990ec7f0111::f3()
```

AST · строки 43–45

```
44 Если ( assertion_starting_events_seen == 3 )
44   Выбрасывает исключение — throw 1;
```

<a id="sym-1785207"></a>

## __anond990ec7f0111::f4

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 47 · function

```
bool __anond990ec7f0111::f4()
```

Результат определяет оператор == для левого операнда assertion_starting_events_seen и правого операнда 4.

AST · строки 47–47

```
47 Возвращает assertion_starting_events_seen == 4
```

<a id="sym-1785208"></a>

## __anond990ec7f0111::f5

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 49 · function

```
void __anond990ec7f0111::f5()
```

AST · строки 49–49

```
49 Выбрасывает исключение — throw assertion_starting_events_seen;
```

<a id="sym-1785209"></a>

## TEST_CASE

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 55 · function

```
AssertionStartingListener TEST_CASE()
```

AST с фрагментами · строки 55–77

```
58 Вызывает REQUIRE( f1() )
59 Вызывает REQUIRE_NOTHROW( f2() )
60 Вызывает REQUIRE_THROWS( f3() )
61 Вызывает REQUIRE_THAT( f4(), Catch::Matchers::Predicate<bool>( []( bool b ) { return b; } ) )
63 Фрагмент с неоднозначным синтаксисом — REQUIRE_THROWS_MATCHES( f5(), size_t, Catch::Matchers::Predicate<size_t>( []( size_t i ) { return i == 5; } ) )
66 Операция — ;
68 Вызывает CAPTURE( assertion_starting_events_seen )
69 Вызывает INFO( "some info msg" )
70 Вызывает WARN( "warning! warning!" )
71 Вызывает SUCCEED()
76 Вызывает REQUIRE( assertion_starting_events_seen == 8 )
```

<a id="sym-1785210"></a>

## TEST_CASE::__anond990ec7f0202

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 62 · function

```
TEST_CASE::__anond990ec7f0202( bool b )
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — []
62 Возвращает b
```

<a id="sym-1785211"></a>

## TEST_CASE::__anond990ec7f0302

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X20-AssertionStartingEventGoesBeforeAssertionIsEvaluated.cpp, строка 64 · function

```
TEST_CASE::__anond990ec7f0302( size_t i )
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Возвращает i == 5
```

<a id="sym-1785212"></a>

## PartialReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 36 · function

```
std::string PartialReporter::getDescription()
```

AST · строки 36–38

```
37 Возвращает "Special reporter for testing TestCasePartialStarting/Ended events"
```

<a id="sym-1785213"></a>

## PartialReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 41 · function

```
void PartialReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 41–43

```
42 Операция — std::cout << "TestCaseStarting: " << testInfo.name << '\n'
```

<a id="sym-1785214"></a>

## PartialReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 45 · function

```
void PartialReporter::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

AST · строки 45–47

```
46 Операция — std::cout << "TestCaseStartingPartial: " << testInfo.name << '#' << partNumber << '\n'
```

<a id="sym-1785215"></a>

## PartialReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 51 · function

```
void PartialReporter::testCasePartialEnded(TestCaseStats const & testCaseStats,uint64_t partNumber)
```

AST · строки 51–53

```
52 Операция — std::cout << "TestCasePartialEnded: " << testCaseStats.testInfo->name << '#' << partNumber << '\n'
```

<a id="sym-1785216"></a>

## PartialReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 55 · function

```
void PartialReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 55–57

```
56 Операция — std::cout << "TestCaseEnded: " << testCaseStats.testInfo->name << '\n'
```

<a id="sym-1785217"></a>

## PartialReporter::~PartialReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X21-PartialTestCaseEvents.cpp, строка 59 · prototype

```
PartialReporter::~PartialReporter()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785218"></a>

## CumulativeBenchmarkReporter::CumulativeBenchmarkReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X22-BenchmarksInCumulativeReporter.cpp, строка 28 · function

```
CumulativeBenchmarkReporter::CumulativeBenchmarkReporter(Catch::ReporterConfig && _config)
```

AST · строки 28–31

```
28 Инициализирует — : CumulativeReporterBase(std::move(_config))
30 Записывает в m_preferences.shouldReportAllAssertions значение true
```

<a id="sym-1785219"></a>

## CumulativeBenchmarkReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X22-BenchmarksInCumulativeReporter.cpp, строка 33 · function

```
std::string CumulativeBenchmarkReporter::getDescription()
```

AST · строки 33–35

```
34 Возвращает "Custom reporter for testing cumulative reporter base"
```

<a id="sym-1785220"></a>

## CumulativeBenchmarkReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X22-BenchmarksInCumulativeReporter.cpp, строка 37 · prototype

```
void CumulativeBenchmarkReporter::testRunEndedCumulative()
```

[Разбор связанной реализации](symbols-1786.md#sym-1785221)

<a id="sym-1785221"></a>

## CumulativeBenchmarkReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X22-BenchmarksInCumulativeReporter.cpp, строка 59 · function

```
void CumulativeBenchmarkReporter::testRunEndedCumulative()
```

AST · строки 59–79

```
60 Объявляет — auto const& testCases = m_testRun->children;
61 Вызывает assert(testCases.size() == 1)
63 Объявляет — auto const& testCase = *testCases.front();
64 Объявляет — auto const& sections = testCase.children;
65 Вызывает assert(sections.size() == 1)
67 Объявляет — auto const& section = *sections.front();
68 Вызывает assert(section.childSections.empty())
69 Перебор — for (auto const& aob : section.assertionsAndBenchmarks)
70   Если (aob.isAssertion())
71     Объявляет — auto const& assertion = aob.asAssertion();
72     Операция — std::cout << assertion.assertionResult.getExpandedExpression() << '\n'
74   Если (aob.isBenchmark())
75     Объявляет — auto const& bench = aob.asBenchmark();
76     Операция — std::cout << bench.info.name << '\n'
```

<a id="sym-1785222"></a>

## TestReporter::TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X23-CasingInReporterNames.cpp, строка 26 · function

```
TestReporter::TestReporter(Catch::ReporterConfig && _config)
```

AST · строки 26–29

```
26 Инициализирует — : StreamingReporterBase(std::move(_config))
28 Операция — std::cout << "TestReporter constructed\n"
```

<a id="sym-1785223"></a>

## TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X23-CasingInReporterNames.cpp, строка 31 · function

```
std::string TestReporter::getDescription()
```

AST · строки 31–33

```
32 Возвращает "Reporter for testing casing handling in reporter registration/selection"
```

<a id="sym-1785224"></a>

## TestReporter::~TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X23-CasingInReporterNames.cpp, строка 38 · prototype

```
TestReporter::~TestReporter()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785225"></a>

## __anon5bd119bf0111::NonCapturingListener::NonCapturingListener

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X24-ListenerStdoutCaptureInMultireporter.cpp, строка 28 · function

```
__anon5bd119bf0111::NonCapturingListener::NonCapturingListener(Catch::IConfig const * config)
```

AST · строки 28–32

```
28 Инициализирует — : EventListenerBase( config )
30 Записывает в m_preferences.shouldRedirectStdOut значение false
31 Операция — std::cerr << "X24 - NonCapturingListener initialized.\n"
```

<a id="sym-1785226"></a>

## __anon5b1524070111::CapturingListener::CapturingListener

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X25-ListenerCanAskForCapturedStdout.cpp, строка 28 · function

```
__anon5b1524070111::CapturingListener::CapturingListener(Catch::IConfig const * config)
```

AST · строки 28–32

```
28 Инициализирует — : EventListenerBase( config )
30 Записывает в m_preferences.shouldRedirectStdOut значение true
31 Операция — std::cerr << "CapturingListener initialized\n"
```

<a id="sym-1785227"></a>

## __anon5b1524070111::CapturingListener::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X25-ListenerCanAskForCapturedStdout.cpp, строка 35 · function

```
void __anon5b1524070111::CapturingListener::testCaseEnded(Catch::TestCaseStats const & testCaseStats)
```

AST · строки 35–39

```
36 Если ( testCaseStats.stdOut.empty() )
37   Операция — std::cerr << "X25 - ERROR: empty stdout\n"
```

<a id="sym-1785228"></a>

## __anon694596360111::TestReporter::TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X26-ReporterPreferencesForPassingAssertionsIsRespected.cpp, строка 25 · function

```
__anon694596360111::TestReporter::TestReporter(Catch::ReporterConfig && _config)
```

AST · строки 25–29

```
25 Инициализирует — : StreamingReporterBase(std::move(_config))
27 Записывает в m_preferences.shouldReportAllAssertions значение false
28 Операция — std::cout << "X26 - TestReporter constructed\n"
```

<a id="sym-1785229"></a>

## __anon694596360111::TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X26-ReporterPreferencesForPassingAssertionsIsRespected.cpp, строка 31 · function

```
std::string __anon694596360111::TestReporter::getDescription()
```

AST · строки 31–33

```
32 Возвращает "X26 - test reporter that opts out of passing assertions"
```

<a id="sym-1785230"></a>

## __anon694596360111::TestReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X26-ReporterPreferencesForPassingAssertionsIsRespected.cpp, строка 36 · function

```
void __anon694596360111::TestReporter::assertionEnded(Catch::AssertionStats const &)
```

AST · строки 36–38

```
37 Операция — std::cerr << "X26 - assertionEnded\n"
```

<a id="sym-1785231"></a>

## __anon694596360111::TestReporter::~TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X26-ReporterPreferencesForPassingAssertionsIsRespected.cpp, строка 43 · prototype

```
__anon694596360111::TestReporter::~TestReporter()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785232"></a>

## TestReporter::stdOutString

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 32 · function

```
std::string TestReporter::stdOutString(uint64_t iter)
```

AST · строки 32–34

```
33 Возвращает "stdout " + std::to_string( iter ) + '\n'
```

<a id="sym-1785233"></a>

## TestReporter::stdErrString

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 35 · function

```
std::string TestReporter::stdErrString(uint64_t iter)
```

AST · строки 35–37

```
36 Возвращает "stderr " + std::to_string( iter ) + '\n'
```

<a id="sym-1785234"></a>

## TestReporter::TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 40 · function

```
TestReporter::TestReporter(Catch::ReporterConfig && _config)
```

AST · строки 40–44

```
40 Инициализирует — : StreamingReporterBase( std::move(_config) )
42 Записывает в m_preferences.shouldRedirectStdOut значение true
43 Операция — std::cout << "X27 - TestReporter constructed\n"
```

<a id="sym-1785235"></a>

## TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 46 · function

```
std::string TestReporter::getDescription()
```

AST · строки 46–48

```
47 Возвращает "X27 test reporter"
```

<a id="sym-1785236"></a>

## TestReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 50 · function

```
void TestReporter::testCasePartialEnded(Catch::TestCaseStats const & stats,uint64_t iter)
```

AST · строки 50–58

```
52 Если ( stats.stdOut != stdOutString( iter ) )
53   Операция — std::cerr << "X27 ERROR in partial stdout\n" << stats.stdOut
55 Если ( stats.stdErr != stdErrString( iter ) )
56   Операция — std::cerr << "X27 ERROR in partial stderr\n" << stats.stdErr
```

<a id="sym-1785237"></a>

## TestReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 60 · function

```
void TestReporter::testCaseEnded(Catch::TestCaseStats const & stats)
```

AST · строки 60–67

```
61 Если ( stats.stdOut != "stdout 0\nstdout 1\nstdout 2\nstdout 3\nstdout 4\nstdout 5\n" )
62   Операция — std::cerr << "X27 ERROR in full stdout\n" << stats.stdOut
64 Если ( stats.stdErr != "stderr 0\nstderr 1\nstderr 2\nstderr 3\nstderr 4\nstderr 5\n" )
65   Операция — std::cerr << "X27 ERROR in full stderr\n" << stats.stdErr
```

<a id="sym-1785238"></a>

## TestReporter::~TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X27-CapturedStdoutInTestCaseEvents.cpp, строка 72 · prototype

```
TestReporter::~TestReporter()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785239"></a>

## __anon88cd3ed80111::TestListener::TestListener

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 35 · function

```
__anon88cd3ed80111::TestListener::TestListener(Catch::IConfig const * config)
```

AST · строки 35–38

```
35 Инициализирует — : EventListenerBase( config )
37 Операция — std::cout << "X28 - TestListener constructed.\n"
```

<a id="sym-1785240"></a>

## __anon88cd3ed80111::TestListener::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 40 · function

```
void __anon88cd3ed80111::TestListener::testRunStarting(Catch::TestRunInfo const &)
```

Выполняет присваивание testRunStartingReceivedByListener из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–42

```
41 Записывает в testRunStartingReceivedByListener значение true
```

<a id="sym-1785241"></a>

## __anon88cd3ed80111::TestListener::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 44 · function

```
void __anon88cd3ed80111::TestListener::testRunEnded(Catch::TestRunStats const &)
```

Выполняет присваивание testRunEndedReceivedByListener из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–46

```
45 Записывает в testRunEndedReceivedByListener значение true
```

<a id="sym-1785242"></a>

## __anon88cd3ed80111::TestListener::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 48 · function

```
void __anon88cd3ed80111::TestListener::assertionStarting(Catch::AssertionInfo const &)
```

Выполняет присваивание assertionStartingReceivedByListener из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–50

```
49 Записывает в assertionStartingReceivedByListener значение true
```

<a id="sym-1785243"></a>

## __anon88cd3ed80111::TestListener::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 52 · function

```
void __anon88cd3ed80111::TestListener::assertionEnded(Catch::AssertionStats const &)
```

Выполняет присваивание assertionEndedReceivedByListener из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–54

```
53 Записывает в assertionEndedReceivedByListener значение true
```

<a id="sym-1785244"></a>

## __anon88cd3ed80111::TestReporter::TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 59 · function

```
__anon88cd3ed80111::TestReporter::TestReporter(Catch::ReporterConfig && _config)
```

AST · строки 59–62

```
59 Инициализирует — : StreamingReporterBase( std::move(_config) )
61 Операция — std::cout << "X28 - TestReporter constructed\n"
```

<a id="sym-1785245"></a>

## __anon88cd3ed80111::TestReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 64 · function

```
void __anon88cd3ed80111::TestReporter::testRunStarting(Catch::TestRunInfo const &)
```

AST · строки 64–68

```
65 Если ( !testRunStartingReceivedByListener )
66   Операция — std::cout << "X28 - ERROR\n"
```

<a id="sym-1785246"></a>

## __anon88cd3ed80111::TestReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 70 · function

```
void __anon88cd3ed80111::TestReporter::testRunEnded(Catch::TestRunStats const &)
```

AST · строки 70–74

```
71 Если ( !testRunEndedReceivedByListener )
72   Операция — std::cout << "X28 - ERROR\n"
```

<a id="sym-1785247"></a>

## __anon88cd3ed80111::TestReporter::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 76 · function

```
void __anon88cd3ed80111::TestReporter::assertionStarting(Catch::AssertionInfo const &)
```

AST · строки 76–80

```
77 Если ( !assertionStartingReceivedByListener )
78   Операция — std::cout << "X28 - ERROR\n"
```

<a id="sym-1785248"></a>

## __anon88cd3ed80111::TestReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 82 · function

```
void __anon88cd3ed80111::TestReporter::assertionEnded(Catch::AssertionStats const &)
```

AST · строки 82–86

```
83 Если ( !assertionEndedReceivedByListener )
84   Операция — std::cout << "X28 - ERROR\n"
```

<a id="sym-1785249"></a>

## __anon88cd3ed80111::TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 88 · function

```
std::string __anon88cd3ed80111::TestReporter::getDescription()
```

AST · строки 88–88

```
88 Возвращает "X28 test reporter"
```

<a id="sym-1785250"></a>

## __anon88cd3ed80111::TestReporter::~TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 92 · prototype

```
__anon88cd3ed80111::TestReporter::~TestReporter()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785251"></a>

## CATCH_REGISTER_LISTENER

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X28-ListenersGetEventsBeforeReporters.cpp, строка 97 · function

```
"test-reporter",TestReporter CATCH_REGISTER_LISTENER(TestListener)
```

Передаёт управление REQUIRE с аргументами  1 == 1 . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 97–99

```
99 Вызывает REQUIRE( 1 == 1 )
```

<a id="sym-1785252"></a>

## TestReporter::TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X29-CustomArgumentsForReporters.cpp, строка 28 · function

```
TestReporter::TestReporter(Catch::ReporterConfig && _config)
```

AST · строки 28–31

```
28 Инициализирует — : StreamingReporterBase( std::move(_config) )
30 Операция — std::cout << "X29 - TestReporter constructed\n"
```

<a id="sym-1785253"></a>

## TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X29-CustomArgumentsForReporters.cpp, строка 33 · function

```
std::string TestReporter::getDescription()
```

AST · строки 33–35

```
34 Возвращает "X29 test reporter"
```

<a id="sym-1785254"></a>

## TestReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X29-CustomArgumentsForReporters.cpp, строка 37 · function

```
void TestReporter::testRunStarting(Catch::TestRunInfo const &)
```

AST · строки 37–51

```
38 Объявляет — std::vector<std::pair<std::string, std::string>> options;
39 Вызывает options.reserve( m_customOptions.size() )
40 Перебор — for ( auto const& kv : m_customOptions )
41   Вызывает options.push_back( kv )
43 Вызывает std::sort( options.begin(), options.end() )
44 Объявляет — bool first = true;
45 Перебор — for ( auto const& kv : options )
46   Если ( !first )
46     Операция — std::cout << "::"
47   Операция — std::cout << kv.first << "=" << kv.second
48   Записывает в first значение false
50 Операция — std::cout << '\n'
```

<a id="sym-1785255"></a>

## TestReporter::~TestReporter

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X29-CustomArgumentsForReporters.cpp, строка 56 · prototype

```
TestReporter::~TestReporter()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785256"></a>

## __anon30eaba150111::TestReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X35-DuplicatedReporterNames.cpp, строка 26 · function

```
std::string __anon30eaba150111::TestReporter::getDescription()
```

AST · строки 26–26

```
26 Возвращает "X35 test reporter"
```

<a id="sym-1785257"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X90-WindowsHeaderInclusion.cpp, строка 20 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785258"></a>

## __anonf3fbe9820102

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X91-AmalgamatedCatch.cpp, строка 25 · function

```
__anonf3fbe9820102(int i)
```

Лямбда AST · строки 25–27

```
25 Захват лямбды — []
26 Возвращает i % 2 == 1
```

<a id="sym-1785259"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X93-AllSkipped.cpp, строка 11 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785260"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X93-AllSkipped.cpp, строка 14 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785261"></a>

## SKIP

Source/ThirdParty/Catch2/v3.11.0/tests/ExtraTests/X93-AllSkipped.cpp, строка 15 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785262"></a>

## __anon239518810111::is_permutation

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 18 · function

```
bool __anon239518810111::is_permutation(Range1 const & r1,Range2 const & r2)
```

AST · строки 18–22

```
19 Объявляет — using std::begin;
19 Объявляет — using std::end;
20 Возвращает Catch::Detail::is_permutation( begin( r1 ), end( r1 ), begin( r2 ), end( r2 ), std::equal_to<>{} )
```

<a id="sym-1785263"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 29 · prototype

```
REQUIRE(is_permutation (empty,empty))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785264"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 30 · prototype

```
REQUIRE_FALSE(is_permutation (empty,non_empty))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785265"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 31 · prototype

```
REQUIRE_FALSE(is_permutation (non_empty,empty))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785266"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 39 · prototype

```
REQUIRE_FALSE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785267"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 40 · prototype

```
REQUIRE_FALSE(is_permutation (arr1,arr3))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785268"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 41 · prototype

```
REQUIRE_FALSE(is_permutation (arr2,arr3))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785269"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 48 · prototype

```
REQUIRE_FALSE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785270"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 54 · prototype

```
REQUIRE(is_permutation (arr1,arr1))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785271"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 55 · prototype

```
REQUIRE(is_permutation (arr2,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785272"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 62 · prototype

```
REQUIRE_FALSE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785273"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 68 · prototype

```
REQUIRE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785274"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 74 · prototype

```
REQUIRE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785275"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 80 · prototype

```
REQUIRE(is_permutation (arr1,arr2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785276"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 90 · prototype

```
REQUIRE(is_permutation (range_1,range_2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785277"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Algorithms.tests.cpp, строка 93 · prototype

```
REQUIRE_FALSE(is_permutation (range_1,range_3))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785278"></a>

## foo

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/AssertionHandler.tests.cpp, строка 20 · function

```
int foo(int i)
```

AST · строки 20–23

```
21 Вызывает REQUIRE( i > 10 )
22 Возвращает 42
```

<a id="sym-1785279"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/AssertionHandler.tests.cpp, строка 28 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

Комментарий исходника

```
We should hit this, because CHECK continues on failure
```

<a id="sym-1785280"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/AssertionHandler.tests.cpp, строка 34 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

Комментарий исходника

```
We should not hit this, because REQUIRE does not continue on failure
```

<a id="sym-1785281"></a>

## do_fail

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/AssertionHandler.tests.cpp, строка 37 · function

```
void do_fail()
```

Передаёт управление FAIL с аргументами  "Throw a Catch::TestFailureException" . Сам вызов записан как отдельная инструкция.

AST · строки 37–37

```
37 Вызывает FAIL( "Throw a Catch::TestFailureException" )
```

<a id="sym-1785282"></a>

## CHECK_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/AssertionHandler.tests.cpp, строка 41 · prototype

```
CHECK_NOTHROW(do_fail ())
```

[Одноимённые определения макроса](macros.md#macro-178)

Комментарий исходника

```
Fails, but the error message makes sense.
```

<a id="sym-1785283"></a>

## __anonb065478a0102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 16 · function

```
__anonb065478a0102(int)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Пустое тело функции.
```

<a id="sym-1785284"></a>

## __anonb065478a0202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 17 · function

```
__anonb065478a0202(std::string const&)
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Пустое тело функции.
```

<a id="sym-1785285"></a>

## __anonb065478a0302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 18 · function

```
__anonb065478a0302(std::string const&)
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — []
18 Пустое тело функции.
```

<a id="sym-1785286"></a>

## __anonb065478a0402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 19 · function

```
__anonb065478a0402(int)
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Возвращает 42
```

<a id="sym-1785287"></a>

## unary5

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 20 · prototype

```
void unary5(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785288"></a>

## unary6

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 21 · prototype

```
double unary6(long)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785289"></a>

## binary1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 23 · prototype

```
double binary1(long,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785290"></a>

## __anonb065478a0502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 24 · function

```
__anonb065478a0502(int, char)
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Пустое тело функции.
```

<a id="sym-1785291"></a>

## __anonb065478a0602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 25 · function

```
__anonb065478a0602()
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Пустое тело функции.
```

<a id="sym-1785292"></a>

## __anonb065478a0702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 26 · function

```
__anonb065478a0702()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает 42
```

<a id="sym-1785293"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 28 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary1) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785294"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 29 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary2) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785295"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 30 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary3) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785296"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 31 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary4) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785297"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 32 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary5) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785298"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 33 · prototype

```
STATIC_REQUIRE(Catch::Clara::Detail::is_unary_function_v<decltype(unary6) >)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785299"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 35 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<decltype(binary1) >)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785300"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 36 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<decltype(binary2) >)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785301"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 37 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<decltype(nullary1) >)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785302"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 38 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<decltype(nullary2) >)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785303"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 39 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<int>)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785304"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 40 · prototype

```
STATIC_REQUIRE_FALSE(Catch::Clara::Detail::is_unary_function_v<std::string const &>)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785305"></a>

## parse

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 50 · prototype

```
p. parse(Catch::Clara::Args{ "UnitTest", "foo" } )
```

Реализация для этой записи пока не установлена.

<a id="sym-1785306"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 61 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785307"></a>

## __anonb065478a0802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 72 · function

```
__anonb065478a0802(std::string const& s)
```

Лямбда AST · строки 72–75

```
72 Захват лямбды — [&]
73 Вызывает res.push_back(s)
74 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1785308"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 80 · prototype

```
CHECK_FALSE(parse_result)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785309"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Clara.tests.cpp, строка 85 · prototype

```
CHECK(parse_result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785310"></a>

## __anond35b4d230111::fakeTestCase

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 22 · function

```
auto __anond35b4d230111::fakeTestCase(const char * name,const char * desc="")
```

Возвращает результат Catch::makeTestCaseInfo с аргументами "", { name, desc }, CATCH_INTERNAL_LINEINFO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает Catch::makeTestCaseInfo("", { name, desc }, CATCH_INTERNAL_LINEINFO)
```

<a id="sym-1785311"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 34 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785312"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 40 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785313"></a>

## cfg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 47 · prototype

```
Catch::Config cfg(config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785314"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 73 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785315"></a>

## cfg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 75 · prototype

```
Catch::Config cfg(config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785316"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 82 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785317"></a>

## cfg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 84 · prototype

```
Catch::Config cfg(config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785318"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 92 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785319"></a>

## cfg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 94 · prototype

```
Catch::Config cfg(config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785320"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 108 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785321"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 116 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785322"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 124 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785323"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 138 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785324"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 145 · prototype

```
CHECK(result)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785325"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 346 · prototype

```
CHECK_FALSE(result)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785326"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 355 · prototype

```
CHECK_FALSE(result)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785327"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 370 · prototype

```
CHECK_FALSE(result)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785328"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 407 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

Комментарий исходника

```
This test case succeeds if we can invoke it from the CLI
```

<a id="sym-1785329"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 421 · prototype

```
CAPTURE(spec)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785330"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 424 · prototype

```
REQUIRE_FALSE(result)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785331"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 435 · prototype

```
REQUIRE(result)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785332"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 437 · prototype

```
REQUIRE_FALSE(result)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785333"></a>

## std::tie

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 450 · prototype

```
std::tie(seed_string,seed_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785334"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 454 · prototype

```
CAPTURE(seed_string)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785335"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 458 · prototype

```
REQUIRE(result)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785336"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/CmdLine.tests.cpp, строка 464 · prototype

```
CAPTURE(seed_string)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785337"></a>

## __anondd6644ed0111::TestColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ColourImpl.tests.cpp, строка 19 · function

```
void __anondd6644ed0111::TestColourImpl::use(Catch::Colour::Code colourCode) const
```

AST · строки 19–21

```
20 Операция — m_stream->stream() << "Using code: " << colourCode << '\n'
```

<a id="sym-1785338"></a>

## __anondd6644ed0111::TestStringStream::stream

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ColourImpl.tests.cpp, строка 27 · function

```
std::ostream & __anondd6644ed0111::TestStringStream::stream()
```

Границы Ctags · строки 27–29

```
28 Возвращает m_stream
```

<a id="sym-1785339"></a>

## __anondd6644ed0111::TestStringStream::str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ColourImpl.tests.cpp, строка 31 · function

```
std::string __anondd6644ed0111::TestStringStream::str() const
```

Возвращает результат m_stream.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает m_stream.str()
```

<a id="sym-1785340"></a>

## __anonfe72c52d0102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 25 · function

```
__anonfe72c52d0102()
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Вызывает CATCH_ENFORCE(false, "")
```

<a id="sym-1785341"></a>

## __anonfe72c52d0202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 26 · function

```
__anonfe72c52d0202()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Вызывает CATCH_ENFORCE(true, "")
```

<a id="sym-1785342"></a>

## __anonfe72c52d0311::MoveChecker::MoveChecker

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 95 · prototype

```
__anonfe72c52d0311::MoveChecker::MoveChecker()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785343"></a>

## __anonfe72c52d0311::MoveChecker::MoveChecker

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 96 · prototype

```
__anonfe72c52d0311::MoveChecker::MoveChecker(MoveChecker const & rhs)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785344"></a>

## __anonfe72c52d0311::MoveChecker::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 97 · prototype

```
MoveChecker & __anonfe72c52d0311::MoveChecker::operator =(MoveChecker const & rhs)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1785345"></a>

## __anonfe72c52d0311::MoveChecker::MoveChecker

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 98 · function

```
__anonfe72c52d0311::MoveChecker::MoveChecker(MoveChecker && rhs)
```

Выполняет присваивание rhs.has_moved из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в rhs.has_moved значение true
```

<a id="sym-1785346"></a>

## __anonfe72c52d0311::MoveChecker::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 99 · function

```
MoveChecker & __anonfe72c52d0311::MoveChecker::operator =(MoveChecker && rhs)
```

Границы Ctags · строки 99–102

```
100 Записывает в rhs.has_moved значение true
101 Возвращает *this
```

<a id="sym-1785347"></a>

## opt_A

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 109 · prototype

```
Optional<MoveChecker> opt_A(a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785348"></a>

## opt_B

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 114 · prototype

```
Optional<MoveChecker> opt_B(CATCH_MOVE (a))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785349"></a>

## opt_B

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 122 · prototype

```
Optional<MoveChecker> opt_B(CATCH_MOVE (opt_A))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785350"></a>

## opt_B

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Details.tests.cpp, строка 126 · prototype

```
Optional<MoveChecker> opt_B(opt_A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785351"></a>

## convertToBits

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 23 · prototype

```
CHECK (==1) convertToBits(std::numeric_limits<float>::denorm_min ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1785352"></a>

## convertToBits

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 24 · prototype

```
CHECK (==1) convertToBits(std::numeric_limits<double>::denorm_min ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1785353"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 32 · prototype

```
CHECK (==0) ulpDistance(FP{},FP{} )
```

Комментарий исходника

```
Distance between zeros is zero
```

<a id="sym-1785354"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 38 · prototype

```
CHECK (==0) ulpDistance(infinity,infinity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785355"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 43 · prototype

```
CHECK (==1) ulpDistance(max_finite,infinity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785356"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 49 · prototype

```
CHECK (2* ==ulpDistance (FP{ -2. },FP{ 2. } )) ulpDistance(FP{ -2. },FP{} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1785357"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 51 · prototype

```
CHECK (2* ==ulpDistance (FP{ -2. },FP{ 2. } )) ulpDistance(FP{ 2. },FP{} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1785358"></a>

## ulpDistance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 55 · prototype

```
CHECK (==1) ulpDistance(std::numeric_limits<FP>::denorm_min (),FP{} )
```

Комментарий исходника

```
Denorms are supported
```

<a id="sym-1785359"></a>

## __anon9edcfae50102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 108 · function

```
__anon9edcfae50102( TestType a, TestType b )
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — []
109 Возвращает count_equidistant_floats( a, b, Catch::Detail::gamma( a, b ) )
```

<a id="sym-1785360"></a>

## __anon9edcfae50202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 119 · function

```
__anon9edcfae50202( auto a, auto b )
```

Лямбда AST · строки 119–121

```
119 Захват лямбды — []
120 Возвращает count_equidistant_floats( a, b, Catch::Detail::gamma( a, b ) )
```

<a id="sym-1785361"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 133 · prototype

```
STATIC_REQUIRE(std::is_same<std::uint64_t,decltype(count_floats_with_scaled_ulp (0.,1.)) >::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785362"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/FloatingPoint.tests.cpp, строка 136 · prototype

```
STATIC_REQUIRE(std::is_same<std::uint32_t,decltype(count_floats_with_scaled_ulp (0.f,1.f)) >::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785363"></a>

## __anon3200e1730102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 68 · function

```
__anon3200e1730102(int i)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает i != 2
```

<a id="sym-1785364"></a>

## __anon3200e1730202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 75 · function

```
__anon3200e1730202(int i)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Возвращает i != 2
```

<a id="sym-1785365"></a>

## __anon3200e1730302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 83 · function

```
__anon3200e1730302(int)
```

Лямбда AST · строки 83–83

```
83 Захват лямбды — []
83 Возвращает false
```

<a id="sym-1785366"></a>

## __anon3200e1730402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 85 · function

```
__anon3200e1730402(int)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — []
85 Возвращает false
```

<a id="sym-1785367"></a>

## __anon3200e1730502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 92 · function

```
__anon3200e1730502
```

Лямбда AST · строки 92–95

```
92 Захват лямбды — [&]
93 Объявляет — const auto predicate = [&](int i) { return i != *evilNumber; };
94 Возвращает filter(predicate, values({ 2, 1, 2, 3, 2, 2 }))
```

<a id="sym-1785368"></a>

## __anon3200e1730502::__anon3200e1730602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 93 · function

```
__anon3200e1730502::__anon3200e1730602(int i)
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [&]
93 Возвращает i != *evilNumber
```

<a id="sym-1785369"></a>

## __anon3200e1730702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 117 · function

```
__anon3200e1730702(int i)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает 2.0 * i
```

<a id="sym-1785370"></a>

## __anon3200e1730802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 126 · function

```
__anon3200e1730802(int i)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает 2.0 * i
```

<a id="sym-1785371"></a>

## __anon3200e1730911::non_copyable::non_copyable

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 324 · prototype

```
__anon3200e1730911::non_copyable::non_copyable()
```

Явное объявление · строки 324–324

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785372"></a>

## __anon3200e1730911::non_copyable::non_copyable

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 325 · prototype

```
__anon3200e1730911::non_copyable::non_copyable(non_copyable const &)
```

Явное объявление · строки 325–325

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1785373"></a>

## __anon3200e1730911::non_copyable::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 326 · prototype

```
non_copyable & __anon3200e1730911::non_copyable::operator =(non_copyable const &)
```

Явное объявление · строки 326–326

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1785374"></a>

## __anon3200e1730911::TestGen::TestGen

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 335 · function

```
__anon3200e1730911::TestGen::TestGen(non_copyable const & nc)
```

AST · строки 335–336

```
335 Инициализирует — : current_number(nc.value)
336 Пустое тело функции.
```

<a id="sym-1785375"></a>

## __anon3200e1730911::TestGen::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 338 · prototype

```
int const & __anon3200e1730911::TestGen::get() const
```

[Разбор связанной реализации](symbols-1786.md#sym-1785377)

<a id="sym-1785376"></a>

## __anon3200e1730911::TestGen::next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 339 · function

```
bool __anon3200e1730911::TestGen::next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 339–341

```
340 Возвращает false
```

<a id="sym-1785377"></a>

## __anon3200e1730911::TestGen::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 345 · function

```
int const & __anon3200e1730911::TestGen::get() const
```

Границы Ctags · строки 345–347

```
346 Возвращает current_number
```

<a id="sym-1785378"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 372 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785379"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 382 · prototype

```
random1. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785380"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 382 · prototype

```
random2. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785381"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 394 · prototype

```
random1. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785382"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 394 · prototype

```
random2. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785383"></a>

## __anon3200e1730a11::always_true

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 409 · function

```
bool __anon3200e1730a11::always_true(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 409–411

```
410 Возвращает true
```

<a id="sym-1785384"></a>

## __anon3200e1730a11::is_even

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 413 · function

```
bool __anon3200e1730a11::is_even(int n)
```

AST · строки 413–415

```
414 Возвращает n % 2 == 0
```

<a id="sym-1785385"></a>

## __anon3200e1730a11::is_multiple_of_3

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 417 · function

```
bool __anon3200e1730a11::is_multiple_of_3(int n)
```

AST · строки 417–419

```
418 Возвращает n % 3 == 0
```

<a id="sym-1785386"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 430 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(str) ,const char * >::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785387"></a>

## __anon3200e1730b11::CustomStringifyGenerator::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 461 · function

```
std::string __anon3200e1730b11::CustomStringifyGenerator::stringifyImpl() const
```

AST · строки 461–463

```
462 Возвращает m_first ? "first" : "second"
```

<a id="sym-1785388"></a>

## __anon3200e1730b11::CustomStringifyGenerator::next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 465 · function

```
bool __anon3200e1730b11::CustomStringifyGenerator::next()
```

AST · строки 465–471

```
466 Если ( m_first )
467   Записывает в m_first значение false
468   Возвращает true
470 Возвращает false
```

<a id="sym-1785389"></a>

## __anon3200e1730b11::CustomStringifyGenerator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 474 · prototype

```
bool const & __anon3200e1730b11::CustomStringifyGenerator::get() const
```

[Разбор связанной реализации](symbols-1786.md#sym-1785390)

<a id="sym-1785390"></a>

## __anon3200e1730b11::CustomStringifyGenerator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 478 · function

```
bool const & __anon3200e1730b11::CustomStringifyGenerator::get() const
```

Границы Ctags · строки 478–478

```
478 Возвращает m_first
```

<a id="sym-1785391"></a>

## __anon3200e1730c11::StringifyCountingGenerator::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 495 · function

```
std::string __anon3200e1730c11::StringifyCountingGenerator::stringifyImpl() const
```

AST · строки 495–498

```
496 Операция — ++m_stringificationCalls
497 Возвращает m_first ? "first" : "second"
```

<a id="sym-1785392"></a>

## __anon3200e1730c11::StringifyCountingGenerator::next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 500 · function

```
bool __anon3200e1730c11::StringifyCountingGenerator::next()
```

AST · строки 500–506

```
501 Если ( m_first )
502   Записывает в m_first значение false
503   Возвращает true
505 Возвращает false
```

<a id="sym-1785393"></a>

## __anon3200e1730c11::StringifyCountingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 510 · prototype

```
bool const & __anon3200e1730c11::StringifyCountingGenerator::get() const
```

[Разбор связанной реализации](symbols-1786.md#sym-1785395)

<a id="sym-1785394"></a>

## __anon3200e1730c11::StringifyCountingGenerator::stringificationCalls

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 511 · function

```
size_t __anon3200e1730c11::StringifyCountingGenerator::stringificationCalls() const
```

AST · строки 511–511

```
511 Возвращает m_stringificationCalls
```

<a id="sym-1785395"></a>

## __anon3200e1730c11::StringifyCountingGenerator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 515 · function

```
bool const & __anon3200e1730c11::StringifyCountingGenerator::get() const
```

Границы Ctags · строки 515–515

```
515 Возвращает m_first
```

<a id="sym-1785396"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 539 · prototype

```
rng1. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785397"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 539 · prototype

```
rng2. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785398"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 548 · prototype

```
rng1. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785399"></a>

## next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 549 · prototype

```
rng2. next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785400"></a>

## __anon3200e1730d02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/GeneratorsImpl.tests.cpp, строка 559 · function

```
__anon3200e1730d02( int )
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — []
559 Возвращает false
```

<a id="sym-1785401"></a>

## __anonbcd114b50111::CommutativeMultCheck

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 16 · function

```
void __anonbcd114b50111::CommutativeMultCheck(Int a,Int b,Int upper_result,Int lower_result)
```

AST · строки 16–23

```
17 Объявляет — using Catch::Detail::extendedMult;
18 Объявляет — using Catch::Detail::ExtendedMultResult;
19 Вызывает CHECK( extendedMult( a, b ) == ExtendedMultResult<Int>{ upper_result, lower_result } )
21 Вызывает CHECK( extendedMult( b, a ) == ExtendedMultResult<Int>{ upper_result, lower_result } )
```

<a id="sym-1785402"></a>

## __anonbcd114b50111::extendedMultNaive

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 27 · function

```
Catch::Detail::ExtendedMultResult<std::uint64_t> __anonbcd114b50111::extendedMultNaive(std::uint64_t lhs,std::uint64_t rhs)
```

AST · строки 27–73

```
42 Операция — #define CarryBits( x ) ( x >> 32 )
43 Операция — #define Digits( x ) ( x & 0xFF'FF'FF'FF )
45 Объявляет — auto r2l2 = Digits( rhs ) * Digits( lhs );
46 Объявляет — auto r2l1 = Digits( rhs ) * CarryBits( lhs );
47 Объявляет — auto r1l2 = CarryBits( rhs ) * Digits( lhs );
48 Объявляет — auto r1l1 = CarryBits( rhs ) * CarryBits( lhs );
51 Объявляет — auto d = Digits( r2l2 );
52 Объявляет — auto c = CarryBits( r2l2 ) + Digits( r2l1 ) + Digits( r1l2 );
53 Объявляет — auto b = CarryBits( r2l1 ) + CarryBits( r1l2 ) + Digits( r1l1 );
54 Объявляет — auto a = CarryBits( r1l1 );
57 Обновляет c операцией += с CarryBits( d )
58 Обновляет b операцией += с CarryBits( c )
59 Обновляет a операцией += с CarryBits( b )
62 Записывает в c значение Digits( c )
63 Записывает в b значение Digits( b )
64 Записывает в a значение Digits( a )
66 Операция — #undef CarryBits
67 Операция — #undef Digits
69 Возвращает { a << 32 | b, // upper 64 bits c << 32 | d // lower 64 bits }
```

<a id="sym-1785403"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 127 · prototype

```
CAPTURE(a,b)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785404"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 149 · prototype

```
STATIC_REQUIRE(std::is_unsigned<DoubleWidthUnsignedType_t<std::uint8_t>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785405"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 151 · prototype

```
STATIC_REQUIRE(std::is_unsigned<DoubleWidthUnsignedType_t<std::uint16_t>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785406"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Integer.tests.cpp, строка 153 · prototype

```
STATIC_REQUIRE(std::is_unsigned<DoubleWidthUnsignedType_t<std::uint32_t>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785407"></a>

## __anond4e5dc2f0111::manual_clock::now

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 36 · function

```
time_point __anond4e5dc2f0111::manual_clock::now()
```

AST · строки 36–38

```
37 Возвращает time_point(duration(tick()))
```

<a id="sym-1785408"></a>

## __anond4e5dc2f0111::manual_clock::advance

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 40 · function

```
void __anond4e5dc2f0111::manual_clock::advance(int ticks=1)
```

AST · строки 40–42

```
41 Обновляет tick() операцией += с ticks
```

<a id="sym-1785409"></a>

## __anond4e5dc2f0111::manual_clock::tick

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 45 · function

```
rep & __anond4e5dc2f0111::manual_clock::tick()
```

Границы Ctags · строки 45–48

```
46 Объявляет — static rep the_tick = 0;
47 Возвращает the_tick
```

<a id="sym-1785410"></a>

## __anond4e5dc2f0111::counting_clock::now

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 59 · function

```
time_point __anond4e5dc2f0111::counting_clock::now()
```

AST · строки 59–62

```
60 Объявляет — static rep ticks = 0;
61 Возвращает time_point(duration(ticks += rate()))
```

<a id="sym-1785411"></a>

## __anond4e5dc2f0111::counting_clock::set_rate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 64 · function

```
void __anond4e5dc2f0111::counting_clock::set_rate(rep new_rate)
```

AST · строки 64–64

```
64 Записывает в rate() значение new_rate
```

<a id="sym-1785412"></a>

## __anond4e5dc2f0111::counting_clock::rate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 67 · function

```
rep & __anond4e5dc2f0111::counting_clock::rate()
```

Границы Ctags · строки 67–70

```
68 Объявляет — static rep the_rate = 1;
69 Возвращает the_rate
```

<a id="sym-1785413"></a>

## __anond4e5dc2f0111::TestChronometerModel::start

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 77 · function

```
void __anond4e5dc2f0111::TestChronometerModel::start()
```

AST · строки 77–77

```
77 Операция — ++started
```

<a id="sym-1785414"></a>

## __anond4e5dc2f0111::TestChronometerModel::finish

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 78 · function

```
void __anond4e5dc2f0111::TestChronometerModel::finish()
```

AST · строки 78–78

```
78 Операция — ++finished
```

<a id="sym-1785415"></a>

## counting_clock::set_rate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 84 · prototype

```
counting_clock::set_rate(rate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1786.md#sym-1785429)

<a id="sym-1785416"></a>

## counting_clock::set_rate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 96 · prototype

```
counting_clock::set_rate(rate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1786.md#sym-1785429)

<a id="sym-1785417"></a>

## counting_clock::set_rate

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 110 · prototype

```
counting_clock::set_rate(rate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 421](symbols-1786.md#sym-1785429)

<a id="sym-1785418"></a>

## __anond4e5dc2f0402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 124 · function

```
__anond4e5dc2f0402
```

Лямбда AST · строки 124–128

```
124 Захват лямбды — [&]
125 Вызывает CHECK(model.started == 1)
126 Вызывает CHECK(model.finished == 0)
127 Операция — ++called
```

<a id="sym-1785419"></a>

## fn

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 130 · prototype

```
fn(meter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785420"></a>

## __anond4e5dc2f0502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 141 · function

```
__anond4e5dc2f0502(Catch::Benchmark::Chronometer)
```

Лямбда AST · строки 141–145

```
141 Захват лямбды — [&]
142 Вызывает CHECK(model.started == 0)
143 Вызывает CHECK(model.finished == 0)
144 Операция — ++called
```

<a id="sym-1785421"></a>

## fn

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 147 · prototype

```
fn(meter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785422"></a>

## __anond4e5dc2f0602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 164 · function

```
__anond4e5dc2f0602( double const* a, double const* b )
```

Лямбда AST · строки 164–167

```
164 Захват лямбды — []
165 Объявляет — auto sum = std::accumulate(a, b, 0.);
166 Возвращает sum / (b - a)
```

<a id="sym-1785423"></a>

## __anond4e5dc2f0702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 223 · function

```
__anond4e5dc2f0702(Catch::Benchmark::OutlierClassification o, int los, int lom, int him, int his)
```

Лямбда AST · строки 223–229

```
223 Захват лямбды — []
224 Вызывает REQUIRE(o.low_severe == los)
225 Вызывает REQUIRE(o.low_mild == lom)
226 Вызывает REQUIRE(o.high_mild == him)
227 Вызывает REQUIRE(o.high_severe == his)
228 Вызывает REQUIRE(o.total() == los + lom + him + his)
```

<a id="sym-1785424"></a>

## __anond4e5dc2f0802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 363 · function

```
int __anond4e5dc2f0802(int x)
```

Лямбда AST · строки 363–368

```
363 Захват лямбды — [&old_x]
364 Вызывает CHECK(x >= old_x)
365 Вызывает manual_clock::advance(x)
366 Записывает в old_x значение x
367 Возвращает x + 17
```

<a id="sym-1785425"></a>

## __anond4e5dc2f0902

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 379 · function

```
int __anond4e5dc2f0902(Catch::Benchmark::Chronometer meter)
```

Лямбда AST · строки 379–387

```
379 Захват лямбды — [&old_runs]
380 Вызывает CHECK(meter.runs() >= old_runs)
381 Вызывает manual_clock::advance(100)
382 Вызывает meter.measure([] { manual_clock::advance(1); })
385 Записывает в old_runs значение meter.runs()
386 Возвращает meter.runs() + 17
```

<a id="sym-1785426"></a>

## __anond4e5dc2f0902::__anond4e5dc2f0a02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 382 · function

```
__anond4e5dc2f0902::__anond4e5dc2f0a02
```

Лямбда AST · строки 382–384

```
382 Захват лямбды — []
383 Вызывает manual_clock::advance(1)
```

<a id="sym-1785427"></a>

## __anond4e5dc2f0b02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 396 · function

```
int __anond4e5dc2f0b02(int x)
```

Лямбда AST · строки 396–400

```
396 Захват лямбды — []
397 Вызывает CHECK(x == 17)
398 Вызывает manual_clock::advance(42)
399 Возвращает 23
```

<a id="sym-1785428"></a>

## __anond4e5dc2f0c02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 401 · function

```
int __anond4e5dc2f0c02(int x)
```

Лямбда AST · строки 401–405

```
401 Захват лямбды — []
402 Вызывает CHECK(x == 23)
403 Вызывает manual_clock::advance(69)
404 Возвращает 17
```

<a id="sym-1785429"></a>

## __anond4e5dc2f0d02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 420 · function

```
__anond4e5dc2f0d02()
```

Лямбда AST · строки 420–423

```
420 Захват лямбды — []
421 Вызывает counting_clock::set_rate(100000)
422 Вызывает meter.measure([] { return counting_clock::now(); })
```

<a id="sym-1785430"></a>

## __anond4e5dc2f0d02::__anond4e5dc2f0e02

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/InternalBenchmark.tests.cpp, строка 422 · function

```
__anond4e5dc2f0d02::__anond4e5dc2f0e02
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — []
422 Возвращает counting_clock::now()
```

<a id="sym-1785431"></a>

## __anon2100db410111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 19 · function

```
std::ostream & __anon2100db410111::operator <<(std::ostream & os,Custom const &)
```

Границы Ctags · строки 19–21

```
20 Возвращает os << "custom"
```

<a id="sym-1785432"></a>

## __anon2100db410111::write

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 43 · prototype

```
writer.write ("true"). __anon2100db410111::write(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785433"></a>

## __anon2100db410111::write

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 44 · prototype

```
writer.write ("false"). __anon2100db410111::write(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785434"></a>

## __anon2100db410111::writeArray

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 46 · prototype

```
writer.write ("array"). __anon2100db410111::writeArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785435"></a>

## __anon2100db410111::writeObject

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 62 · prototype

```
writer.write ("empty_object"). __anon2100db410111::writeObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785436"></a>

## __anon2100db410111::writeObject

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 64 · prototype

```
writer.write ("fully_object"). __anon2100db410111::writeObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785437"></a>

## __anon2100db410111::write

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 84 · prototype

```
writer. __anon2100db410111::write(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785438"></a>

## __anon2100db410111::write

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 85 · prototype

```
writer. __anon2100db410111::write(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785439"></a>

## __anon2100db410111::writeObject

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 87 · prototype

```
writer. __anon2100db410111::writeObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785440"></a>

## __anon2100db410111::writeArray

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 88 · prototype

```
writer. __anon2100db410111::writeArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785441"></a>

## __anon2100db410111::std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 159 · function

```
BENCHMARK_ADVANCED ("write string, no-escaping, len="+)(Catch::Benchmark::Chronometer meter) __anon2100db410111::std::to_string(input_length)
```

Границы Ctags · строки 159–165

```
161 Объявляет — std::stringstream sstream;
162 Вызывает meter.measure( [&]( int ) { Catch::JsonValueWriter( sstream ).write( test_input ); } )
```

<a id="sym-1785442"></a>

## __anon2100db410111::std::to_string::__anon2100db410202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 162 · function

```
__anon2100db410111::std::to_string::__anon2100db410202( int )
```

Лямбда AST · строки 162–164

```
162 Захват лямбды — [&]
163 Вызывает Catch::JsonValueWriter( sstream ).write( test_input )
```

<a id="sym-1785443"></a>

## __anon2100db410111::std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 169 · function

```
BENCHMARK_ADVANCED ("write string, all-escaped, len="+)(Catch::Benchmark::Chronometer meter) __anon2100db410111::std::to_string(input_length)
```

Границы Ctags · строки 169–175

```
171 Объявляет — std::stringstream sstream;
172 Вызывает meter.measure( [&]( int ) { Catch::JsonValueWriter( sstream ).write( escape_input ); } )
```

<a id="sym-1785444"></a>

## __anon2100db410111::std::to_string::__anon2100db410302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Json.tests.cpp, строка 172 · function

```
__anon2100db410111::std::to_string::__anon2100db410302( int )
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — [&]
173 Вызывает Catch::JsonValueWriter( sstream ).write( escape_input )
```

<a id="sym-1785445"></a>

## __anon6962fd2a0111::makeNAL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 17 · function

```
Catch::TestCaseTracking::NameAndLocationRef __anon6962fd2a0111::makeNAL(StringRef name)
```

AST · строки 17–19

```
18 Возвращает Catch::TestCaseTracking::NameAndLocationRef( name, Catch::SourceLineInfo("",0) )
```

<a id="sym-1785446"></a>

## startRun

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 25 · prototype

```
ctx. startRun()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785447"></a>

## startCycle

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 26 · prototype

```
ctx. startCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785448"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 36 · prototype

```
s1. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785449"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 40 · prototype

```
testCase. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785450"></a>

## fail

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 46 · prototype

```
s1. fail()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785451"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 51 · prototype

```
testCase. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785452"></a>

## startCycle

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 56 · prototype

```
ctx. startCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785453"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 63 · prototype

```
testCase2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785454"></a>

## startCycle

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 69 · prototype

```
ctx. startCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785455"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 79 · prototype

```
s2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785456"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 82 · prototype

```
testCase2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785457"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 89 · prototype

```
s1. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785458"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 94 · prototype

```
testCase. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785459"></a>

## startCycle

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 98 · prototype

```
ctx. startCycle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785460"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 111 · prototype

```
s2b. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785461"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 117 · prototype

```
testCase2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785462"></a>

## fail

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 121 · prototype

```
s2b. fail()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785463"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 127 · prototype

```
testCase2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785464"></a>

## startCycle

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 131 · prototype

```
ctx. startCycle()
```

Комментарий исходника

```
Need a final cycle
```

<a id="sym-1785465"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 141 · prototype

```
testCase3. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785466"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 151 · prototype

```
s2. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785467"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 155 · prototype

```
s1. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785468"></a>

## close

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 159 · prototype

```
testCase. close()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785469"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 200 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785470"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 201 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785471"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 204 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785472"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 205 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785473"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 218 · prototype

```
REQUIRE(m)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785474"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 224 · prototype

```
REQUIRE(m)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785475"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 230 · prototype

```
REQUIRE(m)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785476"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 231 · prototype

```
REQUIRE(n)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785477"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 244 · prototype

```
CAPTURE(i,j,k)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785478"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 245 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785479"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/PartTracker.tests.cpp, строка 253 · prototype

```
REQUIRE(m)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785480"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 25 · prototype

```
REQUIRE (==0xfcdb943b) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785481"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 26 · prototype

```
REQUIRE (==0x6f55b921) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785482"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 27 · prototype

```
REQUIRE (==0x4c17a916) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785483"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 28 · prototype

```
REQUIRE (==0x71eae25f) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785484"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 29 · prototype

```
REQUIRE (==0x6ce7909c) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785485"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 33 · prototype

```
REQUIRE (==0x57c08495) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785486"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 34 · prototype

```
REQUIRE (==0x33c956ac) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785487"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 35 · prototype

```
REQUIRE (==0x2206fd76) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785488"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 36 · prototype

```
REQUIRE (==0x3501a35b) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785489"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 37 · prototype

```
REQUIRE (==0xfdffb30f) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785490"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 41 · prototype

```
REQUIRE (==0x57c08495) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785491"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 42 · prototype

```
REQUIRE (==0x33c956ac) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785492"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 43 · prototype

```
REQUIRE (==0x2206fd76) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785493"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 44 · prototype

```
REQUIRE (==0x3501a35b) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785494"></a>

## rng

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 45 · prototype

```
REQUIRE (==0xfdffb30f) rng()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785495"></a>

## REQUIRE_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 69 · prototype

```
REQUIRE_NOTHROW(Catch::generateRandomSeed (method))
```

[Одноимённые определения макроса](macros.md#macro-1735)

Употребления имени в той же области · [строка 59](symbols-1786.md#sym-1785209) · [строка 69](symbols-1786.md#sym-1785725)

<a id="sym-1785496"></a>

## pcg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 75 · prototype

```
Catch::SimplePcg32 pcg(rd ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1785497"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 82 · prototype

```
REQUIRE_FALSE(std::isinf (ret))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785498"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 83 · prototype

```
REQUIRE_FALSE(std::isnan (ret))
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785499"></a>

## __anonaa0a14fd0111::CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 121 · function

```
void __anonaa0a14fd0111::CheckReturnValue(Catch::uniform_integer_distribution<T> & dist,Catch::SimplePcg32 & rng,T target)
```

AST · строки 121–128

```
124 Вызывает REQUIRE( dist.a() == dist.b() )
125 Цикл — for (int i = 0; i < 1'000; ++i)
126   Вызывает REQUIRE( dist( rng ) == target )
```

<a id="sym-1785500"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 150 · prototype

```
CAPTURE(seed)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785501"></a>

## pcg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 151 · prototype

```
Catch::SimplePcg32 pcg(seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785502"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 157 · prototype

```
Catch::uniform_integer_distribution<TestType> dist(lowest,lowest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785503"></a>

## CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 158 · prototype

```
CheckReturnValue(dist,pcg,lowest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785504"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 162 · prototype

```
Catch::uniform_integer_distribution<TestType> dist(highest,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785505"></a>

## CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 163 · prototype

```
CheckReturnValue(dist,pcg,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785506"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 167 · prototype

```
Catch::uniform_integer_distribution<TestType> dist(some,some)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785507"></a>

## CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 168 · prototype

```
CheckReturnValue(dist,pcg,some)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785508"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 179 · prototype

```
CAPTURE(seed)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785509"></a>

## pcg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 180 · prototype

```
Catch::SimplePcg32 pcg(seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785510"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 185 · prototype

```
Catch::uniform_integer_distribution<bool> dist(false,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785511"></a>

## CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 186 · prototype

```
CheckReturnValue(dist,pcg,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785512"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 189 · prototype

```
Catch::uniform_integer_distribution<bool> dist(true,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785513"></a>

## CheckReturnValue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 190 · prototype

```
CheckReturnValue(dist,pcg,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785514"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 211 · prototype

```
CAPTURE(seed)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785515"></a>

## pcg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 212 · prototype

```
Catch::SimplePcg32 pcg(seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785516"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 216 · prototype

```
Catch::uniform_integer_distribution<TestType> dist(lowest,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785517"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 217 · prototype

```
STATIC_REQUIRE(std::is_same<TestType,decltype(dist (pcg)) >::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785518"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 487 · prototype

```
Catch::uniform_integer_distribution<TestType> dist(lowest,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785519"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 495 · prototype

```
REQUIRE_THAT(generated,Catch::Matchers::RangeEquals (uniform_integer_test_params<TestType>::expected))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785520"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 579 · prototype

```
Catch::uniform_floating_point_distribution<TestType> dist(lowest,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785521"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 587 · prototype

```
REQUIRE_THAT(generated,Catch::Matchers::RangeEquals (uniform_fp_test_params<TestType>::expected))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785522"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 598 · prototype

```
CAPTURE(seed)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785523"></a>

## pcg

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 599 · prototype

```
Catch::SimplePcg32 pcg(seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785524"></a>

## dist

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 602 · prototype

```
Catch::uniform_floating_point_distribution<TestType> dist(highest,highest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785525"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/RandomNumberGeneration.tests.cpp, строка 607 · prototype

```
REQUIRE(Catch::Detail::directCompare (dist (pcg),highest))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785526"></a>

## __anon8fe736ed0111::StringIStream::stream

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 32 · function

```
std::ostream & __anon8fe736ed0111::StringIStream::stream()
```

Границы Ctags · строки 32–32

```
32 Возвращает sstr
```

<a id="sym-1785527"></a>

## __anon8fe736ed0111::StringIStream::str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 33 · function

```
std::string __anon8fe736ed0111::StringIStream::str() const
```

Возвращает результат sstr.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает sstr.str()
```

<a id="sym-1785528"></a>

## __anon8fe736ed0111::makeDummyRepConfig

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 39 · function

```
Catch::ReporterConfig __anon8fe736ed0111::makeDummyRepConfig(Catch::Config const & config)
```

AST · строки 39–45

```
40 Возвращает Catch::ReporterConfig{ &config, Catch::Detail::make_unique<StringIStream>(), Catch::ColourMode::None, {} }
```

<a id="sym-1785529"></a>

## config

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 114 · prototype

```
Catch::Config config(cfg_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785530"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 154 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785531"></a>

## __anon8fe736ed0211::MockListener::MockListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 164 · function

```
__anon8fe736ed0211::MockListener::MockListener(std::string witness,std::vector<std::string> & recorder,Catch::IConfig const * config)
```

AST · строки 164–170

```
166 Инициализирует — : EventListenerBase( config ), m_witness( CATCH_MOVE(witness) ), m_recorder( recorder )
170 Пустое тело функции.
```

<a id="sym-1785532"></a>

## __anon8fe736ed0211::MockListener::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 172 · function

```
void __anon8fe736ed0211::MockListener::testRunStarting(Catch::TestRunInfo const &)
```

Передаёт управление m_recorder.push_back с аргументами  m_witness . Сам вызов записан как отдельная инструкция.

AST · строки 172–174

```
173 Вызывает m_recorder.push_back( m_witness )
```

<a id="sym-1785533"></a>

## __anon8fe736ed0211::MockReporter::MockReporter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 182 · function

```
__anon8fe736ed0211::MockReporter::MockReporter(std::string witness,std::vector<std::string> & recorder,Catch::ReporterConfig && config)
```

AST · строки 182–188

```
184 Инициализирует — : StreamingReporterBase( CATCH_MOVE(config) ), m_witness( CATCH_MOVE(witness) ), m_recorder( recorder )
188 Пустое тело функции.
```

<a id="sym-1785534"></a>

## __anon8fe736ed0211::MockReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 190 · function

```
void __anon8fe736ed0211::MockReporter::testRunStarting(Catch::TestRunInfo const &)
```

Передаёт управление m_recorder.push_back с аргументами  m_witness . Сам вызов записан как отдельная инструкция.

AST · строки 190–192

```
191 Вызывает m_recorder.push_back( m_witness )
```

<a id="sym-1785535"></a>

## config

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 198 · prototype

```
Catch::Config config(Catch::ConfigData{} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1785536"></a>

## __anon8fe736ed0311::PreferenceListener::PreferenceListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 223 · function

```
__anon8fe736ed0311::PreferenceListener::PreferenceListener(bool redirectStdout,bool reportAllAssertions,Catch::IConfig const * config)
```

AST · строки 223–229

```
225 Инициализирует — : EventListenerBase( config )
227 Записывает в m_preferences.shouldRedirectStdOut значение redirectStdout
228 Записывает в m_preferences.shouldReportAllAssertions значение reportAllAssertions
```

<a id="sym-1785537"></a>

## __anon8fe736ed0311::PreferenceReporter::PreferenceReporter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 235 · function

```
__anon8fe736ed0311::PreferenceReporter::PreferenceReporter(bool redirectStdout,bool reportAllAssertions,Catch::ReporterConfig && config)
```

AST · строки 235–241

```
237 Инициализирует — : StreamingReporterBase( CATCH_MOVE(config) )
239 Записывает в m_preferences.shouldRedirectStdOut значение redirectStdout
240 Записывает в m_preferences.shouldReportAllAssertions значение reportAllAssertions
```

<a id="sym-1785538"></a>

## config

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 248 · prototype

```
Catch::Config config(Catch::ConfigData{} )
```

Реализация для этой записи пока не установлена.

<a id="sym-1785539"></a>

## addListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 256 · prototype

```
multiReporter. addListener(Catch::Detail::make_unique<PreferenceListener> (true,false,& config))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785540"></a>

## addListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 262 · prototype

```
multiReporter. addListener(Catch::Detail::make_unique<PreferenceListener> (false,true,& config))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785541"></a>

## addListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 268 · prototype

```
multiReporter. addListener(Catch::Detail::make_unique<PreferenceListener> (false,false,& config))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785542"></a>

## addReporter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 275 · prototype

```
multiReporter. addReporter(Catch::Detail::make_unique<PreferenceReporter> (true,false,makeDummyRepConfig (config)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785543"></a>

## addReporter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 281 · prototype

```
multiReporter. addReporter(Catch::Detail::make_unique<PreferenceReporter> (false,true,makeDummyRepConfig (config)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785544"></a>

## addReporter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 287 · prototype

```
multiReporter. addReporter(Catch::Detail::make_unique<PreferenceReporter> (false,false,makeDummyRepConfig (config)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785545"></a>

## __anon8fe736ed0411::TestReporterFactory::create

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 297 · function

```
Catch::IEventListenerPtr __anon8fe736ed0411::TestReporterFactory::create(Catch::ReporterConfig &&) const
```

Передаёт управление CATCH_INTERNAL_ERROR с аргументами  "This factory should never create a reporter" . Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
298 Вызывает CATCH_INTERNAL_ERROR( "This factory should never create a reporter" )
```

<a id="sym-1785546"></a>

## __anon8fe736ed0411::TestReporterFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Reporters.tests.cpp, строка 301 · function

```
std::string __anon8fe736ed0411::TestReporterFactory::getDescription() const
```

AST · строки 301–303

```
302 Возвращает "Fake test factory"
```

<a id="sym-1785547"></a>

## __anon95e262370102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Sharding.tests.cpp, строка 30 · function

```
__anon95e262370102(int i)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [=]
30 Возвращает i < shardCount
```

<a id="sym-1785548"></a>

## left

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/String.tests.cpp, строка 96 · prototype

```
StringRef left(buffer1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785549"></a>

## right

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/String.tests.cpp, строка 96 · prototype

```
StringRef right(buffer2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785550"></a>

## sr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/String.tests.cpp, строка 110 · prototype

```
StringRef sr(stdStr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785551"></a>

## stdStr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/String.tests.cpp, строка 126 · prototype

```
std::string stdStr(sr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785552"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 23 · prototype

```
REQUIRE (==no_whitespace) trim(std::string (no_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785553"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 24 · prototype

```
REQUIRE (==no_whitespace) trim(std::string (leading_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785554"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 25 · prototype

```
REQUIRE (==no_whitespace) trim(std::string (trailing_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785555"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 26 · prototype

```
REQUIRE (==no_whitespace) trim(std::string (whitespace_at_both_ends))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785556"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 28 · prototype

```
REQUIRE (==StringRef (no_whitespace)) trim(StringRef (no_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785557"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 29 · prototype

```
REQUIRE (==StringRef (no_whitespace)) trim(StringRef (leading_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785558"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 30 · prototype

```
REQUIRE (==StringRef (no_whitespace)) trim(StringRef (trailing_whitespace))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785559"></a>

## trim

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/StringManip.tests.cpp, строка 31 · prototype

```
REQUIRE (==StringRef (no_whitespace)) trim(StringRef (whitespace_at_both_ends))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785560"></a>

## h1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 24 · prototype

```
REQUIRE (==h2 (dummy)) h1(dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785561"></a>

## h1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 35 · prototype

```
REQUIRE (!=h2 (dummy)) h1(dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785562"></a>

## h

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 44 · prototype

```
REQUIRE (==h (dummy)) h(dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785563"></a>

## h

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 54 · prototype

```
REQUIRE (!=h (dummy2)) h(dummy1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785564"></a>

## h

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 62 · prototype

```
REQUIRE (!=h (dummy2)) h(dummy1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785565"></a>

## h

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestCaseInfoHasher.tests.cpp, строка 70 · prototype

```
REQUIRE (!=h (dummy2)) h(dummy1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785566"></a>

## __anon5c0ab5120111::fakeTestCase

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestSpec.tests.cpp, строка 23 · function

```
auto __anon5c0ab5120111::fakeTestCase(const char * name,const char * desc="")
```

Возвращает результат Catch::makeTestCaseInfo с аргументами "", { name, desc }, CATCH_INTERNAL_LINEINFO. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает Catch::makeTestCaseInfo("", { name, desc }, CATCH_INTERNAL_LINEINFO)
```

<a id="sym-1785567"></a>

## __anon5c0ab5120202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestSpec.tests.cpp, строка 334 · function

```
__anon5c0ab5120202( std::string const& spec )
```

Лямбда AST · строки 334–338

```
334 Захват лямбды — []
335 Объявляет — Catch::ReusableStringStream sstr;
336 Операция — sstr << parseTestSpec( spec )
337 Возвращает sstr.str()
```

<a id="sym-1785568"></a>

## __anonc4acc65f0111::parseAndCreateSpec

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestSpecParser.tests.cpp, строка 18 · function

```
Catch::TestSpec __anonc4acc65f0111::parseAndCreateSpec(std::string const & str)
```

AST · строки 18–28

```
19 Объявляет — Catch::TagAliasRegistry registry;
20 Объявляет — Catch::TestSpecParser parser( registry );
22 Вызывает parser.parse( str )
23 Объявляет — auto spec = parser.testSpec();
24 Вызывает REQUIRE( spec.hasFilters() )
25 Вызывает REQUIRE( spec.getInvalidSpecs().empty())
27 Возвращает spec
```

<a id="sym-1785569"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TestSpecParser.tests.cpp, строка 37 · prototype

```
CAPTURE(tagString)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785570"></a>

## __anonae152e240111::as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 18 · function

```
std::string __anonae152e240111::as_written(Column const & c)
```

AST · строки 18–22

```
19 Объявляет — std::stringstream sstr;
20 Операция — sstr << c
21 Возвращает sstr.str()
```

<a id="sym-1785571"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 29 · prototype

```
REQUIRE (=="simple short line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785572"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 35 · prototype

```
REQUIRE (=="abc\\ndef") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785573"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 44 · prototype

```
REQUIRE (=="The quick brown fox\\n""jumped over the lazy\\n""dog") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785574"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 50 · prototype

```
REQUIRE (=="The quick\\n""brown fox\\n""jumped\\n""over the\\n""lazy dog") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785575"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 59 · prototype

```
REQUIRE (=="The\\n""quick\\n""brown\\n""fox\\n""jump-\\n""ed\\n""over\\n""the\\n""lazy\\n""dog") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785576"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 77 · prototype

```
REQUIRE (=="First line\\nSecond line\\nThird line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785577"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 81 · prototype

```
REQUIRE (=="   First line\\nSecond line\\nThird line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785578"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 85 · prototype

```
REQUIRE (=="   First line\\n   Second line\\n   Third line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785579"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 89 · prototype

```
REQUIRE (=="First line\\n     Second line\\n     Third line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785580"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 93 · prototype

```
REQUIRE (==" First line\\n  Second line\\n  Third line") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785581"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 102 · prototype

```
REQUIRE (==" text with whitespace\\n after newlines") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785582"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 106 · prototype

```
REQUIRE (=="  text with whitespace\\n   after newlines") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785583"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 116 · prototype

```
REQUIRE (=="(Hello)aaa(World)") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785584"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 120 · prototype

```
REQUIRE (=="(Hello)aaa\\n(World)") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785585"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 124 · prototype

```
REQUIRE (=="(Hello)\\naaa\\n(World)") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785586"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 131 · prototype

```
REQUIRE (=="Hello,\\nworld") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785587"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 163 · prototype

```
REQUIRE (=="some trailing whitespace: \\t") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785588"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 167 · prototype

```
REQUIRE (=="\\t \\t whitespace wooo") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785589"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 171 · prototype

```
REQUIRE (==" abc ") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785590"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 175 · prototype

```
REQUIRE (=="\\t \\t") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785591"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 182 · prototype

```
REQUIRE (=="") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785592"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 196 · prototype

```
REQUIRE (=="  Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque nisl \\n""  massa, luctus ut ligula vitae, suscipit tempus velit. Vivamus sodales, quam\\n""  in \\n""  convallis posuere, libero nisi ultricies orci, nec lobortis.") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785593"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 208 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785594"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 242 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785595"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 270 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785596"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 298 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785597"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 326 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785598"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 334 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785599"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 342 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785600"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 356 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785601"></a>

## str

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 370 · prototype

```
AnsiSkippingString str(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785602"></a>

## col

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 387 · prototype

```
Column col(text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785603"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 391 · prototype

```
REQUIRE (=="\\033[38;2;98;174;239m\\033[38;2;198;120;221mThe quick brown \\033[38;2;198;120;221mfox\\n""jumped over the lazy\\n""dog\\033[0m") as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785604"></a>

## as_written

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/TextFlow.tests.cpp, строка 398 · prototype

```
REQUIRE (==text) as_written(col)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785605"></a>

## UsesSentinel::begin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 25 · function

```
const_iterator UsesSentinel::begin() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 25–25

```
25 Возвращает nullptr
```

<a id="sym-1785606"></a>

## UsesSentinel::end

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 26 · function

```
const_iterator UsesSentinel::end() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-1785607"></a>

## __anon6117a2610111::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 126 · function

```
bool __anon6117a2610111::operator ==(ThrowsOnStringification,ThrowsOnStringification)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–129

```
128 Возвращает true
```

<a id="sym-1785608"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 135 · function

```
std::string Catch::StringMaker::convert(ThrowsOnStringification)
```

AST · строки 135–137

```
136 Выбрасывает исключение — throw std::runtime_error( "Invalid" );
```

<a id="sym-1785609"></a>

## std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 149 · function

```
BENCHMARK ("no-escape string, no-escaping, len="+) std::to_string(input_length)
```

Возвращает результат Catch::Detail::convertIntoString с аргументами  test_input, false . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–151

```
150 Возвращает Catch::Detail::convertIntoString( test_input, false )
```

<a id="sym-1785610"></a>

## std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 153 · function

```
BENCHMARK ("no-escape string, escaping, len="+) std::to_string(input_length)
```

Возвращает результат Catch::Detail::convertIntoString с аргументами  test_input, true . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–155

```
154 Возвращает Catch::Detail::convertIntoString( test_input, true )
```

<a id="sym-1785611"></a>

## std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 159 · function

```
BENCHMARK ("full escape string, no-escaping, len="+) std::to_string(input_length)
```

Возвращает результат Catch::Detail::convertIntoString с аргументами  escape_input, false . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 159–161

```
160 Возвращает Catch::Detail::convertIntoString( escape_input, false )
```

<a id="sym-1785612"></a>

## std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/ToString.tests.cpp, строка 163 · function

```
BENCHMARK ("full escape string, escaping, len="+) std::to_string(input_length)
```

Возвращает результат Catch::Detail::convertIntoString с аргументами  escape_input, true . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 163–165

```
164 Возвращает Catch::Detail::convertIntoString( escape_input, true )
```

<a id="sym-1785613"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 24 · prototype

```
REQUIRE_FALSE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785614"></a>

## ptr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 29 · prototype

```
unique_ptr<int> ptr(naked_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785615"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 30 · prototype

```
REQUIRE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785616"></a>

## reset

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 34 · prototype

```
ptr. reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785617"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 35 · prototype

```
REQUIRE_FALSE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785618"></a>

## reset

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 39 · prototype

```
ptr. reset(new int{ 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785619"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 40 · prototype

```
REQUIRE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785620"></a>

## ptr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 47 · prototype

```
unique_ptr<int> ptr(naked_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785621"></a>

## release

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 48 · prototype

```
ptr. release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785622"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 49 · prototype

```
CHECK_FALSE(ptr)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785623"></a>

## ptr1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 54 · prototype

```
unique_ptr<int> ptr1(new int{ 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785624"></a>

## ptr2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 55 · prototype

```
auto ptr2(std::move (ptr1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785625"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 56 · prototype

```
REQUIRE_FALSE(ptr1)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785626"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 57 · prototype

```
REQUIRE(ptr2)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785627"></a>

## ptr1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 61 · prototype

```
unique_ptr<int> ptr1(new int{ 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785628"></a>

## ptr2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 61 · prototype

```
unique_ptr ptr2(new int{ 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785629"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 63 · prototype

```
REQUIRE_FALSE(ptr2)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785630"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 64 · prototype

```
REQUIRE(ptr1)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785631"></a>

## ptr1

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 68 · prototype

```
unique_ptr<int> ptr1(new int{ 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785632"></a>

## ptr2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 68 · prototype

```
unique_ptr ptr2(new int{ 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785633"></a>

## swap

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 69 · prototype

```
swap(ptr1,ptr2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785634"></a>

## __anone083e1540211::base::base

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 79 · function

```
__anone083e1540211::base::base(int i_)
```

AST · строки 79–79

```
79 Инициализирует — :i(i_)
79 Пустое тело функции.
```

<a id="sym-1785635"></a>

## dptr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 96 · prototype

```
unique_ptr<derived> dptr(new derived{3})
```

Реализация для этой записи пока не установлена.

<a id="sym-1785636"></a>

## bptr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 98 · prototype

```
unique_ptr<base> bptr(std::move (dptr))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785637"></a>

## bptr

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 102 · prototype

```
unique_ptr<base> bptr(new base{ 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1785638"></a>

## __anone083e1540311::move_detector::move_detector

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 111 · prototype

```
__anone083e1540311::move_detector::move_detector()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785639"></a>

## __anone083e1540311::move_detector::move_detector

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 112 · prototype

```
__anone083e1540311::move_detector::move_detector(move_detector const & rhs)
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785640"></a>

## __anone083e1540311::move_detector::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 113 · prototype

```
move_detector & __anone083e1540311::move_detector::operator =(move_detector const & rhs)
```

Явное объявление · строки 113–113

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1785641"></a>

## __anone083e1540311::move_detector::move_detector

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 115 · function

```
__anone083e1540311::move_detector::move_detector(move_detector && rhs)
```

Выполняет присваивание rhs.has_moved из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–117

```
116 Записывает в rhs.has_moved значение true
```

<a id="sym-1785642"></a>

## __anone083e1540311::move_detector::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/UniquePtr.tests.cpp, строка 118 · function

```
move_detector & __anone083e1540311::move_detector::operator =(move_detector && rhs)
```

Границы Ctags · строки 118–121

```
119 Записывает в rhs.has_moved значение true
120 Возвращает *this
```

<a id="sym-1785643"></a>

## __anonbab50e380111::encode

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 20 · function

```
std::string __anonbab50e380111::encode(std::string const & str,Catch::XmlEncode::ForWhat forWhat=Catch::XmlEncode::ForTextNodes)
```

AST · строки 20–24

```
21 Объявляет — Catch::ReusableStringStream oss;
22 Операция — oss << Catch::XmlEncode( str, forWhat )
23 Возвращает oss.str()
```

<a id="sym-1785644"></a>

## __anonbab50e380111::encode

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 45 · prototype

```
REQUIRE (==stringWithQuotes) __anonbab50e380111::encode(stringWithQuotes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785645"></a>

## __anonbab50e380111::encode

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 46 · prototype

```
REQUIRE (=="don't &quot;quote&quot; me on that") __anonbab50e380111::encode(stringWithQuotes,Catch::XmlEncode::ForAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785646"></a>

## __anonbab50e380111::xml

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 132 · prototype

```
Catch::XmlWriter __anonbab50e380111::xml(stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785647"></a>

## __anonbab50e380111::xml

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 148 · prototype

```
Catch::XmlWriter __anonbab50e380111::xml(stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785648"></a>

## __anonbab50e380111::xml

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 158 · prototype

```
Catch::XmlWriter __anonbab50e380111::xml(stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785649"></a>

## __anonbab50e380111::xml

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 166 · prototype

```
Catch::XmlWriter __anonbab50e380111::xml(stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785650"></a>

## __anonbab50e380111::xml

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 179 · prototype

```
Catch::XmlWriter __anonbab50e380111::xml(stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785651"></a>

## __anonbab50e380111::std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 192 · function

```
BENCHMARK_ADVANCED ("write string, no-escaping, len="+) __anonbab50e380111::std::to_string(input_length)
```

Возвращает результат encode с аргументами  test_input . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 192–194

```
193 Возвращает encode( test_input )
```

<a id="sym-1785652"></a>

## __anonbab50e380111::std::to_string

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/IntrospectiveTests/Xml.tests.cpp, строка 198 · function

```
BENCHMARK_ADVANCED ("write string, all-escaped, len="+) __anonbab50e380111::std::to_string(input_length)
```

Возвращает результат encode с аргументами  escape_input . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–200

```
199 Возвращает encode( escape_input )
```

<a id="sym-1785653"></a>

## ValidatingTestListener::EventCounter::hasActiveEvent

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 38 · function

```
bool ValidatingTestListener::EventCounter::hasActiveEvent() const
```

Результат определяет оператор > для левого операнда starting и правого операнда ended.

AST · строки 38–40

```
39 Возвращает starting > ended
```

<a id="sym-1785654"></a>

## ValidatingTestListener::EventCounter::hasSingleActiveEvent

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 41 · function

```
bool ValidatingTestListener::EventCounter::hasSingleActiveEvent() const
```

AST · строки 41–43

```
42 Возвращает starting - 1 == ended
```

<a id="sym-1785655"></a>

## ValidatingTestListener::EventCounter::allEventsEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 44 · function

```
bool ValidatingTestListener::EventCounter::allEventsEnded() const
```

Результат определяет оператор == для левого операнда starting и правого операнда ended.

AST · строки 44–46

```
45 Возвращает starting == ended
```

<a id="sym-1785656"></a>

## ValidatingTestListener::getDescription

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 50 · function

```
std::string ValidatingTestListener::getDescription()
```

AST · строки 50–52

```
51 Возвращает "Validates ordering of Catch2's listener events"
```

<a id="sym-1785657"></a>

## ValidatingTestListener::ValidatingTestListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 54 · function

```
ValidatingTestListener::ValidatingTestListener(Catch::IConfig const * config)
```

AST · строки 54–58

```
54 Инициализирует — : EventListenerBase(config)
56 Записывает в m_preferences.shouldReportAllAssertions значение true
57 Записывает в m_preferences.shouldReportAllAssertionStarts значение true
```

<a id="sym-1785658"></a>

## ValidatingTestListener::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 60 · function

```
void ValidatingTestListener::testRunStarting(Catch::TestRunInfo const &)
```

AST · строки 60–64

```
61 Вызывает CATCH_ENFORCE( m_testRunCounter.starting == 0, "Test run can only start once" )
63 Операция — ++m_testRunCounter.starting
```

<a id="sym-1785659"></a>

## ValidatingTestListener::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 65 · function

```
void ValidatingTestListener::testCaseStarting(Catch::TestCaseInfo const &)
```

AST · строки 65–75

```
66 Вызывает CATCH_ENFORCE( m_testRunCounter.hasActiveEvent(), "Test case can only be started if the test run has already started" )
68 Вызывает CATCH_ENFORCE( m_testCaseCounter.allEventsEnded(), "Test case cannot start if there is an unfinished one" )
71 Операция — ++m_testCaseCounter.starting
74 Записывает в m_lastSeenPartNumber значение uint64_t(-1)
```

<a id="sym-1785660"></a>

## ValidatingTestListener::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 77 · function

```
void ValidatingTestListener::testCasePartialStarting(Catch::TestCaseInfo const &,uint64_t partNumber)
```

AST · строки 77–86

```
79 Вызывает CATCH_ENFORCE( m_testCaseCounter.hasSingleActiveEvent(), "Test case can only be partially started if the test case has fully started already" )
81 Вызывает CATCH_ENFORCE( m_lastSeenPartNumber + 1 == partNumber, "Partial test case started out of order" )
84 Операция — ++m_testCasePartialCounter.starting
85 Записывает в m_lastSeenPartNumber значение partNumber
```

<a id="sym-1785661"></a>

## ValidatingTestListener::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 88 · function

```
void ValidatingTestListener::sectionStarting(Catch::SectionInfo const &)
```

AST · строки 88–95

```
89 Вызывает CATCH_ENFORCE( m_testCaseCounter.hasSingleActiveEvent(), "Section can only start in a test case" )
91 Вызывает CATCH_ENFORCE( m_testCasePartialCounter.hasSingleActiveEvent(), "Section can only start in a test case" )
94 Операция — ++m_sectionCounter.starting
```

<a id="sym-1785662"></a>

## ValidatingTestListener::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 97 · function

```
void ValidatingTestListener::assertionStarting(Catch::AssertionInfo const &)
```

AST · строки 97–102

```
98 Вызывает CATCH_ENFORCE( m_testCaseCounter.hasSingleActiveEvent(), "Assertion can only start if test case is started" )
101 Операция — ++m_assertionCounter.starting
```

<a id="sym-1785663"></a>

## ValidatingTestListener::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 103 · function

```
void ValidatingTestListener::assertionEnded(Catch::AssertionStats const &)
```

AST · строки 103–108

```
107 Операция — ++m_assertionCounter.ended
```

<a id="sym-1785664"></a>

## ValidatingTestListener::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 110 · function

```
void ValidatingTestListener::sectionEnded(Catch::SectionStats const &)
```

AST · строки 110–116

```
111 Вызывает CATCH_ENFORCE( m_sectionCounter.hasActiveEvent(), "Section ended without corresponding start" )
115 Операция — ++m_sectionCounter.ended
```

<a id="sym-1785665"></a>

## ValidatingTestListener::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 119 · function

```
void ValidatingTestListener::testCasePartialEnded(Catch::TestCaseStats const &,uint64_t partNumber)
```

AST · строки 119–130

```
121 Вызывает CATCH_ENFORCE( m_lastSeenPartNumber == partNumber, "Partial test case ended out of order" )
123 Вызывает CATCH_ENFORCE( m_testCasePartialCounter.hasSingleActiveEvent(), "Partial test case ended without corresponding start" )
125 Вызывает CATCH_ENFORCE( m_sectionCounter.allEventsEnded(), "Partial test case ended with unbalanced sections" )
129 Операция — ++m_testCasePartialCounter.ended
```

<a id="sym-1785666"></a>

## ValidatingTestListener::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 133 · function

```
void ValidatingTestListener::testCaseEnded(Catch::TestCaseStats const &)
```

AST · строки 133–144

```
134 Вызывает CATCH_ENFORCE( m_testCaseCounter.hasSingleActiveEvent(), "Test case end is not matched with test case start" )
136 Вызывает CATCH_ENFORCE( m_testCasePartialCounter.allEventsEnded(), "A partial test case has not ended" )
138 Вызывает CATCH_ENFORCE( m_sectionCounter.allEventsEnded(), "Test case ended with unbalanced sections" )
143 Операция — ++m_testCaseCounter.ended
```

<a id="sym-1785667"></a>

## ValidatingTestListener::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 145 · function

```
void ValidatingTestListener::testRunEnded(Catch::TestRunStats const &)
```

AST · строки 145–152

```
146 Вызывает CATCH_ENFORCE( m_testRunCounter.hasSingleActiveEvent(), "Test run end is not matched with test run start" )
148 Вызывает CATCH_ENFORCE( m_testRunCounter.ended == 0, "Test run can only end once" )
151 Операция — ++m_testRunCounter.ended
```

<a id="sym-1785668"></a>

## ValidatingTestListener::~ValidatingTestListener

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TestRegistrations.cpp, строка 166 · function

```
ValidatingTestListener::~ValidatingTestListener()
```

AST · строки 166–179

```
171 Вызывает CATCH_ENFORCE( m_testRunCounter.ended < 2, "Test run should be started at most once" )
173 Вызывает CATCH_ENFORCE( m_testRunCounter.allEventsEnded(), "The test run has not finished" )
175 Вызывает CATCH_ENFORCE( m_testCaseCounter.allEventsEnded(), "A test case did not finish" )
```

<a id="sym-1785669"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TimingTests/Sleep.tests.cpp, строка 17 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785670"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/TimingTests/Sleep.tests.cpp, строка 23 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785671"></a>

## __anon530de9070111::divide

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 17 · function

```
double __anon530de9070111::divide(double a,double b)
```

AST · строки 17–19

```
18 Возвращает a / b
```

<a id="sym-1785672"></a>

## __anon530de9070111::StrongDoubleTypedef::StrongDoubleTypedef

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 25 · function

```
__anon530de9070111::StrongDoubleTypedef::StrongDoubleTypedef(double d)
```

AST · строки 25–25

```
25 Инициализирует — : d_(d)
25 Пустое тело функции.
```

<a id="sym-1785673"></a>

## __anon530de9070111::StrongDoubleTypedef::operator double

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 26 · function

```
__anon530de9070111::StrongDoubleTypedef::operator double() const
```

Границы Ctags · строки 26–26

```
26 Возвращает d_
```

<a id="sym-1785674"></a>

## __anon530de9070111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 29 · function

```
std::ostream & __anon530de9070111::operator <<(std::ostream & os,StrongDoubleTypedef td)
```

Границы Ctags · строки 29–31

```
30 Возвращает os << "StrongDoubleTypedef(" << static_cast<double>(td) << ")"
```

<a id="sym-1785675"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 59 · prototype

```
REQUIRE (==1.23) Approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785676"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 60 · prototype

```
REQUIRE (!=1.22) Approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785677"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 61 · prototype

```
REQUIRE (!=1.24) Approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785678"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 111 · prototype

```
REQUIRE (0==) Approx(dZero)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785679"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 112 · prototype

```
REQUIRE (0==.margin (0.001)) Approx(dSmall)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785680"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 113 · prototype

```
REQUIRE (1.234f==) Approx(dMedium)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785681"></a>

## approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 128 · prototype

```
REQUIRE (==1.23) approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785682"></a>

## approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 129 · prototype

```
REQUIRE (==1.22) approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785683"></a>

## approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 130 · prototype

```
REQUIRE (==1.24) approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785684"></a>

## approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 131 · prototype

```
REQUIRE (!=1.25) approx(d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785685"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 185 · prototype

```
REQUIRE (1!=) Approx(INFINITY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785686"></a>

## Approx

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Approx.tests.cpp, строка 208 · prototype

```
REQUIRE (>=td) Approx(td)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785687"></a>

## __anonbabefd370111::itDoesThis

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 13 · function

```
bool __anonbabefd370111::itDoesThis()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1785688"></a>

## __anonbabefd370111::itDoesThat

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 15 · function

```
bool __anonbabefd370111::itDoesThat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–15

```
15 Возвращает true
```

<a id="sym-1785689"></a>

## __anonbabefd370111::Fixture::Fixture

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 19 · function

```
__anonbabefd370111::Fixture::Fixture()
```

AST · строки 19–19

```
19 Инициализирует — : d_counter( 0 )
19 Пустое тело функции.
```

<a id="sym-1785690"></a>

## __anonbabefd370111::Fixture::counter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 21 · function

```
int __anonbabefd370111::Fixture::counter()
```

AST · строки 21–21

```
21 Возвращает d_counter++
```

<a id="sym-1785691"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 37 · prototype

```
REQUIRE(itDoesThis ())
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785692"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 39 · prototype

```
REQUIRE(itDoesThat ())
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785693"></a>

## before

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 96 · prototype

```
const int before(counter ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1785694"></a>

## after

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/BDD.tests.cpp, строка 100 · prototype

```
const int after(counter ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1785695"></a>

## __anon1d041e980111::Fibonacci

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 18 · function

```
std::uint64_t __anon1d041e980111::Fibonacci(std::uint64_t number)
```

AST · строки 18–20

```
19 Возвращает number < 2 ? number : Fibonacci(number - 1) + Fibonacci(number - 2)
```

<a id="sym-1785696"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 58 · prototype

```
v. push_back(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785697"></a>

## reserve

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 79 · prototype

```
v. reserve(size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785698"></a>

## push_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 81 · prototype

```
v. push_back(i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785699"></a>

## resize

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 87 · prototype

```
v. resize(size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785700"></a>

## __anon1d041e980202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 107 · function

```
__anon1d041e980202(int idx)
```

Лямбда AST · строки 107–111

```
107 Захват лямбды — [&]
108 Записывает в k значение std::vector<int>()
109 Цикл — for (int i = 0; i < size; ++i)
110   Вызывает k.push_back(idx)
```

<a id="sym-1785701"></a>

## resize

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 118 · prototype

```
v. resize(size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785702"></a>

## resize

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 134 · prototype

```
v. resize(size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785703"></a>

## __anon1d041e980302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 146 · function

```
__anon1d041e980302(int i)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [&]
146 Вызывает storage[i].construct("thing")
```

<a id="sym-1785704"></a>

## __anon1d041e980402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 153 · function

```
__anon1d041e980402(int i)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [&]
153 Вызывает storage[i].destruct()
```

<a id="sym-1785705"></a>

## __anon1d041e980502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Benchmark.tests.cpp, строка 170 · function

```
__anon1d041e980502(int i)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [&]
170 Вызывает storage[i].construct("thing")
170 Операция — counter++
```

<a id="sym-1785706"></a>

## __anon586533c30111::TestClass::TestClass

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 23 · function

```
__anon586533c30111::TestClass::TestClass()
```

AST · строки 23–23

```
23 Инициализирует — : s( "hello" )
23 Пустое тело функции.
```

<a id="sym-1785707"></a>

## __anon586533c30111::TestClass::succeedingCase

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 25 · function

```
void __anon586533c30111::TestClass::succeedingCase()
```

Передаёт управление REQUIRE с аргументами  s == "hello" . Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает REQUIRE( s == "hello" )
```

<a id="sym-1785708"></a>

## __anon586533c30111::TestClass::failingCase

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 26 · function

```
void __anon586533c30111::TestClass::failingCase()
```

Передаёт управление REQUIRE с аргументами  s == "world" . Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает REQUIRE( s == "world" )
```

<a id="sym-1785709"></a>

## __anon586533c30111::Fixture::Fixture

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 30 · function

```
__anon586533c30111::Fixture::Fixture()
```

AST · строки 30–30

```
30 Инициализирует — : m_a( 1 )
30 Пустое тело функции.
```

<a id="sym-1785710"></a>

## __anon586533c30111::Template_Fixture::Template_Fixture

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 40 · function

```
__anon586533c30111::Template_Fixture::Template_Fixture()
```

AST · строки 40–40

```
40 Инициализирует — : m_a( 1 )
40 Пустое тело функции.
```

<a id="sym-1785711"></a>

## __anon586533c30111::Template_Fixture_2::Template_Fixture_2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 46 · prototype

```
__anon586533c30111::Template_Fixture_2::Template_Fixture_2()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785712"></a>

## __anon586533c30111::Template_Foo::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 52 · function

```
size_t __anon586533c30111::Template_Foo::size()
```

AST · строки 52–52

```
52 Возвращает 0
```

<a id="sym-1785713"></a>

## __anon586533c30111::Template_Foo_2::size

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 56 · function

```
size_t __anon586533c30111::Template_Foo_2::size()
```

AST · строки 56–56

```
56 Возвращает V
```

<a id="sym-1785714"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Class.tests.cpp, строка 158 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785715"></a>

## foo::helper_1403::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 20 · function

```
bool foo::helper_1403::operator ==(helper_1403) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1785716"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 32 · function

```
std::ostream & operator <<(std::ostream & out,foo::helper_1403 const &)
```

Границы Ctags · строки 32–34

```
33 Возвращает out << "[1403 helper]"
```

<a id="sym-1785717"></a>

## logic_t::operator <

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 46 · function

```
logic_t logic_t::operator <(logic_t) const
```

AST · строки 46–46

```
46 Возвращает {}
```

<a id="sym-1785718"></a>

## logic_t::operator <=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 47 · function

```
logic_t logic_t::operator <=(logic_t) const
```

AST · строки 47–47

```
47 Возвращает {}
```

<a id="sym-1785719"></a>

## logic_t::operator >

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 48 · function

```
logic_t logic_t::operator >(logic_t) const
```

AST · строки 48–48

```
48 Возвращает {}
```

<a id="sym-1785720"></a>

## logic_t::operator >=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 49 · function

```
logic_t logic_t::operator >=(logic_t) const
```

AST · строки 49–49

```
49 Возвращает {}
```

<a id="sym-1785721"></a>

## logic_t::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 50 · function

```
logic_t logic_t::operator ==(logic_t) const
```

AST · строки 50–50

```
50 Возвращает {}
```

<a id="sym-1785722"></a>

## logic_t::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 51 · function

```
logic_t logic_t::operator !=(logic_t) const
```

AST · строки 51–51

```
51 Возвращает {}
```

<a id="sym-1785723"></a>

## logic_t::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 52 · function

```
logic_t::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 52–52

```
52 Возвращает true
```

<a id="sym-1785724"></a>

## throws_int

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 56 · function

```
void throws_int(bool b)
```

AST · строки 56–60

```
57 Если (b)
58   Выбрасывает исключение — throw 1;
```

<a id="sym-1785725"></a>

## templated_tests

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 63 · function

```
bool templated_tests(T t)
```

AST с фрагментами · строки 63–72

```
64 Объявляет — int a = 3;
65 Вызывает REQUIRE(a == t)
66 Вызывает CHECK(a == t)
67 Вызывает REQUIRE_THROWS(throws_int(true))
68 Фрагмент с неоднозначным синтаксисом — CHECK_THROWS_AS(throws_int(true), int)
68 Операция — ;
69 Вызывает REQUIRE_NOTHROW(throws_int(false))
70 Вызывает REQUIRE_THAT("aaa", Catch::Matchers::EndsWith("aaa"))
71 Возвращает true
```

<a id="sym-1785726"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 76 · function

```
std::ostream & operator <<(std::ostream & o,const A &)
```

Границы Ctags · строки 76–76

```
76 Возвращает o << 0
```

<a id="sym-1785727"></a>

## B::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 79 · function

```
bool B::operator ==(int) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–79

```
79 Возвращает true
```

<a id="sym-1785728"></a>

## f

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 92 · prototype

```
B f()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785729"></a>

## g

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 94 · prototype

```
std::ostream g()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785730"></a>

## operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 109 · function

```
bool operator ==(const T & val,dummy_809 f)
```

Результат определяет оператор == для левого операнда val и правого операнда f.i.

AST · строки 109–111

```
110 Возвращает val == f.i
```

<a id="sym-1785731"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 133 · prototype

```
CAPTURE(dummy)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785732"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 179 · prototype

```
CAPTURE(uarr)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785733"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 181 · prototype

```
CAPTURE(sarr)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785734"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 188 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785735"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 197 · prototype

```
STATIC_REQUIRE(std::is_void<void>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785736"></a>

## STATIC_REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 198 · prototype

```
STATIC_REQUIRE_FALSE(std::is_void<int>::value)
```

[Одноимённые определения макроса](macros.md#macro-1834)

<a id="sym-1785737"></a>

## STATIC_CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 199 · prototype

```
STATIC_CHECK(std::is_void<void>::value)
```

[Одноимённые определения макроса](macros.md#macro-1831)

<a id="sym-1785738"></a>

## STATIC_CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 200 · prototype

```
STATIC_CHECK_FALSE(std::is_void<int>::value)
```

[Одноимённые определения макроса](macros.md#macro-1832)

<a id="sym-1785739"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 205 · prototype

```
REQUIRE(std::is_same<TypeList<int>,TypeList<int>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785740"></a>

## utility::synchronizing_callback

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 216 · function

```
void utility::synchronizing_callback(void *)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1785741"></a>

## SUCCEED

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 236 · prototype

```
SUCCEED()
```

[Одноимённые определения макроса](macros.md#macro-1848)

Употребления имени в той же области · [строка 71](symbols-1786.md#sym-1785209) · [строка 184](symbols-1787.md#sym-1786178) · [строка 193](symbols-1787.md#sym-1786181) · [строка 14](symbols-1787.md#sym-1786315)

<a id="sym-1785742"></a>

## __anon2e07eb2c0102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 241 · function

```
__anon2e07eb2c0102()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — []
241 Возвращает true
```

<a id="sym-1785743"></a>

## __anon2e07eb2c0211::operator |

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 248 · function

```
HasBitOperators __anon2e07eb2c0211::operator |(HasBitOperators lhs,HasBitOperators rhs)
```

AST · строки 248–250

```
249 Возвращает { lhs.value | rhs.value }
```

<a id="sym-1785744"></a>

## __anon2e07eb2c0211::operator &

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 251 · function

```
HasBitOperators __anon2e07eb2c0211::operator &(HasBitOperators lhs,HasBitOperators rhs)
```

AST · строки 251–253

```
252 Возвращает { lhs.value & rhs.value }
```

<a id="sym-1785745"></a>

## __anon2e07eb2c0211::operator ^

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 254 · function

```
HasBitOperators __anon2e07eb2c0211::operator ^(HasBitOperators lhs,HasBitOperators rhs)
```

AST · строки 254–256

```
255 Возвращает { lhs.value ^ rhs.value }
```

<a id="sym-1785746"></a>

## __anon2e07eb2c0211::HasBitOperators::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 257 · function

```
__anon2e07eb2c0211::HasBitOperators::operator bool() const
```

Границы Ctags · строки 257–259

```
258 Возвращает !!value
```

<a id="sym-1785747"></a>

## __anon2e07eb2c0211::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 261 · function

```
std::ostream & __anon2e07eb2c0211::operator <<(std::ostream & out,HasBitOperators val)
```

Границы Ctags · строки 261–264

```
262 Операция — out << "Val: " << val.value
263 Возвращает out
```

<a id="sym-1785748"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 271 · prototype

```
REQUIRE_FALSE(lhs & rhs)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785749"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 272 · prototype

```
REQUIRE(HasBitOperators{ 1 } & HasBitOperators{ 1 })
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785750"></a>

## __anon2e07eb2c0311::ImmovableType::ImmovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 279 · prototype

```
__anon2e07eb2c0311::ImmovableType::ImmovableType()
```

Явное объявление · строки 279–279

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785751"></a>

## __anon2e07eb2c0311::ImmovableType::ImmovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 281 · prototype

```
__anon2e07eb2c0311::ImmovableType::ImmovableType(ImmovableType const &)
```

Явное объявление · строки 281–281

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1785752"></a>

## __anon2e07eb2c0311::ImmovableType::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 282 · prototype

```
ImmovableType & __anon2e07eb2c0311::ImmovableType::operator =(ImmovableType const &)
```

Явное объявление · строки 282–282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1785753"></a>

## __anon2e07eb2c0311::ImmovableType::ImmovableType

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 283 · prototype

```
__anon2e07eb2c0311::ImmovableType::ImmovableType(ImmovableType &&)
```

Явное объявление · строки 283–283

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1785754"></a>

## __anon2e07eb2c0311::ImmovableType::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 284 · prototype

```
ImmovableType & __anon2e07eb2c0311::ImmovableType::operator =(ImmovableType &&)
```

Явное объявление · строки 284–284

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1785755"></a>

## __anon2e07eb2c0311::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 286 · function

```
bool __anon2e07eb2c0311::operator ==(ImmovableType const &,ImmovableType const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 286–288

```
287 Возвращает true
```

<a id="sym-1785756"></a>

## adl::always_true::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 299 · function

```
adl::always_true::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 299–299

```
299 Возвращает true
```

<a id="sym-1785757"></a>

## REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 323 · prototype

```
REQUIRE(adl::always_true{})
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 58](symbols-1786.md#sym-1785209) · [строка 99](symbols-1786.md#sym-1785251) · [строка 21](symbols-1786.md#sym-1785278) · [строка 224](symbols-1786.md#sym-1785423)

<a id="sym-1785758"></a>

## ZeroLiteralErrorFunc

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 358 · prototype

```
void ZeroLiteralErrorFunc()
```

Комментарий исходника

```
Can't have internal linkage to avoid warnings
```

<a id="sym-1785759"></a>

## __anon2e07eb2c0411::ZeroLiteralConsteval::ZeroLiteralConsteval

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 362 · function

```
__anon2e07eb2c0411::ZeroLiteralConsteval::ZeroLiteralConsteval(T zero)
```

AST · строки 362–364

```
363 Если ( zero != 0 )
363   Вызывает ZeroLiteralErrorFunc()
```

<a id="sym-1785760"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::MultipleImplicitConstructors

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 454 · function

```
__anon2e07eb2c0511::MultipleImplicitConstructors::MultipleImplicitConstructors(double)
```

AST · строки 454–454

```
454 Пустое тело функции.
```

<a id="sym-1785761"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::MultipleImplicitConstructors

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 455 · function

```
__anon2e07eb2c0511::MultipleImplicitConstructors::MultipleImplicitConstructors(int64_t)
```

AST · строки 455–455

```
455 Пустое тело функции.
```

<a id="sym-1785762"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 456 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator ==(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 456–456

```
456 Возвращает true
```

<a id="sym-1785763"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 457 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator !=(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 457–457

```
457 Возвращает true
```

<a id="sym-1785764"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator <

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 458 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator <(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 458–458

```
458 Возвращает true
```

<a id="sym-1785765"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator <=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 459 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator <=(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 459–459

```
459 Возвращает true
```

<a id="sym-1785766"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator >

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 460 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator >(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 460–460

```
460 Возвращает true
```

<a id="sym-1785767"></a>

## __anon2e07eb2c0511::MultipleImplicitConstructors::operator >=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 461 · function

```
bool __anon2e07eb2c0511::MultipleImplicitConstructors::operator >=(MultipleImplicitConstructors) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 461–461

```
461 Возвращает true
```

<a id="sym-1785768"></a>

## HasBadIterator::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 503 · function

```
HasBadIterator::iterator::iterator(const int * ptr)
```

AST · строки 503–503

```
503 Инициализирует — : m_ptr( ptr )
503 Пустое тело функции.
```

<a id="sym-1785769"></a>

## HasBadIterator::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 511 · function

```
iterator & HasBadIterator::iterator::operator ++()
```

Границы Ctags · строки 511–514

```
512 Операция — ++m_ptr
513 Возвращает *this
```

<a id="sym-1785770"></a>

## HasBadIterator::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 516 · function

```
iterator HasBadIterator::iterator::operator ++(int)
```

AST · строки 516–520

```
517 Объявляет — auto ret( *this );
518 Операция — ++( *this )
519 Возвращает ret
```

<a id="sym-1785771"></a>

## HasBadIterator::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 522 · function

```
bool HasBadIterator::operator ==(iterator lhs,iterator rhs)
```

Результат определяет оператор == для левого операнда lhs.m_ptr и правого операнда rhs.m_ptr.

AST · строки 522–524

```
523 Возвращает lhs.m_ptr == rhs.m_ptr
```

<a id="sym-1785772"></a>

## HasBadIterator::operator !=

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 525 · function

```
bool HasBadIterator::operator !=(iterator lhs,iterator rhs)
```

AST · строки 525–527

```
526 Возвращает !( lhs == rhs )
```

<a id="sym-1785773"></a>

## HasBadIterator::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 529 · function

```
int HasBadIterator::iterator::operator *() const
```

AST · строки 529–529

```
529 Возвращает *m_ptr
```

<a id="sym-1785774"></a>

## HasBadIterator::cbegin

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 532 · function

```
iterator HasBadIterator::cbegin() const
```

AST · строки 532–532

```
532 Возвращает { m_arr.data() }
```

<a id="sym-1785775"></a>

## HasBadIterator::cend

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Compilation.tests.cpp, строка 533 · function

```
iterator HasBadIterator::cend() const
```

AST · строки 533–533

```
533 Возвращает { m_arr.data() + m_arr.size() }
```

<a id="sym-1785776"></a>

## __anone12e54d40111::returnsConstNull

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 36 · function

```
const char * __anone12e54d40111::returnsConstNull()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 36–36

```
36 Возвращает nullptr
```

<a id="sym-1785777"></a>

## __anone12e54d40111::returnsNull

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 37 · function

```
char * __anone12e54d40111::returnsNull()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1785778"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 84 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785779"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 85 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785780"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 88 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785781"></a>

## FAIL

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 89 · prototype

```
FAIL()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 37](symbols-1786.md#sym-1785281) · [строка 187](symbols-1787.md#sym-1786179) · [строка 190](symbols-1787.md#sym-1786180) · [строка 199](symbols-1787.md#sym-1786182)

<a id="sym-1785782"></a>

## returnsNull

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 291 · prototype

```
REQUIRE (==nullptr) returnsNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785783"></a>

## returnsConstNull

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 292 · prototype

```
REQUIRE (==nullptr) returnsConstNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785784"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 311 · prototype

```
REQUIRE_FALSE(false)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785785"></a>

## REQUIRE_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 314 · prototype

```
REQUIRE_FALSE(falseValue)
```

[Одноимённые определения макроса](macros.md#macro-1733)

<a id="sym-1785786"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 327 · prototype

```
CHECK_FALSE(true)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785787"></a>

## CHECK_FALSE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Condition.tests.cpp, строка 330 · prototype

```
CHECK_FALSE(trueValue)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1785788"></a>

## __anone99ef60a0111::truthy::truthy

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Decomposition.tests.cpp, строка 15 · function

```
__anone99ef60a0111::truthy::truthy(bool b)
```

AST · строки 15–15

```
15 Инициализирует — :m_value(b)
15 Пустое тело функции.
```

<a id="sym-1785789"></a>

## __anone99ef60a0111::truthy::operator bool

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Decomposition.tests.cpp, строка 16 · function

```
__anone99ef60a0111::truthy::operator bool() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 16–18

```
17 Возвращает false
```

<a id="sym-1785790"></a>

## __anone99ef60a0111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Decomposition.tests.cpp, строка 22 · function

```
std::ostream & __anone99ef60a0111::operator <<(std::ostream & o,truthy)
```

Границы Ctags · строки 22–25

```
23 Операция — o << "Hey, its truthy!"
24 Возвращает o
```

<a id="sym-1785791"></a>

## CHECK

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Decomposition.tests.cpp, строка 32 · prototype

```
CHECK(truthy (false))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 125](symbols-1786.md#sym-1785418) · [строка 142](symbols-1786.md#sym-1785420) · [строка 364](symbols-1786.md#sym-1785424) · [строка 380](symbols-1786.md#sym-1785425)

<a id="sym-1785792"></a>

## __anonc967a73c0111::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/EnumToString.tests.cpp, строка 20 · function

```
std::ostream & __anonc967a73c0111::operator <<(std::ostream & os,Enum2 v)
```

Границы Ctags · строки 20–22

```
21 Возвращает os << "E2{" << static_cast<int>(v) << "}"
```

<a id="sym-1785793"></a>

## __anonc967a73c0211::operator <<

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/EnumToString.tests.cpp, строка 46 · function

```
std::ostream & __anonc967a73c0211::operator <<(std::ostream & os,EnumClass2 e2)
```

Границы Ctags · строки 46–55

```
47 Выбор ветви — switch( static_cast<int>( e2 ) )
48   Ветка static_cast<int>( EnumClass2::EnumClass2Value0 )
49     Возвращает os << "E2/V0"
50   Ветка static_cast<int>( EnumClass2::EnumClass2Value1 )
51     Возвращает os << "E2/V1"
52   Ветка default
53     Возвращает os << "Unknown enum value " << static_cast<int>( e2 )
```

<a id="sym-1785794"></a>

## CATCH_REGISTER_ENUM

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/EnumToString.tests.cpp, строка 79 · function

```
CATCH_REGISTER_ENUM(EnumClass3,EnumClass3::Value1,EnumClass3::Value2,EnumClass3::Value3)
```

Границы Ctags · строки 79–91

```
83 Объявляет — using Catch::Detail::stringify;
84 Вызывает REQUIRE( stringify( EnumClass3::Value1 ) == "Value1" )
85 Вызывает REQUIRE( stringify( EnumClass3::Value2 ) == "Value2" )
86 Вызывает REQUIRE( stringify( EnumClass3::Value3 ) == "Value3" )
87 Вызывает REQUIRE( stringify( EnumClass3::Value4 ) == "{** unexpected enum value **}" )
89 Объявляет — EnumClass3 ec3 = EnumClass3::Value2;
90 Вызывает REQUIRE( stringify( ec3 ) == "Value2" )
```

<a id="sym-1785795"></a>

## CATCH_REGISTER_ENUM

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/EnumToString.tests.cpp, строка 99 · function

```
CATCH_REGISTER_ENUM(Bikeshed::Colours,Bikeshed::Colours::Red,Bikeshed::Colours::Green,Bikeshed::Colours::Blue)
```

Границы Ctags · строки 99–108

```
105 Объявляет — using Catch::Detail::stringify;
106 Вызывает REQUIRE( stringify( Bikeshed::Colours::Red ) == "Red" )
107 Вызывает REQUIRE( stringify( Bikeshed::Colours::Blue ) == "Blue" )
```

<a id="sym-1785796"></a>

## __anond576c49c0111::thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 28 · function

```
int __anond576c49c0111::thisThrows()
```

AST · строки 28–31

```
29 Выбрасывает исключение — throw std::domain_error("expected exception");
30 Возвращает 1
```

<a id="sym-1785797"></a>

## __anond576c49c0111::thisDoesntThrow

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 33 · function

```
int __anond576c49c0111::thisDoesntThrow()
```

AST · строки 33–35

```
34 Возвращает 0
```

<a id="sym-1785798"></a>

## __anond576c49c0111::CustomException::CustomException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 39 · function

```
__anond576c49c0111::CustomException::CustomException(const std::string & msg)
```

AST · строки 39–40

```
40 Инициализирует — : m_msg(msg)
40 Пустое тело функции.
```

<a id="sym-1785799"></a>

## __anond576c49c0111::CustomException::getMessage

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 42 · function

```
std::string const & __anond576c49c0111::CustomException::getMessage() const
```

Границы Ctags · строки 42–44

```
43 Возвращает m_msg
```

<a id="sym-1785800"></a>

## __anond576c49c0111::CustomStdException::CustomStdException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 52 · function

```
__anond576c49c0111::CustomStdException::CustomStdException(const std::string & msg)
```

AST · строки 52–53

```
53 Инициализирует — : m_msg(msg)
53 Пустое тело функции.
```

<a id="sym-1785801"></a>

## __anond576c49c0111::CustomStdException::~CustomStdException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 54 · prototype

```
__anond576c49c0111::CustomStdException::~CustomStdException()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785802"></a>

## __anond576c49c0111::CustomStdException::CustomStdException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 56 · prototype

```
__anond576c49c0111::CustomStdException::CustomStdException(CustomStdException const &)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785803"></a>

## __anond576c49c0111::CustomStdException::operator =

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 57 · prototype

```
CustomStdException & __anond576c49c0111::CustomStdException::operator =(CustomStdException const &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1785804"></a>

## __anond576c49c0111::CustomStdException::getMessage

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 59 · function

```
std::string const & __anond576c49c0111::CustomStdException::getMessage() const
```

Границы Ctags · строки 59–61

```
60 Возвращает m_msg
```

<a id="sym-1785805"></a>

## __anond576c49c0111::throwCustom

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 67 · function

```
void __anond576c49c0111::throwCustom()
```

AST · строки 67–69

```
68 Выбрасывает исключение — throw CustomException("custom exception - not std");
```

<a id="sym-1785806"></a>

## REQUIRE_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 74 · prototype

```
REQUIRE_THROWS_AS(thisThrows (),std::domain_error)
```

[Одноимённые определения макроса](macros.md#macro-1738)

<a id="sym-1785807"></a>

## REQUIRE_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 75 · prototype

```
REQUIRE_NOTHROW(thisDoesntThrow ())
```

[Одноимённые определения макроса](macros.md#macro-1735)

Употребления имени в той же области · [строка 59](symbols-1786.md#sym-1785209) · [строка 69](symbols-1786.md#sym-1785725)

<a id="sym-1785808"></a>

## REQUIRE_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 76 · prototype

```
REQUIRE_THROWS(thisThrows ())
```

[Одноимённые определения макроса](macros.md#macro-1737)

Употребления имени в той же области · [строка 60](symbols-1786.md#sym-1785209) · [строка 67](symbols-1786.md#sym-1785725)

<a id="sym-1785809"></a>

## CHECK_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 80 · prototype

```
CHECK_THROWS_AS(thisThrows (),std::string)
```

[Одноимённые определения макроса](macros.md#macro-181)

<a id="sym-1785810"></a>

## CHECK_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 81 · prototype

```
CHECK_THROWS_AS(thisDoesntThrow (),std::domain_error)
```

[Одноимённые определения макроса](macros.md#macro-181)

<a id="sym-1785811"></a>

## CHECK_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 82 · prototype

```
CHECK_NOTHROW(thisThrows ())
```

[Одноимённые определения макроса](macros.md#macro-178)

<a id="sym-1785812"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 101 · prototype

```
CHECK (==0) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785813"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 105 · prototype

```
REQUIRE (==0) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785814"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 111 · prototype

```
CHECK (==0) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785815"></a>

## CATCH_TRANSLATE_EXCEPTION

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 126 · function

```
CATCH_TRANSLATE_EXCEPTION(CustomException const & ex)
```

Возвращает результат ex.getMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–128

```
127 Возвращает ex.getMessage()
```

<a id="sym-1785816"></a>

## CATCH_TRANSLATE_EXCEPTION

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 130 · function

```
CATCH_TRANSLATE_EXCEPTION(CustomStdException const & ex)
```

Возвращает результат ex.getMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–132

```
131 Возвращает ex.getMessage()
```

<a id="sym-1785817"></a>

## CATCH_TRANSLATE_EXCEPTION

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 134 · function

```
CATCH_TRANSLATE_EXCEPTION(double const & ex)
```

Возвращает результат Catch::Detail::stringify с аргументами  ex . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает Catch::Detail::stringify( ex )
```

<a id="sym-1785818"></a>

## REQUIRE_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 147 · prototype

```
REQUIRE_NOTHROW(throwCustom ())
```

[Одноимённые определения макроса](macros.md#macro-1735)

Употребления имени в той же области · [строка 59](symbols-1786.md#sym-1785209) · [строка 69](symbols-1786.md#sym-1785725)

<a id="sym-1785819"></a>

## REQUIRE_THROWS_AS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 151 · prototype

```
REQUIRE_THROWS_AS(throwCustom (),std::exception)
```

[Одноимённые определения макроса](macros.md#macro-1738)

<a id="sym-1785820"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 170 · prototype

```
thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785821"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 172 · prototype

```
thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785822"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 174 · prototype

```
REQUIRE_THROWS_WITH (,StartsWith ("expected")) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785823"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 175 · prototype

```
REQUIRE_THROWS_WITH (,EndsWith ("exception")) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785824"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 176 · prototype

```
REQUIRE_THROWS_WITH (,ContainsSubstring ("except")) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785825"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 177 · prototype

```
REQUIRE_THROWS_WITH (,ContainsSubstring ("exCept",Catch::CaseSensitive::No)) thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785826"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 182 · prototype

```
REQUIRE_THROWS_WITH (,"expected exception") thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785827"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 183 · prototype

```
REQUIRE_THROWS_WITH (,"should fail") thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785828"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 184 · prototype

```
REQUIRE_THROWS_WITH (,"expected exception") thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785829"></a>

## CAPTURE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 189 · prototype

```
CAPTURE(answer)
```

[Одноимённые определения макроса](macros.md#macro-158)

Употребления имени в той же области · [строка 68](symbols-1786.md#sym-1785209)

<a id="sym-1785830"></a>

## thisThrows

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 192 · prototype

```
thisThrows()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785831"></a>

## REQUIRE_NOTHROW

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 195 · prototype

```
REQUIRE_NOTHROW(thisThrows ())
```

[Одноимённые определения макроса](macros.md#macro-1735)

Употребления имени в той же области · [строка 59](symbols-1786.md#sym-1785209) · [строка 69](symbols-1786.md#sym-1785725)

<a id="sym-1785832"></a>

## REQUIRE_THROWS

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Exception.tests.cpp, строка 198 · prototype

```
REQUIRE_THROWS(thisThrows ())
```

[Одноимённые определения макроса](macros.md#macro-1737)

Употребления имени в той же области · [строка 60](symbols-1786.md#sym-1785209) · [строка 67](symbols-1786.md#sym-1785725)

<a id="sym-1785833"></a>

## strlen

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 65 · prototype

```
REQUIRE (==static_cast<size_t> (std::get<1> (data))) strlen(std::get<0> (data))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785834"></a>

## eatCucumbers

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 111 · function

```
int eatCucumbers(int start,int eat)
```

AST · строки 111–111

```
111 Возвращает start-eat
```

<a id="sym-1785835"></a>

## eatCucumbers

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 121 · prototype

```
REQUIRE (==left) eatCucumbers(start,eat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785836"></a>

## __anonf9f111470102

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 133 · function

```
__anonf9f111470102(int val)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — []
133 Возвращает val % 2 == 0
```

<a id="sym-1785837"></a>

## __anonf9f111470202

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 138 · function

```
__anonf9f111470202(int)
```

Лямбда AST · строки 138–138

```
138 Захват лямбды — []
138 Возвращает false
```

<a id="sym-1785838"></a>

## __anonf9f111470302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 149 · function

```
__anonf9f111470302(int val)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает val * 2
```

<a id="sym-1785839"></a>

## __anonf9f111470402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 154 · function

```
__anonf9f111470402(int val)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает std::to_string(val)
```

<a id="sym-1785840"></a>

## __anonf9f111470502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 159 · function

```
__anonf9f111470502(int val)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Возвращает std::to_string(val)
```

<a id="sym-1785841"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 196 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(val) ,int>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785842"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 202 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(val) ,double>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785843"></a>

## __anonf9f111470611::make_data

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 229 · function

```
std::vector<int> __anonf9f111470611::make_data()
```

AST · строки 229–231

```
230 Возвращает { 1, 3, 5, 7, 9, 11 }
```

<a id="sym-1785844"></a>

## __anonf9f111470611::make_data_counted

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 232 · function

```
std::vector<int> __anonf9f111470611::make_data_counted()
```

AST · строки 232–235

```
233 Операция — ++call_count
234 Возвращает make_data()
```

<a id="sym-1785845"></a>

## make_data

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 260 · prototype

```
REQUIRE (.size ()==test_count) make_data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785846"></a>

## __anonf9f111470711::test_generator::test_generator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 287 · function

```
__anonf9f111470711::test_generator::test_generator()
```

AST · строки 287–291

```
290 Выбрасывает исключение — throw Catch::GeneratorException( "failure to init" );
```

<a id="sym-1785847"></a>

## __anonf9f111470711::test_generator::get

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 293 · function

```
int const & override __anonf9f111470711::test_generator::get() const
```

AST · строки 293–296

```
294 Объявляет — static constexpr int value = 1;
295 Возвращает value
```

<a id="sym-1785848"></a>

## __anonf9f111470711::test_generator::next

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 298 · function

```
bool override __anonf9f111470711::test_generator::next()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–298

```
298 Возвращает false
```

<a id="sym-1785849"></a>

## __anonf9f111470711::make_test_generator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 301 · function

```
Catch::Generators::GeneratorWrapper<int> __anonf9f111470711::make_test_generator()
```

AST · строки 301–304

```
303 Возвращает { new test_generator() }
```

<a id="sym-1785850"></a>

## __anonf9f111470802

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Generators.tests.cpp, строка 320 · function

```
__anonf9f111470802( int val )
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — []
320 Возвращает val % 2 == 0
```

<a id="sym-1785851"></a>

## __anond731b0640111::testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 32 · function

```
const char * __anond731b0640111::testStringForMatching()
```

AST · строки 32–34

```
33 Возвращает "this string contains 'abc' as a substring"
```

<a id="sym-1785852"></a>

## __anond731b0640111::testStringForMatching2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 36 · function

```
const char * __anond731b0640111::testStringForMatching2()
```

AST · строки 36–38

```
37 Возвращает "some completely different text that contains one common word"
```

<a id="sym-1785853"></a>

## __anond731b0640111::alwaysTrue

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 40 · function

```
bool __anond731b0640111::alwaysTrue(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1785854"></a>

## __anond731b0640111::alwaysFalse

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 41 · function

```
bool __anond731b0640111::alwaysFalse(int)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1785855"></a>

## __anond731b0640111::SpecialException::SpecialException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 49 · function

```
__anond731b0640111::SpecialException::SpecialException(int i_)
```

AST · строки 49–49

```
49 Инициализирует — : i( i_ )
49 Пустое тело функции.
```

<a id="sym-1785856"></a>

## __anond731b0640111::SpecialException::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 51 · function

```
char const * __anond731b0640111::SpecialException::what() const
```

AST · строки 51–53

```
52 Возвращает "SpecialException::what"
```

<a id="sym-1785857"></a>

## __anond731b0640111::DerivedException::what

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 59 · function

```
char const * __anond731b0640111::DerivedException::what() const
```

AST · строки 59–61

```
60 Возвращает "DerivedException::what"
```

<a id="sym-1785858"></a>

## __anond731b0640111::doesNotThrow

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 64 · function

```
void __anond731b0640111::doesNotThrow()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1785859"></a>

## __anond731b0640111::throwsSpecialException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 66 · function

```
void __anond731b0640111::throwsSpecialException(int i)
```

AST · строки 66–68

```
67 Выбрасывает исключение — throw SpecialException{ i };
```

<a id="sym-1785860"></a>

## __anond731b0640111::throwsAsInt

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 70 · function

```
void __anond731b0640111::throwsAsInt(int i)
```

AST · строки 70–70

```
70 Выбрасывает исключение — throw i;
```

<a id="sym-1785861"></a>

## __anond731b0640111::throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 72 · function

```
void __anond731b0640111::throwsDerivedException()
```

AST · строки 72–74

```
73 Выбрасывает исключение — throw DerivedException{};
```

<a id="sym-1785862"></a>

## __anond731b0640111::ExceptionMatcher::ExceptionMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 81 · function

```
__anond731b0640111::ExceptionMatcher::ExceptionMatcher(int i)
```

AST · строки 81–81

```
81 Инициализирует — : m_expected( i )
81 Пустое тело функции.
```

<a id="sym-1785863"></a>

## __anond731b0640111::ExceptionMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 83 · function

```
bool __anond731b0640111::ExceptionMatcher::match(SpecialException const & se) const
```

Результат определяет оператор == для левого операнда se.i и правого операнда m_expected.

AST · строки 83–85

```
84 Возвращает se.i == m_expected
```

<a id="sym-1785864"></a>

## __anond731b0640111::ExceptionMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 87 · function

```
std::string __anond731b0640111::ExceptionMatcher::describe() const
```

AST · строки 87–91

```
88 Объявляет — std::ostringstream ss;
89 Операция — ss << "special exception has value of " << m_expected
90 Возвращает ss.str()
```

<a id="sym-1785865"></a>

## __anond731b0640111::nextafter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 97 · function

```
float __anond731b0640111::nextafter(float from,float to)
```

AST · строки 97–99

```
98 Возвращает ::nextafterf( from, to )
```

<a id="sym-1785866"></a>

## __anond731b0640111::nextafter

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 101 · function

```
double __anond731b0640111::nextafter(double from,double to)
```

AST · строки 101–103

```
102 Возвращает ::nextafter( from, to )
```

<a id="sym-1785867"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 111 · prototype

```
REQUIRE_THAT (,ContainsSubstring ("string")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785868"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 112 · prototype

```
REQUIRE_THAT (,ContainsSubstring ("string",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785869"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 114 · prototype

```
CHECK_THAT (,ContainsSubstring ("abc")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785870"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 115 · prototype

```
CHECK_THAT (,ContainsSubstring ("aBC",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785871"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 118 · prototype

```
CHECK_THAT (,StartsWith ("this")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785872"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 119 · prototype

```
CHECK_THAT (,StartsWith ("THIS",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785873"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 121 · prototype

```
CHECK_THAT (,EndsWith ("substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785874"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 122 · prototype

```
CHECK_THAT (,EndsWith (" SuBsTrInG",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785875"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 127 · prototype

```
CHECK_THAT (,ContainsSubstring ("not there",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785876"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 129 · prototype

```
CHECK_THAT (,ContainsSubstring ("STRING")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785877"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 133 · prototype

```
CHECK_THAT (,StartsWith ("This String")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785878"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 134 · prototype

```
CHECK_THAT (,StartsWith ("string",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785879"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 139 · prototype

```
CHECK_THAT (,EndsWith ("Substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785880"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 140 · prototype

```
CHECK_THAT (,EndsWith ("this",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785881"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 145 · prototype

```
CHECK_THAT (,Equals ("this string contains 'ABC' as a substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785882"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 147 · prototype

```
CHECK_THAT (,Equals ("something else",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785883"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 152 · prototype

```
CHECK_THAT (,Equals ("this string contains 'abc' as a substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785884"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 154 · prototype

```
CHECK_THAT (,Equals ("this string contains 'ABC' as a substring",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785885"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 163 · prototype

```
REQUIRE_THAT (,Matches ("this string contains 'abc' as a substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785886"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 165 · prototype

```
REQUIRE_THAT (,Matches ("this string CONTAINS 'abc' as a substring",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785887"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 168 · prototype

```
REQUIRE_THAT (,Matches ("^this string contains 'abc' as a substring$")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785888"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 170 · prototype

```
REQUIRE_THAT (,Matches ("^.* 'abc' .*$")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785889"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 171 · prototype

```
REQUIRE_THAT (,Matches ("^.* 'ABC' .*$",Catch::CaseSensitive::No)) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785890"></a>

## testStringForMatching2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 175 · prototype

```
REQUIRE_THAT (,!Matches ("this string contains 'abc' as a substring")) testStringForMatching2()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785891"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 180 · prototype

```
CHECK_THAT (,Matches ("this STRING contains 'abc' as a substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785892"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 182 · prototype

```
CHECK_THAT (,Matches ("contains 'abc' as a substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785893"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 184 · prototype

```
CHECK_THAT (,Matches ("this string contains 'abc' as a")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785894"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 190 · prototype

```
CHECK_THAT (,ContainsSubstring ("string")&& ContainsSubstring ("abc")&& ContainsSubstring ("substring")&& ContainsSubstring ("contains")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785895"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 197 · prototype

```
CHECK_THAT (,ContainsSubstring ("string")||ContainsSubstring ("different")||ContainsSubstring ("random")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785896"></a>

## testStringForMatching2

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 200 · prototype

```
CHECK_THAT (,ContainsSubstring ("string")||ContainsSubstring ("different")||ContainsSubstring ("random")) testStringForMatching2()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785897"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 207 · prototype

```
CHECK_THAT (,(ContainsSubstring ("string")||ContainsSubstring ("different"))&& ContainsSubstring ("substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785898"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 214 · prototype

```
CHECK_THAT (,(ContainsSubstring ("string")||ContainsSubstring ("different"))&& ContainsSubstring ("random")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785899"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 221 · prototype

```
CHECK_THAT (,!ContainsSubstring ("different")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785900"></a>

## testStringForMatching

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 226 · prototype

```
CHECK_THAT (,!ContainsSubstring ("substring")) testStringForMatching()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785901"></a>

## CustomAllocator::CustomAllocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 243 · prototype

```
CustomAllocator::CustomAllocator()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785902"></a>

## CustomAllocator::CustomAllocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 245 · function

```
CustomAllocator::CustomAllocator(const CustomAllocator & other)
```

AST · строки 245–246

```
245 Инициализирует — : std::allocator<T>( other )
246 Пустое тело функции.
```

<a id="sym-1785903"></a>

## CustomAllocator::CustomAllocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 248 · function

```
CustomAllocator::CustomAllocator(const CustomAllocator<U> &)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1785904"></a>

## CustomAllocator::~CustomAllocator

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 250 · prototype

```
CustomAllocator::~CustomAllocator()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1785905"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 293 · prototype

```
CHECK_THAT(v,Contains (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785906"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 300 · prototype

```
CHECK_THAT(v,Contains (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785907"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 302 · prototype

```
CHECK_THAT(v,Contains (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785908"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 303 · prototype

```
CHECK_THAT(empty,Contains (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785909"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 308 · prototype

```
CHECK_THAT(v5,Contains (v6))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785910"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 317 · prototype

```
CHECK_THAT(v,Equals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

Комментарий исходника

```
Same vector
```

<a id="sym-1785911"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 319 · prototype

```
CHECK_THAT(empty,Equals (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785912"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 324 · prototype

```
CHECK_THAT(v,Equals (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785913"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 331 · prototype

```
CHECK_THAT(v5,Equals (v6))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785914"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 334 · prototype

```
CHECK_THAT(v,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785915"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 336 · prototype

```
CHECK_THAT(empty,UnorderedEquals (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785916"></a>

## std::next_permutation

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 339 · prototype

```
std::next_permutation(begin (permuted),end (permuted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785917"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 340 · prototype

```
REQUIRE_THAT(permuted,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785918"></a>

## std::reverse

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 342 · prototype

```
std::reverse(begin (permuted),end (permuted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785919"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 343 · prototype

```
REQUIRE_THAT(permuted,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785920"></a>

## std::next_permutation

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 351 · prototype

```
std::next_permutation(begin (v5_permuted),end (v5_permuted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785921"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 352 · prototype

```
CHECK_THAT(v5_permuted,UnorderedEquals (v5))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785922"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 383 · prototype

```
CHECK_THAT(empty,Contains (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785923"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 385 · prototype

```
CHECK_THAT(v,Contains (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785924"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 390 · prototype

```
CHECK_THAT(v,Equals (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785925"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 391 · prototype

```
CHECK_THAT(v2,Equals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785926"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 392 · prototype

```
CHECK_THAT(empty,Equals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785927"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 393 · prototype

```
CHECK_THAT(v,Equals (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785928"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 396 · prototype

```
CHECK_THAT(v,UnorderedEquals (empty))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785929"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 397 · prototype

```
CHECK_THAT(empty,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785930"></a>

## std::next_permutation

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 400 · prototype

```
std::next_permutation(begin (permuted),end (permuted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785931"></a>

## pop_back

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 401 · prototype

```
permuted. pop_back()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785932"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 402 · prototype

```
CHECK_THAT(permuted,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785933"></a>

## std::reverse

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 404 · prototype

```
std::reverse(begin (permuted),end (permuted))
```

Реализация для этой записи пока не установлена.

<a id="sym-1785934"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 405 · prototype

```
CHECK_THAT(permuted,UnorderedEquals (v))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785935"></a>

## __anond731b0640211::operator ==

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 412 · function

```
bool __anond731b0640211::operator ==(SomeType lhs,SomeType rhs)
```

Результат определяет оператор == для левого операнда lhs.i и правого операнда rhs.i.

AST · строки 412–414

```
413 Возвращает lhs.i == rhs.i
```

<a id="sym-1785936"></a>

## CHECK_THROWS_MATCHES

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 439 · prototype

```
CHECK_THROWS_MATCHES(doesNotThrow (),SpecialException,ExceptionMatcher{ 1 } )
```

[Одноимённые определения макроса](macros.md#macro-182)

<a id="sym-1785937"></a>

## REQUIRE_THROWS_MATCHES

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 441 · prototype

```
REQUIRE_THROWS_MATCHES(doesNotThrow (),SpecialException,ExceptionMatcher{ 1 } )
```

[Одноимённые определения макроса](macros.md#macro-1739)

<a id="sym-1785938"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 472 · prototype

```
REQUIRE_THAT(v1,WithinRel (v2))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785939"></a>

## IsNaN

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 520 · prototype

```
REQUIRE_THAT (1.,!) IsNaN()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785940"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 536 · prototype

```
REQUIRE_THAT(v1,WithinRel (v2))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785941"></a>

## IsNaN

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 578 · prototype

```
REQUIRE_THAT (1.,!) IsNaN()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785942"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 587 · prototype

```
REQUIRE_THAT(INFINITY,WithinRel (INFINITY))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785943"></a>

## WithinRel

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 589 · prototype

```
REQUIRE_THAT (1.,!) WithinRel(INFINITY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785944"></a>

## WithinRel

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 592 · prototype

```
REQUIRE_THAT (1.,!) WithinRel(NAN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785945"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 594 · prototype

```
REQUIRE_THAT(NAN,IsNaN ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785946"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 595 · prototype

```
REQUIRE_THAT(static_cast<double> (NAN),IsNaN ())
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785947"></a>

## __anond731b0640302

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 606 · function

```
bool __anond731b0640302( std::string const& str )
```

Лямбда AST · строки 606–608

```
606 Захват лямбды — []
607 Возвращает str.front() == str.back()
```

<a id="sym-1785948"></a>

## __anond731b0640402

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 613 · function

```
bool __anond731b0640402( std::string const& str )
```

Лямбда AST · строки 613–615

```
613 Захват лямбды — []
614 Возвращает str.front() == str.back()
```

<a id="sym-1785949"></a>

## __anond731b0640502

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 630 · function

```
__anond731b0640502( const char* const& )
```

Лямбда AST · строки 630–632

```
630 Захват лямбды — []
631 Возвращает true
```

<a id="sym-1785950"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 639 · prototype

```
REQUIRE_THAT(empty,Approx (empty))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785951"></a>

## REQUIRE_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 644 · prototype

```
REQUIRE_THAT(v1,Approx (v1))
```

[Одноимённые определения макроса](macros.md#macro-1736)

Употребления имени в той же области · [строка 61](symbols-1786.md#sym-1785209) · [строка 70](symbols-1786.md#sym-1785725)

<a id="sym-1785952"></a>

## temp

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 649 · prototype

```
auto temp(v1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1785953"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 667 · prototype

```
CHECK_THAT(empty,Approx (t1))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785954"></a>

## CHECK_THAT

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 671 · prototype

```
CHECK_THAT(v1,Approx (v2))
```

[Одноимённые определения макроса](macros.md#macro-179)

<a id="sym-1785955"></a>

## throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 676 · prototype

```
REQUIRE_THROWS_MATCHES (,DerivedException,Message ("DerivedException::what")) throwsDerivedException()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785956"></a>

## throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 679 · prototype

```
REQUIRE_THROWS_MATCHES (,DerivedException,!Message ("derivedexception::what")) throwsDerivedException()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785957"></a>

## throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 691 · prototype

```
REQUIRE_THROWS_MATCHES (,DerivedException,MessageMatches (StartsWith ("Derived"))) throwsDerivedException()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785958"></a>

## throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 694 · prototype

```
REQUIRE_THROWS_MATCHES (,DerivedException,MessageMatches (EndsWith ("::what"))) throwsDerivedException()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785959"></a>

## throwsDerivedException

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 697 · prototype

```
REQUIRE_THROWS_MATCHES (,DerivedException,MessageMatches (!StartsWith ("::what"))) throwsDerivedException()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785960"></a>

## CheckedTestingMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 709 · function

```
bool CheckedTestingMatcher::match(int const &) const
```

AST · строки 709–712

```
710 Записывает в matchCalled значение true
711 Возвращает matchSucceeds
```

<a id="sym-1785961"></a>

## CheckedTestingMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 713 · function

```
std::string CheckedTestingMatcher::describe() const
```

AST · строки 713–717

```
714 Возвращает "CheckedTestingMatcher set to " + ( matchSucceeds ? std::string( "succeed" ) : std::string( "fail" ) )
```

<a id="sym-1785962"></a>

## CheckedTestingGenericMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 752 · function

```
bool CheckedTestingGenericMatcher::match(int const &) const
```

AST · строки 752–755

```
753 Записывает в matchCalled значение true
754 Возвращает matchSucceeds
```

<a id="sym-1785963"></a>

## CheckedTestingGenericMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 756 · function

```
std::string CheckedTestingGenericMatcher::describe() const
```

AST · строки 756–760

```
757 Возвращает "CheckedTestingGenericMatcher set to " + ( matchSucceeds ? std::string( "succeed" ) : std::string( "fail" ) )
```

<a id="sym-1785964"></a>

## EqualsRangeMatcher::EqualsRangeMatcher

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 798 · function

```
EqualsRangeMatcher::EqualsRangeMatcher(Range const & range)
```

AST · строки 798–798

```
798 Инициализирует — : m_range{ range }
798 Пустое тело функции.
```

<a id="sym-1785965"></a>

## EqualsRangeMatcher::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 800 · function

```
bool EqualsRangeMatcher::match(OtherRange const & other) const
```

AST · строки 800–806

```
801 Объявляет — using std::begin;
802 Объявляет — using std::end;
804 Возвращает std::equal( begin( m_range ), end( m_range ), begin( other ), end( other ) )
```

<a id="sym-1785966"></a>

## EqualsRangeMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 808 · function

```
std::string EqualsRangeMatcher::describe() const
```

AST · строки 808–810

```
809 Возвращает "Equals: " + Catch::rangeToString( m_range )
```

<a id="sym-1785967"></a>

## EqualsRange

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 817 · function

```
EqualsRangeMatcher<Range> EqualsRange(const Range & range)
```

AST · строки 817–819

```
818 Возвращает EqualsRangeMatcher<Range>{ range }
```

<a id="sym-1785968"></a>

## __anond731b0640602

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 840 · function

```
__anond731b0640602( auto const& v )
```

Лямбда AST · строки 840–845

```
840 Захват лямбды — []
841 Возвращает std::all_of( v.begin(), v.end(), []( int elem ) { return elem % 2 == 1; } )
```

<a id="sym-1785969"></a>

## __anond731b0640602::__anond731b0640702

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 842 · function

```
__anond731b0640602::__anond731b0640702( int elem )
```

Лямбда AST · строки 842–844

```
842 Захват лямбды — []
843 Возвращает elem % 2 == 1
```

<a id="sym-1785970"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 881 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(StartsWith ("foo")||(StartsWith ("bar")&& EndsWith ("bar")&&!EndsWith ("foo"))) ,Catch::Matchers::Detail::MatchAnyOf<std::string>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785971"></a>

## MatcherA::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 889 · function

```
std::string MatcherA::describe() const
```

AST · строки 889–891

```
890 Возвращает "equals: (int) 1 or (string) \"1\""
```

<a id="sym-1785972"></a>

## MatcherA::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 892 · function

```
bool MatcherA::match(int i) const
```

Результат определяет оператор == для левого операнда i и правого операнда 1.

AST · строки 892–892

```
892 Возвращает i == 1
```

<a id="sym-1785973"></a>

## MatcherA::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 893 · function

```
bool MatcherA::match(std::string const & s) const
```

AST · строки 893–893

```
893 Возвращает s == "1"
```

<a id="sym-1785974"></a>

## MatcherB::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 897 · function

```
std::string MatcherB::describe() const
```

AST · строки 897–897

```
897 Возвращает "equals: (long long) 1"
```

<a id="sym-1785975"></a>

## MatcherB::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 898 · function

```
bool MatcherB::match(long long l) const
```

Результат определяет оператор == для левого операнда l и правого операнда 1ll.

AST · строки 898–898

```
898 Возвращает l == 1ll
```

<a id="sym-1785976"></a>

## MatcherC::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 902 · function

```
std::string MatcherC::describe() const
```

AST · строки 902–902

```
902 Возвращает "equals: (T) 1"
```

<a id="sym-1785977"></a>

## MatcherC::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 903 · function

```
bool MatcherC::match(T t) const
```

AST · строки 903–903

```
903 Возвращает t == T{ 1 }
```

<a id="sym-1785978"></a>

## MatcherD::describe

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 907 · function

```
std::string MatcherD::describe() const
```

AST · строки 907–907

```
907 Возвращает "equals: true"
```

<a id="sym-1785979"></a>

## MatcherD::match

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 908 · function

```
bool MatcherD::match(bool b) const
```

Результат определяет оператор == для левого операнда b и правого операнда true.

AST · строки 908–908

```
908 Возвращает b == true
```

<a id="sym-1785980"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 912 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(MatcherA ()||MatcherB ()) ,Catch::Matchers::Detail::MatchAnyOfGeneric<MatcherA,MatcherB>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785981"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 917 · prototype

```
REQUIRE_THAT (1,||MatcherB ()) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785982"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 919 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(MatcherA ()&& MatcherB ()) ,Catch::Matchers::Detail::MatchAllOfGeneric<MatcherA,MatcherB>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785983"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 924 · prototype

```
REQUIRE_THAT (1,&& MatcherB ()) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785984"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 926 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(MatcherA ()||!MatcherB ()) ,Catch::Matchers::Detail::MatchAnyOfGeneric<MatcherA,Catch::Matchers::Detail::MatchNotOfGeneric<MatcherB>>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785985"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 933 · prototype

```
REQUIRE_THAT (1,||!MatcherB ()) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785986"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 939 · prototype

```
STATIC_REQUIRE(std::is_same<decltype((MatcherA ()||MatcherB ())||MatcherC ()) ,Catch::Matchers::Detail::MatchAnyOfGeneric<MatcherA,MatcherB,MatcherC>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
MatchAnyOfGeneric LHS + some matcher RHS
```

<a id="sym-1785987"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 945 · prototype

```
REQUIRE_THAT (1,(||MatcherB ())||MatcherC ()) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785988"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 948 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(MatcherA ()||(MatcherB ()||MatcherC ())) ,Catch::Matchers::Detail::MatchAnyOfGeneric<MatcherA,MatcherB,MatcherC>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
some matcher LHS + MatchAnyOfGeneric RHS
```

<a id="sym-1785989"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 954 · prototype

```
REQUIRE_THAT (1,||(MatcherB ()||MatcherC ())) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785990"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 957 · prototype

```
STATIC_REQUIRE(std::is_same<decltype((MatcherA ()||MatcherB ())||(MatcherC ()||MatcherD ())) ,Catch::Matchers::Detail::MatchAnyOfGeneric<MatcherA,MatcherB,MatcherC,MatcherD>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
MatchAnyOfGeneric LHS + MatchAnyOfGeneric RHS
```

<a id="sym-1785991"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 966 · prototype

```
REQUIRE_THAT (1,(||MatcherB ())||(MatcherC ()||MatcherD ())) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785992"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 972 · prototype

```
STATIC_REQUIRE(std::is_same<decltype((MatcherA ()&& MatcherB ())&& MatcherC ()) ,Catch::Matchers::Detail::MatchAllOfGeneric<MatcherA,MatcherB,MatcherC>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
MatchAllOfGeneric lhs + some matcher RHS
```

<a id="sym-1785993"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 978 · prototype

```
REQUIRE_THAT (1,(&& MatcherB ())&& MatcherC ()) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785994"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 981 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(MatcherA ()&& (MatcherB ()&& MatcherC ())) ,Catch::Matchers::Detail::MatchAllOfGeneric<MatcherA,MatcherB,MatcherC>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
some matcher LHS + MatchAllOfGeneric RSH
```

<a id="sym-1785995"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 987 · prototype

```
REQUIRE_THAT (1,&& (MatcherB ()&& MatcherC ())) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785996"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 990 · prototype

```
STATIC_REQUIRE(std::is_same<decltype((MatcherA ()&& MatcherB ())&& (MatcherC ()&& MatcherD ())) ,Catch::Matchers::Detail::MatchAllOfGeneric<MatcherA,MatcherB,MatcherC,MatcherD>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

Комментарий исходника

```
MatchAllOfGeneric LHS + MatchAllOfGeneric RHS
```

<a id="sym-1785997"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 999 · prototype

```
REQUIRE_THAT (1,(&& MatcherB ())&& (MatcherC ()&& MatcherD ())) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1785998"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1004 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(!MatcherA ()) ,Catch::Matchers::Detail::MatchNotOfGeneric<MatcherA>>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

<a id="sym-1785999"></a>

## MatcherA

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1009 · prototype

```
REQUIRE_THAT (0,!) MatcherA()
```

Реализация для этой записи пока не установлена.

<a id="sym-1786000"></a>

## STATIC_REQUIRE

Source/ThirdParty/Catch2/v3.11.0/tests/SelfTest/UsageTests/Matchers.tests.cpp, строка 1011 · prototype

```
STATIC_REQUIRE(std::is_same<decltype(!!MatcherA ()) ,MatcherA const &>::value)
```

[Одноимённые определения макроса](macros.md#macro-1833)

