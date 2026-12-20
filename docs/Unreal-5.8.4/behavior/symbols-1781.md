# Записи 1780001–1781000

[По модулям](README.md) · [Предыдущий том](symbols-1780.md) · [Следующий том](symbols-1782.md)

<a id="sym-1780001"></a>

## Catch::RunContext::invokeAllGroupsAfterGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6532 · function

```
void Catch::RunContext::invokeAllGroupsAfterGlobalEvents(std::set<StringRef> filteredGroups)
```

AST · строки 6532–6541

```
6533 Перебор — for (auto group : filteredGroups)
6534   Объявляет — TestGroupHandle* groupHandle = TestGroupHandleFactory::getMutable().getGroupHandle(group.data());
6535   Объявляет — IGroupLifecycleEventInvoker* afterGlobalInvoker = groupHandle->getAfterAllGlobalInvoker();
6536   Если (afterGlobalInvoker && !afterGlobalInvoker->wasInvoked())
6538     Вызывает afterGlobalInvoker->invoke()
```

<a id="sym-1780002"></a>

## Catch::RunContext::invokeGroupLevelEvents

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6543 · function

```
void Catch::RunContext::invokeGroupLevelEvents()
```

AST · строки 6543–6574

```
6544 Если ( m_activeTestCase )
6545   Объявляет — StringRef activeGroup = m_activeTestCase->getTestCaseInfo().group;
6547   Если ( !m_previousTestCase || ( m_activeTestCase && m_previousTestCase->getTestCaseInfo().group != activeGroup ) )
6548     Если ( m_previousTestCase )
6549       Объявляет — TestGroupHandle* finishedGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( m_previousTestCase->getTestCaseInfo().group.data() );
6552       Объявляет — IGroupLifecycleEventInvoker* afterAllInvoker = finishedGroupHandle->getAfterAllTestsInvoker();
6553       Если ( afterAllInvoker && !afterAllInvoker->wasInvoked() )
6554         Вызывает afterAllInvoker->invoke()
6558     Объявляет — TestGroupHandle* nextGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( activeGroup.data() );
6560     Объявляет — IGroupLifecycleEventInvoker* beforeAllInvoker = nextGroupHandle->getBeforeAllTestsInvoker();
6561     Если ( beforeAllInvoker && !beforeAllInvoker->wasInvoked() )
6562       Вызывает beforeAllInvoker->invoke()
6565 Иначе
6565   Если ( m_previousTestCase )
6566     Объявляет — TestGroupHandle* finishedGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( m_previousTestCase->getTestCaseInfo().group.data() );
6569     Объявляет — IGroupLifecycleEventInvoker* afterAllInvoker = finishedGroupHandle->getAfterAllTestsInvoker();
6570     Если ( afterAllInvoker && !afterAllInvoker->wasInvoked() )
6571       Вызывает afterAllInvoker->invoke()
```

<a id="sym-1780003"></a>

## Catch::RunContext::invokeActiveTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6576 · function

```
void Catch::RunContext::invokeActiveTestCase()
```

AST · строки 6576–6602

```
6580 Объявляет — FatalConditionHandlerGuard _(&m_fatalConditionhandler);
6584 Операция — (void)_
6586 Объявляет — IGroupLifecycleEventInvoker* beforeEachInvoker = TestGroupHandleFactory::getMutable() .getGroupHandle( m_activeTestCase->getTestCaseInfo().group.data() )->getBeforeEachTestInvoker();
6589 Если ( beforeEachInvoker )
6590   Вызывает beforeEachInvoker->invoke()
6593 Вызывает m_activeTestCase->invoke()
6595 Объявляет — IGroupLifecycleEventInvoker* afterEachInvoker = TestGroupHandleFactory::getMutable() .getGroupHandle( m_activeTestCase->getTestCaseInfo().group.data() )->getAfterEachTestInvoker();
6599 Если ( afterEachInvoker )
6600   Вызывает afterEachInvoker->invoke()
```

<a id="sym-1780004"></a>

## Catch::RunContext::handleUnfinishedSections

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6604 · function

```
void Catch::RunContext::handleUnfinishedSections()
```

AST · строки 6604–6614

```
6607 Цикл — for ( auto it = m_unfinishedSections.rbegin(), itEnd = m_unfinishedSections.rend(); it != itEnd; ++it )
6611   Вызывает sectionEnded( CATCH_MOVE( *it ) )
6613 Вызывает m_unfinishedSections.clear()
```

<a id="sym-1780005"></a>

## Catch::RunContext::handleExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6616 · function

```
void Catch::RunContext::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

AST · строки 6616–6637

```
6621 Объявляет — bool negated = isFalseTest( info.resultDisposition );
6622 Объявляет — bool result = expr.getResult() != negated;
6624 Если ( result )
6625   Если (!m_includeSuccessfulResults)
6626     Вызывает assertionPassedFastPath(info.lineInfo)
6628   Иначе
6629     Вызывает reportExpr(info, ResultWas::Ok, &expr, negated)
6632 Иначе
6633   Вызывает reportExpr(info, ResultWas::ExpressionFailed, &expr, negated )
6634   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1780006"></a>

## Catch::RunContext::reportExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6638 · function

```
void Catch::RunContext::reportExpr(AssertionInfo const & info,ResultWas::OfType resultType,ITransientExpression const * expr,bool negated)
```

AST · строки 6638–6651

```
6644 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
6645 Объявляет — AssertionResultData data( resultType, LazyExpression( negated ) );
6647 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
6648 Записывает в assertionResult.m_resultData.lazyExpression.m_transientExpression значение expr
6650 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
```

<a id="sym-1780007"></a>

## Catch::RunContext::handleMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6653 · function

```
void Catch::RunContext::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

AST · строки 6653–6676

```
6659 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
6661 Объявляет — AssertionResultData data( resultType, LazyExpression( false ) );
6662 Записывает в data.message значение CATCH_MOVE( message )
6663 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
6666 Объявляет — const auto isOk = assertionResult.isOk();
6667 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
6668 Если ( !isOk )
6669   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
6671 Иначе
6671   Если ( resultType == ResultWas::ExplicitSkip )
6674     Записывает в reaction.shouldSkip значение true
```

<a id="sym-1780008"></a>

## Catch::RunContext::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6678 · function

```
void Catch::RunContext::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

Передаёт управление handleNonExpr с аргументами info, Catch::ResultWas::DidntThrowException, reaction. Сам вызов записан как отдельная инструкция.

AST · строки 6678–6683

```
6682 Вызывает handleNonExpr(info, Catch::ResultWas::DidntThrowException, reaction)
```

<a id="sym-1780009"></a>

## Catch::RunContext::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6685 · function

```
void Catch::RunContext::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

AST · строки 6685–6698

```
6690 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
6692 Объявляет — AssertionResultData data( ResultWas::ThrewException, LazyExpression( false ) );
6693 Записывает в data.message значение CATCH_MOVE(message)
6694 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE(data) };
6695 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
6696 Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1780010"></a>

## Catch::RunContext::populateReaction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6700 · function

```
void Catch::RunContext::populateReaction(AssertionReaction & reaction,bool has_normal_disposition)
```

AST · строки 6700–6704

```
6702 Записывает в reaction.shouldDebugBreak значение m_shouldDebugBreak
6703 Записывает в reaction.shouldThrow значение aborting() || has_normal_disposition
```

<a id="sym-1780011"></a>

## Catch::RunContext::makeDummyAssertionInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6706 · function

```
AssertionInfo Catch::RunContext::makeDummyAssertionInfo()
```

AST · строки 6706–6717

```
6707 Объявляет — const bool testCaseJustStarted = Detail::g_lastKnownLineInfo == m_activeTestCase->getTestCaseInfo().lineInfo;
6711 Возвращает AssertionInfo{ testCaseJustStarted ? "TEST_CASE"_sr : StringRef(), Detail::g_lastKnownLineInfo, testCaseJustStarted ? StringRef() : "{Unknown expression after the reported line}"_sr, ResultDisposition::Normal }
```

<a id="sym-1780012"></a>

## Catch::RunContext::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6719 · function

```
void Catch::RunContext::handleIncomplete(AssertionInfo const & info)
```

AST · строки 6719–6729

```
6722 Объявляет — using namespace std::string_literals;
6723 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
6725 Объявляет — AssertionResultData data( ResultWas::ThrewException, LazyExpression( false ) );
6726 Записывает в data.message значение "Exception translation was disabled by CATCH_CONFIG_FAST_COMPILE"s
6727 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
6728 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
```

<a id="sym-1780013"></a>

## Catch::RunContext::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6731 · function

```
void Catch::RunContext::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

AST · строки 6731–6750

```
6736 Объявляет — AssertionResultData data( resultType, LazyExpression( false ) );
6737 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
6739 Объявляет — const auto isOk = assertionResult.isOk();
6740 Если ( isOk && !m_includeSuccessfulResults )
6741   Вызывает assertionPassedFastPath( info.lineInfo )
6742   Завершает вызов без значения
6745 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
6746 Если ( !isOk )
6747   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1780014"></a>

## Catch::IResultCapture::pushScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6752 · function

```
void Catch::IResultCapture::pushScopedMessage(MessageInfo && message)
```

AST · строки 6752–6754

```
6753 Вызывает Detail::g_messages.push_back( CATCH_MOVE( message ) )
```

<a id="sym-1780015"></a>

## Catch::IResultCapture::popScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6756 · function

```
void Catch::IResultCapture::popScopedMessage(unsigned int messageId)
```

AST · строки 6756–6768

```
6762 Вызывает Detail::g_messages.erase( std::find_if( Detail::g_messages.begin(), Detail::g_messages.end(), [=]( MessageInfo const& msg ) { return msg.sequence == messageId; } ) )
```

<a id="sym-1780016"></a>

## Catch::IResultCapture::popScopedMessage::__anonc48784103b02

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6764 · function

```
Catch::IResultCapture::popScopedMessage::__anonc48784103b02( MessageInfo const& msg )
```

Лямбда AST · строки 6764–6767

```
6764 Захват лямбды — [=]
6765 Возвращает msg.sequence == messageId
```

<a id="sym-1780017"></a>

## Catch::IResultCapture::emplaceUnscopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6770 · function

```
void Catch::IResultCapture::emplaceUnscopedMessage(MessageBuilder && builder)
```

AST · строки 6770–6772

```
6771 Вызывает Detail::g_messageScopes.emplace_back( CATCH_MOVE( builder ) )
```

<a id="sym-1780018"></a>

## Catch::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6774 · function

```
IRunCapture & Catch::getRunCapture()
```

Границы Ctags · строки 6774–6779

```
6775 Если ( auto* capture = getCurrentContext().getRunCapture() )
6776   Возвращает *capture
6777 Иначе
6778   Вызывает CATCH_INTERNAL_ERROR( "No run capture instance" )
```

<a id="sym-1780019"></a>

## Catch::seedRng

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6782 · function

```
void Catch::seedRng(IConfig const & config)
```

AST · строки 6782–6784

```
6783 Вызывает sharedRng().seed(config.rngSeed())
```

<a id="sym-1780020"></a>

## Catch::rngSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6786 · function

```
unsigned int Catch::rngSeed()
```

AST · строки 6786–6788

```
6787 Возвращает getCurrentContext().getConfig()->rngSeed()
```

<a id="sym-1780021"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6796 · function

```
Catch::Section::Section(SectionInfo && info)
```

AST · строки 6796–6805

```
6796 Инициализирует — : m_info( CATCH_MOVE( info ) ), m_sectionIncluded( getResultCapture().sectionStarted( m_info.name, m_info.lineInfo, m_assertions ) )
6802 Если (m_sectionIncluded)
6803   Вызывает m_timer.start()
```

<a id="sym-1780022"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6807 · function

```
Catch::Section::Section(SourceLineInfo const & _lineInfo,StringRef _name,const char * const)
```

AST · строки 6807–6822

```
6809 Инициализирует — : m_info( { "invalid", static_cast<std::size_t>( -1 ) }, std::string{} ), m_sectionIncluded( getResultCapture().sectionStarted( _name, _lineInfo, m_assertions ) )
6817 Если ( m_sectionIncluded )
6818   Записывает в m_info.name значение static_cast<std::string>( _name )
6819   Записывает в m_info.lineInfo значение _lineInfo
6820   Вызывает m_timer.start()
```

<a id="sym-1780023"></a>

## Catch::Section::~Section

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6824 · function

```
Catch::Section::~Section()
```

AST · строки 6824–6833

```
6825 Если ( m_sectionIncluded )
6826   Объявляет — SectionEndInfo endInfo{ CATCH_MOVE(m_info), m_assertions, m_timer.getElapsedSeconds() };
6827   Если ( uncaught_exceptions() )
6828     Вызывает getResultCapture().sectionEndedEarly( CATCH_MOVE(endInfo) )
6829   Иначе
6830     Вызывает getResultCapture().sectionEnded( CATCH_MOVE( endInfo ) )
```

<a id="sym-1780024"></a>

## Catch::Section::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6836 · function

```
Catch::Section::operator bool() const
```

Границы Ctags · строки 6836–6838

```
6837 Возвращает m_sectionIncluded
```

<a id="sym-1780025"></a>

## Catch::__anonc48784103c11::getSingletons

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6850 · function

```
std::vector<ISingleton * > * & Catch::__anonc48784103c11::getSingletons()
```

AST · строки 6850–6855

```
6851 Объявляет — static std::vector<ISingleton*>* g_singletons = nullptr;
6852 Если ( !g_singletons )
6853   Записывает в g_singletons значение new std::vector<ISingleton*>()
6854 Возвращает g_singletons
```

<a id="sym-1780026"></a>

## Catch::ISingleton::~ISingleton

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6858 · prototype

```
Catch::ISingleton::~ISingleton()
```

Явное объявление · строки 6858–6858

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780027"></a>

## Catch::addSingleton

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6860 · function

```
void Catch::addSingleton(ISingleton * singleton)
```

AST · строки 6860–6862

```
6861 Вызывает getSingletons()->push_back( singleton )
```

<a id="sym-1780028"></a>

## Catch::cleanupSingletons

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6863 · function

```
void Catch::cleanupSingletons()
```

AST · строки 6863–6869

```
6864 Объявляет — auto& singletons = getSingletons();
6865 Перебор — for( auto singleton : *singletons )
6866   Операция — delete singleton
6867 Операция — delete singletons
6868 Записывает в singletons значение nullptr
```

<a id="sym-1780029"></a>

## Catch::SourceLineInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6880 · function

```
bool Catch::SourceLineInfo::operator ==(SourceLineInfo const & other) const
```

AST · строки 6880–6882

```
6881 Возвращает line == other.line && (file == other.file || std::strcmp(file, other.file) == 0)
```

<a id="sym-1780030"></a>

## Catch::SourceLineInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6883 · function

```
bool Catch::SourceLineInfo::operator <(SourceLineInfo const & other) const
```

AST · строки 6883–6887

```
6886 Возвращает line < other.line || ( line == other.line && file != other.file && (std::strcmp(file, other.file) < 0))
```

<a id="sym-1780031"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6889 · function

```
std::ostream & Catch::operator <<(std::ostream & os,SourceLineInfo const & info)
```

Границы Ctags · строки 6889–6896

```
6890 Ветка препроцессора — #ifndef __GNUG__
6891   Операция — os << info.file << '(' << info.line << ')'
6892   Ветка препроцессора — #else
6893     Операция — os << info.file << ':' << info.line
6895 Возвращает os
```

<a id="sym-1780032"></a>

## Catch::StartupExceptionRegistry::add

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6905 · function

```
void Catch::StartupExceptionRegistry::add(std::exception_ptr const & exception)
```

AST с фрагментами · строки 6905–6912

```
6906 Операция — CATCH_TRY { m_exceptions.push_back(exception)
```

<a id="sym-1780033"></a>

## Catch::StartupExceptionRegistry::getExceptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6914 · function

```
std::vector<std::exception_ptr> const & Catch::StartupExceptionRegistry::getExceptions() const
```

Границы Ctags · строки 6914–6916

```
6915 Возвращает m_exceptions
```

<a id="sym-1780034"></a>

## Catch::cout

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6931 · function

```
std::ostream & Catch::cout()
```

Границы Ctags · строки 6931–6931

```
6931 Возвращает std::cout
```

<a id="sym-1780035"></a>

## Catch::cerr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6932 · function

```
std::ostream & Catch::cerr()
```

Границы Ctags · строки 6932–6932

```
6932 Возвращает std::cerr
```

<a id="sym-1780036"></a>

## Catch::clog

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6933 · function

```
std::ostream & Catch::clog()
```

Границы Ctags · строки 6933–6933

```
6933 Возвращает std::clog
```

<a id="sym-1780037"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6947 · function

```
bool Catch::startsWith(std::string const & s,std::string const & prefix)
```

AST · строки 6947–6949

```
6948 Возвращает s.size() >= prefix.size() && std::equal(prefix.begin(), prefix.end(), s.begin())
```

<a id="sym-1780038"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6950 · function

```
bool Catch::startsWith(StringRef s,char prefix)
```

AST · строки 6950–6952

```
6951 Возвращает !s.empty() && s[0] == prefix
```

<a id="sym-1780039"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6953 · function

```
bool Catch::endsWith(std::string const & s,std::string const & suffix)
```

AST · строки 6953–6955

```
6954 Возвращает s.size() >= suffix.size() && std::equal(suffix.rbegin(), suffix.rend(), s.rbegin())
```

<a id="sym-1780040"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6956 · function

```
bool Catch::endsWith(std::string const & s,char suffix)
```

AST · строки 6956–6958

```
6957 Возвращает !s.empty() && s[s.size()-1] == suffix
```

<a id="sym-1780041"></a>

## Catch::contains

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6959 · function

```
bool Catch::contains(std::string const & s,std::string const & infix)
```

AST · строки 6959–6961

```
6960 Возвращает s.find( infix ) != std::string::npos
```

<a id="sym-1780042"></a>

## Catch::toLowerInPlace

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6962 · function

```
void Catch::toLowerInPlace(std::string & s)
```

AST · строки 6962–6966

```
6963 Перебор — for ( char& c : s )
6964   Записывает в c значение toLower( c )
```

<a id="sym-1780043"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6967 · function

```
std::string Catch::toLower(std::string const & s)
```

AST · строки 6967–6971

```
6968 Объявляет — std::string lc = s;
6969 Вызывает toLowerInPlace( lc )
6970 Возвращает lc
```

<a id="sym-1780044"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6972 · function

```
char Catch::toLower(char c)
```

AST · строки 6972–6974

```
6973 Возвращает static_cast<char>(std::tolower(static_cast<unsigned char>(c)))
```

<a id="sym-1780045"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6976 · function

```
std::string Catch::trim(std::string const & str)
```

AST · строки 6976–6982

```
6977 Объявляет — static char const* whitespaceChars = "\n\r\t ";
6978 Объявляет — std::string::size_type start = str.find_first_not_of( whitespaceChars );
6979 Объявляет — std::string::size_type end = str.find_last_not_of( whitespaceChars );
6981 Возвращает start != std::string::npos ? str.substr( start, 1+end-start ) : std::string()
```

<a id="sym-1780046"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6984 · function

```
StringRef Catch::trim(StringRef ref)
```

AST · строки 6984–6994

```
6985 Объявляет — const auto is_ws = [](char c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r'; };
6988 Объявляет — size_t real_begin = 0;
6989 Цикл с условием — while (real_begin < ref.size() && is_ws(ref[real_begin]))
6989   Операция — ++real_begin
6990 Объявляет — size_t real_end = ref.size();
6991 Цикл с условием — while (real_end > real_begin && is_ws(ref[real_end - 1]))
6991   Операция — --real_end
6993 Возвращает ref.substr(real_begin, real_end - real_begin)
```

<a id="sym-1780047"></a>

## Catch::trim::__anonc48784103d02

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6985 · function

```
Catch::trim::__anonc48784103d02(char c)
```

Лямбда AST · строки 6985–6987

```
6985 Захват лямбды — []
6986 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\r'
```

<a id="sym-1780048"></a>

## Catch::replaceInPlace

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 6996 · function

```
bool Catch::replaceInPlace(std::string & str,std::string const & replaceThis,std::string const & withThis)
```

AST · строки 6996–7020

```
6997 Объявляет — std::size_t i = str.find( replaceThis );
6998 Если (i == std::string::npos)
6999   Возвращает false
7001 Объявляет — std::size_t copyBegin = 0;
7002 Объявляет — std::string origStr = CATCH_MOVE(str);
7003 Вызывает str.clear()
7006 Вызывает str.reserve(origStr.size() - replaceThis.size() + withThis.size())
7007 Тело цикла — do
7008   Вызывает str.append(origStr, copyBegin, i-copyBegin )
7009   Обновляет str операцией += с withThis
7010   Записывает в copyBegin значение i + replaceThis.size()
7011   Если ( copyBegin < origStr.size() )
7012     Записывает в i значение origStr.find( replaceThis, copyBegin )
7013   Иначе
7014     Записывает в i значение std::string::npos
7007 Условие продолжения — ( i != std::string::npos )
7016 Если ( copyBegin < origStr.size() )
7017   Вызывает str.append(origStr, copyBegin, origStr.size() )
7019 Возвращает true
```

<a id="sym-1780049"></a>

## Catch::splitStringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7022 · function

```
std::vector<StringRef> Catch::splitStringRef(StringRef str,char delimiter)
```

AST · строки 7022–7035

```
7023 Объявляет — std::vector<StringRef> subStrings;
7024 Объявляет — std::size_t start = 0;
7025 Цикл — for(std::size_t pos = 0; pos < str.size(); ++pos )
7026   Если ( str[pos] == delimiter )
7027     Если ( pos - start > 1 )
7028       Вызывает subStrings.push_back( str.substr( start, pos-start ) )
7029     Записывает в start значение pos+1
7032 Если ( start < str.size() )
7033   Вызывает subStrings.push_back( str.substr( start, str.size()-start ) )
7034 Возвращает subStrings
```

<a id="sym-1780050"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7037 · function

```
std::ostream & Catch::operator <<(std::ostream & os,pluralise const & pluraliser)
```

Границы Ctags · строки 7037–7042

```
7038 Операция — os << pluraliser.m_count << ' ' << pluraliser.m_label
7039 Если ( pluraliser.m_count != 1 )
7040   Операция — os << 's'
7041 Возвращает os
```

<a id="sym-1780051"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7053 · function

```
Catch::StringRef::StringRef(char const * rawChars)
```

AST · строки 7053–7055

```
7054 Инициализирует — : StringRef( rawChars, std::strlen(rawChars) )
7055 Пустое тело функции.
```

<a id="sym-1780052"></a>

## Catch::StringRef::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7058 · function

```
bool Catch::StringRef::operator <(StringRef rhs) const
```

AST · строки 7058–7063

```
7059 Если (m_size < rhs.m_size)
7060   Возвращает strncmp(m_start, rhs.m_start, m_size) <= 0
7062 Возвращает strncmp(m_start, rhs.m_start, rhs.m_size) < 0
```

<a id="sym-1780053"></a>

## Catch::StringRef::compare

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7065 · function

```
int Catch::StringRef::compare(StringRef rhs) const
```

AST · строки 7065–7084

```
7066 Объявляет — auto cmpResult = strncmp( m_start, rhs.m_start, std::min( m_size, rhs.m_size ) );
7071 Если ( cmpResult != 0 )
7072   Возвращает cmpResult
7077 Если ( m_size < rhs.m_size )
7078   Возвращает -1
7079 Иначе
7079   Если ( m_size > rhs.m_size )
7080     Возвращает 1
7081   Иначе
7082     Возвращает 0
```

<a id="sym-1780054"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7086 · function

```
std::ostream & Catch::operator <<(std::ostream & os,StringRef str)
```

AST · строки 7086–7088

```
7087 Возвращает os.write(str.data(), static_cast<std::streamsize>(str.size()))
```

<a id="sym-1780055"></a>

## Catch::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7090 · function

```
std::string Catch::operator +(StringRef lhs,StringRef rhs)
```

AST · строки 7090–7096

```
7091 Объявляет — std::string ret;
7092 Вызывает ret.reserve(lhs.size() + rhs.size())
7093 Обновляет ret операцией += с lhs
7094 Обновляет ret операцией += с rhs
7095 Возвращает ret
```

<a id="sym-1780056"></a>

## Catch::operator +=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7098 · function

```
std::string & Catch::operator +=(std::string & lhs,StringRef rhs)
```

AST · строки 7098–7101

```
7099 Вызывает lhs.append(rhs.data(), rhs.size())
7100 Возвращает lhs
```

<a id="sym-1780057"></a>

## Catch::TagAliasRegistry::~TagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7109 · prototype

```
Catch::TagAliasRegistry::~TagAliasRegistry()
```

Явное объявление · строки 7109–7109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780058"></a>

## Catch::TagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7111 · function

```
TagAlias const * Catch::TagAliasRegistry::find(std::string const & alias) const
```

AST · строки 7111–7117

```
7112 Объявляет — auto it = m_registry.find( alias );
7113 Если ( it != m_registry.end() )
7114   Возвращает &(it->second)
7115 Иначе
7116   Возвращает nullptr
```

<a id="sym-1780059"></a>

## Catch::TagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7119 · function

```
std::string Catch::TagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

AST · строки 7119–7130

```
7120 Объявляет — std::string expandedTestSpec = unexpandedTestSpec;
7121 Перебор — for( auto const& registryKvp : m_registry )
7122   Объявляет — std::size_t pos = expandedTestSpec.find( registryKvp.first );
7123   Если ( pos != std::string::npos )
7124     Записывает в expandedTestSpec значение expandedTestSpec.substr( 0, pos ) + registryKvp.second.tag + expandedTestSpec.substr( pos + registryKvp.first.size() )
7129 Возвращает expandedTestSpec
```

<a id="sym-1780060"></a>

## Catch::TagAliasRegistry::add

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7132 · function

```
void Catch::TagAliasRegistry::add(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

AST · строки 7132–7140

```
7133 Вызывает CATCH_ENFORCE( startsWith(alias, "[@") && endsWith(alias, ']'), "error: tag alias, '" << alias << "' is not of the form [@alias name].\n" << lineInfo )
7136 Вызывает CATCH_ENFORCE( m_registry.insert(std::make_pair(alias, TagAlias(tag, lineInfo))).second, "error: tag alias, '" << alias << "' already registered.\n" << "\tFirst seen at: " << find(alias)->lineInfo << "\n" << "\tRedefined at: " << lineInfo )
```

<a id="sym-1780061"></a>

## Catch::ITagAliasRegistry::~ITagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7142 · prototype

```
Catch::ITagAliasRegistry::~ITagAliasRegistry()
```

Явное объявление · строки 7142–7142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780062"></a>

## Catch::ITagAliasRegistry::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7144 · function

```
ITagAliasRegistry const & Catch::ITagAliasRegistry::get()
```

Границы Ctags · строки 7144–7146

```
7145 Возвращает getRegistryHub().getTagAliasRegistry()
```

<a id="sym-1780063"></a>

## Catch::TestCaseInfoHasher::TestCaseInfoHasher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7154 · function

```
Catch::TestCaseInfoHasher::TestCaseInfoHasher(hash_t seed)
```

AST · строки 7154–7154

```
7154 Инициализирует — : m_seed( seed )
7154 Пустое тело функции.
```

<a id="sym-1780064"></a>

## Catch::TestCaseInfoHasher::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7156 · function

```
uint32_t Catch::TestCaseInfoHasher::operator ()(TestCaseInfo const & t) const
```

AST · строки 7156–7183

```
7158 Объявляет — const hash_t prime = 1099511628211u;
7159 Объявляет — hash_t hash = 14695981039346656037u;
7160 Перебор — for ( const char c : t.group )
7161   Обновляет hash операцией ^= с c
7162   Обновляет hash операцией *= с prime
7164 Перебор — for ( const char c : t.name )
7165   Обновляет hash операцией ^= с c
7166   Обновляет hash операцией *= с prime
7168 Перебор — for ( const char c : t.className )
7169   Обновляет hash операцией ^= с c
7170   Обновляет hash операцией *= с prime
7172 Перебор — for ( const Tag& tag : t.tags )
7173   Перебор — for ( const char c : tag.original )
7174     Обновляет hash операцией ^= с c
7175     Обновляет hash операцией *= с prime
7178 Обновляет hash операцией ^= с m_seed
7179 Обновляет hash операцией *= с prime
7180 Объявляет — const uint32_t low{ static_cast<uint32_t>( hash ) };
7181 Объявляет — const uint32_t high{ static_cast<uint32_t>( hash >> 32 ) };
7182 Возвращает low * high
```

<a id="sym-1780065"></a>

## Catch::__anonc48784103e11::enforceNoDuplicateTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7195 · function

```
void Catch::__anonc48784103e11::enforceNoDuplicateTestCases(std::vector<TestCaseHandle> const & tests)
```

AST · строки 7195–7215

```
7197 Объявляет — auto testInfoCmp = []( TestCaseInfo const* lhs, TestCaseInfo const* rhs ) { return *lhs < *rhs; };
7201 Объявляет — std::set<TestCaseInfo const*, decltype( testInfoCmp )&> seenTests( testInfoCmp );
7203 Перебор — for ( auto const& test : tests )
7204   Объявляет — const auto infoPtr = &test.getTestCaseInfo();
7205   Объявляет — const auto prev = seenTests.insert( infoPtr );
7206   Вызывает CATCH_ENFORCE( prev.second, "error: test case \"" << infoPtr->name << "\", with tags \"" << infoPtr->tagsAsString() << "\" already defined.\n" << "\tFirst seen at " << ( *prev.first )->lineInfo << "\n" << "\tRedefined at " << infoPtr->lineInfo )
```

<a id="sym-1780066"></a>

## Catch::__anonc48784103e11::enforceNoDuplicateTestCases::__anonc48784103f02

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7198 · function

```
Catch::__anonc48784103e11::enforceNoDuplicateTestCases::__anonc48784103f02( TestCaseInfo const* lhs, TestCaseInfo const* rhs )
```

Лямбда AST · строки 7198–7200

```
7197 Захват лямбды — []
7199 Возвращает *lhs < *rhs
```

<a id="sym-1780067"></a>

## Catch::__anonc48784103e11::matchTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7217 · function

```
bool Catch::__anonc48784103e11::matchTest(TestCaseHandle const & testCase,TestSpec const & testSpec,IConfig const & config)
```

AST · строки 7217–7222

```
7220 Возвращает testSpec.matches( testCase.getTestCaseInfo() ) && isThrowSafe( testCase, config )
```

<a id="sym-1780068"></a>

## Catch::sortTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7226 · function

```
std::vector<TestCaseHandle> Catch::sortTests(IConfig const & config,std::vector<TestCaseHandle> const & unsortedTestCases)
```

AST · строки 7226–7282

```
7227 Выбор ветви — switch (config.runOrder())
7228   Ветка TestRunOrder::Declared
7229     Возвращает unsortedTestCases
7231   Ветка TestRunOrder::LexicographicallySorted
7232     Объявляет — std::vector<TestCaseHandle> sorted = unsortedTestCases;
7233     Вызывает std::sort( sorted.begin(), sorted.end(), []( TestCaseHandle const& lhs, TestCaseHandle const& rhs ) { return lhs.getTestCaseInfo() < rhs.getTestCaseInfo(); } )
7240     Возвращает sorted
7242   Ветка TestRunOrder::Randomized
7243     Операция — using TestWithHash = std::pair<TestCaseInfoHasher::hash_t, TestCaseHandle>;
7245     Объявляет — TestCaseInfoHasher h{ config.rngSeed() };
7246     Объявляет — std::vector<TestWithHash> indexed_tests;
7247     Вызывает indexed_tests.reserve(unsortedTestCases.size())
7249     Перебор — for (auto const& handle : unsortedTestCases)
7250       Вызывает indexed_tests.emplace_back(h(handle.getTestCaseInfo()), handle)
7253     Вызывает std::sort( indexed_tests.begin(), indexed_tests.end(), []( TestWithHash const& lhs, TestWithHash const& rhs ) { if ( lhs.first == rhs.first ) { return lhs.second.getTestCaseInfo() < rhs.second.getTestCaseInfo(); } return lhs.first < rhs.first; } )
7264     Вызывает std::sort( indexed_tests.begin(), indexed_tests.end(), []( TestWithHash const& lhs, TestWithHash const& rhs ) { return lhs.second.getTestCaseInfo().group < rhs.second.getTestCaseInfo().group; } )
7270     Объявляет — std::vector<TestCaseHandle> randomized;
7271     Вызывает randomized.reserve(indexed_tests.size())
7273     Перебор — for (auto const& indexed : indexed_tests)
7274       Вызывает randomized.push_back(indexed.second)
7277     Возвращает randomized
7281 Вызывает CATCH_INTERNAL_ERROR("Unknown test order value!")
```

<a id="sym-1780069"></a>

## Catch::sortTests::__anonc48784104002

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7236 · function

```
Catch::sortTests::__anonc48784104002( TestCaseHandle const& lhs, TestCaseHandle const& rhs )
```

Лямбда AST · строки 7236–7238

```
7236 Захват лямбды — []
7237 Возвращает lhs.getTestCaseInfo() < rhs.getTestCaseInfo()
```

<a id="sym-1780070"></a>

## Catch::sortTests::__anonc48784104102

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7255 · function

```
Catch::sortTests::__anonc48784104102( TestWithHash const& lhs, TestWithHash const& rhs )
```

Лямбда AST · строки 7255–7261

```
7255 Захват лямбды — []
7256 Если ( lhs.first == rhs.first )
7257   Возвращает lhs.second.getTestCaseInfo() < rhs.second.getTestCaseInfo()
7260 Возвращает lhs.first < rhs.first
```

<a id="sym-1780071"></a>

## Catch::sortTests::__anonc48784104202

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7266 · function

```
Catch::sortTests::__anonc48784104202( TestWithHash const& lhs, TestWithHash const& rhs )
```

Лямбда AST · строки 7266–7269

```
7266 Захват лямбды — []
7267 Возвращает lhs.second.getTestCaseInfo().group < rhs.second.getTestCaseInfo().group
```

<a id="sym-1780072"></a>

## Catch::isThrowSafe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7284 · function

```
bool Catch::isThrowSafe(TestCaseHandle const & testCase,IConfig const & config)
```

AST · строки 7284–7286

```
7285 Возвращает !testCase.getTestCaseInfo().throws() || config.allowThrows()
```

<a id="sym-1780073"></a>

## Catch::filterTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7288 · function

```
std::vector<TestCaseHandle> Catch::filterTests(std::vector<TestCaseHandle> const & testCases,TestSpec const & testSpec,IConfig const & config)
```

AST · строки 7288–7298

```
7289 Объявляет — std::vector<TestCaseHandle> filtered;
7290 Вызывает filtered.reserve( testCases.size() )
7291 Перебор — for (auto const& testCase : testCases)
7292   Если ((!testSpec.hasFilters() && !testCase.getTestCaseInfo().isHidden()) || (testSpec.hasFilters() && matchTest(testCase, testSpec, config)))
7294     Вызывает filtered.push_back(testCase)
7297 Возвращает createShard(filtered, config.shardCount(), config.shardIndex())
```

<a id="sym-1780074"></a>

## Catch::getAllTestCasesSorted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7299 · function

```
std::vector<TestCaseHandle> const & Catch::getAllTestCasesSorted(IConfig const & config)
```

Границы Ctags · строки 7299–7301

```
7300 Возвращает getRegistryHub().getTestCaseRegistry().getAllTestsSorted( config )
```

<a id="sym-1780075"></a>

## Catch::TestRegistry::~TestRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7303 · prototype

```
Catch::TestRegistry::~TestRegistry()
```

Явное объявление · строки 7303–7303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780076"></a>

## Catch::TestRegistry::registerTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7305 · function

```
void Catch::TestRegistry::registerTest(Detail::unique_ptr<TestCaseInfo> testInfo,Detail::unique_ptr<ITestInvoker> testInvoker)
```

AST · строки 7305–7318

```
7306 Объявляет — auto handlesForGroup = m_groups.find(testInfo.get()->group);
7307 Если (handlesForGroup == m_groups.end())
7308   Объявляет — std::vector<TestCaseHandle> newGroupHandles;
7309   Вызывает newGroupHandles.emplace_back(testInfo.get(), testInvoker.get())
7310   Вызывает m_groups.emplace(testInfo.get()->group, newGroupHandles)
7311 Иначе
7312   Вызывает handlesForGroup->second.emplace_back(testInfo.get(), testInvoker.get())
7315 Вызывает m_viewed_test_infos.push_back(testInfo.get())
7316 Вызывает m_owned_test_infos.push_back(CATCH_MOVE(testInfo))
7317 Вызывает m_invokers.push_back(CATCH_MOVE(testInvoker))
```

<a id="sym-1780077"></a>

## Catch::TestRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7320 · function

```
std::vector<TestCaseInfo * > const & Catch::TestRegistry::getAllInfos() const
```

Границы Ctags · строки 7320–7322

```
7321 Возвращает m_viewed_test_infos
```

<a id="sym-1780078"></a>

## Catch::TestRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7324 · function

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::TestRegistry::getAllGroups() const
```

Границы Ctags · строки 7324–7326

```
7325 Возвращает m_groups
```

<a id="sym-1780079"></a>

## Catch::TestRegistry::updateAllTestHandles

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7328 · function

```
void Catch::TestRegistry::updateAllTestHandles() const
```

AST · строки 7328–7333

```
7329 Вызывает m_handles.clear()
7330 Перебор — for ( auto const& group : m_groups )
7331   Вызывает m_handles.insert( m_handles.end(), group.second.begin(), group.second.end() )
```

<a id="sym-1780080"></a>

## Catch::TestRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7335 · function

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTests() const
```

Границы Ctags · строки 7335–7338

```
7336 Вызывает updateAllTestHandles()
7337 Возвращает m_handles
```

<a id="sym-1780081"></a>

## Catch::TestRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7339 · function

```
std::vector<TestCaseHandle> const & Catch::TestRegistry::getAllTestsSorted(IConfig const & config) const
```

Границы Ctags · строки 7339–7349

```
7340 Вызывает updateAllTestHandles()
7341 Если ( m_sortedFunctions.empty() )
7342   Вызывает enforceNoDuplicateTestCases( m_handles )
7344 Если ( m_currentSortOrder != config.runOrder() || m_sortedFunctions.empty() )
7345   Записывает в m_sortedFunctions значение sortTests( config, m_handles )
7346   Записывает в m_currentSortOrder значение config.runOrder()
7348 Возвращает m_sortedFunctions
```

<a id="sym-1780082"></a>

## Catch::TestCaseTracking::NameAndLocation::NameAndLocation

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7367 · function

```
Catch::TestCaseTracking::NameAndLocation::NameAndLocation(std::string && _name,SourceLineInfo const & _location)
```

AST · строки 7367–7370

```
7368 Инициализирует — : name( CATCH_MOVE(_name) ), location( _location )
7370 Пустое тело функции.
```

<a id="sym-1780083"></a>

## Catch::TestCaseTracking::ITracker::~ITracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7373 · prototype

```
Catch::TestCaseTracking::ITracker::~ITracker()
```

Явное объявление · строки 7373–7373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780084"></a>

## Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7375 · function

```
void Catch::TestCaseTracking::ITracker::markAsNeedingAnotherRun()
```

Выполняет присваивание m_runState из NeedsAnotherRun. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7375–7377

```
7376 Записывает в m_runState значение NeedsAnotherRun
```

<a id="sym-1780085"></a>

## Catch::TestCaseTracking::ITracker::addChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7379 · function

```
void Catch::TestCaseTracking::ITracker::addChild(ITrackerPtr && child)
```

AST · строки 7379–7381

```
7380 Вызывает m_children.push_back( CATCH_MOVE(child) )
```

<a id="sym-1780086"></a>

## Catch::TestCaseTracking::ITracker::findChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7383 · function

```
ITracker * Catch::TestCaseTracking::ITracker::findChild(NameAndLocationRef const & nameAndLocation)
```

AST · строки 7383–7396

```
7384 Объявляет — auto it = std::find_if( m_children.begin(), m_children.end(), [&nameAndLocation]( ITrackerPtr const& tracker ) { auto const& tnameAndLoc = tracker->nameAndLocation(); if ( tnameAndLoc.location.line != nameAndLocation.location.line ) { return false; } return tnameAndLoc == nameAndLocation; } );
7395 Возвращает ( it != m_children.end() ) ? it->get() : nullptr
```

<a id="sym-1780087"></a>

## Catch::TestCaseTracking::ITracker::findChild::__anonc48784104302

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7387 · function

```
Catch::TestCaseTracking::ITracker::findChild::__anonc48784104302( ITrackerPtr const& tracker )
```

Лямбда AST · строки 7387–7394

```
7387 Захват лямбды — [&nameAndLocation]
7388 Объявляет — auto const& tnameAndLoc = tracker->nameAndLocation();
7389 Если ( tnameAndLoc.location.line != nameAndLocation.location.line )
7391   Возвращает false
7393 Возвращает tnameAndLoc == nameAndLocation
```

<a id="sym-1780088"></a>

## Catch::TestCaseTracking::ITracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7398 · function

```
bool Catch::TestCaseTracking::ITracker::isSectionTracker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7398–7398

```
7398 Возвращает false
```

<a id="sym-1780089"></a>

## Catch::TestCaseTracking::ITracker::isGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7399 · function

```
bool Catch::TestCaseTracking::ITracker::isGeneratorTracker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7399–7399

```
7399 Возвращает false
```

<a id="sym-1780090"></a>

## Catch::TestCaseTracking::ITracker::isOpen

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7401 · function

```
bool Catch::TestCaseTracking::ITracker::isOpen() const
```

AST · строки 7401–7403

```
7402 Возвращает m_runState != NotStarted && !isComplete()
```

<a id="sym-1780091"></a>

## Catch::TestCaseTracking::ITracker::hasStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7405 · function

```
bool Catch::TestCaseTracking::ITracker::hasStarted() const
```

Результат определяет оператор != для левого операнда m_runState и правого операнда NotStarted.

AST · строки 7405–7405

```
7405 Возвращает m_runState != NotStarted
```

<a id="sym-1780092"></a>

## Catch::TestCaseTracking::ITracker::openChild

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7407 · function

```
void Catch::TestCaseTracking::ITracker::openChild()
```

AST · строки 7407–7414

```
7408 Если (m_runState != ExecutingChildren)
7409   Записывает в m_runState значение ExecutingChildren
7410   Если (m_parent)
7411     Вызывает m_parent->openChild()
```

<a id="sym-1780093"></a>

## Catch::TestCaseTracking::TrackerContext::startRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7416 · function

```
ITracker & Catch::TestCaseTracking::TrackerContext::startRun()
```

Границы Ctags · строки 7416–7425

```
7417 Объявляет — using namespace std::string_literals;
7418 Записывает в m_rootTracker значение Catch::Detail::make_unique<SectionTracker>( NameAndLocation( "{root}"s, CATCH_INTERNAL_LINEINFO ), *this, nullptr )
7422 Записывает в m_currentTracker значение nullptr
7423 Записывает в m_runState значение Executing
7424 Возвращает *m_rootTracker
```

<a id="sym-1780094"></a>

## Catch::TestCaseTracking::TrackerContext::completeCycle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7427 · function

```
void Catch::TestCaseTracking::TrackerContext::completeCycle()
```

Выполняет присваивание m_runState из CompletedCycle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7427–7429

```
7428 Записывает в m_runState значение CompletedCycle
```

<a id="sym-1780095"></a>

## Catch::TestCaseTracking::TrackerContext::completedCycle

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7431 · function

```
bool Catch::TestCaseTracking::TrackerContext::completedCycle() const
```

Результат определяет оператор == для левого операнда m_runState и правого операнда CompletedCycle.

AST · строки 7431–7433

```
7432 Возвращает m_runState == CompletedCycle
```

<a id="sym-1780096"></a>

## Catch::TestCaseTracking::TrackerContext::setCurrentTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7434 · function

```
void Catch::TestCaseTracking::TrackerContext::setCurrentTracker(ITracker * tracker)
```

Выполняет присваивание m_currentTracker из tracker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7434–7436

```
7435 Записывает в m_currentTracker значение tracker
```

<a id="sym-1780097"></a>

## Catch::TestCaseTracking::TrackerBase::TrackerBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7439 · function

```
Catch::TestCaseTracking::TrackerBase::TrackerBase(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

AST · строки 7439–7442

```
7439 Инициализирует — : ITracker(CATCH_MOVE(nameAndLocation), parent), m_ctx( ctx )
7442 Пустое тело функции.
```

<a id="sym-1780098"></a>

## Catch::TestCaseTracking::TrackerBase::isComplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7444 · function

```
bool Catch::TestCaseTracking::TrackerBase::isComplete() const
```

AST · строки 7444–7446

```
7445 Возвращает m_runState == CompletedSuccessfully || m_runState == Failed
```

<a id="sym-1780099"></a>

## Catch::TestCaseTracking::TrackerBase::open

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7448 · function

```
void Catch::TestCaseTracking::TrackerBase::open()
```

AST · строки 7448–7453

```
7449 Записывает в m_runState значение Executing
7450 Вызывает moveToThis()
7451 Если ( m_parent )
7452   Вызывает m_parent->openChild()
```

<a id="sym-1780100"></a>

## Catch::TestCaseTracking::TrackerBase::close

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7455 · function

```
void Catch::TestCaseTracking::TrackerBase::close()
```

AST · строки 7455–7483

```
7458 Цикл с условием — while( &m_ctx.currentTracker() != this )
7459   Вызывает m_ctx.currentTracker().close()
7461 Выбор ветви — switch( m_runState )
7462   Ветка NeedsAnotherRun
7463     Выходит из ближайшего цикла или switch — break;
7465   Ветка Executing
7466     Записывает в m_runState значение CompletedSuccessfully
7467     Выходит из ближайшего цикла или switch — break;
7468   Ветка ExecutingChildren
7469     Если ( std::all_of(m_children.begin(), m_children.end(), [](ITrackerPtr const& t){ return t->isComplete(); }) )
7470       Записывает в m_runState значение CompletedSuccessfully
7471     Выходит из ближайшего цикла или switch — break;
7473   Ветка NotStarted
7474   Ветка CompletedSuccessfully
7475   Ветка Failed
7476     Вызывает CATCH_INTERNAL_ERROR( "Illogical state: " << m_runState )
7478   Ветка default
7479     Вызывает CATCH_INTERNAL_ERROR( "Unknown state: " << m_runState )
7481 Вызывает moveToParent()
7482 Вызывает m_ctx.completeCycle()
```

<a id="sym-1780101"></a>

## Catch::TestCaseTracking::TrackerBase::close::__anonc48784104402

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7469 · function

```
Catch::TestCaseTracking::TrackerBase::close::__anonc48784104402(ITrackerPtr const& t)
```

Лямбда AST · строки 7469–7469

```
7469 Захват лямбды — []
7469 Возвращает t->isComplete()
```

<a id="sym-1780102"></a>

## Catch::TestCaseTracking::TrackerBase::fail

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7484 · function

```
void Catch::TestCaseTracking::TrackerBase::fail()
```

AST · строки 7484–7490

```
7485 Записывает в m_runState значение Failed
7486 Если ( m_parent )
7487   Вызывает m_parent->markAsNeedingAnotherRun()
7488 Вызывает moveToParent()
7489 Вызывает m_ctx.completeCycle()
```

<a id="sym-1780103"></a>

## Catch::TestCaseTracking::TrackerBase::moveToParent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7492 · function

```
void Catch::TestCaseTracking::TrackerBase::moveToParent()
```

AST · строки 7492–7495

```
7493 Вызывает assert( m_parent )
7494 Вызывает m_ctx.setCurrentTracker( m_parent )
```

<a id="sym-1780104"></a>

## Catch::TestCaseTracking::TrackerBase::moveToThis

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7496 · function

```
void Catch::TestCaseTracking::TrackerBase::moveToThis()
```

Передаёт управление m_ctx.setCurrentTracker с аргументами  this . Сам вызов записан как отдельная инструкция.

AST · строки 7496–7498

```
7497 Вызывает m_ctx.setCurrentTracker( this )
```

<a id="sym-1780105"></a>

## Catch::TestCaseTracking::SectionTracker::SectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7500 · function

```
Catch::TestCaseTracking::SectionTracker::SectionTracker(NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

AST · строки 7500–7512

```
7501 Инициализирует — : TrackerBase( CATCH_MOVE(nameAndLocation), ctx, parent ), m_trimmed_name(trim(StringRef(ITracker::nameAndLocation().name)))
7504 Если ( parent )
7505   Цикл с условием — while ( !parent->isSectionTracker() )
7506     Записывает в parent значение parent->parent()
7509   Объявляет — SectionTracker& parentSection = static_cast<SectionTracker&>( *parent );
7510   Вызывает addNextFilters( parentSection.m_filters )
```

<a id="sym-1780106"></a>

## Catch::TestCaseTracking::SectionTracker::isComplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7514 · function

```
bool Catch::TestCaseTracking::SectionTracker::isComplete() const
```

AST · строки 7514–7523

```
7515 Объявляет — bool complete = true;
7517 Если (m_filters.empty() || m_filters[0].empty() || std::find(m_filters.begin(), m_filters.end(), m_trimmed_name) != m_filters.end())
7520   Записывает в complete значение TrackerBase::isComplete()
7522 Возвращает complete
```

<a id="sym-1780107"></a>

## Catch::TestCaseTracking::SectionTracker::isSectionTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7525 · function

```
bool Catch::TestCaseTracking::SectionTracker::isSectionTracker() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 7525–7525

```
7525 Возвращает true
```

<a id="sym-1780108"></a>

## Catch::TestCaseTracking::SectionTracker::acquire

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7527 · function

```
SectionTracker & Catch::TestCaseTracking::SectionTracker::acquire(TrackerContext & ctx,NameAndLocationRef const & nameAndLocation)
```

Границы Ctags · строки 7527–7551

```
7528 Объявляет — SectionTracker* tracker;
7530 Объявляет — ITracker& currentTracker = ctx.currentTracker();
7531 Если ( ITracker* childTracker = currentTracker.findChild( nameAndLocation ) )
7533   Вызывает assert( childTracker )
7534   Вызывает assert( childTracker->isSectionTracker() )
7535   Записывает в tracker значение static_cast<SectionTracker*>( childTracker )
7536 Иначе
7537   Объявляет — auto newTracker = Catch::Detail::make_unique<SectionTracker>( NameAndLocation{ static_cast<std::string>(nameAndLocation.name), nameAndLocation.location }, ctx, &currentTracker );
7542   Записывает в tracker значение newTracker.get()
7543   Вызывает currentTracker.addChild( CATCH_MOVE( newTracker ) )
7546 Если ( !ctx.completedCycle() )
7547   Вызывает tracker->tryOpen()
7550 Возвращает *tracker
```

<a id="sym-1780109"></a>

## Catch::TestCaseTracking::SectionTracker::tryOpen

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7553 · function

```
void Catch::TestCaseTracking::SectionTracker::tryOpen()
```

AST · строки 7553–7556

```
7554 Если ( !isComplete() )
7555   Вызывает open()
```

<a id="sym-1780110"></a>

## Catch::TestCaseTracking::SectionTracker::addInitialFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7558 · function

```
void Catch::TestCaseTracking::SectionTracker::addInitialFilters(std::vector<std::string> const & filters)
```

AST · строки 7558–7565

```
7559 Если ( !filters.empty() )
7560   Вызывает m_filters.reserve( m_filters.size() + filters.size() + 2 )
7561   Вызывает m_filters.emplace_back(StringRef{})
7562   Вызывает m_filters.emplace_back(StringRef{})
7563   Вызывает m_filters.insert( m_filters.end(), filters.begin(), filters.end() )
```

<a id="sym-1780111"></a>

## Catch::TestCaseTracking::SectionTracker::addNextFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7566 · function

```
void Catch::TestCaseTracking::SectionTracker::addNextFilters(std::vector<StringRef> const & filters)
```

AST · строки 7566–7569

```
7567 Если ( filters.size() > 1 )
7568   Вызывает m_filters.insert( m_filters.end(), filters.begin()+1, filters.end() )
```

<a id="sym-1780112"></a>

## Catch::TestCaseTracking::SectionTracker::trimmedName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7571 · function

```
StringRef Catch::TestCaseTracking::SectionTracker::trimmedName() const
```

AST · строки 7571–7573

```
7572 Возвращает m_trimmed_name
```

<a id="sym-1780113"></a>

## Catch::throw_test_failure_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7588 · function

```
void Catch::throw_test_failure_exception()
```

AST · строки 7588–7594

```
7589 Ветка препроцессора — #if !defined( CATCH_CONFIG_DISABLE_EXCEPTIONS )
7590   Выбрасывает исключение — throw TestFailureException{};
7591   Ветка препроцессора — #else
7592     Вызывает CATCH_ERROR( "Test failure requires aborting test!" )
```

<a id="sym-1780114"></a>

## Catch::throw_test_skip_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7596 · function

```
void Catch::throw_test_skip_exception()
```

AST · строки 7596–7602

```
7597 Ветка препроцессора — #if !defined( CATCH_CONFIG_DISABLE_EXCEPTIONS )
7598   Выбрасывает исключение — throw Catch::TestSkipException();
7599   Ветка препроцессора — #else
7600     Вызывает CATCH_ERROR( "Explicitly skipping tests during runtime requires exceptions" )
```

<a id="sym-1780115"></a>

## Catch::TestGroupEventRegistry::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7611 · function

```
void Catch::TestGroupEventRegistry::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

AST · строки 7611–7634

```
7612 Объявляет — TestGroupHandle* groupHandle = TestGroupHandleFactory::getMutable().getGroupHandle( group );
7613 Выбор ветви — switch (stage)
7615   Ветка GroupLifecycleStage::BeforeAllTests
7616     Вызывает groupHandle->setBeforeAllTestsInvoker(invoker)
7617     Выходит из ближайшего цикла или switch — break;
7618   Ветка GroupLifecycleStage::AfterAllTests
7619     Вызывает groupHandle->setAfterAllTestsInvoker(invoker)
7620     Выходит из ближайшего цикла или switch — break;
7621   Ветка GroupLifecycleStage::BeforeEachTest
7622     Вызывает groupHandle->setBeforeEachTestInvoker(invoker)
7623     Выходит из ближайшего цикла или switch — break;
7624   Ветка GroupLifecycleStage::AfterEachTest
7625     Вызывает groupHandle->setAfterEachTestInvoker(invoker)
7626     Выходит из ближайшего цикла или switch — break;
7627   Ветка GroupLifecycleStage::BeforeGlobal
7628     Вызывает groupHandle->setBeforeAllGlobalInvoker(invoker)
7629     Выходит из ближайшего цикла или switch — break;
7630   Ветка GroupLifecycleStage::AfterGlobal
7631     Вызывает groupHandle->setAfterAllGlobalInvoker(invoker)
7632     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1780116"></a>

## Catch::ITestInvoker::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7644 · function

```
void Catch::ITestInvoker::prepareTestCase()
```

AST · строки 7644–7644

```
7644 Пустое тело функции.
```

<a id="sym-1780117"></a>

## Catch::ITestInvoker::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7645 · function

```
void Catch::ITestInvoker::tearDownTestCase()
```

AST · строки 7645–7645

```
7645 Пустое тело функции.
```

<a id="sym-1780118"></a>

## Catch::ITestInvoker::~ITestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7646 · prototype

```
Catch::ITestInvoker::~ITestInvoker()
```

Явное объявление · строки 7646–7646

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780119"></a>

## Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7647 · prototype

```
Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker()
```

Явное объявление · строки 7647–7647

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780120"></a>

## Catch::__anonc48784104511::extractClassName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7650 · function

```
StringRef Catch::__anonc48784104511::extractClassName(StringRef classOrMethodName)
```

AST · строки 7650–7676

```
7651 Если ( !startsWith( classOrMethodName, '&' ) )
7652   Возвращает classOrMethodName
7656 Объявляет — const auto methodName = classOrMethodName.substr( 1, classOrMethodName.size() );
7659 Объявляет — auto reverseStart = std::make_reverse_iterator( methodName.end() );
7660 Объявляет — auto reverseEnd = std::make_reverse_iterator( methodName.begin() );
7666 Объявляет — auto lastColons = std::find( reverseStart, reverseEnd, ':' ) + 1;
7667 Объявляет — auto secondLastColons = std::find( lastColons + 1, reverseEnd, ':' );
7670 Объявляет — auto const startIdx = reverseEnd - secondLastColons;
7671 Объявляет — auto const classNameSize = secondLastColons - lastColons - 1;
7673 Возвращает methodName.substr( static_cast<std::size_t>( startIdx ), static_cast<std::size_t>( classNameSize ) )
```

<a id="sym-1780121"></a>

## Catch::__anonc48784104511::TestInvokerAsFunction::TestInvokerAsFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7683 · function

```
Catch::__anonc48784104511::TestInvokerAsFunction::TestInvokerAsFunction(TestType testAsFunction)
```

AST · строки 7683–7684

```
7683 Инициализирует — : m_testAsFunction( testAsFunction )
7684 Пустое тело функции.
```

<a id="sym-1780122"></a>

## Catch::__anonc48784104511::TestInvokerAsFunction::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7686 · function

```
void Catch::__anonc48784104511::TestInvokerAsFunction::invoke() const
```

Передаёт управление m_testAsFunction без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7686–7686

```
7686 Вызывает m_testAsFunction()
```

<a id="sym-1780123"></a>

## Catch::makeGroupEventInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7691 · function

```
IGroupLifecycleEventInvoker * Catch::makeGroupEventInvoker(void (* groupEventAsFunction)(),GroupLifecycleStage stage)
```

AST · строки 7691–7693

```
7692 Возвращает new GroupLifecycleEventInvokerAsFunction( groupEventAsFunction, stage )
```

<a id="sym-1780124"></a>

## Catch::makeTestInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7694 · function

```
Detail::unique_ptr<ITestInvoker> Catch::makeTestInvoker(void (* testAsFunction)())
```

AST · строки 7694–7696

```
7695 Возвращает Detail::make_unique<TestInvokerAsFunction>( testAsFunction )
```

<a id="sym-1780125"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7698 · function

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

AST с фрагментами · строки 7698–7714

```
7700 Операция — CATCH_TRY { getMutableRegistryHub() .registerTest( makeTestCaseInfo( extractClassName( classOrMethod ), nameAndTags, lineInfo, Catch::DefaultGroup), CATCH_MOVE(invoker) )
```

<a id="sym-1780126"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7716 · function

```
Catch::AutoReg::AutoReg(Detail::unique_ptr<ITestInvoker> invoker,SourceLineInfo const & lineInfo,StringRef group,StringRef classOrMethod,NameAndTags const & nameAndTags)
```

AST с фрагментами · строки 7716–7731

```
7717 Операция — CATCH_TRY { getMutableRegistryHub() .registerTest( makeTestCaseInfo( extractClassName( classOrMethod ), nameAndTags, lineInfo, group), CATCH_MOVE(invoker) )
```

<a id="sym-1780127"></a>

## Catch::AutoReg::AutoReg

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7733 · function

```
Catch::AutoReg::AutoReg(std::string group,GroupLifecycleStage stage,IGroupLifecycleEventInvoker * invoker)
```

AST с фрагментами · строки 7733–7745

```
7734 Операция — CATCH_TRY { getMutableRegistryHub() .registerTestGroupEvent( group, stage, invoker )
```

<a id="sym-1780128"></a>

## Catch::TestSpecParser::TestSpecParser

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7754 · function

```
Catch::TestSpecParser::TestSpecParser(ITagAliasRegistry const & tagAliases)
```

AST · строки 7754–7754

```
7754 Инициализирует — : m_tagAliases( &tagAliases )
7754 Пустое тело функции.
```

<a id="sym-1780129"></a>

## Catch::TestSpecParser::parse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7756 · function

```
TestSpecParser & Catch::TestSpecParser::parse(std::string const & arg)
```

Границы Ctags · строки 7756–7773

```
7757 Записывает в m_mode значение None
7758 Записывает в m_exclusion значение false
7759 Записывает в m_arg значение m_tagAliases->expandAliases( arg )
7760 Вызывает m_escapeChars.clear()
7761 Вызывает m_substring.reserve(m_arg.size())
7762 Вызывает m_patternName.reserve(m_arg.size())
7763 Записывает в m_realPatternPos значение 0
7765 Цикл — for( m_pos = 0; m_pos < m_arg.size(); ++m_pos ) //if visitChar fails
7767   Если ( !visitChar( m_arg[m_pos] ) )
7768     Вызывает m_testSpec.m_invalidSpecs.push_back(arg)
7769     Выходит из ближайшего цикла или switch — break;
7771 Вызывает endMode()
7772 Возвращает *this
```

<a id="sym-1780130"></a>

## Catch::TestSpecParser::testSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7774 · function

```
TestSpec Catch::TestSpecParser::testSpec()
```

AST · строки 7774–7777

```
7775 Вызывает addFilter()
7776 Возвращает CATCH_MOVE(m_testSpec)
```

<a id="sym-1780131"></a>

## Catch::TestSpecParser::visitChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7778 · function

```
bool Catch::TestSpecParser::visitChar(char c)
```

AST · строки 7778–7814

```
7779 Если ( (m_mode != EscapedName) && (c == '\\') )
7780   Вызывает escape()
7781   Вызывает addCharToPattern(c)
7782   Возвращает true
7783 Иначе
7783   Если ((m_mode != EscapedName) && (c == ',') )
7784     Возвращает separate()
7787 Выбор ветви — switch( m_mode )
7788   Ветка None
7789     Если ( processNoneChar( c ) )
7790       Возвращает true
7791     Выходит из ближайшего цикла или switch — break;
7792   Ветка Name
7793     Вызывает processNameChar( c )
7794     Выходит из ближайшего цикла или switch — break;
7795   Ветка EscapedName
7796     Вызывает endMode()
7797     Вызывает addCharToPattern(c)
7798     Возвращает true
7799   Ветка default
7800   Ветка Tag
7801   Ветка Group
7802   Ветка QuotedName
7803     Если ( processOtherChar( c ) )
7804       Возвращает true
7805     Выходит из ближайшего цикла или switch — break;
7808 Обновляет m_substring операцией += с c
7809 Если ( !isControlChar( c ) )
7810   Обновляет m_patternName операцией += с c
7811   Операция — m_realPatternPos++
7813 Возвращает true
```

<a id="sym-1780132"></a>

## Catch::TestSpecParser::processNoneChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7817 · function

```
bool Catch::TestSpecParser::processNoneChar(char c)
```

AST · строки 7817–7837

```
7818 Выбор ветви — switch( c )
7819   Ветка ' '
7820     Возвращает true
7821   Ветка '~'
7822     Записывает в m_exclusion значение true
7823     Возвращает false
7824   Ветка '['
7825     Вызывает startNewMode( Tag )
7826     Возвращает false
7827   Ветка '<'
7828     Вызывает startNewMode( Group )
7829     Возвращает false
7830   Ветка '"'
7831     Вызывает startNewMode( QuotedName )
7832     Возвращает false
7833   Ветка default
7834     Вызывает startNewMode( Name )
7835     Возвращает false
```

<a id="sym-1780133"></a>

## Catch::TestSpecParser::processNameChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7838 · function

```
void Catch::TestSpecParser::processNameChar(char c)
```

AST · строки 7838–7852

```
7839 Если ( c == '[' )
7840   Если ( m_substring == "exclude:" )
7841     Записывает в m_exclusion значение true
7842   Иначе
7843     Вызывает endMode()
7844   Вызывает startNewMode( Tag )
7845 Иначе
7845   Если ( c == '<' )
7846     Если ( m_substring == "exclude:" )
7847       Записывает в m_exclusion значение true
7848     Иначе
7849       Вызывает endMode()
7850     Вызывает startNewMode( Group )
```

<a id="sym-1780134"></a>

## Catch::TestSpecParser::processOtherChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7853 · function

```
bool Catch::TestSpecParser::processOtherChar(char c)
```

AST · строки 7853–7859

```
7854 Если ( !isControlChar( c ) )
7855   Возвращает false
7856 Обновляет m_substring операцией += с c
7857 Вызывает endMode()
7858 Возвращает true
```

<a id="sym-1780135"></a>

## Catch::TestSpecParser::startNewMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7860 · function

```
void Catch::TestSpecParser::startNewMode(Mode mode)
```

Выполняет присваивание m_mode из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7860–7862

```
7861 Записывает в m_mode значение mode
```

<a id="sym-1780136"></a>

## Catch::TestSpecParser::endMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7863 · function

```
void Catch::TestSpecParser::endMode()
```

AST · строки 7863–7879

```
7864 Выбор ветви — switch( m_mode )
7865   Ветка Name
7866   Ветка QuotedName
7867     Возвращает addNamePattern()
7868   Ветка Tag
7869     Возвращает addTagPattern()
7870   Ветка Group
7871     Возвращает addGroupPattern()
7872   Ветка EscapedName
7873     Вызывает revertBackToLastMode()
7874     Завершает вызов без значения
7875   Ветка None
7876   Ветка default
7877     Возвращает startNewMode( None )
```

<a id="sym-1780137"></a>

## Catch::TestSpecParser::escape

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7880 · function

```
void Catch::TestSpecParser::escape()
```

AST · строки 7880–7884

```
7881 Вызывает saveLastMode()
7882 Записывает в m_mode значение EscapedName
7883 Вызывает m_escapeChars.push_back(m_realPatternPos)
```

<a id="sym-1780138"></a>

## Catch::TestSpecParser::isControlChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7885 · function

```
bool Catch::TestSpecParser::isControlChar(char c) const
```

AST · строки 7885–7902

```
7886 Выбор ветви — switch( m_mode )
7887   Ветка default
7888     Возвращает false
7889   Ветка None
7890     Возвращает c == '~'
7891   Ветка Name
7892     Возвращает c == '['
7893   Ветка EscapedName
7894     Возвращает true
7895   Ветка QuotedName
7896     Возвращает c == '"'
7897   Ветка Tag
7898     Возвращает c == '[' || c == ']'
7899   Ветка Group
7900     Возвращает c == '<' || c == '>'
```

<a id="sym-1780139"></a>

## Catch::TestSpecParser::addFilter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7904 · function

```
void Catch::TestSpecParser::addFilter()
```

AST · строки 7904–7909

```
7905 Если ( !m_currentFilter.m_required.empty() || !m_currentFilter.m_forbidden.empty() )
7906   Вызывает m_testSpec.m_filters.push_back( CATCH_MOVE(m_currentFilter) )
7907   Записывает в m_currentFilter значение TestSpec::Filter()
```

<a id="sym-1780140"></a>

## Catch::TestSpecParser::saveLastMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7911 · function

```
void Catch::TestSpecParser::saveLastMode()
```

Выполняет присваивание lastMode из m_mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7911–7913

```
7912 Записывает в lastMode значение m_mode
```

<a id="sym-1780141"></a>

## Catch::TestSpecParser::revertBackToLastMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7915 · function

```
void Catch::TestSpecParser::revertBackToLastMode()
```

Выполняет присваивание m_mode из lastMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7915–7917

```
7916 Записывает в m_mode значение lastMode
```

<a id="sym-1780142"></a>

## Catch::TestSpecParser::separate

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7919 · function

```
bool Catch::TestSpecParser::separate()
```

AST · строки 7919–7932

```
7920 Если ( (m_mode==QuotedName) || (m_mode==Tag) || (m_mode==Group) )
7922   Записывает в m_mode значение None
7923   Записывает в m_pos значение m_arg.size()
7924   Вызывает m_substring.clear()
7925   Вызывает m_patternName.clear()
7926   Записывает в m_realPatternPos значение 0
7927   Возвращает false
7929 Вызывает endMode()
7930 Вызывает addFilter()
7931 Возвращает true
```

<a id="sym-1780143"></a>

## Catch::TestSpecParser::preprocessPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7934 · function

```
std::string Catch::TestSpecParser::preprocessPattern()
```

AST · строки 7934–7948

```
7935 Объявляет — std::string token = m_patternName;
7936 Цикл — for (std::size_t i = 0; i < m_escapeChars.size(); ++i)
7937   Записывает в token значение token.substr(0, m_escapeChars[i] - i) + token.substr(m_escapeChars[i] - i + 1)
7938 Вызывает m_escapeChars.clear()
7939 Если (startsWith(token, "exclude:"))
7940   Записывает в m_exclusion значение true
7941   Записывает в token значение token.substr(8)
7944 Вызывает m_patternName.clear()
7945 Записывает в m_realPatternPos значение 0
7947 Возвращает token
```

<a id="sym-1780144"></a>

## Catch::TestSpecParser::addNamePattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7950 · function

```
void Catch::TestSpecParser::addNamePattern()
```

AST · строки 7950–7963

```
7951 Объявляет — auto token = preprocessPattern();
7953 Если (!token.empty())
7954   Если (m_exclusion)
7955     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::NamePattern>(token, m_substring))
7956   Иначе
7957     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::NamePattern>(token, m_substring))
7960 Вызывает m_substring.clear()
7961 Записывает в m_exclusion значение false
7962 Записывает в m_mode значение None
```

<a id="sym-1780145"></a>

## Catch::TestSpecParser::addTagPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7965 · function

```
void Catch::TestSpecParser::addTagPattern()
```

AST · строки 7965–7988

```
7966 Объявляет — auto token = preprocessPattern();
7968 Если (!token.empty())
7971   Если (token.size() > 1 && token[0] == '.')
7972     Вызывает token.erase(token.begin())
7973     Если (m_exclusion)
7974       Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::TagPattern>(".", m_substring))
7975     Иначе
7976       Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::TagPattern>(".", m_substring))
7979   Если (m_exclusion)
7980     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::TagPattern>(token, m_substring))
7981   Иначе
7982     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::TagPattern>(token, m_substring))
7985 Вызывает m_substring.clear()
7986 Записывает в m_exclusion значение false
7987 Записывает в m_mode значение None
```

<a id="sym-1780146"></a>

## Catch::TestSpecParser::addGroupPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 7990 · function

```
void Catch::TestSpecParser::addGroupPattern()
```

AST · строки 7990–8003

```
7991 Объявляет — auto token = preprocessPattern();
7993 Если (!token.empty())
7994   Если (m_exclusion)
7995     Вызывает m_currentFilter.m_forbidden.emplace_back(Detail::make_unique<TestSpec::GroupPattern>(token, m_substring))
7996   Иначе
7997     Вызывает m_currentFilter.m_required.emplace_back(Detail::make_unique<TestSpec::GroupPattern>(token, m_substring))
8000 Вызывает m_substring.clear()
8001 Записывает в m_exclusion значение false
8002 Записывает в m_mode значение None
```

<a id="sym-1780147"></a>

## __anonc48784104611::isWhitespace

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8013 · function

```
bool __anonc48784104611::isWhitespace(char c)
```

AST · строки 8013–8015

```
8014 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\r'
```

<a id="sym-1780148"></a>

## __anonc48784104611::isBreakableBefore

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8017 · function

```
bool __anonc48784104611::isBreakableBefore(char c)
```

AST · строки 8017–8020

```
8018 Объявляет — static const char chars[] = "[({<|";
8019 Возвращает std::memchr( chars, c, sizeof( chars ) - 1 ) != nullptr
```

<a id="sym-1780149"></a>

## __anonc48784104611::isBreakableAfter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8022 · function

```
bool __anonc48784104611::isBreakableAfter(char c)
```

AST · строки 8022–8025

```
8023 Объявляет — static const char chars[] = "])}>.,:;*+-=&/\\";
8024 Возвращает std::memchr( chars, c, sizeof( chars ) - 1 ) != nullptr
```

<a id="sym-1780150"></a>

## Catch::TextFlow::AnsiSkippingString::preprocessString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8031 · function

```
void Catch::TextFlow::AnsiSkippingString::preprocessString()
```

AST · строки 8031–8055

```
8032 Цикл — for ( auto it = m_string.begin(); it != m_string.end(); )
8034   Цикл с условием — while ( it != m_string.end() && *it == '\033' && it + 1 != m_string.end() && *( it + 1 ) == '[' )
8036     Объявляет — auto cursor = it + 2;
8037     Цикл с условием — while ( cursor != m_string.end() && ( isdigit( *cursor ) || *cursor == ';' ) )
8039       Операция — ++cursor
8041     Если ( cursor == m_string.end() || *cursor != 'm' )
8042       Выходит из ближайшего цикла или switch — break;
8045     Записывает в *cursor значение AnsiSkippingString::sentinel
8048     Записывает в it значение cursor + 1
8050   Если ( it != m_string.end() )
8051     Операция — ++m_size
8052     Операция — ++it
```

<a id="sym-1780151"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8057 · function

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string const & text)
```

AST · строки 8057–8060

```
8057 Инициализирует — : m_string( text )
8059 Вызывает preprocessString()
```

<a id="sym-1780152"></a>

## Catch::TextFlow::AnsiSkippingString::AnsiSkippingString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8062 · function

```
Catch::TextFlow::AnsiSkippingString::AnsiSkippingString(std::string && text)
```

AST · строки 8062–8065

```
8062 Инициализирует — : m_string( CATCH_MOVE( text ) )
8064 Вызывает preprocessString()
```

<a id="sym-1780153"></a>

## Catch::TextFlow::AnsiSkippingString::begin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8067 · function

```
AnsiSkippingString::const_iterator Catch::TextFlow::AnsiSkippingString::begin() const
```

Возвращает результат const_iterator с аргументами  m_string . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8067–8069

```
8068 Возвращает const_iterator( m_string )
```

<a id="sym-1780154"></a>

## Catch::TextFlow::AnsiSkippingString::end

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8071 · function

```
AnsiSkippingString::const_iterator Catch::TextFlow::AnsiSkippingString::end() const
```

Возвращает результат const_iterator с аргументами  m_string, const_iterator::EndTag{} . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8071–8073

```
8072 Возвращает const_iterator( m_string, const_iterator::EndTag{} )
```

<a id="sym-1780155"></a>

## Catch::TextFlow::AnsiSkippingString::substring

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8075 · function

```
std::string Catch::TextFlow::AnsiSkippingString::substring(const_iterator begin,const_iterator end) const
```

AST · строки 8075–8090

```
8083 Объявляет — auto str = std::string( begin == this->begin() ? m_string.begin() : begin.m_it, end.m_it );
8086 Вызывает std::transform( str.begin(), str.end(), str.begin(), []( char c ) { return c == AnsiSkippingString::sentinel ? 'm' : c; } )
8089 Возвращает str
```

<a id="sym-1780156"></a>

## Catch::TextFlow::AnsiSkippingString::substring::__anonc48784104702

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8086 · function

```
Catch::TextFlow::AnsiSkippingString::substring::__anonc48784104702( char c )
```

Лямбда AST · строки 8086–8088

```
8086 Захват лямбды — []
8087 Возвращает c == AnsiSkippingString::sentinel ? 'm' : c
```

<a id="sym-1780157"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8092 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::tryParseAnsiEscapes()
```

Границы Ctags · строки 8092–8110

```
8095 Цикл с условием — while ( m_it != m_string->end() && *m_it == '\033' && m_it + 1 != m_string->end() && *( m_it + 1 ) == '[' )
8097   Объявляет — auto cursor = m_it + 2;
8098   Цикл с условием — while ( cursor != m_string->end() && ( isdigit( *cursor ) || *cursor == ';' ) )
8100     Операция — ++cursor
8102   Если ( cursor == m_string->end() || *cursor != AnsiSkippingString::sentinel )
8104     Выходит из ближайшего цикла или switch — break;
8108   Записывает в m_it значение cursor + 1
```

<a id="sym-1780158"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::advance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8112 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::advance()
```

Границы Ctags · строки 8112–8116

```
8113 Вызывает assert( m_it != m_string->end() )
8114 Операция — m_it++
8115 Вызывает tryParseAnsiEscapes()
```

<a id="sym-1780159"></a>

## Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8118 · function

```
void Catch::TextFlow::AnsiSkippingString::const_iterator::unadvance()
```

Границы Ctags · строки 8118–8134

```
8119 Вызывает assert( m_it != m_string->begin() )
8120 Операция — m_it--
8123 Цикл с условием — while ( *m_it == AnsiSkippingString::sentinel )
8124   Цикл с условием — while ( *m_it != '\033' )
8125     Вызывает assert( m_it != m_string->begin() )
8126     Операция — m_it--
8130   Вызывает assert( m_it != m_string->begin() )
8131   Вызывает assert( *m_it == '\033' )
8132   Операция — m_it--
```

<a id="sym-1780160"></a>

## Catch::TextFlow::isBoundary

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8136 · function

```
bool Catch::TextFlow::isBoundary(AnsiSkippingString const & line,AnsiSkippingString::const_iterator it)
```

AST · строки 8136–8143

```
8138 Возвращает it == line.end() || ( isWhitespace( *it ) && !isWhitespace( *it.oneBefore() ) ) || isBreakableBefore( *it ) || isBreakableAfter( *it.oneBefore() )
```

<a id="sym-1780161"></a>

## Catch::TextFlow::Column::const_iterator::calcLength

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8145 · function

```
void Catch::TextFlow::Column::const_iterator::calcLength()
```

Границы Ctags · строки 8145–8194

```
8146 Записывает в m_addHyphen значение false
8147 Записывает в m_parsedTo значение m_lineStart
8148 Объявляет — AnsiSkippingString const& current_line = m_column.m_string;
8150 Если ( m_parsedTo == current_line.end() )
8151   Записывает в m_lineEnd значение m_parsedTo
8152   Завершает вызов без значения
8155 Вызывает assert( m_lineStart != current_line.end() )
8156 Если ( *m_lineStart == '\n' )
8156   Операция — ++m_parsedTo
8158 Объявляет — const auto maxLineLength = m_column.m_width - indentSize();
8159 Объявляет — std::size_t lineLength = 0;
8160 Цикл с условием — while ( m_parsedTo != current_line.end() && lineLength < maxLineLength && *m_parsedTo != '\n' )
8162   Операция — ++m_parsedTo
8163   Операция — ++lineLength
8169 Если ( lineLength < maxLineLength )
8170   Записывает в m_lineEnd значение m_parsedTo
8171 Иначе
8175   Записывает в m_lineEnd значение m_parsedTo
8176   Цикл с условием — while ( lineLength > 0 && !isBoundary( current_line, m_lineEnd ) )
8178     Операция — --lineLength
8179     Операция — --m_lineEnd
8181   Цикл с условием — while ( lineLength > 0 && isWhitespace( *m_lineEnd.oneBefore() ) )
8183     Операция — --lineLength
8184     Операция — --m_lineEnd
8189   Если ( lineLength == 0 )
8190     Записывает в m_addHyphen значение true
8191     Записывает в m_lineEnd значение m_parsedTo.oneBefore()
```

<a id="sym-1780162"></a>

## Catch::TextFlow::Column::const_iterator::indentSize

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8196 · function

```
size_t Catch::TextFlow::Column::const_iterator::indentSize() const
```

Границы Ctags · строки 8196–8201

```
8197 Объявляет — auto initial = m_lineStart == m_column.m_string.begin() ? m_column.m_initialIndent : std::string::npos;
8200 Возвращает initial == std::string::npos ? m_column.m_indent : initial
```

<a id="sym-1780163"></a>

## Catch::TextFlow::Column::const_iterator::addIndentAndSuffix

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8203 · function

```
std::string Catch::TextFlow::Column::const_iterator::addIndentAndSuffix(AnsiSkippingString::const_iterator start,AnsiSkippingString::const_iterator end) const
```

Границы Ctags · строки 8203–8215

```
8206 Объявляет — std::string ret;
8207 Объявляет — const auto desired_indent = indentSize();
8209 Вызывает ret.append( desired_indent, ' ' )
8211 Обновляет ret операцией += с m_column.m_string.substring( start, end )
8212 Если ( m_addHyphen )
8212   Вызывает ret.push_back( '-' )
8214 Возвращает ret
```

<a id="sym-1780164"></a>

## Catch::TextFlow::Column::const_iterator::const_iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8217 · function

```
Catch::TextFlow::Column::const_iterator::const_iterator(Column const & column)
```

Границы Ctags · строки 8217–8229

```
8222 Вызывает assert( m_column.m_width > m_column.m_indent )
8223 Вызывает assert( m_column.m_initialIndent == std::string::npos || m_column.m_width > m_column.m_initialIndent )
8225 Вызывает calcLength()
8226 Если ( m_lineStart == m_lineEnd )
8227   Записывает в m_lineStart значение m_column.m_string.end()
```

<a id="sym-1780165"></a>

## Catch::TextFlow::Column::const_iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8231 · function

```
std::string Catch::TextFlow::Column::const_iterator::operator *() const
```

Границы Ctags · строки 8231–8234

```
8232 Вызывает assert( m_lineStart <= m_parsedTo )
8233 Возвращает addIndentAndSuffix( m_lineStart, m_lineEnd )
```

<a id="sym-1780166"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8236 · function

```
Column::const_iterator & Catch::TextFlow::Column::const_iterator::operator ++()
```

Границы Ctags · строки 8236–8250

```
8237 Записывает в m_lineStart значение m_lineEnd
8238 Объявляет — AnsiSkippingString const& current_line = m_column.m_string;
8239 Если ( m_lineStart != current_line.end() && *m_lineStart == '\n' )
8240   Операция — m_lineStart++
8241 Иначе
8242   Цикл с условием — while ( m_lineStart != current_line.end() && isWhitespace( *m_lineStart ) )
8244     Операция — ++m_lineStart
8248 Если ( m_lineStart != current_line.end() )
8248   Вызывает calcLength()
8249 Возвращает *this
```

<a id="sym-1780167"></a>

## Catch::TextFlow::Column::const_iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8252 · function

```
Column::const_iterator Catch::TextFlow::Column::const_iterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 8252–8256

```
8253 Объявляет — const_iterator prev( *this );
8254 Фрагмент с неоднозначным синтаксисом — operator++()
8254 Операция — ;
8255 Возвращает prev
```

<a id="sym-1780168"></a>

## Catch::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8258 · function

```
std::ostream & Catch::TextFlow::operator <<(std::ostream & os,Column const & col)
```

Границы Ctags · строки 8258–8269

```
8259 Объявляет — bool first = true;
8260 Перебор — for ( auto line : col )
8261   Если ( first )
8262     Записывает в first значение false
8263   Иначе
8264     Операция — os << '\n'
8266   Операция — os << line
8268 Возвращает os
```

<a id="sym-1780169"></a>

## Catch::TextFlow::Spacer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8271 · function

```
Column Catch::TextFlow::Spacer(size_t spaceWidth)
```

AST · строки 8271–8275

```
8272 Объявляет — Column ret{ "" };
8273 Вызывает ret.width( spaceWidth )
8274 Возвращает ret
```

<a id="sym-1780170"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8277 · function

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns,EndTag)
```

Границы Ctags · строки 8277–8284

```
8280 Вызывает m_iterators.reserve( m_columns.size() )
8281 Перебор — for ( auto const& col : m_columns )
8282   Вызывает m_iterators.push_back( col.end() )
```

<a id="sym-1780171"></a>

## Catch::TextFlow::Columns::iterator::iterator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8286 · function

```
Catch::TextFlow::Columns::iterator::iterator(Columns const & columns)
```

Границы Ctags · строки 8286–8294

```
8290 Вызывает m_iterators.reserve( m_columns.size() )
8291 Перебор — for ( auto const& col : m_columns )
8292   Вызывает m_iterators.push_back( col.begin() )
```

<a id="sym-1780172"></a>

## Catch::TextFlow::Columns::iterator::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8296 · function

```
std::string Catch::TextFlow::Columns::iterator::operator *() const
```

Границы Ctags · строки 8296–8315

```
8297 Объявляет — std::string row, padding;
8299 Цикл — for ( size_t i = 0; i < m_columns.size(); ++i )
8300   Объявляет — const auto width = m_columns[i].width();
8301   Если ( m_iterators[i] != m_columns[i].end() )
8302     Объявляет — std::string col = *m_iterators[i];
8303     Обновляет row операцией += с padding
8304     Обновляет row операцией += с col
8306     Вызывает padding.clear()
8307     Если ( col.size() < width )
8308       Вызывает padding.append( width - col.size(), ' ' )
8310   Иначе
8311     Вызывает padding.append( width, ' ' )
8314 Возвращает row
```

<a id="sym-1780173"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8317 · function

```
Columns::iterator & Catch::TextFlow::Columns::iterator::operator ++()
```

Границы Ctags · строки 8317–8324

```
8318 Цикл — for ( size_t i = 0; i < m_columns.size(); ++i )
8319   Если ( m_iterators[i] != m_columns[i].end() )
8320     Операция — ++m_iterators[i]
8323 Возвращает *this
```

<a id="sym-1780174"></a>

## Catch::TextFlow::Columns::iterator::operator ++

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8326 · function

```
Columns::iterator Catch::TextFlow::Columns::iterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 8326–8330

```
8327 Объявляет — iterator prev( *this );
8328 Фрагмент с неоднозначным синтаксисом — operator++()
8328 Операция — ;
8329 Возвращает prev
```

<a id="sym-1780175"></a>

## Catch::TextFlow::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8332 · function

```
std::ostream & Catch::TextFlow::operator <<(std::ostream & os,Columns const & cols)
```

Границы Ctags · строки 8332–8343

```
8333 Объявляет — bool first = true;
8334 Перебор — for ( auto line : cols )
8335   Если ( first )
8336     Записывает в first значение false
8337   Иначе
8338     Операция — os << '\n'
8340   Операция — os << line
8342 Возвращает os
```

<a id="sym-1780176"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8345 · function

```
Columns Catch::TextFlow::operator +(Column const & lhs,Column const & rhs)
```

AST · строки 8345–8350

```
8346 Объявляет — Columns cols;
8347 Обновляет cols операцией += с lhs
8348 Обновляет cols операцией += с rhs
8349 Возвращает cols
```

<a id="sym-1780177"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8351 · function

```
Columns Catch::TextFlow::operator +(Column && lhs,Column && rhs)
```

AST · строки 8351–8356

```
8352 Объявляет — Columns cols;
8353 Обновляет cols операцией += с CATCH_MOVE( lhs )
8354 Обновляет cols операцией += с CATCH_MOVE( rhs )
8355 Возвращает cols
```

<a id="sym-1780178"></a>

## Catch::TextFlow::operator +=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8358 · function

```
Columns & Catch::TextFlow::operator +=(Columns & lhs,Column const & rhs)
```

Границы Ctags · строки 8358–8361

```
8359 Вызывает lhs.m_columns.push_back( rhs )
8360 Возвращает lhs
```

<a id="sym-1780179"></a>

## Catch::TextFlow::operator +=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8362 · function

```
Columns & Catch::TextFlow::operator +=(Columns & lhs,Column && rhs)
```

Границы Ctags · строки 8362–8365

```
8363 Вызывает lhs.m_columns.push_back( CATCH_MOVE( rhs ) )
8364 Возвращает lhs
```

<a id="sym-1780180"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8366 · function

```
Columns Catch::TextFlow::operator +(Columns const & lhs,Column const & rhs)
```

AST · строки 8366–8370

```
8367 Объявляет — auto combined( lhs );
8368 Обновляет combined операцией += с rhs
8369 Возвращает combined
```

<a id="sym-1780181"></a>

## Catch::TextFlow::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8371 · function

```
Columns Catch::TextFlow::operator +(Columns && lhs,Column && rhs)
```

AST · строки 8371–8374

```
8372 Обновляет lhs операцией += с CATCH_MOVE( rhs )
8373 Возвращает CATCH_MOVE( lhs )
```

<a id="sym-1780182"></a>

## Catch::uncaught_exceptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8385 · function

```
bool Catch::uncaught_exceptions()
```

AST · строки 8385–8393

```
8386 Ветка препроцессора — #if defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
8387   Возвращает false
8388   Ветка препроцессора — #elif defined(CATCH_CONFIG_CPP17_UNCAUGHT_EXCEPTIONS)
8389     Возвращает std::uncaught_exceptions() > 0
8390     Ветка препроцессора — #else
8391       Возвращает std::uncaught_exception()
```

<a id="sym-1780183"></a>

## Catch::WildcardPattern::WildcardPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8400 · function

```
Catch::WildcardPattern::WildcardPattern(std::string const & pattern,CaseSensitive caseSensitivity)
```

AST · строки 8400–8413

```
8402 Инициализирует — : m_caseSensitivity( caseSensitivity ), m_pattern( normaliseString( pattern ) )
8405 Если ( startsWith( m_pattern, '*' ) )
8406   Записывает в m_pattern значение m_pattern.substr( 1 )
8407   Записывает в m_wildcard значение WildcardAtStart
8409 Если ( endsWith( m_pattern, '*' ) )
8410   Записывает в m_pattern значение m_pattern.substr( 0, m_pattern.size()-1 )
8411   Записывает в m_wildcard значение static_cast<WildcardPosition>( m_wildcard | WildcardAtEnd )
```

<a id="sym-1780184"></a>

## Catch::WildcardPattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8415 · function

```
bool Catch::WildcardPattern::matches(std::string const & str) const
```

AST · строки 8415–8428

```
8416 Выбор ветви — switch( m_wildcard )
8417   Ветка NoWildcard
8418     Возвращает m_pattern == normaliseString( str )
8419   Ветка WildcardAtStart
8420     Возвращает endsWith( normaliseString( str ), m_pattern )
8421   Ветка WildcardAtEnd
8422     Возвращает startsWith( normaliseString( str ), m_pattern )
8423   Ветка WildcardAtBothEnds
8424     Возвращает contains( normaliseString( str ), m_pattern )
8425   Ветка default
8426     Вызывает CATCH_INTERNAL_ERROR( "Unknown enum" )
```

<a id="sym-1780185"></a>

## Catch::WildcardPattern::normaliseString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8430 · function

```
std::string Catch::WildcardPattern::normaliseString(std::string const & str) const
```

AST · строки 8430–8432

```
8431 Возвращает trim( m_caseSensitivity == CaseSensitive::No ? toLower( str ) : str )
```

<a id="sym-1780186"></a>

## Catch::__anonc48784104811::trailingBytes

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8448 · function

```
size_t Catch::__anonc48784104811::trailingBytes(unsigned char c)
```

AST · строки 8448–8459

```
8449 Если ((c & 0xE0) == 0xC0)
8450   Возвращает 2
8452 Если ((c & 0xF0) == 0xE0)
8453   Возвращает 3
8455 Если ((c & 0xF8) == 0xF0)
8456   Возвращает 4
8458 Вызывает CATCH_INTERNAL_ERROR("Invalid multibyte utf-8 start byte encountered")
```

<a id="sym-1780187"></a>

## Catch::__anonc48784104811::headerValue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8461 · function

```
uint32_t Catch::__anonc48784104811::headerValue(unsigned char c)
```

AST · строки 8461–8472

```
8462 Если ((c & 0xE0) == 0xC0)
8463   Возвращает c & 0x1F
8465 Если ((c & 0xF0) == 0xE0)
8466   Возвращает c & 0x0F
8468 Если ((c & 0xF8) == 0xF0)
8469   Возвращает c & 0x07
8471 Вызывает CATCH_INTERNAL_ERROR("Invalid multibyte utf-8 start byte encountered")
```

<a id="sym-1780188"></a>

## Catch::__anonc48784104811::hexEscapeChar

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8474 · function

```
void Catch::__anonc48784104811::hexEscapeChar(std::ostream & os,unsigned char c)
```

AST · строки 8474–8480

```
8475 Объявляет — std::ios_base::fmtflags f(os.flags());
8476 Операция — os << "\\x"_sr << std::uppercase << std::hex << std::setfill('0') << std::setw(2) << static_cast<int>(c)
8479 Вызывает os.flags(f)
```

<a id="sym-1780189"></a>

## Catch::__anonc48784104811::shouldNewline

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8482 · function

```
bool Catch::__anonc48784104811::shouldNewline(XmlFormatting fmt)
```

AST · строки 8482–8484

```
8483 Возвращает !!(static_cast<std::underlying_type_t<XmlFormatting>>(fmt & XmlFormatting::Newline))
```

<a id="sym-1780190"></a>

## Catch::__anonc48784104811::shouldIndent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8486 · function

```
bool Catch::__anonc48784104811::shouldIndent(XmlFormatting fmt)
```

AST · строки 8486–8488

```
8487 Возвращает !!(static_cast<std::underlying_type_t<XmlFormatting>>(fmt & XmlFormatting::Indent))
```

<a id="sym-1780191"></a>

## Catch::XmlEncode::encodeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8492 · function

```
void Catch::XmlEncode::encodeTo(std::ostream & os) const
```

AST · строки 8492–8600

```
8495 Объявляет — size_t last_start = 0;
8496 Объявляет — auto write_to = [&]( size_t idx ) { if ( last_start < idx ) { os << m_str.substr( last_start, idx - last_start ); } last_start = idx + 1; };
8503 Цикл — for ( std::size_t idx = 0; idx < m_str.size(); ++idx )
8504   Объявляет — unsigned char c = static_cast<unsigned char>( m_str[idx] );
8505   Выбор ветви — switch ( c )
8506     Ветка '<'
8507       Вызывает write_to( idx )
8508       Операция — os << "&lt;"_sr
8509       Выходит из ближайшего цикла или switch — break;
8510     Ветка '&'
8511       Вызывает write_to( idx )
8512       Операция — os << "&amp;"_sr
8513       Выходит из ближайшего цикла или switch — break;
8515     Ветка '>'
8517       Если ( idx > 2 && m_str[idx - 1] == ']' && m_str[idx - 2] == ']' )
8518         Вызывает write_to( idx )
8519         Операция — os << "&gt;"_sr
8521       Выходит из ближайшего цикла или switch — break;
8523     Ветка '\"'
8524       Если ( m_forWhat == ForAttributes )
8525         Вызывает write_to( idx )
8526         Операция — os << "&quot;"_sr
8528       Выходит из ближайшего цикла или switch — break;
8530     Ветка default
8536       Если ( c < 0x09 || ( c > 0x0D && c < 0x20 ) || c == 0x7F )
8537         Вызывает write_to( idx )
8538         Вызывает hexEscapeChar( os, c )
8539         Выходит из ближайшего цикла или switch — break;
8543       Если ( c < 0x7F )
8544         Выходит из ближайшего цикла или switch — break;
8553       Если ( c < 0xC0 || c >= 0xF8 )
8554         Вызывает write_to( idx )
8555         Вызывает hexEscapeChar( os, c )
8556         Выходит из ближайшего цикла или switch — break;
8559       Объявляет — auto encBytes = trailingBytes( c );
8562       Если ( idx + encBytes - 1 >= m_str.size() )
8563         Вызывает write_to( idx )
8564         Вызывает hexEscapeChar( os, c )
8565         Выходит из ближайшего цикла или switch — break;
8571       Объявляет — bool valid = true;
8572       Объявляет — uint32_t value = headerValue( c );
8573       Цикл — for ( std::size_t n = 1; n < encBytes; ++n )
8574         Объявляет — unsigned char nc = static_cast<unsigned char>( m_str[idx + n] );
8575         Обновляет valid операцией &= с ( ( nc & 0xC0 ) == 0x80 )
8576         Записывает в value значение ( value << 6 ) | ( nc & 0x3F )
8579       Если ( // Wrong bit pattern of following bytes ( !valid ) || // Overlong encodings ( value < 0x80 ) || ( 0x80 <= value && value < 0x800 && encBytes > 2 ) || ( 0x800 < value && value < 0x10000 && encBytes > 3 ) || // Encoded value out of range ( value >= 0x110000 ) )
8588         Вызывает write_to( idx )
8589         Вызывает hexEscapeChar( os, c )
8590         Выходит из ближайшего цикла или switch — break;
8594       Обновляет idx операцией += с encBytes - 1
8595       Выходит из ближайшего цикла или switch — break;
8599 Вызывает write_to( m_str.size() )
```

<a id="sym-1780192"></a>

## Catch::XmlEncode::encodeTo::__anonc48784104902

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8496 · function

```
Catch::XmlEncode::encodeTo::__anonc48784104902( size_t idx )
```

Лямбда AST · строки 8496–8501

```
8496 Захват лямбды — [&]
8497 Если ( last_start < idx )
8498   Операция — os << m_str.substr( last_start, idx - last_start )
8500 Записывает в last_start значение idx + 1
```

<a id="sym-1780193"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8602 · function

```
std::ostream & Catch::operator <<(std::ostream & os,XmlEncode const & xmlEncode)
```

Границы Ctags · строки 8602–8605

```
8603 Вызывает xmlEncode.encodeTo( os )
8604 Возвращает os
```

<a id="sym-1780194"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8607 · function

```
Catch::XmlWriter::ScopedElement::ScopedElement(XmlWriter * writer,XmlFormatting fmt)
```

Границы Ctags · строки 8607–8610

```
8610 Пустое тело функции.
```

<a id="sym-1780195"></a>

## Catch::XmlWriter::ScopedElement::ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8612 · function

```
Catch::XmlWriter::ScopedElement::ScopedElement(ScopedElement && other)
```

Границы Ctags · строки 8612–8618

```
8616 Записывает в other.m_writer значение nullptr
8617 Записывает в other.m_fmt значение XmlFormatting::None
```

<a id="sym-1780196"></a>

## Catch::XmlWriter::ScopedElement::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8619 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::operator =(ScopedElement && other)
```

Границы Ctags · строки 8619–8628

```
8620 Если ( m_writer )
8621   Вызывает m_writer->endElement()
8623 Записывает в m_writer значение other.m_writer
8624 Записывает в other.m_writer значение nullptr
8625 Записывает в m_fmt значение other.m_fmt
8626 Записывает в other.m_fmt значение XmlFormatting::None
8627 Возвращает *this
```

<a id="sym-1780197"></a>

## Catch::XmlWriter::ScopedElement::~ScopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8631 · function

```
Catch::XmlWriter::ScopedElement::~ScopedElement()
```

Границы Ctags · строки 8631–8635

```
8632 Если (m_writer)
8633   Вызывает m_writer->endElement(m_fmt)
```

<a id="sym-1780198"></a>

## Catch::XmlWriter::ScopedElement::writeText

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8638 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::writeText(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 8638–8641

```
8639 Вызывает m_writer->writeText( text, fmt )
8640 Возвращает *this
```

<a id="sym-1780199"></a>

## Catch::XmlWriter::ScopedElement::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8644 · function

```
XmlWriter::ScopedElement & Catch::XmlWriter::ScopedElement::writeAttribute(StringRef name,StringRef attribute)
```

Границы Ctags · строки 8644–8648

```
8646 Вызывает m_writer->writeAttribute( name, attribute )
8647 Возвращает *this
```

<a id="sym-1780200"></a>

## Catch::XmlWriter::XmlWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8651 · function

```
Catch::XmlWriter::XmlWriter(std::ostream & os)
```

AST · строки 8651–8654

```
8651 Инициализирует — : m_os( os )
8653 Вызывает writeDeclaration()
```

<a id="sym-1780201"></a>

## Catch::XmlWriter::~XmlWriter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8656 · function

```
Catch::XmlWriter::~XmlWriter()
```

AST · строки 8656–8661

```
8657 Цикл с условием — while (!m_tags.empty())
8658   Вызывает endElement()
8660 Вызывает newlineIfNecessary()
```

<a id="sym-1780202"></a>

## Catch::XmlWriter::startElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8663 · function

```
XmlWriter & Catch::XmlWriter::startElement(std::string const & name,XmlFormatting fmt)
```

Границы Ctags · строки 8663–8675

```
8664 Вызывает ensureTagClosed()
8665 Вызывает newlineIfNecessary()
8666 Если (shouldIndent(fmt))
8667   Операция — m_os << m_indent
8668   Обновляет m_indent операцией += с "  "
8670 Операция — m_os << '<' << name
8671 Вызывает m_tags.push_back( name )
8672 Записывает в m_tagIsOpen значение true
8673 Вызывает applyFormatting(fmt)
8674 Возвращает *this
```

<a id="sym-1780203"></a>

## Catch::XmlWriter::scopedElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8677 · function

```
XmlWriter::ScopedElement Catch::XmlWriter::scopedElement(std::string const & name,XmlFormatting fmt)
```

AST · строки 8677–8681

```
8678 Объявляет — ScopedElement scoped( this, fmt );
8679 Вызывает startElement( name, fmt )
8680 Возвращает scoped
```

<a id="sym-1780204"></a>

## Catch::XmlWriter::endElement

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8683 · function

```
XmlWriter & Catch::XmlWriter::endElement(XmlFormatting fmt)
```

Границы Ctags · строки 8683–8700

```
8684 Записывает в m_indent значение m_indent.substr(0, m_indent.size() - 2)
8686 Если ( m_tagIsOpen )
8687   Операция — m_os << "/>"
8688   Записывает в m_tagIsOpen значение false
8689 Иначе
8690   Вызывает newlineIfNecessary()
8691   Если (shouldIndent(fmt))
8692     Операция — m_os << m_indent
8694   Операция — m_os << "</" << m_tags.back() << '>'
8696 Операция — m_os << std::flush
8697 Вызывает applyFormatting(fmt)
8698 Вызывает m_tags.pop_back()
8699 Возвращает *this
```

<a id="sym-1780205"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8702 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,StringRef attribute)
```

Границы Ctags · строки 8702–8707

```
8704 Если ( !name.empty() && !attribute.empty() )
8705   Операция — m_os << ' ' << name << "=\"" << XmlEncode( attribute, XmlEncode::ForAttributes ) << '"'
8706 Возвращает *this
```

<a id="sym-1780206"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8709 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,bool attribute)
```

Границы Ctags · строки 8709–8712

```
8710 Вызывает writeAttribute(name, (attribute ? "true"_sr : "false"_sr))
8711 Возвращает *this
```

<a id="sym-1780207"></a>

## Catch::XmlWriter::writeAttribute

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8714 · function

```
XmlWriter & Catch::XmlWriter::writeAttribute(StringRef name,char const * attribute)
```

Границы Ctags · строки 8714–8718

```
8716 Вызывает writeAttribute( name, StringRef( attribute ) )
8717 Возвращает *this
```

<a id="sym-1780208"></a>

## Catch::XmlWriter::writeText

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8720 · function

```
XmlWriter & Catch::XmlWriter::writeText(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 8720–8732

```
8721 Вызывает CATCH_ENFORCE(!m_tags.empty(), "Cannot write text as top level element")
8722 Если ( !text.empty() )
8723   Объявляет — bool tagWasOpen = m_tagIsOpen;
8724   Вызывает ensureTagClosed()
8725   Если (tagWasOpen && shouldIndent(fmt))
8726     Операция — m_os << m_indent
8728   Операция — m_os << XmlEncode( text, XmlEncode::ForTextNodes )
8729   Вызывает applyFormatting(fmt)
8731 Возвращает *this
```

<a id="sym-1780209"></a>

## Catch::XmlWriter::writeComment

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8734 · function

```
XmlWriter & Catch::XmlWriter::writeComment(StringRef text,XmlFormatting fmt)
```

Границы Ctags · строки 8734–8742

```
8735 Вызывает ensureTagClosed()
8736 Если (shouldIndent(fmt))
8737   Операция — m_os << m_indent
8739 Операция — m_os << "<!-- " << text << " -->"
8740 Вызывает applyFormatting(fmt)
8741 Возвращает *this
```

<a id="sym-1780210"></a>

## Catch::XmlWriter::writeStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8744 · function

```
void Catch::XmlWriter::writeStylesheetRef(StringRef url)
```

AST · строки 8744–8746

```
8745 Операция — m_os << R"(<?xml-stylesheet type="text/xsl" href=")" << url << R"("?>)" << '\n'
```

<a id="sym-1780211"></a>

## Catch::XmlWriter::ensureTagClosed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8748 · function

```
void Catch::XmlWriter::ensureTagClosed()
```

AST · строки 8748–8754

```
8749 Если ( m_tagIsOpen )
8750   Операция — m_os << '>' << std::flush
8751   Вызывает newlineIfNecessary()
8752   Записывает в m_tagIsOpen значение false
```

<a id="sym-1780212"></a>

## Catch::XmlWriter::applyFormatting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8756 · function

```
void Catch::XmlWriter::applyFormatting(XmlFormatting fmt)
```

AST · строки 8756–8758

```
8757 Записывает в m_needsNewline значение shouldNewline(fmt)
```

<a id="sym-1780213"></a>

## Catch::XmlWriter::writeDeclaration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8760 · function

```
void Catch::XmlWriter::writeDeclaration()
```

AST · строки 8760–8762

```
8761 Операция — m_os << R"(<?xml version="1.0" encoding="UTF-8"?>)" << '\n'
```

<a id="sym-1780214"></a>

## Catch::XmlWriter::newlineIfNecessary

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8764 · function

```
void Catch::XmlWriter::newlineIfNecessary()
```

AST · строки 8764–8769

```
8765 Если ( m_needsNewline )
8766   Операция — m_os << '\n' << std::flush
8767   Записывает в m_needsNewline значение false
```

<a id="sym-1780215"></a>

## Catch::Matchers::MatcherUntypedBase::toString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8779 · function

```
std::string Catch::Matchers::MatcherUntypedBase::toString() const
```

AST · строки 8779–8784

```
8780 Если (m_cachedToString.empty())
8781   Записывает в m_cachedToString значение describe()
8783 Возвращает m_cachedToString
```

<a id="sym-1780216"></a>

## Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8786 · prototype

```
Catch::Matchers::MatcherUntypedBase::~MatcherUntypedBase()
```

Явное объявление · строки 8786–8786

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780217"></a>

## Catch::Matchers::IsEmptyMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8797 · function

```
std::string Catch::Matchers::IsEmptyMatcher::describe() const
```

AST · строки 8797–8799

```
8798 Возвращает "is empty"
```

<a id="sym-1780218"></a>

## Catch::Matchers::HasSizeMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8801 · function

```
std::string Catch::Matchers::HasSizeMatcher::describe() const
```

AST · строки 8801–8805

```
8802 Объявляет — ReusableStringStream sstr;
8803 Операция — sstr << "has size == " << m_target_size
8804 Возвращает sstr.str()
```

<a id="sym-1780219"></a>

## Catch::Matchers::IsEmpty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8807 · function

```
IsEmptyMatcher Catch::Matchers::IsEmpty()
```

AST · строки 8807–8809

```
8808 Возвращает {}
```

<a id="sym-1780220"></a>

## Catch::Matchers::SizeIs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8811 · function

```
HasSizeMatcher Catch::Matchers::SizeIs(std::size_t sz)
```

AST · строки 8811–8813

```
8812 Возвращает HasSizeMatcher{ sz }
```

<a id="sym-1780221"></a>

## Catch::Matchers::ExceptionMessageMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8823 · function

```
bool Catch::Matchers::ExceptionMessageMatcher::match(std::exception const & ex) const
```

AST · строки 8823–8825

```
8824 Возвращает ex.what() == m_message
```

<a id="sym-1780222"></a>

## Catch::Matchers::ExceptionMessageMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8827 · function

```
std::string Catch::Matchers::ExceptionMessageMatcher::describe() const
```

AST · строки 8827–8829

```
8828 Возвращает "exception message matches \"" + m_message + '"'
```

<a id="sym-1780223"></a>

## Catch::Matchers::Message

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8831 · function

```
ExceptionMessageMatcher Catch::Matchers::Message(std::string const & message)
```

Возвращает результат ExceptionMessageMatcher с аргументами message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8831–8833

```
8832 Возвращает ExceptionMessageMatcher(message)
```

<a id="sym-1780224"></a>

## Catch::__anonc48784104a11::almostEqualUlps

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8853 · function

```
bool Catch::__anonc48784104a11::almostEqualUlps(FP lhs,FP rhs,uint64_t maxUlpDiff)
```

AST · строки 8853–8864

```
8856 Если (Catch::isnan(lhs) || Catch::isnan(rhs))
8857   Возвращает false
8861 Объявляет — const auto ulpDist = ulpDistance(lhs, rhs);
8863 Возвращает ulpDist <= maxUlpDiff
```

<a id="sym-1780225"></a>

## Catch::__anonc48784104a11::step

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8868 · function

```
FP Catch::__anonc48784104a11::step(FP start,FP direction,uint64_t steps)
```

AST · строки 8868–8873

```
8869 Цикл — for (uint64_t i = 0; i < steps; ++i)
8870   Записывает в start значение Catch::nextafter(start, direction)
8872 Возвращает start
```

<a id="sym-1780226"></a>

## Catch::__anonc48784104a11::marginComparison

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8877 · function

```
bool Catch::__anonc48784104a11::marginComparison(double lhs,double rhs,double margin)
```

AST · строки 8877–8879

```
8878 Возвращает (lhs + margin >= rhs) && (rhs + margin >= lhs)
```

<a id="sym-1780227"></a>

## Catch::__anonc48784104a11::write

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8882 · function

```
void Catch::__anonc48784104a11::write(std::ostream & out,FloatingPoint num)
```

AST · строки 8882–8886

```
8883 Операция — out << std::scientific << std::setprecision(std::numeric_limits<FloatingPoint>::max_digits10 - 1) << num
```

<a id="sym-1780228"></a>

## Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8901 · function

```
Catch::Matchers::WithinAbsMatcher::WithinAbsMatcher(double target,double margin)
```

AST · строки 8901–8905

```
8902 Инициализирует — :m_target{ target }, m_margin{ margin }
8903 Вызывает CATCH_ENFORCE(margin >= 0, "Invalid margin: " << margin << '.' << " Margin has to be non-negative.")
```

<a id="sym-1780229"></a>

## Catch::Matchers::WithinAbsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8909 · function

```
bool Catch::Matchers::WithinAbsMatcher::match(double const & matchee) const
```

AST · строки 8909–8911

```
8910 Возвращает (matchee + m_margin >= m_target) && (m_target + m_margin >= matchee)
```

<a id="sym-1780230"></a>

## Catch::Matchers::WithinAbsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8913 · function

```
std::string Catch::Matchers::WithinAbsMatcher::describe() const
```

AST · строки 8913–8915

```
8914 Возвращает "is within " + ::Catch::Detail::stringify(m_margin) + " of " + ::Catch::Detail::stringify(m_target)
```

<a id="sym-1780231"></a>

## Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8918 · function

```
Catch::Matchers::WithinUlpsMatcher::WithinUlpsMatcher(double target,uint64_t ulps,Detail::FloatingPointKind baseType)
```

AST · строки 8918–8926

```
8919 Инициализирует — :m_target{ target }, m_ulps{ ulps }, m_type{ baseType }
8920 Вызывает CATCH_ENFORCE(m_type == Detail::FloatingPointKind::Double || m_ulps < (std::numeric_limits<uint32_t>::max)(), "Provided ULP is impossibly large for a float comparison.")
8923 Вызывает CATCH_ENFORCE( std::numeric_limits<double>::is_iec559, "WithinUlp matcher only supports platforms with " "IEEE-754 compatible floating point representation" )
```

<a id="sym-1780232"></a>

## Catch::Matchers::WithinUlpsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8934 · function

```
bool Catch::Matchers::WithinUlpsMatcher::match(double const & matchee) const
```

AST · строки 8934–8943

```
8935 Выбор ветви — switch (m_type)
8936   Ветка Detail::FloatingPointKind::Float
8937     Возвращает almostEqualUlps<float>(static_cast<float>(matchee), static_cast<float>(m_target), m_ulps)
8938   Ветка Detail::FloatingPointKind::Double
8939     Возвращает almostEqualUlps<double>(matchee, m_target, m_ulps)
8940   Ветка default
8941     Вызывает CATCH_INTERNAL_ERROR( "Unknown Detail::FloatingPointKind value" )
```

<a id="sym-1780233"></a>

## Catch::Matchers::WithinUlpsMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8949 · function

```
std::string Catch::Matchers::WithinUlpsMatcher::describe() const
```

AST · строки 8949–8987

```
8950 Объявляет — std::stringstream ret;
8952 Операция — ret << "is within " << m_ulps << " ULPs of "
8954 Если (m_type == Detail::FloatingPointKind::Float)
8955   Вызывает write(ret, static_cast<float>(m_target))
8956   Операция — ret << 'f'
8957 Иначе
8958   Вызывает write(ret, m_target)
8961 Операция — ret << " (["
8962 Если (m_type == Detail::FloatingPointKind::Double)
8963   Вызывает write( ret, step( m_target, -std::numeric_limits<double>::infinity(), m_ulps ) )
8967   Операция — ret << ", "
8968   Вызывает write( ret, step( m_target, std::numeric_limits<double>::infinity(), m_ulps ) )
8972 Иначе
8974   Вызывает write( ret, step( static_cast<float>( m_target ), -std::numeric_limits<float>::infinity(), m_ulps ) )
8978   Операция — ret << ", "
8979   Вызывает write( ret, step( static_cast<float>( m_target ), std::numeric_limits<float>::infinity(), m_ulps ) )
8984 Операция — ret << "])"
8986 Возвращает ret.str()
```

<a id="sym-1780234"></a>

## Catch::Matchers::WithinRelMatcher::WithinRelMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8989 · function

```
Catch::Matchers::WithinRelMatcher::WithinRelMatcher(double target,double epsilon)
```

AST · строки 8989–8994

```
8989 Инициализирует — : m_target(target), m_epsilon(epsilon)
8992 Вызывает CATCH_ENFORCE(m_epsilon >= 0., "Relative comparison with epsilon <  0 does not make sense.")
8993 Вызывает CATCH_ENFORCE(m_epsilon < 1., "Relative comparison with epsilon >= 1 does not make sense.")
```

<a id="sym-1780235"></a>

## Catch::Matchers::WithinRelMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 8996 · function

```
bool Catch::Matchers::WithinRelMatcher::match(double const & matchee) const
```

AST · строки 8996–9000

```
8997 Объявляет — const auto relMargin = m_epsilon * (std::max)(std::fabs(matchee), std::fabs(m_target));
8998 Возвращает marginComparison(matchee, m_target, std::isinf(relMargin)? 0 : relMargin)
```

<a id="sym-1780236"></a>

## Catch::Matchers::WithinRelMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9002 · function

```
std::string Catch::Matchers::WithinRelMatcher::describe() const
```

AST · строки 9002–9006

```
9003 Объявляет — Catch::ReusableStringStream sstr;
9004 Операция — sstr << "and " << ::Catch::Detail::stringify(m_target) << " are within " << m_epsilon * 100. << "% of each other"
9005 Возвращает sstr.str()
```

<a id="sym-1780237"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9009 · function

```
WithinUlpsMatcher Catch::Matchers::WithinULP(double target,uint64_t maxUlpDiff)
```

Возвращает результат WithinUlpsMatcher с аргументами target, maxUlpDiff, Detail::FloatingPointKind::Double. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9009–9011

```
9010 Возвращает WithinUlpsMatcher(target, maxUlpDiff, Detail::FloatingPointKind::Double)
```

<a id="sym-1780238"></a>

## Catch::Matchers::WithinULP

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9013 · function

```
WithinUlpsMatcher Catch::Matchers::WithinULP(float target,uint64_t maxUlpDiff)
```

Возвращает результат WithinUlpsMatcher с аргументами target, maxUlpDiff, Detail::FloatingPointKind::Float. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9013–9015

```
9014 Возвращает WithinUlpsMatcher(target, maxUlpDiff, Detail::FloatingPointKind::Float)
```

<a id="sym-1780239"></a>

## Catch::Matchers::WithinAbs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9017 · function

```
WithinAbsMatcher Catch::Matchers::WithinAbs(double target,double margin)
```

Возвращает результат WithinAbsMatcher с аргументами target, margin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9017–9019

```
9018 Возвращает WithinAbsMatcher(target, margin)
```

<a id="sym-1780240"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9021 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(double target,double eps)
```

Возвращает результат WithinRelMatcher с аргументами target, eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9021–9023

```
9022 Возвращает WithinRelMatcher(target, eps)
```

<a id="sym-1780241"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9025 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(double target)
```

AST · строки 9025–9027

```
9026 Возвращает WithinRelMatcher(target, std::numeric_limits<double>::epsilon() * 100)
```

<a id="sym-1780242"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9029 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(float target,float eps)
```

Возвращает результат WithinRelMatcher с аргументами target, eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9029–9031

```
9030 Возвращает WithinRelMatcher(target, eps)
```

<a id="sym-1780243"></a>

## Catch::Matchers::WithinRel

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9033 · function

```
WithinRelMatcher Catch::Matchers::WithinRel(float target)
```

AST · строки 9033–9035

```
9034 Возвращает WithinRelMatcher(target, std::numeric_limits<float>::epsilon() * 100)
```

<a id="sym-1780244"></a>

## Catch::Matchers::IsNaNMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9039 · function

```
bool Catch::Matchers::IsNaNMatcher::match(double const & matchee) const
```

Возвращает результат std::isnan с аргументами  matchee . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9039–9041

```
9040 Возвращает std::isnan( matchee )
```

<a id="sym-1780245"></a>

## Catch::Matchers::IsNaNMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9043 · function

```
std::string Catch::Matchers::IsNaNMatcher::describe() const
```

AST · строки 9043–9046

```
9044 Объявляет — using namespace std::string_literals;
9045 Возвращает "is NaN"s
```

<a id="sym-1780246"></a>

## Catch::Matchers::IsNaN

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9048 · function

```
IsNaNMatcher Catch::Matchers::IsNaN()
```

Возвращает результат IsNaNMatcher без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9048–9048

```
9048 Возвращает IsNaNMatcher()
```

<a id="sym-1780247"></a>

## Catch::Matchers::Detail::finalizeDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9056 · function

```
std::string Catch::Matchers::Detail::finalizeDescription(const std::string & desc)
```

Границы Ctags · строки 9056–9062

```
9057 Если (desc.empty())
9058   Возвращает "matches undescribed predicate"
9059 Иначе
9060   Возвращает "matches predicate: \"" + desc + '"'
```

<a id="sym-1780248"></a>

## Catch::Matchers::AllTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9068 · function

```
std::string Catch::Matchers::AllTrueMatcher::describe() const
```

AST · строки 9068–9068

```
9068 Возвращает "contains only true"
```

<a id="sym-1780249"></a>

## Catch::Matchers::AllTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9070 · function

```
AllTrueMatcher Catch::Matchers::AllTrue()
```

AST · строки 9070–9070

```
9070 Возвращает AllTrueMatcher{}
```

<a id="sym-1780250"></a>

## Catch::Matchers::NoneTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9072 · function

```
std::string Catch::Matchers::NoneTrueMatcher::describe() const
```

AST · строки 9072–9072

```
9072 Возвращает "contains no true"
```

<a id="sym-1780251"></a>

## Catch::Matchers::NoneTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9074 · function

```
NoneTrueMatcher Catch::Matchers::NoneTrue()
```

AST · строки 9074–9074

```
9074 Возвращает NoneTrueMatcher{}
```

<a id="sym-1780252"></a>

## Catch::Matchers::AnyTrueMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9076 · function

```
std::string Catch::Matchers::AnyTrueMatcher::describe() const
```

AST · строки 9076–9076

```
9076 Возвращает "contains at least one true"
```

<a id="sym-1780253"></a>

## Catch::Matchers::AnyTrue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9078 · function

```
AnyTrueMatcher Catch::Matchers::AnyTrue()
```

AST · строки 9078–9078

```
9078 Возвращает AnyTrueMatcher{}
```

<a id="sym-1780254"></a>

## Catch::Matchers::CasedString::CasedString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9089 · function

```
Catch::Matchers::CasedString::CasedString(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 9089–9092

```
9090 Инициализирует — : m_caseSensitivity( caseSensitivity ), m_str( adjustString( str ) )
9092 Пустое тело функции.
```

<a id="sym-1780255"></a>

## Catch::Matchers::CasedString::adjustString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9093 · function

```
std::string Catch::Matchers::CasedString::adjustString(std::string const & str) const
```

AST · строки 9093–9097

```
9094 Возвращает m_caseSensitivity == CaseSensitive::No ? toLower( str ) : str
```

<a id="sym-1780256"></a>

## Catch::Matchers::CasedString::caseSensitivitySuffix

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9098 · function

```
StringRef Catch::Matchers::CasedString::caseSensitivitySuffix() const
```

AST · строки 9098–9102

```
9099 Возвращает m_caseSensitivity == CaseSensitive::Yes ? StringRef() : " (case insensitive)"_sr
```

<a id="sym-1780257"></a>

## Catch::Matchers::StringMatcherBase::StringMatcherBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9105 · function

```
Catch::Matchers::StringMatcherBase::StringMatcherBase(StringRef operation,CasedString const & comparator)
```

AST · строки 9105–9108

```
9106 Инициализирует — : m_comparator( comparator ), m_operation( operation )
9107 Пустое тело функции.
```

<a id="sym-1780258"></a>

## Catch::Matchers::StringMatcherBase::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9110 · function

```
std::string Catch::Matchers::StringMatcherBase::describe() const
```

AST · строки 9110–9120

```
9111 Объявляет — std::string description;
9112 Вызывает description.reserve(5 + m_operation.size() + m_comparator.m_str.size() + m_comparator.caseSensitivitySuffix().size())
9114 Обновляет description операцией += с m_operation
9115 Обновляет description операцией += с ": \""
9116 Обновляет description операцией += с m_comparator.m_str
9117 Обновляет description операцией += с '"'
9118 Обновляет description операцией += с m_comparator.caseSensitivitySuffix()
9119 Возвращает description
```

<a id="sym-1780259"></a>

## Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9122 · function

```
Catch::Matchers::StringEqualsMatcher::StringEqualsMatcher(CasedString const & comparator)
```

AST · строки 9122–9122

```
9122 Инициализирует — : StringMatcherBase( "equals"_sr, comparator )
9122 Пустое тело функции.
```

<a id="sym-1780260"></a>

## Catch::Matchers::StringEqualsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9124 · function

```
bool Catch::Matchers::StringEqualsMatcher::match(std::string const & source) const
```

AST · строки 9124–9126

```
9125 Возвращает m_comparator.adjustString( source ) == m_comparator.m_str
```

<a id="sym-1780261"></a>

## Catch::Matchers::StringContainsMatcher::StringContainsMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9129 · function

```
Catch::Matchers::StringContainsMatcher::StringContainsMatcher(CasedString const & comparator)
```

AST · строки 9129–9129

```
9129 Инициализирует — : StringMatcherBase( "contains"_sr, comparator )
9129 Пустое тело функции.
```

<a id="sym-1780262"></a>

## Catch::Matchers::StringContainsMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9131 · function

```
bool Catch::Matchers::StringContainsMatcher::match(std::string const & source) const
```

AST · строки 9131–9133

```
9132 Возвращает contains( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1780263"></a>

## Catch::Matchers::StartsWithMatcher::StartsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9136 · function

```
Catch::Matchers::StartsWithMatcher::StartsWithMatcher(CasedString const & comparator)
```

AST · строки 9136–9136

```
9136 Инициализирует — : StringMatcherBase( "starts with"_sr, comparator )
9136 Пустое тело функции.
```

<a id="sym-1780264"></a>

## Catch::Matchers::StartsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9138 · function

```
bool Catch::Matchers::StartsWithMatcher::match(std::string const & source) const
```

AST · строки 9138–9140

```
9139 Возвращает startsWith( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1780265"></a>

## Catch::Matchers::EndsWithMatcher::EndsWithMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9143 · function

```
Catch::Matchers::EndsWithMatcher::EndsWithMatcher(CasedString const & comparator)
```

AST · строки 9143–9143

```
9143 Инициализирует — : StringMatcherBase( "ends with"_sr, comparator )
9143 Пустое тело функции.
```

<a id="sym-1780266"></a>

## Catch::Matchers::EndsWithMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9145 · function

```
bool Catch::Matchers::EndsWithMatcher::match(std::string const & source) const
```

AST · строки 9145–9147

```
9146 Возвращает endsWith( m_comparator.adjustString( source ), m_comparator.m_str )
```

<a id="sym-1780267"></a>

## Catch::Matchers::RegexMatcher::RegexMatcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9151 · function

```
Catch::Matchers::RegexMatcher::RegexMatcher(std::string regex,CaseSensitive caseSensitivity)
```

AST · строки 9151–9151

```
9151 Инициализирует — : m_regex(CATCH_MOVE(regex)), m_caseSensitivity(caseSensitivity)
9151 Пустое тело функции.
```

<a id="sym-1780268"></a>

## Catch::Matchers::RegexMatcher::match

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9153 · function

```
bool Catch::Matchers::RegexMatcher::match(std::string const & matchee) const
```

AST · строки 9153–9160

```
9154 Объявляет — auto flags = std::regex::ECMAScript;
9155 Если (m_caseSensitivity == CaseSensitive::No)
9156   Обновляет flags операцией |= с std::regex::icase
9158 Объявляет — auto reg = std::regex(m_regex, flags);
9159 Возвращает std::regex_match(matchee, reg)
```

<a id="sym-1780269"></a>

## Catch::Matchers::RegexMatcher::describe

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9162 · function

```
std::string Catch::Matchers::RegexMatcher::describe() const
```

AST · строки 9162–9164

```
9163 Возвращает "matches " + ::Catch::Detail::stringify(m_regex) + ((m_caseSensitivity == CaseSensitive::Yes)? " case sensitively" : " case insensitively")
```

<a id="sym-1780270"></a>

## Catch::Matchers::Equals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9167 · function

```
StringEqualsMatcher Catch::Matchers::Equals(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 9167–9169

```
9168 Возвращает StringEqualsMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1780271"></a>

## Catch::Matchers::ContainsSubstring

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9170 · function

```
StringContainsMatcher Catch::Matchers::ContainsSubstring(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 9170–9172

```
9171 Возвращает StringContainsMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1780272"></a>

## Catch::Matchers::EndsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9173 · function

```
EndsWithMatcher Catch::Matchers::EndsWith(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 9173–9175

```
9174 Возвращает EndsWithMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1780273"></a>

## Catch::Matchers::StartsWith

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9176 · function

```
StartsWithMatcher Catch::Matchers::StartsWith(std::string const & str,CaseSensitive caseSensitivity)
```

AST · строки 9176–9178

```
9177 Возвращает StartsWithMatcher( CasedString( str, caseSensitivity) )
```

<a id="sym-1780274"></a>

## Catch::Matchers::Matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9180 · function

```
RegexMatcher Catch::Matchers::Matches(std::string const & regex,CaseSensitive caseSensitivity)
```

Возвращает результат RegexMatcher с аргументами regex, caseSensitivity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9180–9182

```
9181 Возвращает RegexMatcher(regex, caseSensitivity)
```

<a id="sym-1780275"></a>

## Catch::Matchers::MatcherGenericBase::~MatcherGenericBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9191 · prototype

```
Catch::Matchers::MatcherGenericBase::~MatcherGenericBase()
```

Явное объявление · строки 9191–9191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780276"></a>

## Catch::Matchers::Detail::describe_multi_matcher

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9195 · function

```
std::string Catch::Matchers::Detail::describe_multi_matcher(StringRef combine,std::string const * descriptions_begin,std::string const * descriptions_end)
```

AST · строки 9195–9216

```
9196 Объявляет — std::string description;
9197 Объявляет — std::size_t combined_size = 4;
9198 Цикл — for ( auto desc = descriptions_begin; desc != descriptions_end; ++desc )
9199   Обновляет combined_size операцией += с desc->size()
9201 Обновляет combined_size операцией += с static_cast<size_t>(descriptions_end - descriptions_begin - 1) * combine.size()
9203 Вызывает description.reserve(combined_size)
9205 Обновляет description операцией += с "( "
9206 Объявляет — bool first = true;
9207 Цикл — for( auto desc = descriptions_begin; desc != descriptions_end; ++desc )
9208   Если ( first )
9209     Записывает в first значение false
9210   Иначе
9211     Обновляет description операцией += с combine
9212   Обновляет description операцией += с *desc
9214 Обновляет description операцией += с " )"
9215 Возвращает description
```

<a id="sym-1780277"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9230 · function

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,StringMatcher const & matcher)
```

AST · строки 9230–9234

```
9231 Объявляет — std::string exceptionMessage = Catch::translateActiveException();
9232 Объявляет — MatchExpr<std::string, StringMatcher const&> expr( CATCH_MOVE(exceptionMessage), matcher );
9233 Вызывает handler.handleExpr( expr )
```

<a id="sym-1780278"></a>

## Catch::AutomakeReporter::~AutomakeReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9244 · prototype

```
Catch::AutomakeReporter::~AutomakeReporter()
```

Явное объявление · строки 9244–9244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780279"></a>

## Catch::AutomakeReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9246 · function

```
void Catch::AutomakeReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

AST · строки 9246–9260

```
9248 Операция — m_stream << ":test-result: "
9249 Если ( _testCaseStats.totals.testCases.skipped > 0 )
9250   Операция — m_stream << "SKIP"
9251 Иначе
9251   Если (_testCaseStats.totals.assertions.allPassed())
9252     Операция — m_stream << "PASS"
9253   Иначе
9253     Если (_testCaseStats.totals.assertions.allOk())
9254       Операция — m_stream << "XFAIL"
9255     Иначе
9256       Операция — m_stream << "FAIL"
9258 Операция — m_stream << ' ' << _testCaseStats.testInfo->name << '\n'
9259 Вызывает StreamingReporterBase::testCaseEnded(_testCaseStats)
```

<a id="sym-1780280"></a>

## Catch::AutomakeReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9262 · function

```
void Catch::AutomakeReporter::skipTest(TestCaseInfo const & testInfo)
```

AST · строки 9262–9264

```
9263 Операция — m_stream << ":test-result: SKIP " << testInfo.name << '\n'
```

<a id="sym-1780281"></a>

## Catch::ReporterBase::ReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9274 · function

```
Catch::ReporterBase::ReporterBase(ReporterConfig && config)
```

AST · строки 9274–9280

```
9274 Инициализирует — : IEventListener( config.fullConfig() ), m_wrapped_stream( CATCH_MOVE(config).takeStream() ), m_stream( m_wrapped_stream->stream() ), m_colour( makeColourImpl( config.colourMode(), m_wrapped_stream.get() ) ), m_customOptions( config.customOptions() )
9280 Пустое тело функции.
```

<a id="sym-1780282"></a>

## Catch::ReporterBase::~ReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9282 · prototype

```
Catch::ReporterBase::~ReporterBase()
```

Явное объявление · строки 9282–9282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780283"></a>

## Catch::ReporterBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9284 · function

```
void Catch::ReporterBase::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 9284–9287

```
9286 Вызывает defaultListReporters(m_stream, descriptions, m_config->verbosity())
```

<a id="sym-1780284"></a>

## Catch::ReporterBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9289 · function

```
void Catch::ReporterBase::listListeners(std::vector<ListenerDescription> const & descriptions)
```

Передаёт управление defaultListListeners с аргументами  m_stream, descriptions . Сам вызов записан как отдельная инструкция.

AST · строки 9289–9292

```
9291 Вызывает defaultListListeners( m_stream, descriptions )
```

<a id="sym-1780285"></a>

## Catch::ReporterBase::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9294 · function

```
void Catch::ReporterBase::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 9294–9300

```
9295 Вызывает defaultListTests(m_stream, m_colour.get(), tests, m_config->hasTestFilters(), m_config->verbosity())
```

<a id="sym-1780286"></a>

## Catch::ReporterBase::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9302 · function

```
void Catch::ReporterBase::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 9302–9304

```
9303 Вызывает defaultListTags( m_stream, tags, m_config->hasTestFilters() )
```

<a id="sym-1780287"></a>

## Catch::__anonc48784104b11::AssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9330 · prototype

```
AssertionPrinter & Catch::__anonc48784104b11::AssertionPrinter::operator =(AssertionPrinter const &)
```

Явное объявление · строки 9330–9330

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780288"></a>

## Catch::__anonc48784104b11::AssertionPrinter::AssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9331 · prototype

```
Catch::__anonc48784104b11::AssertionPrinter::AssertionPrinter(AssertionPrinter const &)
```

Явное объявление · строки 9331–9331

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780289"></a>

## Catch::__anonc48784104b11::AssertionPrinter::AssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9332 · function

```
Catch::__anonc48784104b11::AssertionPrinter::AssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,bool _printInfoMessages,ColourImpl * colourImpl_)
```

AST · строки 9332–9339

```
9333 Инициализирует — : stream(_stream) , result(_stats.assertionResult) , messages(_stats.infoMessages) , itMessage(_stats.infoMessages.begin()) , printInfoMessages(_printInfoMessages) , colourImpl(colourImpl_)
9339 Пустое тело функции.
```

<a id="sym-1780290"></a>

## Catch::__anonc48784104b11::AssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9341 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::print()
```

AST · строки 9341–9412

```
9342 Вызывает printSourceInfo()
9344 Записывает в itMessage значение messages.begin()
9346 Выбор ветви — switch (result.getResultType())
9347   Ветка ResultWas::Ok
9348     Вызывает printResultType(Colour::ResultSuccess, compactPassedString)
9349     Вызывает printOriginalExpression()
9350     Вызывает printReconstructedExpression()
9351     Если (!result.hasExpression())
9352       Вызывает printRemainingMessages(Colour::None)
9353     Иначе
9354       Вызывает printRemainingMessages()
9355     Выходит из ближайшего цикла или switch — break;
9356   Ветка ResultWas::ExpressionFailed
9357     Если (result.isOk())
9358       Вызывает printResultType(Colour::ResultSuccess, compactFailedString + " - but was ok"_sr)
9359     Иначе
9360       Вызывает printResultType(Colour::Error, compactFailedString)
9361     Вызывает printOriginalExpression()
9362     Вызывает printReconstructedExpression()
9363     Вызывает printRemainingMessages()
9364     Выходит из ближайшего цикла или switch — break;
9365   Ветка ResultWas::ThrewException
9366     Вызывает printResultType(Colour::Error, compactFailedString)
9367     Вызывает printIssue("unexpected exception with message:")
9368     Вызывает printMessage()
9369     Вызывает printExpressionWas()
9370     Вызывает printRemainingMessages()
9371     Выходит из ближайшего цикла или switch — break;
9372   Ветка ResultWas::FatalErrorCondition
9373     Вызывает printResultType(Colour::Error, compactFailedString)
9374     Вызывает printIssue("fatal error condition with message:")
9375     Вызывает printMessage()
9376     Вызывает printExpressionWas()
9377     Вызывает printRemainingMessages()
9378     Выходит из ближайшего цикла или switch — break;
9379   Ветка ResultWas::DidntThrowException
9380     Вызывает printResultType(Colour::Error, compactFailedString)
9381     Вызывает printIssue("expected exception, got none")
9382     Вызывает printExpressionWas()
9383     Вызывает printRemainingMessages()
9384     Выходит из ближайшего цикла или switch — break;
9385   Ветка ResultWas::Info
9386     Вызывает printResultType(Colour::None, "info"_sr)
9387     Вызывает printMessage()
9388     Вызывает printRemainingMessages()
9389     Выходит из ближайшего цикла или switch — break;
9390   Ветка ResultWas::Warning
9391     Вызывает printResultType(Colour::None, "warning"_sr)
9392     Вызывает printMessage()
9393     Вызывает printRemainingMessages()
9394     Выходит из ближайшего цикла или switch — break;
9395   Ветка ResultWas::ExplicitFailure
9396     Вызывает printResultType(Colour::Error, compactFailedString)
9397     Вызывает printIssue("explicitly")
9398     Вызывает printRemainingMessages(Colour::None)
9399     Выходит из ближайшего цикла или switch — break;
9400   Ветка ResultWas::ExplicitSkip
9401     Вызывает printResultType(Colour::Skip, "skipped"_sr)
9402     Вызывает printMessage()
9403     Вызывает printRemainingMessages()
9404     Выходит из ближайшего цикла или switch — break;
9406   Ветка ResultWas::Unknown
9407   Ветка ResultWas::FailureBit
9408   Ветка ResultWas::Exception
9409     Вызывает printResultType(Colour::Error, "** internal error **")
9410     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1780291"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9415 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printSourceInfo() const
```

AST · строки 9415–9418

```
9416 Операция — stream << colourImpl->guardColour( Colour::FileName ) << result.getSourceInfo() << ':'
```

<a id="sym-1780292"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9420 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printResultType(Colour::Code colour,StringRef passOrFail) const
```

AST · строки 9420–9425

```
9421 Если (!passOrFail.empty())
9422   Операция — stream << colourImpl->guardColour(colour) << ' ' << passOrFail
9423   Операция — stream << ':'
```

<a id="sym-1780293"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printIssue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9427 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printIssue(char const * issue) const
```

AST · строки 9427–9429

```
9428 Операция — stream << ' ' << issue
```

<a id="sym-1780294"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printExpressionWas

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9431 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printExpressionWas()
```

AST · строки 9431–9439

```
9432 Если (result.hasExpression())
9433   Операция — stream << ';'
9435   Операция — stream << colourImpl->guardColour(compactDimColour) << " expression was:"
9437   Вызывает printOriginalExpression()
```

<a id="sym-1780295"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9441 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printOriginalExpression() const
```

AST · строки 9441–9445

```
9442 Если (result.hasExpression())
9443   Операция — stream << ' ' << result.getExpression()
```

<a id="sym-1780296"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9447 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printReconstructedExpression() const
```

AST · строки 9447–9452

```
9448 Если (result.hasExpandedExpression())
9449   Операция — stream << colourImpl->guardColour(compactDimColour) << " for: "
9450   Операция — stream << result.getExpandedExpression()
```

<a id="sym-1780297"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9454 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printMessage()
```

AST · строки 9454–9459

```
9455 Если (itMessage != messages.end())
9456   Операция — stream << " '" << itMessage->message << '\''
9457   Операция — ++itMessage
```

<a id="sym-1780298"></a>

## Catch::__anonc48784104b11::AssertionPrinter::printRemainingMessages

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9461 · function

```
void Catch::__anonc48784104b11::AssertionPrinter::printRemainingMessages(Colour::Code colour=compactDimColour)
```

AST · строки 9461–9482

```
9462 Если (itMessage == messages.end())
9463   Завершает вызов без значения
9465 Объявляет — const auto itEnd = messages.cend();
9466 Объявляет — const auto N = static_cast<std::size_t>(itEnd - itMessage);
9468 Операция — stream << colourImpl->guardColour( colour ) << " with " << pluralise( N, "message"_sr ) << ':'
9471 Цикл с условием — while (itMessage != itEnd)
9473   Если (printInfoMessages || itMessage->type != ResultWas::Info)
9474     Вызывает printMessage()
9475     Если (itMessage != itEnd)
9476       Операция — stream << colourImpl->guardColour(compactDimColour) << " and"
9478     Переходит к следующей итерации — continue;
9480   Операция — ++itMessage
```

<a id="sym-1780299"></a>

## Catch::CompactReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9495 · function

```
std::string Catch::CompactReporter::getDescription()
```

AST · строки 9495–9497

```
9496 Возвращает "Reports test results on a single line, suitable for IDEs"
```

<a id="sym-1780300"></a>

## Catch::CompactReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9499 · function

```
void Catch::CompactReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 9499–9501

```
9500 Операция — m_stream << "No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1780301"></a>

## Catch::CompactReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9503 · function

```
void Catch::CompactReporter::testRunStarting(TestRunInfo const &)
```

AST · строки 9503–9512

```
9504 Если ( m_config->testSpec().hasFilters() )
9505   Операция — m_stream << m_colour->guardColour( Colour::BrightYellow ) << "Filters: " << m_config->testSpec() << '\n'
9510 Операция — m_stream << "RNG seed: " << getSeed() << '\n' << std::flush
```

<a id="sym-1780302"></a>

## Catch::CompactReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9514 · function

```
void Catch::CompactReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 9514–9530

```
9515 Объявляет — AssertionResult const& result = _assertionStats.assertionResult;
9517 Объявляет — bool printInfoMessages = true;
9520 Если ( !m_config->includeSuccessfulResults() && result.isOk() )
9521   Если ( result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip )
9522     Завершает вызов без значения
9523   Записывает в printInfoMessages значение false
9526 Объявляет — AssertionPrinter printer( m_stream, _assertionStats, printInfoMessages, m_colour.get() );
9527 Вызывает printer.print()
9529 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1780303"></a>

## Catch::CompactReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9532 · function

```
void Catch::CompactReporter::sectionEnded(SectionStats const & _sectionStats)
```

AST · строки 9532–9537

```
9533 Объявляет — double dur = _sectionStats.durationInSeconds;
9534 Если ( shouldShowDuration( *m_config, dur ) )
9535   Операция — m_stream << getFormattedDuration( dur ) << " s: " << _sectionStats.sectionInfo.name << '\n' << std::flush
```

<a id="sym-1780304"></a>

## Catch::CompactReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9539 · function

```
void Catch::CompactReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 9539–9543

```
9540 Вызывает printTestRunTotals( m_stream, *m_colour, _testRunStats.totals )
9541 Операция — m_stream << "\n\n" << std::flush
9542 Вызывает StreamingReporterBase::testRunEnded( _testRunStats )
```

<a id="sym-1780305"></a>

## Catch::CompactReporter::~CompactReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9545 · prototype

```
Catch::CompactReporter::~CompactReporter()
```

Явное объявление · строки 9545–9545

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780306"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9575 · prototype

```
ConsoleAssertionPrinter & Catch::__anonc48784104c11::ConsoleAssertionPrinter::operator =(ConsoleAssertionPrinter const &)
```

Явное объявление · строки 9575–9575

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780307"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::ConsoleAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9576 · prototype

```
Catch::__anonc48784104c11::ConsoleAssertionPrinter::ConsoleAssertionPrinter(ConsoleAssertionPrinter const &)
```

Явное объявление · строки 9576–9576

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780308"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::ConsoleAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9577 · function

```
Catch::__anonc48784104c11::ConsoleAssertionPrinter::ConsoleAssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,ColourImpl * colourImpl_,bool _printInfoMessages)
```

AST · строки 9577–9663

```
9578 Инициализирует — : stream(_stream), stats(_stats), result(_stats.assertionResult), colour(Colour::None), messages(_stats.infoMessages), colourImpl(colourImpl_), printInfoMessages(_printInfoMessages)
9585 Выбор ветви — switch (result.getResultType())
9586   Ветка ResultWas::Ok
9587     Записывает в colour значение Colour::Success
9588     Записывает в passOrFail значение "PASSED"_sr
9590     Если (messages.size() == 1)
9591       Записывает в messageLabel значение "with message"_sr
9592     Если (messages.size() > 1)
9593       Записывает в messageLabel значение "with messages"_sr
9594     Выходит из ближайшего цикла или switch — break;
9595   Ветка ResultWas::ExpressionFailed
9596     Если (result.isOk())
9597       Записывает в colour значение Colour::Success
9598       Записывает в passOrFail значение "FAILED - but was ok"_sr
9599     Иначе
9600       Записывает в colour значение Colour::Error
9601       Записывает в passOrFail значение "FAILED"_sr
9603     Если (messages.size() == 1)
9604       Записывает в messageLabel значение "with message"_sr
9605     Если (messages.size() > 1)
9606       Записывает в messageLabel значение "with messages"_sr
9607     Выходит из ближайшего цикла или switch — break;
9608   Ветка ResultWas::ThrewException
9609     Записывает в colour значение Colour::Error
9610     Записывает в passOrFail значение "FAILED"_sr
9612     Выбор ветви — switch (messages.size())
9612       Ветка 0
9613         Записывает в messageLabel значение "due to unexpected exception with "_sr
9614         Выходит из ближайшего цикла или switch — break;
9615       Ветка 1
9616         Записывает в messageLabel значение "due to unexpected exception with message"_sr
9617         Выходит из ближайшего цикла или switch — break;
9618       Ветка default
9619         Записывает в messageLabel значение "due to unexpected exception with messages"_sr
9620         Выходит из ближайшего цикла или switch — break;
9622     Выходит из ближайшего цикла или switch — break;
9623   Ветка ResultWas::FatalErrorCondition
9624     Записывает в colour значение Colour::Error
9625     Записывает в passOrFail значение "FAILED"_sr
9626     Записывает в messageLabel значение "due to a fatal error condition"_sr
9627     Выходит из ближайшего цикла или switch — break;
9628   Ветка ResultWas::DidntThrowException
9629     Записывает в colour значение Colour::Error
9630     Записывает в passOrFail значение "FAILED"_sr
9631     Записывает в messageLabel значение "because no exception was thrown where one was expected"_sr
9632     Выходит из ближайшего цикла или switch — break;
9633   Ветка ResultWas::Info
9634     Записывает в messageLabel значение "info"_sr
9635     Выходит из ближайшего цикла или switch — break;
9636   Ветка ResultWas::Warning
9637     Записывает в messageLabel значение "warning"_sr
9638     Выходит из ближайшего цикла или switch — break;
9639   Ветка ResultWas::ExplicitFailure
9640     Записывает в passOrFail значение "FAILED"_sr
9641     Записывает в colour значение Colour::Error
9642     Если (messages.size() == 1)
9643       Записывает в messageLabel значение "explicitly with message"_sr
9644     Если (messages.size() > 1)
9645       Записывает в messageLabel значение "explicitly with messages"_sr
9646     Выходит из ближайшего цикла или switch — break;
9647   Ветка ResultWas::ExplicitSkip
9648     Записывает в colour значение Colour::Skip
9649     Записывает в passOrFail значение "SKIPPED"_sr
9650     Если (messages.size() == 1)
9651       Записывает в messageLabel значение "explicitly with message"_sr
9652     Если (messages.size() > 1)
9653       Записывает в messageLabel значение "explicitly with messages"_sr
9654     Выходит из ближайшего цикла или switch — break;
9656   Ветка ResultWas::Unknown
9657   Ветка ResultWas::FailureBit
9658   Ветка ResultWas::Exception
9659     Записывает в passOrFail значение "** internal error **"_sr
9660     Записывает в colour значение Colour::Error
9661     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1780309"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9665 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::print() const
```

AST · строки 9665–9675

```
9666 Вызывает printSourceInfo()
9667 Если (stats.totals.assertions.total() > 0)
9668   Вызывает printResultType()
9669   Вызывает printOriginalExpression()
9670   Вызывает printReconstructedExpression()
9671 Иначе
9672   Операция — stream << '\n'
9674 Вызывает printMessage()
```

<a id="sym-1780310"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9678 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::printResultType() const
```

AST · строки 9678–9682

```
9679 Если (!passOrFail.empty())
9680   Операция — stream << colourImpl->guardColour(colour) << passOrFail << ":\n"
```

<a id="sym-1780311"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9683 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::printOriginalExpression() const
```

AST · строки 9683–9688

```
9684 Если (result.hasExpression())
9685   Операция — stream << colourImpl->guardColour( Colour::OriginalExpression ) << "  " << result.getExpressionInMacro() << '\n'
```

<a id="sym-1780312"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9689 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::printReconstructedExpression() const
```

AST · строки 9689–9697

```
9690 Если (result.hasExpandedExpression())
9691   Операция — stream << "with expansion:\n"
9692   Операция — stream << colourImpl->guardColour( Colour::ReconstructedExpression ) << TextFlow::Column( result.getExpandedExpression() ) .indent( 2 ) << '\n'
```

<a id="sym-1780313"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9698 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::printMessage() const
```

AST · строки 9698–9706

```
9699 Если (!messageLabel.empty())
9700   Операция — stream << messageLabel << ':' << '\n'
9701 Перебор — for (auto const& msg : messages)
9703   Если (printInfoMessages || msg.type != ResultWas::Info)
9704     Операция — stream << TextFlow::Column(msg.message).indent(2) << '\n'
```

<a id="sym-1780314"></a>

## Catch::__anonc48784104c11::ConsoleAssertionPrinter::printSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9707 · function

```
void Catch::__anonc48784104c11::ConsoleAssertionPrinter::printSourceInfo() const
```

AST · строки 9707–9710

```
9708 Операция — stream << colourImpl->guardColour( Colour::FileName ) << result.getSourceInfo() << ": "
```

<a id="sym-1780315"></a>

## Catch::__anonc48784104c11::makeRatio

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9723 · function

```
std::size_t Catch::__anonc48784104c11::makeRatio(std::uint64_t number,std::uint64_t total)
```

AST · строки 9723–9726

```
9724 Объявляет — const auto ratio = total > 0 ? CATCH_CONFIG_CONSOLE_WIDTH * number / total : 0;
9725 Возвращает (ratio == 0 && number > 0) ? 1 : static_cast<std::size_t>(ratio)
```

<a id="sym-1780316"></a>

## Catch::__anonc48784104c11::findMax

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9729 · function

```
std::size_t & Catch::__anonc48784104c11::findMax(std::size_t & i,std::size_t & j,std::size_t & k,std::size_t & l)
```

AST · строки 9729–9738

```
9730 Если (i > j && i > k && i > l)
9731   Возвращает i
9732 Иначе
9732   Если (j > k && j > l)
9733     Возвращает j
9734   Иначе
9734     Если (k > l)
9735       Возвращает k
9736     Иначе
9737       Возвращает l
```

<a id="sym-1780317"></a>

## Catch::__anonc48784104c11::Duration::Duration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9762 · function

```
Catch::__anonc48784104c11::Duration::Duration(double inNanoseconds,Unit units=Unit::Auto)
```

AST · строки 9762–9778

```
9763 Инициализирует — : m_inNanoseconds(inNanoseconds), m_units(units)
9765 Если (m_units == Unit::Auto)
9766   Если (m_inNanoseconds < s_nanosecondsInAMicrosecond)
9767     Записывает в m_units значение Unit::Nanoseconds
9768   Иначе
9768     Если (m_inNanoseconds < s_nanosecondsInAMillisecond)
9769       Записывает в m_units значение Unit::Microseconds
9770     Иначе
9770       Если (m_inNanoseconds < s_nanosecondsInASecond)
9771         Записывает в m_units значение Unit::Milliseconds
9772       Иначе
9772         Если (m_inNanoseconds < s_nanosecondsInAMinute)
9773           Записывает в m_units значение Unit::Seconds
9774         Иначе
9775           Записывает в m_units значение Unit::Minutes
```

<a id="sym-1780318"></a>

## Catch::__anonc48784104c11::Duration::value

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9780 · function

```
double Catch::__anonc48784104c11::Duration::value() const
```

AST · строки 9780–9793

```
9781 Выбор ветви — switch (m_units)
9782   Ветка Unit::Microseconds
9783     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMicrosecond)
9784   Ветка Unit::Milliseconds
9785     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMillisecond)
9786   Ветка Unit::Seconds
9787     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInASecond)
9788   Ветка Unit::Minutes
9789     Возвращает m_inNanoseconds / static_cast<double>(s_nanosecondsInAMinute)
9790   Ветка default
9791     Возвращает m_inNanoseconds
```

<a id="sym-1780319"></a>

## Catch::__anonc48784104c11::Duration::unitsAsString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9794 · function

```
StringRef Catch::__anonc48784104c11::Duration::unitsAsString() const
```

AST · строки 9794–9810

```
9795 Выбор ветви — switch (m_units)
9796   Ветка Unit::Nanoseconds
9797     Возвращает "ns"_sr
9798   Ветка Unit::Microseconds
9799     Возвращает "us"_sr
9800   Ветка Unit::Milliseconds
9801     Возвращает "ms"_sr
9802   Ветка Unit::Seconds
9803     Возвращает "s"_sr
9804   Ветка Unit::Minutes
9805     Возвращает "m"_sr
9806   Ветка default
9807     Возвращает "** internal error **"_sr
```

<a id="sym-1780320"></a>

## Catch::__anonc48784104c11::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9811 · function

```
std::ostream & Catch::__anonc48784104c11::operator <<(std::ostream & os,Duration const & duration)
```

AST · строки 9811–9813

```
9812 Возвращает os << duration.value() << ' ' << duration.unitsAsString()
```

<a id="sym-1780321"></a>

## Catch::TablePrinter::TablePrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9836 · function

```
Catch::TablePrinter::TablePrinter(std::ostream & os,std::vector<ColumnInfo> columnInfos)
```

AST · строки 9836–9838

```
9837 Инициализирует — : m_os( os ), m_columnInfos( CATCH_MOVE( columnInfos ) )
9838 Пустое тело функции.
```

<a id="sym-1780322"></a>

## Catch::TablePrinter::columnInfos

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9840 · function

```
std::vector<ColumnInfo> const & Catch::TablePrinter::columnInfos() const
```

AST · строки 9840–9842

```
9841 Возвращает m_columnInfos
```

<a id="sym-1780323"></a>

## Catch::TablePrinter::open

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9844 · function

```
void Catch::TablePrinter::open()
```

AST · строки 9844–9859

```
9845 Если (!m_isOpen)
9846   Записывает в m_isOpen значение true
9847   Операция — *this << RowBreak()
9849   Объявляет — TextFlow::Columns headerCols;
9850   Перебор — for (auto const& info : m_columnInfos)
9851     Вызывает assert(info.width > 2)
9852     Обновляет headerCols операцией += с TextFlow::Column(info.name).width(info.width - 2)
9853     Обновляет headerCols операцией += с TextFlow::Spacer( 2 )
9855   Операция — m_os << headerCols << '\n'
9857   Операция — m_os << lineOfChars('-') << '\n'
```

<a id="sym-1780324"></a>

## Catch::TablePrinter::close

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9860 · function

```
void Catch::TablePrinter::close()
```

AST · строки 9860–9866

```
9861 Если (m_isOpen)
9862   Операция — *this << RowBreak()
9863   Операция — m_os << '\n' << std::flush
9864   Записывает в m_isOpen значение false
```

<a id="sym-1780325"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9869 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,T const & value)
```

Границы Ctags · строки 9869–9872

```
9870 Операция — tp.m_oss << value
9871 Возвращает tp
```

<a id="sym-1780326"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9874 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,ColumnBreak)
```

Границы Ctags · строки 9874–9894

```
9875 Объявляет — auto colStr = tp.m_oss.str();
9876 Объявляет — const auto strSize = colStr.size();
9877 Вызывает tp.m_oss.str("")
9878 Вызывает tp.open()
9879 Если (tp.m_currentColumn == static_cast<int>(tp.m_columnInfos.size() - 1))
9880   Записывает в tp.m_currentColumn значение -1
9881   Операция — tp.m_os << '\n'
9883 Операция — tp.m_currentColumn++
9885 Объявляет — auto colInfo = tp.m_columnInfos[tp.m_currentColumn];
9886 Объявляет — auto padding = (strSize + 1 < colInfo.width) ? std::string(colInfo.width - (strSize + 1), ' ') : std::string();
9889 Если (colInfo.justification == Justification::Left)
9890   Операция — tp.m_os << colStr << padding << ' '
9891 Иначе
9892   Операция — tp.m_os << padding << colStr << ' '
9893 Возвращает tp
```

<a id="sym-1780327"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9896 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,RowBreak)
```

Границы Ctags · строки 9896–9902

```
9897 Если (tp.m_currentColumn > 0)
9898   Операция — tp.m_os << '\n'
9899   Записывает в tp.m_currentColumn значение -1
9901 Возвращает tp
```

<a id="sym-1780328"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9904 · function

```
TablePrinter & Catch::operator <<(TablePrinter & tp,OutputFlush)
```

Границы Ctags · строки 9904–9907

```
9905 Операция — tp.m_os << std::flush
9906 Возвращает tp
```

<a id="sym-1780329"></a>

## Catch::__anonc48784104d02

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9913 · function

```
std::vector<ColumnInfo> Catch::__anonc48784104d02()
```

Лямбда AST · строки 9913–9932

```
9913 Захват лямбды — [&config]
9914 Если (config.fullConfig()->benchmarkNoAnalysis())
9916   Возвращает { { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "     samples", 14, Justification::Right }, { "  iterations", 14, Justification::Right }, { "        mean", 14, Justification::Right } }
9923 Иначе
9925   Возвращает { { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "samples      mean       std dev", 14, Justification::Right }, { "iterations   low mean   low std dev", 14, Justification::Right }, { "est run time high mean  high std dev", 14, Justification::Right } }
```

<a id="sym-1780330"></a>

## Catch::ConsoleReporter::ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9910 · function

```
Catch::ConsoleReporter::ConsoleReporter(ReporterConfig && config)
```

AST · строки 9910–9934

```
9910 Инициализирует — : StreamingReporterBase( CATCH_MOVE( config ) ), m_tablePrinter(Detail::make_unique<TablePrinter>(m_stream, [&config]() -> std::vector<ColumnInfo> { if (config.fullConfig()->benchmarkNoAnalysis()) { return{ { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "     samples", 14, Justification::Right }, { "  iterations", 14, Justification::Right }, { "        mean", 14, Justification::Right } }; } else { return{ { "benchmark name", CATCH_CONFIG_CONSOLE_WIDTH - 43, Justification::Left }, { "samples      mean       std dev", 14, Justification::Right }, { "iterations   low mean   low std dev", 14, Justification::Right }, { "est run time high mean  high std dev", 14, Justification::Right } }; } }()))
9933 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1780331"></a>

## Catch::ConsoleReporter::~ConsoleReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9936 · prototype

```
Catch::ConsoleReporter::~ConsoleReporter()
```

Явное объявление · строки 9936–9936

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780332"></a>

## Catch::ConsoleReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9938 · function

```
std::string Catch::ConsoleReporter::getDescription()
```

AST · строки 9938–9940

```
9939 Возвращает "Reports test results as plain lines of text"
```

<a id="sym-1780333"></a>

## Catch::ConsoleReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9942 · function

```
void Catch::ConsoleReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 9942–9944

```
9943 Операция — m_stream << "No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1780334"></a>

## Catch::ConsoleReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9946 · function

```
void Catch::ConsoleReporter::reportInvalidTestSpec(StringRef arg)
```

AST · строки 9946–9948

```
9947 Операция — m_stream << "Invalid Filter: " << arg << '\n'
```

<a id="sym-1780335"></a>

## Catch::ConsoleReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9950 · function

```
void Catch::ConsoleReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 9950–9965

```
9951 Объявляет — AssertionResult const& result = _assertionStats.assertionResult;
9953 Объявляет — bool includeResults = m_config->includeSuccessfulResults() || !result.isOk();
9957 Если (!includeResults && result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip)
9958   Завершает вызов без значения
9960 Вызывает lazyPrint()
9962 Объявляет — ConsoleAssertionPrinter printer(m_stream, _assertionStats, m_colour.get(), includeResults);
9963 Вызывает printer.print()
9964 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1780336"></a>

## Catch::ConsoleReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9967 · function

```
void Catch::ConsoleReporter::sectionStarting(SectionInfo const & _sectionInfo)
```

AST · строки 9967–9971

```
9968 Вызывает m_tablePrinter->close()
9969 Записывает в m_headerPrinted значение false
9970 Вызывает StreamingReporterBase::sectionStarting(_sectionInfo)
```

<a id="sym-1780337"></a>

## Catch::ConsoleReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9972 · function

```
void Catch::ConsoleReporter::sectionEnded(SectionStats const & _sectionStats)
```

AST · строки 9972–9992

```
9973 Вызывает m_tablePrinter->close()
9974 Если (_sectionStats.missingAssertions)
9975   Вызывает lazyPrint()
9976   Объявляет — auto guard = m_colour->guardColour( Colour::ResultError ).engage( m_stream );
9978   Если (m_sectionStack.size() > 1)
9979     Операция — m_stream << "\nNo assertions in section"
9980   Иначе
9981     Операция — m_stream << "\nNo assertions in test case"
9982   Операция — m_stream << " '" << _sectionStats.sectionInfo.name << "'\n\n" << std::flush
9984 Объявляет — double dur = _sectionStats.durationInSeconds;
9985 Если (shouldShowDuration(*m_config, dur))
9986   Операция — m_stream << getFormattedDuration(dur) << " s: " << _sectionStats.sectionInfo.name << '\n' << std::flush
9988 Если (m_headerPrinted)
9989   Записывает в m_headerPrinted значение false
9991 Вызывает StreamingReporterBase::sectionEnded(_sectionStats)
```

<a id="sym-1780338"></a>

## Catch::ConsoleReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 9994 · function

```
void Catch::ConsoleReporter::benchmarkPreparing(StringRef name)
```

AST · строки 9994–10009

```
9995 Вызывает lazyPrintWithoutClosingBenchmarkTable()
9997 Объявляет — auto nameCol = TextFlow::Column( static_cast<std::string>( name ) ) .width( m_tablePrinter->columnInfos()[0].width - 2 );
10000 Объявляет — bool firstLine = true;
10001 Перебор — for (auto line : nameCol)
10002   Если (!firstLine)
10003     Операция — (*m_tablePrinter) << ColumnBreak() << ColumnBreak() << ColumnBreak()
10004   Иначе
10005     Записывает в firstLine значение false
10007   Операция — (*m_tablePrinter) << line << ColumnBreak()
```

<a id="sym-1780339"></a>

## Catch::ConsoleReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10011 · function

```
void Catch::ConsoleReporter::benchmarkStarting(BenchmarkInfo const & info)
```

AST · строки 10011–10019

```
10012 Операция — (*m_tablePrinter) << info.samples << ColumnBreak() << info.iterations << ColumnBreak()
10014 Если ( !m_config->benchmarkNoAnalysis() )
10015   Операция — ( *m_tablePrinter ) << Duration( info.estimatedDuration ) << ColumnBreak()
10018 Операция — ( *m_tablePrinter ) << OutputFlush{}
```

<a id="sym-1780340"></a>

## Catch::ConsoleReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10020 · function

```
void Catch::ConsoleReporter::benchmarkEnded(BenchmarkStats<> const & stats)
```

AST · строки 10020–10035

```
10021 Если (m_config->benchmarkNoAnalysis())
10023   Операция — (*m_tablePrinter) << Duration(stats.mean.point.count()) << ColumnBreak()
10025 Иначе
10027   Операция — (*m_tablePrinter) << ColumnBreak() << Duration(stats.mean.point.count()) << ColumnBreak() << Duration(stats.mean.lower_bound.count()) << ColumnBreak() << Duration(stats.mean.upper_bound.count()) << ColumnBreak() << ColumnBreak() << Duration(stats.standardDeviation.point.count()) << ColumnBreak() << Duration(stats.standardDeviation.lower_bound.count()) << ColumnBreak() << Duration(stats.standardDeviation.upper_bound.count()) << ColumnBreak() << ColumnBreak() << ColumnBreak() << ColumnBreak() << ColumnBreak()
```

<a id="sym-1780341"></a>

## Catch::ConsoleReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10037 · function

```
void Catch::ConsoleReporter::benchmarkFailed(StringRef error)
```

AST · строки 10037–10042

```
10038 Объявляет — auto guard = m_colour->guardColour( Colour::Red ).engage( m_stream );
10039 Операция — (*m_tablePrinter) << "Benchmark failed (" << error << ')' << ColumnBreak() << RowBreak()
```

<a id="sym-1780342"></a>

## Catch::ConsoleReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10044 · function

```
void Catch::ConsoleReporter::testCaseEnded(TestCaseStats const & _testCaseStats)
```

AST · строки 10044–10048

```
10045 Вызывает m_tablePrinter->close()
10046 Вызывает StreamingReporterBase::testCaseEnded(_testCaseStats)
10047 Записывает в m_headerPrinted значение false
```

<a id="sym-1780343"></a>

## Catch::ConsoleReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10049 · function

```
void Catch::ConsoleReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 10049–10054

```
10050 Вызывает printTotalsDivider(_testRunStats.totals)
10051 Вызывает printTestRunTotals( m_stream, *m_colour, _testRunStats.totals )
10052 Операция — m_stream << '\n' << std::flush
10053 Вызывает StreamingReporterBase::testRunEnded(_testRunStats)
```

<a id="sym-1780344"></a>

## Catch::ConsoleReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10055 · function

```
void Catch::ConsoleReporter::testRunStarting(TestRunInfo const & _testRunInfo)
```

AST · строки 10055–10063

```
10056 Вызывает StreamingReporterBase::testRunStarting(_testRunInfo)
10057 Если ( m_config->testSpec().hasFilters() )
10058   Операция — m_stream << m_colour->guardColour( Colour::BrightYellow ) << "Filters: " << m_config->testSpec() << '\n'
10061 Операция — m_stream << "Randomness seeded to: " << getSeed() << '\n' << std::flush
```

<a id="sym-1780345"></a>

## Catch::ConsoleReporter::lazyPrint

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10065 · function

```
void Catch::ConsoleReporter::lazyPrint()
```

AST · строки 10065–10069

```
10067 Вызывает m_tablePrinter->close()
10068 Вызывает lazyPrintWithoutClosingBenchmarkTable()
```

<a id="sym-1780346"></a>

## Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10071 · function

```
void Catch::ConsoleReporter::lazyPrintWithoutClosingBenchmarkTable()
```

AST · строки 10071–10080

```
10073 Если ( !m_testRunInfoPrinted )
10074   Вызывает lazyPrintRunInfo()
10076 Если (!m_headerPrinted)
10077   Вызывает printTestCaseAndSectionHeader()
10078   Записывает в m_headerPrinted значение true
```

<a id="sym-1780347"></a>

## Catch::ConsoleReporter::lazyPrintRunInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10081 · function

```
void Catch::ConsoleReporter::lazyPrintRunInfo()
```

AST · строки 10081–10090

```
10082 Операция — m_stream << '\n' << lineOfChars( '~' ) << '\n' << m_colour->guardColour( Colour::SecondaryText ) << currentTestRunInfo.name << " is a Catch2 v" << libraryVersion() << " host application.\n" << "Run with -? for options\n\n"
10089 Записывает в m_testRunInfoPrinted значение true
```

<a id="sym-1780348"></a>

## Catch::ConsoleReporter::printTestCaseAndSectionHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10091 · function

```
void Catch::ConsoleReporter::printTestCaseAndSectionHeader()
```

AST · строки 10091–10112

```
10092 Вызывает assert(!m_sectionStack.empty())
10093 Вызывает printOpenHeader(currentTestCaseInfo->name)
10095 Если (m_sectionStack.size() > 1)
10096   Объявляет — auto guard = m_colour->guardColour( Colour::Headers ).engage( m_stream );
10098   Объявляет — auto it = m_sectionStack.begin() + 1, // Skip first section (test case) itEnd = m_sectionStack.end();
10101   Цикл — for (; it != itEnd; ++it)
10102     Вызывает printHeaderString(it->name, 2)
10105 Объявляет — SourceLineInfo lineInfo = m_sectionStack.back().lineInfo;
10108 Операция — m_stream << lineOfChars( '-' ) << '\n' << m_colour->guardColour( Colour::FileName ) << lineInfo << '\n' << lineOfChars( '.' ) << "\n\n" << std::flush
```

<a id="sym-1780349"></a>

## Catch::ConsoleReporter::printClosedHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10114 · function

```
void Catch::ConsoleReporter::printClosedHeader(std::string const & _name)
```

AST · строки 10114–10117

```
10115 Вызывает printOpenHeader(_name)
10116 Операция — m_stream << lineOfChars('.') << '\n'
```

<a id="sym-1780350"></a>

## Catch::ConsoleReporter::printOpenHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10118 · function

```
void Catch::ConsoleReporter::printOpenHeader(std::string const & _name)
```

AST · строки 10118–10124

```
10119 Операция — m_stream << lineOfChars('-') << '\n'
10121 Объявляет — auto guard = m_colour->guardColour( Colour::Headers ).engage( m_stream );
10122 Вызывает printHeaderString(_name)
```

<a id="sym-1780351"></a>

## Catch::ConsoleReporter::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10126 · function

```
void Catch::ConsoleReporter::printHeaderString(std::string const & _string,std::size_t indent)
```

AST · строки 10126–10157

```
10147 Объявляет — std::size_t idx = _string.find( ": " );
10148 Если ( idx != std::string::npos && idx < CATCH_CONFIG_CONSOLE_WIDTH / 4 )
10149   Обновляет idx операцией += с 2
10150 Иначе
10151   Записывает в idx значение 0
10153 Операция — m_stream << TextFlow::Column( _string ) .indent( indent + idx ) .initialIndent( indent ) << '\n'
```

<a id="sym-1780352"></a>

## Catch::ConsoleReporter::printTotalsDivider

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10159 · function

```
void Catch::ConsoleReporter::printTotalsDivider(Totals const & totals)
```

AST · строки 10159–10188

```
10160 Если (totals.testCases.total() > 0)
10161   Объявляет — std::size_t failedRatio = makeRatio(totals.testCases.failed, totals.testCases.total());
10162   Объявляет — std::size_t failedButOkRatio = makeRatio(totals.testCases.failedButOk, totals.testCases.total());
10163   Объявляет — std::size_t passedRatio = makeRatio(totals.testCases.passed, totals.testCases.total());
10164   Объявляет — std::size_t skippedRatio = makeRatio(totals.testCases.skipped, totals.testCases.total());
10165   Цикл с условием — while (failedRatio + failedButOkRatio + passedRatio + skippedRatio < CATCH_CONFIG_CONSOLE_WIDTH - 1)
10166     Операция — findMax(failedRatio, failedButOkRatio, passedRatio, skippedRatio)++
10167   Цикл с условием — while (failedRatio + failedButOkRatio + passedRatio > CATCH_CONFIG_CONSOLE_WIDTH - 1)
10168     Операция — findMax(failedRatio, failedButOkRatio, passedRatio, skippedRatio)--
10170   Операция — m_stream << m_colour->guardColour( Colour::Error ) << std::string( failedRatio, '=' ) << m_colour->guardColour( Colour::ResultExpectedFailure ) << std::string( failedButOkRatio, '=' )
10174   Если ( totals.testCases.allPassed() )
10175     Операция — m_stream << m_colour->guardColour( Colour::ResultSuccess ) << std::string( passedRatio, '=' )
10177   Иначе
10178     Операция — m_stream << m_colour->guardColour( Colour::Success ) << std::string( passedRatio, '=' )
10181   Операция — m_stream << m_colour->guardColour( Colour::Skip ) << std::string( skippedRatio, '=' )
10183 Иначе
10184   Операция — m_stream << m_colour->guardColour( Colour::Warning ) << std::string( CATCH_CONFIG_CONSOLE_WIDTH - 1, '=' )
10187 Операция — m_stream << '\n'
```

<a id="sym-1780353"></a>

## Catch::__anonc48784104e11::BySectionInfo::BySectionInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10209 · function

```
Catch::__anonc48784104e11::BySectionInfo::BySectionInfo(SectionInfo const & other)
```

AST · строки 10209–10209

```
10209 Инициализирует — : m_other( other )
10209 Пустое тело функции.
```

<a id="sym-1780354"></a>

## Catch::__anonc48784104e11::BySectionInfo::BySectionInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10210 · prototype

```
Catch::__anonc48784104e11::BySectionInfo::BySectionInfo(BySectionInfo const & other)
```

Явное объявление · строки 10210–10210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780355"></a>

## Catch::__anonc48784104e11::BySectionInfo::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10211 · function

```
bool Catch::__anonc48784104e11::BySectionInfo::operator ()(Detail::unique_ptr<CumulativeReporterBase::SectionNode> const & node) const
```

AST · строки 10211–10217

```
10214 Возвращает ( ( node->stats.sectionInfo.name == m_other.name ) && ( node->stats.sectionInfo.lineInfo == m_other.lineInfo ) )
```

<a id="sym-1780356"></a>

## Catch::__anonc48784104e11::BySectionInfo::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10218 · prototype

```
void Catch::__anonc48784104e11::BySectionInfo::operator =(BySectionInfo const &)
```

Явное объявление · строки 10218–10218

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780357"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10227 · function

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(AssertionStats const & assertion)
```

AST · строки 10227–10229

```
10228 Инициализирует — : m_assertion( assertion )
10229 Пустое тело функции.
```

<a id="sym-1780358"></a>

## Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10231 · function

```
Catch::Detail::AssertionOrBenchmarkResult::AssertionOrBenchmarkResult(BenchmarkStats<> const & benchmark)
```

AST · строки 10231–10233

```
10232 Инициализирует — : m_benchmark( benchmark )
10233 Пустое тело функции.
```

<a id="sym-1780359"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10235 · function

```
bool Catch::Detail::AssertionOrBenchmarkResult::isAssertion() const
```

Возвращает результат m_assertion.some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10235–10237

```
10236 Возвращает m_assertion.some()
```

<a id="sym-1780360"></a>

## Catch::Detail::AssertionOrBenchmarkResult::isBenchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10238 · function

```
bool Catch::Detail::AssertionOrBenchmarkResult::isBenchmark() const
```

Возвращает результат m_benchmark.some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10238–10240

```
10239 Возвращает m_benchmark.some()
```

<a id="sym-1780361"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10242 · function

```
AssertionStats const & Catch::Detail::AssertionOrBenchmarkResult::asAssertion() const
```

Границы Ctags · строки 10242–10246

```
10243 Вызывает assert(m_assertion.some())
10245 Возвращает *m_assertion
```

<a id="sym-1780362"></a>

## Catch::Detail::AssertionOrBenchmarkResult::asBenchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10247 · function

```
BenchmarkStats<> const & Catch::Detail::AssertionOrBenchmarkResult::asBenchmark() const
```

Границы Ctags · строки 10247–10251

```
10248 Вызывает assert(m_benchmark.some())
10250 Возвращает *m_benchmark
```

<a id="sym-1780363"></a>

## Catch::CumulativeReporterBase::~CumulativeReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10255 · prototype

```
Catch::CumulativeReporterBase::~CumulativeReporterBase()
```

Явное объявление · строки 10255–10255

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780364"></a>

## Catch::CumulativeReporterBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10257 · function

```
void Catch::CumulativeReporterBase::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 10257–10259

```
10258 Вызывает m_sectionStack.back()->assertionsAndBenchmarks.emplace_back(benchmarkStats)
```

<a id="sym-1780365"></a>

## Catch::CumulativeReporterBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10262 · function

```
void Catch::CumulativeReporterBase::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 10262–10289

```
10264 Объявляет — SectionStats incompleteStats( SectionInfo(sectionInfo), Counts(), 0, false );
10265 Объявляет — SectionNode* node;
10266 Если ( m_sectionStack.empty() )
10267   Если ( !m_rootSection )
10268     Записывает в m_rootSection значение Detail::make_unique<SectionNode>( incompleteStats )
10271   Записывает в node значение m_rootSection.get()
10272 Иначе
10273   Объявляет — SectionNode& parentNode = *m_sectionStack.back();
10274   Объявляет — auto it = std::find_if( parentNode.childSections.begin(), parentNode.childSections.end(), BySectionInfo( sectionInfo ) );
10277   Если ( it == parentNode.childSections.end() )
10278     Объявляет — auto newNode = Detail::make_unique<SectionNode>( incompleteStats );
10280     Записывает в node значение newNode.get()
10281     Вызывает parentNode.childSections.push_back( CATCH_MOVE( newNode ) )
10282   Иначе
10283     Записывает в node значение it->get()
10287 Записывает в m_deepestSection значение node
10288 Вызывает m_sectionStack.push_back( node )
```

<a id="sym-1780366"></a>

## Catch::CumulativeReporterBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10291 · function

```
void Catch::CumulativeReporterBase::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 10291–10311

```
10293 Вызывает assert( !m_sectionStack.empty() )
10299 Если ( m_shouldStoreFailedAssertions && !assertionStats.assertionResult.isOk() )
10301   Вызывает static_cast<void>( assertionStats.assertionResult.getExpandedExpression() )
10304 Если ( m_shouldStoreSuccesfulAssertions && assertionStats.assertionResult.isOk() )
10306   Вызывает static_cast<void>( assertionStats.assertionResult.getExpandedExpression() )
10309 Объявляет — SectionNode& sectionNode = *m_sectionStack.back();
10310 Вызывает sectionNode.assertionsAndBenchmarks.emplace_back( assertionStats )
```

<a id="sym-1780367"></a>

## Catch::CumulativeReporterBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10313 · function

```
void Catch::CumulativeReporterBase::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 10313–10318

```
10314 Вызывает assert( !m_sectionStack.empty() )
10315 Объявляет — SectionNode& node = *m_sectionStack.back();
10316 Записывает в node.stats значение sectionStats
10317 Вызывает m_sectionStack.pop_back()
```

<a id="sym-1780368"></a>

## Catch::CumulativeReporterBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10320 · function

```
void Catch::CumulativeReporterBase::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 10320–10330

```
10322 Объявляет — auto node = Detail::make_unique<TestCaseNode>( testCaseStats );
10323 Вызывает assert( m_sectionStack.size() == 0 )
10324 Вызывает node->children.push_back( CATCH_MOVE(m_rootSection) )
10325 Вызывает m_testCases.push_back( CATCH_MOVE(node) )
10327 Вызывает assert( m_deepestSection )
10328 Записывает в m_deepestSection->stdOut значение testCaseStats.stdOut
10329 Записывает в m_deepestSection->stdErr значение testCaseStats.stdErr
```

<a id="sym-1780369"></a>

## Catch::CumulativeReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10333 · function

```
void Catch::CumulativeReporterBase::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 10333–10338

```
10334 Вызывает assert(!m_testRun && "CumulativeReporterBase assumes there can only be one test run")
10335 Записывает в m_testRun значение Detail::make_unique<TestRunNode>( testRunStats )
10336 Вызывает m_testRun->children.swap( m_testCases )
10337 Вызывает testRunEndedCumulative()
```

<a id="sym-1780370"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10340 · function

```
bool Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions() const
```

Границы Ctags · строки 10340–10347

```
10341 Возвращает std::any_of( assertionsAndBenchmarks.begin(), assertionsAndBenchmarks.end(), []( Detail::AssertionOrBenchmarkResult const& res ) { return res.isAssertion(); } )
```

<a id="sym-1780371"></a>

## Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions::__anonc48784104f02

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10344 · function

```
Catch::CumulativeReporterBase::SectionNode::hasAnyAssertions::__anonc48784104f02( Detail::AssertionOrBenchmarkResult const& res )
```

Лямбда AST · строки 10344–10346

```
10344 Захват лямбды — []
10345 Возвращает res.isAssertion()
```

<a id="sym-1780372"></a>

## Catch::EventListenerBase::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10356 · function

```
void Catch::EventListenerBase::fatalErrorEncountered(StringRef)
```

AST · строки 10356–10356

```
10356 Пустое тело функции.
```

<a id="sym-1780373"></a>

## Catch::EventListenerBase::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10358 · function

```
void Catch::EventListenerBase::benchmarkPreparing(StringRef)
```

AST · строки 10358–10358

```
10358 Пустое тело функции.
```

<a id="sym-1780374"></a>

## Catch::EventListenerBase::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10359 · function

```
void Catch::EventListenerBase::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 10359–10359

```
10359 Пустое тело функции.
```

<a id="sym-1780375"></a>

## Catch::EventListenerBase::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10360 · function

```
void Catch::EventListenerBase::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 10360–10360

```
10360 Пустое тело функции.
```

<a id="sym-1780376"></a>

## Catch::EventListenerBase::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10361 · function

```
void Catch::EventListenerBase::benchmarkFailed(StringRef)
```

AST · строки 10361–10361

```
10361 Пустое тело функции.
```

<a id="sym-1780377"></a>

## Catch::EventListenerBase::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10363 · function

```
void Catch::EventListenerBase::assertionStarting(AssertionInfo const &)
```

AST · строки 10363–10363

```
10363 Пустое тело функции.
```

<a id="sym-1780378"></a>

## Catch::EventListenerBase::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10365 · function

```
void Catch::EventListenerBase::assertionEnded(AssertionStats const &)
```

AST · строки 10365–10365

```
10365 Пустое тело функции.
```

<a id="sym-1780379"></a>

## Catch::EventListenerBase::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10366 · function

```
void Catch::EventListenerBase::listReporters(std::vector<ReporterDescription> const &)
```

AST · строки 10366–10367

```
10367 Пустое тело функции.
```

<a id="sym-1780380"></a>

## Catch::EventListenerBase::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10368 · function

```
void Catch::EventListenerBase::listListeners(std::vector<ListenerDescription> const &)
```

AST · строки 10368–10369

```
10369 Пустое тело функции.
```

<a id="sym-1780381"></a>

## Catch::EventListenerBase::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10370 · function

```
void Catch::EventListenerBase::listTests(std::vector<TestCaseHandle> const &)
```

AST · строки 10370–10370

```
10370 Пустое тело функции.
```

<a id="sym-1780382"></a>

## Catch::EventListenerBase::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10371 · function

```
void Catch::EventListenerBase::listTags(std::vector<TagInfo> const &)
```

AST · строки 10371–10371

```
10371 Пустое тело функции.
```

<a id="sym-1780383"></a>

## Catch::EventListenerBase::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10372 · function

```
void Catch::EventListenerBase::noMatchingTestCases(StringRef)
```

AST · строки 10372–10372

```
10372 Пустое тело функции.
```

<a id="sym-1780384"></a>

## Catch::EventListenerBase::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10373 · function

```
void Catch::EventListenerBase::reportInvalidTestSpec(StringRef)
```

AST · строки 10373–10373

```
10373 Пустое тело функции.
```

<a id="sym-1780385"></a>

## Catch::EventListenerBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10374 · function

```
void Catch::EventListenerBase::testRunStarting(TestRunInfo const &)
```

AST · строки 10374–10374

```
10374 Пустое тело функции.
```

<a id="sym-1780386"></a>

## Catch::EventListenerBase::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10375 · function

```
void Catch::EventListenerBase::testCaseStarting(TestCaseInfo const &)
```

AST · строки 10375–10375

```
10375 Пустое тело функции.
```

<a id="sym-1780387"></a>

## Catch::EventListenerBase::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10376 · function

```
void Catch::EventListenerBase::testCasePartialStarting(TestCaseInfo const &,uint64_t)
```

AST · строки 10376–10376

```
10376 Пустое тело функции.
```

<a id="sym-1780388"></a>

## Catch::EventListenerBase::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10377 · function

```
void Catch::EventListenerBase::sectionStarting(SectionInfo const &)
```

AST · строки 10377–10377

```
10377 Пустое тело функции.
```

<a id="sym-1780389"></a>

## Catch::EventListenerBase::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10378 · function

```
void Catch::EventListenerBase::sectionEnded(SectionStats const &)
```

AST · строки 10378–10378

```
10378 Пустое тело функции.
```

<a id="sym-1780390"></a>

## Catch::EventListenerBase::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10379 · function

```
void Catch::EventListenerBase::testCasePartialEnded(TestCaseStats const &,uint64_t)
```

AST · строки 10379–10379

```
10379 Пустое тело функции.
```

<a id="sym-1780391"></a>

## Catch::EventListenerBase::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10380 · function

```
void Catch::EventListenerBase::testCaseEnded(TestCaseStats const &)
```

AST · строки 10380–10380

```
10380 Пустое тело функции.
```

<a id="sym-1780392"></a>

## Catch::EventListenerBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10381 · function

```
void Catch::EventListenerBase::testRunEnded(TestRunStats const &)
```

AST · строки 10381–10381

```
10381 Пустое тело функции.
```

<a id="sym-1780393"></a>

## Catch::EventListenerBase::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10382 · function

```
void Catch::EventListenerBase::skipTest(TestCaseInfo const &)
```

AST · строки 10382–10382

```
10382 Пустое тело функции.
```

<a id="sym-1780394"></a>

## Catch::__anonc48784105011::listTestNamesOnly

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10398 · function

```
void Catch::__anonc48784105011::listTestNamesOnly(std::ostream & out,std::vector<TestCaseHandle> const & tests)
```

AST · строки 10398–10412

```
10400 Перебор — for (auto const& test : tests)
10401   Объявляет — auto const& testCaseInfo = test.getTestCaseInfo();
10403   Если (startsWith(testCaseInfo.name, '#'))
10404     Операция — out << '"' << testCaseInfo.name << '"'
10405   Иначе
10406     Операция — out << testCaseInfo.name
10409   Операция — out << '\n'
10411 Операция — out << std::flush
```

<a id="sym-1780395"></a>

## Catch::getFormattedDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10419 · function

```
std::string Catch::getFormattedDuration(double duration)
```

AST · строки 10419–10437

```
10424 Объявляет — const std::size_t maxDoubleSize = DBL_MAX_10_EXP + 1 + 1 + 3 + 1;
10425 Объявляет — char buffer[maxDoubleSize];
10428 Объявляет — ErrnoGuard guard;
10429 Ветка препроцессора — #ifdef _MSC_VER
10430   Объявляет — size_t printedLength = static_cast<size_t>( sprintf_s( buffer, "%.3f", duration ) );
10432   Ветка препроцессора — #else
10433     Объявляет — size_t printedLength = static_cast<size_t>( std::snprintf( buffer, maxDoubleSize, "%.3f", duration ) );
10436 Возвращает std::string( buffer, printedLength )
```

<a id="sym-1780396"></a>

## Catch::shouldShowDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10439 · function

```
bool Catch::shouldShowDuration(IConfig const & config,double duration)
```

AST · строки 10439–10448

```
10440 Если ( config.showDurations() == ShowDurations::Always )
10441   Возвращает true
10443 Если ( config.showDurations() == ShowDurations::Never )
10444   Возвращает false
10446 Объявляет — const double min = config.minDuration();
10447 Возвращает min >= 0 && duration >= min
```

<a id="sym-1780397"></a>

## Catch::serializeFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10450 · function

```
std::string Catch::serializeFilters(std::vector<std::string> const & filters)
```

AST · строки 10450–10470

```
10452 Объявляет — size_t serialized_size = filters.size() - 1;
10453 Перебор — for (auto const& filter : filters)
10454   Обновляет serialized_size операцией += с filter.size()
10457 Объявляет — std::string serialized;
10458 Вызывает serialized.reserve(serialized_size)
10459 Объявляет — bool first = true;
10461 Перебор — for (auto const& filter : filters)
10462   Если (!first)
10463     Вызывает serialized.push_back(' ')
10465   Записывает в first значение false
10466   Вызывает serialized.append(filter)
10469 Возвращает serialized
```

<a id="sym-1780398"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10472 · function

```
std::ostream & Catch::operator <<(std::ostream & out,lineOfChars value)
```

Границы Ctags · строки 10472–10477

```
10473 Цикл — for ( size_t idx = 0; idx < CATCH_CONFIG_CONSOLE_WIDTH - 1; ++idx )
10474   Вызывает out.put( value.c )
10476 Возвращает out
```

<a id="sym-1780399"></a>

## Catch::defaultListReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10480 · function

```
void Catch::defaultListReporters(std::ostream & out,std::vector<ReporterDescription> const & descriptions,Verbosity verbosity)
```

AST · строки 10480–10511

```
10483 Операция — out << "Available reporters:\n"
10484 Объявляет — const auto maxNameLen = std::max_element( descriptions.begin(), descriptions.end(), []( ReporterDescription const& lhs, ReporterDescription const& rhs ) { return lhs.name.size() < rhs.name.size(); } ) ->name.size();
10493 Перебор — for ( auto const& desc : descriptions )
10494   Если ( verbosity == Verbosity::Quiet )
10495     Операция — out << TextFlow::Column( desc.name ) .indent( 2 ) .width( 5 + maxNameLen ) << '\n'
10499   Иначе
10500     Операция — out << TextFlow::Column( desc.name + ':' ) .indent( 2 ) .width( 5 + maxNameLen ) + TextFlow::Column( desc.description ) .initialIndent( 0 ) .indent( 2 ) .width( CATCH_CONFIG_CONSOLE_WIDTH - maxNameLen - 8 ) << '\n'
10510 Операция — out << '\n' << std::flush
```

<a id="sym-1780400"></a>

## Catch::defaultListReporters::__anonc48784105102

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10488 · function

```
Catch::defaultListReporters::__anonc48784105102( ReporterDescription const& lhs, ReporterDescription const& rhs )
```

Лямбда AST · строки 10488–10490

```
10487 Захват лямбды — []
10489 Возвращает lhs.name.size() < rhs.name.size()
```

<a id="sym-1780401"></a>

## Catch::defaultListListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10513 · function

```
void Catch::defaultListListeners(std::ostream & out,std::vector<ListenerDescription> const & descriptions)
```

AST · строки 10513–10543

```
10515 Операция — out << "Registered listeners:\n"
10517 Если (descriptions.empty())
10518   Завершает вызов без значения
10521 Объявляет — const auto maxNameLen = std::max_element( descriptions.begin(), descriptions.end(), []( ListenerDescription const& lhs, ListenerDescription const& rhs ) { return lhs.name.size() < rhs.name.size(); } ) ->name.size();
10530 Перебор — for ( auto const& desc : descriptions )
10531   Операция — out << TextFlow::Column( static_cast<std::string>( desc.name ) + ':' ) .indent( 2 ) .width( maxNameLen + 5 ) + TextFlow::Column( desc.description ) .initialIndent( 0 ) .indent( 2 ) .width( CATCH_CONFIG_CONSOLE_WIDTH - maxNameLen - 8 ) << '\n'
10542 Операция — out << '\n' << std::flush
```

<a id="sym-1780402"></a>

## Catch::defaultListListeners::__anonc48784105202

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10525 · function

```
Catch::defaultListListeners::__anonc48784105202( ListenerDescription const& lhs, ListenerDescription const& rhs )
```

Лямбда AST · строки 10525–10527

```
10524 Захват лямбды — []
10526 Возвращает lhs.name.size() < rhs.name.size()
```

<a id="sym-1780403"></a>

## Catch::defaultListTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10545 · function

```
void Catch::defaultListTags(std::ostream & out,std::vector<TagInfo> const & tags,bool isFiltered)
```

AST · строки 10545–10585

```
10548 Если ( isFiltered )
10549   Операция — out << "Tags for matching test cases:\n"
10550 Иначе
10551   Операция — out << "All available tags:\n"
10555 Объявляет — size_t maxTagCountLen = 2;
10558 Если ( ! tags.empty() )
10559   Объявляет — const auto maxTagCount = std::max_element( tags.begin(), tags.end(), []( auto const& lhs, auto const& rhs ) { return lhs.count < rhs.count; } ) ->count;
10568   Если (maxTagCount >= 100)
10569     Объявляет — auto numDigits = 1 + std::floor( std::log10( maxTagCount ) );
10570     Записывает в maxTagCountLen значение static_cast<size_t>( numDigits )
10574 Перебор — for ( auto const& tagCount : tags )
10575   Объявляет — ReusableStringStream rss;
10576   Операция — rss << "  " << std::setw( maxTagCountLen ) << tagCount.count << "  "
10577   Объявляет — auto str = rss.str();
10578   Объявляет — auto wrapper = TextFlow::Column( tagCount.all() ) .initialIndent( 0 ) .indent( str.size() ) .width( CATCH_CONFIG_CONSOLE_WIDTH - 10 );
10582   Операция — out << str << wrapper << '\n'
10584 Операция — out << pluralise(tags.size(), "tag"_sr) << "\n\n" << std::flush
```

<a id="sym-1780404"></a>

## Catch::defaultListTags::__anonc48784105302

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10562 · function

```
Catch::defaultListTags::__anonc48784105302( auto const& lhs, auto const& rhs )
```

Лямбда AST · строки 10562–10564

```
10562 Захват лямбды — []
10563 Возвращает lhs.count < rhs.count
```

<a id="sym-1780405"></a>

## Catch::defaultListTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10587 · function

```
void Catch::defaultListTests(std::ostream & out,ColourImpl * streamColour,std::vector<TestCaseHandle> const & tests,bool isFiltered,Verbosity verbosity)
```

AST · строки 10587–10625

```
10591 Если (verbosity == Verbosity::Quiet)
10592   Вызывает listTestNamesOnly(out, tests)
10593   Завершает вызов без значения
10596 Если (isFiltered)
10597   Операция — out << "Matching test cases:\n"
10598 Иначе
10599   Операция — out << "All available test cases:\n"
10602 Перебор — for (auto const& test : tests)
10603   Объявляет — auto const& testCaseInfo = test.getTestCaseInfo();
10604   Объявляет — Colour::Code colour = testCaseInfo.isHidden() ? Colour::SecondaryText : Colour::None;
10607   Объявляет — auto colourGuard = streamColour->guardColour( colour ).engage( out );
10609   Операция — out << TextFlow::Column(testCaseInfo.name).indent(2) << '\n'
10610   Если (verbosity >= Verbosity::High)
10611     Операция — out << TextFlow::Column(Catch::Detail::stringify(testCaseInfo.lineInfo)).indent(4) << '\n'
10613   Если (!testCaseInfo.tags.empty() && verbosity > Verbosity::Quiet)
10615     Операция — out << TextFlow::Column(testCaseInfo.tagsAsString()).indent(6) << '\n'
10619 Если (isFiltered)
10620   Операция — out << pluralise(tests.size(), "matching test case"_sr)
10621 Иначе
10622   Операция — out << pluralise(tests.size(), "test case"_sr)
10624 Операция — out << "\n\n" << std::flush
```

<a id="sym-1780406"></a>

## Catch::__anonc48784105411::SummaryColumn::SummaryColumn

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10630 · function

```
Catch::__anonc48784105411::SummaryColumn::SummaryColumn(std::string suffix,Colour::Code colour)
```

AST · строки 10630–10631

```
10630 Инициализирует — : m_suffix( CATCH_MOVE( suffix ) ), m_colour( colour )
10631 Пустое тело функции.
```

<a id="sym-1780407"></a>

## Catch::__anonc48784105411::SummaryColumn::addRow

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10633 · function

```
SummaryColumn && Catch::__anonc48784105411::SummaryColumn::addRow(std::uint64_t count)
```

Границы Ctags · строки 10633–10646

```
10634 Объявляет — std::string row = std::to_string(count);
10635 Объявляет — auto const new_width = std::max( m_width, row.size() );
10636 Если ( new_width > m_width )
10637   Перебор — for ( auto& oldRow : m_rows )
10638     Вызывает oldRow.insert( 0, new_width - m_width, ' ' )
10640 Иначе
10641   Вызывает row.insert( 0, m_width - row.size(), ' ' )
10643 Записывает в m_width значение new_width
10644 Вызывает m_rows.push_back( row )
10645 Возвращает std::move( *this )
```

<a id="sym-1780408"></a>

## Catch::__anonc48784105411::SummaryColumn::getSuffix

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10648 · function

```
std::string const & Catch::__anonc48784105411::SummaryColumn::getSuffix() const
```

Границы Ctags · строки 10648–10648

```
10648 Возвращает m_suffix
```

<a id="sym-1780409"></a>

## Catch::__anonc48784105411::SummaryColumn::getColour

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10649 · function

```
Colour::Code Catch::__anonc48784105411::SummaryColumn::getColour() const
```

AST · строки 10649–10649

```
10649 Возвращает m_colour
```

<a id="sym-1780410"></a>

## Catch::__anonc48784105411::SummaryColumn::getRow

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10650 · function

```
std::string const & Catch::__anonc48784105411::SummaryColumn::getRow(std::size_t index) const
```

Возвращает результат индексирования m_rows значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_rows.

Границы Ctags · строки 10650–10652

```
10651 Возвращает m_rows[index]
```

<a id="sym-1780411"></a>

## Catch::__anonc48784105411::printSummaryRow

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10661 · function

```
void Catch::__anonc48784105411::printSummaryRow(std::ostream & stream,ColourImpl & colour,StringRef label,std::vector<SummaryColumn> const & cols,std::size_t row)
```

AST · строки 10661–10684

```
10666 Перебор — for ( auto const& col : cols )
10667   Объявляет — auto const& value = col.getRow( row );
10668   Объявляет — auto const& suffix = col.getSuffix();
10669   Если ( suffix.empty() )
10670     Операция — stream << label << ": "
10671     Если ( value != "0" )
10672       Операция — stream << value
10673     Иначе
10674       Операция — stream << colour.guardColour( Colour::Warning ) << "- none -"
10677   Иначе
10677     Если ( value != "0" )
10678       Операция — stream << colour.guardColour( Colour::LightGrey ) << " | " << colour.guardColour( col.getColour() ) << value << ' ' << suffix
10683 Операция — stream << '\n'
```

<a id="sym-1780412"></a>

## Catch::printTestRunTotals

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10687 · function

```
void Catch::printTestRunTotals(std::ostream & stream,ColourImpl & streamColour,Totals const & totals)
```

AST · строки 10687–10730

```
10690 Если ( totals.testCases.total() == 0 )
10691   Операция — stream << streamColour.guardColour( Colour::Warning ) << "No tests ran\n"
10693   Завершает вызов без значения
10696 Если ( totals.assertions.total() > 0 && totals.testCases.allPassed() )
10697   Операция — stream << streamColour.guardColour( Colour::ResultSuccess ) << "All tests passed"
10699   Операция — stream << " (" << pluralise( totals.assertions.passed, "assertion"_sr ) << " in " << pluralise( totals.testCases.passed, "test case"_sr ) << ')' << '\n'
10704   Завершает вызов без значения
10707 Объявляет — std::vector<SummaryColumn> columns;
10709 Объявляет — const auto totalAssertionCount = totals.assertions.total() - totals.assertions.skipped;
10711 Вызывает columns.push_back( SummaryColumn( "", Colour::None ) .addRow( totals.testCases.total() ) .addRow( totalAssertionCount ) )
10714 Вызывает columns.push_back( SummaryColumn( "passed", Colour::Success ) .addRow( totals.testCases.passed ) .addRow( totals.assertions.passed ) )
10717 Вызывает columns.push_back( SummaryColumn( "failed", Colour::ResultError ) .addRow( totals.testCases.failed ) .addRow( totals.assertions.failed ) )
10720 Вызывает columns.push_back( SummaryColumn( "skipped", Colour::Skip ) .addRow( totals.testCases.skipped ) // Don't print "skipped assertions" .addRow( 0 ) )
10724 Вызывает columns.push_back( SummaryColumn( "failed as expected", Colour::ResultExpectedFailure ) .addRow( totals.testCases.failedButOk ) .addRow( totals.assertions.failedButOk ) )
10728 Вызывает printSummaryRow( stream, streamColour, "test cases"_sr, columns, 0 )
10729 Вызывает printSummaryRow( stream, streamColour, "assertions"_sr, columns, 1 )
```

<a id="sym-1780413"></a>

## Catch::__anonc48784105511::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10739 · function

```
void Catch::__anonc48784105511::writeSourceInfo(JsonObjectWriter & writer,SourceLineInfo const & sourceInfo)
```

AST · строки 10739–10746

```
10741 Объявляет — auto source_location_writer = writer.write( "source-location"_sr ).writeObject();
10743 Вызывает source_location_writer.write( "filename"_sr ) .write( sourceInfo.file )
10745 Вызывает source_location_writer.write( "line"_sr ).write( sourceInfo.line )
```

<a id="sym-1780414"></a>

## Catch::__anonc48784105511::writeTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10748 · function

```
void Catch::__anonc48784105511::writeTags(JsonArrayWriter writer,std::vector<Tag> const & tags)
```

AST · строки 10748–10752

```
10749 Перебор — for ( auto const& tag : tags )
10750   Вызывает writer.write( tag.original )
```

<a id="sym-1780415"></a>

## Catch::__anonc48784105511::writeProperties

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10754 · function

```
void Catch::__anonc48784105511::writeProperties(JsonArrayWriter writer,TestCaseInfo const & info)
```

AST · строки 10754–10762

```
10756 Если ( info.isHidden() )
10756   Вызывает writer.write( "is-hidden"_sr )
10757 Если ( info.okToFail() )
10757   Вызывает writer.write( "ok-to-fail"_sr )
10758 Если ( info.expectedToFail() )
10759   Вызывает writer.write( "expected-to-fail"_sr )
10761 Если ( info.throws() )
10761   Вызывает writer.write( "throws"_sr )
```

<a id="sym-1780416"></a>

## Catch::JsonReporter::JsonReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10766 · function

```
Catch::JsonReporter::JsonReporter(ReporterConfig && config)
```

AST · строки 10766–10794

```
10766 Инициализирует — : StreamingReporterBase{ CATCH_MOVE( config ) }
10769 Записывает в m_preferences.shouldRedirectStdOut значение true
10773 Записывает в m_preferences.shouldReportAllAssertions значение true
10775 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
10777 Вызывает m_objectWriters.emplace( m_stream )
10778 Вызывает m_writers.emplace( Writer::Object )
10779 Объявляет — auto& writer = m_objectWriters.top();
10781 Вызывает writer.write( "version"_sr ).write( 1 )
10784 Объявляет — auto metadata_writer = writer.write( "metadata"_sr ).writeObject();
10785 Вызывает metadata_writer.write( "name"_sr ).write( m_config->name() )
10786 Вызывает metadata_writer.write( "rng-seed"_sr ).write( m_config->rngSeed() )
10787 Вызывает metadata_writer.write( "catch2-version"_sr ) .write( libraryVersion() )
10789 Если ( m_config->testSpec().hasFilters() )
10790   Вызывает metadata_writer.write( "filters"_sr ) .write( m_config->testSpec() )
```

<a id="sym-1780417"></a>

## Catch::JsonReporter::~JsonReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10796 · function

```
Catch::JsonReporter::~JsonReporter()
```

AST · строки 10796–10804

```
10797 Вызывает endListing()
10799 Вызывает assert( m_writers.size() == 1 && "Only the top level object should be open" )
10800 Вызывает assert( m_writers.top() == Writer::Object )
10801 Вызывает endObject()
10802 Операция — m_stream << '\n' << std::flush
10803 Вызывает assert( m_writers.empty() )
```

<a id="sym-1780418"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10806 · function

```
JsonArrayWriter & Catch::JsonReporter::startArray()
```

Границы Ctags · строки 10806–10810

```
10807 Вызывает m_arrayWriters.emplace( m_arrayWriters.top().writeArray() )
10808 Вызывает m_writers.emplace( Writer::Array )
10809 Возвращает m_arrayWriters.top()
```

<a id="sym-1780419"></a>

## Catch::JsonReporter::startArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10811 · function

```
JsonArrayWriter & Catch::JsonReporter::startArray(StringRef key)
```

Границы Ctags · строки 10811–10816

```
10812 Вызывает m_arrayWriters.emplace( m_objectWriters.top().write( key ).writeArray() )
10814 Вызывает m_writers.emplace( Writer::Array )
10815 Возвращает m_arrayWriters.top()
```

<a id="sym-1780420"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10818 · function

```
JsonObjectWriter & Catch::JsonReporter::startObject()
```

Границы Ctags · строки 10818–10822

```
10819 Вызывает m_objectWriters.emplace( m_arrayWriters.top().writeObject() )
10820 Вызывает m_writers.emplace( Writer::Object )
10821 Возвращает m_objectWriters.top()
```

<a id="sym-1780421"></a>

## Catch::JsonReporter::startObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10823 · function

```
JsonObjectWriter & Catch::JsonReporter::startObject(StringRef key)
```

Границы Ctags · строки 10823–10828

```
10824 Вызывает m_objectWriters.emplace( m_objectWriters.top().write( key ).writeObject() )
10826 Вызывает m_writers.emplace( Writer::Object )
10827 Возвращает m_objectWriters.top()
```

<a id="sym-1780422"></a>

## Catch::JsonReporter::endObject

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10830 · function

```
void Catch::JsonReporter::endObject()
```

AST · строки 10830–10834

```
10831 Вызывает assert( isInside( Writer::Object ) )
10832 Вызывает m_objectWriters.pop()
10833 Вызывает m_writers.pop()
```

<a id="sym-1780423"></a>

## Catch::JsonReporter::endArray

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10835 · function

```
void Catch::JsonReporter::endArray()
```

AST · строки 10835–10839

```
10836 Вызывает assert( isInside( Writer::Array ) )
10837 Вызывает m_arrayWriters.pop()
10838 Вызывает m_writers.pop()
```

<a id="sym-1780424"></a>

## Catch::JsonReporter::isInside

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10841 · function

```
bool Catch::JsonReporter::isInside(Writer writer)
```

AST · строки 10841–10843

```
10842 Возвращает !m_writers.empty() && m_writers.top() == writer
```

<a id="sym-1780425"></a>

## Catch::JsonReporter::startListing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10845 · function

```
void Catch::JsonReporter::startListing()
```

AST · строки 10845–10848

```
10846 Если ( !m_startedListing )
10846   Вызывает startObject( "listings"_sr )
10847 Записывает в m_startedListing значение true
```

<a id="sym-1780426"></a>

## Catch::JsonReporter::endListing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10849 · function

```
void Catch::JsonReporter::endListing()
```

AST · строки 10849–10852

```
10850 Если ( m_startedListing )
10850   Вызывает endObject()
10851 Записывает в m_startedListing значение false
```

<a id="sym-1780427"></a>

## Catch::JsonReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10854 · function

```
std::string Catch::JsonReporter::getDescription()
```

AST · строки 10854–10856

```
10855 Возвращает "Outputs listings as JSON. Test listing is Work-in-Progress!"
```

<a id="sym-1780428"></a>

## Catch::JsonReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10858 · function

```
void Catch::JsonReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 10858–10865

```
10859 Вызывает StreamingReporterBase::testRunStarting( runInfo )
10860 Вызывает endListing()
10862 Вызывает assert( isInside( Writer::Object ) )
10863 Вызывает startObject( "test-run"_sr )
10864 Вызывает startArray( "test-cases"_sr )
```

<a id="sym-1780429"></a>

## Catch::writeCounts

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10867 · function

```
void Catch::writeCounts(JsonObjectWriter && writer,Counts const & counts)
```

AST · строки 10867–10872

```
10868 Вызывает writer.write( "passed"_sr ).write( counts.passed )
10869 Вызывает writer.write( "failed"_sr ).write( counts.failed )
10870 Вызывает writer.write( "fail-but-ok"_sr ).write( counts.failedButOk )
10871 Вызывает writer.write( "skipped"_sr ).write( counts.skipped )
```

<a id="sym-1780430"></a>

## Catch::JsonReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10874 · function

```
void Catch::JsonReporter::testRunEnded(TestRunStats const & runStats)
```

AST · строки 10874–10890

```
10875 Вызывает assert( isInside( Writer::Array ) )
10877 Вызывает endArray()
10880 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
10882 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), runStats.totals.assertions )
10884 Вызывает writeCounts( totals.write( "test-cases"_sr ).writeObject(), runStats.totals.testCases )
10889 Вызывает endObject()
```

<a id="sym-1780431"></a>

## Catch::JsonReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10892 · function

```
void Catch::JsonReporter::testCaseStarting(TestCaseInfo const & tcInfo)
```

AST · строки 10892–10913

```
10893 Вызывает StreamingReporterBase::testCaseStarting( tcInfo )
10895 Вызывает assert( isInside( Writer::Array ) && "We should be in the 'test-cases' array" )
10897 Вызывает startObject()
10900 Объявляет — auto testInfo = m_objectWriters.top().write( "test-info"_sr ).writeObject();
10903 Вызывает testInfo.write( "name"_sr ).write( tcInfo.name )
10904 Вызывает writeSourceInfo(testInfo, tcInfo.lineInfo)
10905 Вызывает writeTags( testInfo.write( "tags"_sr ).writeArray(), tcInfo.tags )
10906 Вызывает writeProperties( testInfo.write( "properties"_sr ).writeArray(), tcInfo )
10912 Вызывает startArray( "runs"_sr )
```

<a id="sym-1780432"></a>

## Catch::JsonReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10915 · function

```
void Catch::JsonReporter::testCaseEnded(TestCaseStats const & tcStats)
```

AST · строки 10915–10937

```
10916 Вызывает StreamingReporterBase::testCaseEnded( tcStats )
10919 Вызывает assert( isInside( Writer::Array ) )
10920 Вызывает endArray()
10923 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
10925 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), tcStats.totals.assertions )
10935 Вызывает assert( isInside( Writer::Object ) )
10936 Вызывает endObject()
```

<a id="sym-1780433"></a>

## Catch::JsonReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10939 · function

```
void Catch::JsonReporter::testCasePartialStarting(TestCaseInfo const &,uint64_t index)
```

AST · строки 10939–10946

```
10941 Вызывает startObject()
10942 Вызывает m_objectWriters.top().write( "run-idx"_sr ).write( index )
10943 Вызывает startArray( "path"_sr )
```

<a id="sym-1780434"></a>

## Catch::JsonReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10948 · function

```
void Catch::JsonReporter::testCasePartialEnded(TestCaseStats const & tcStats,uint64_t)
```

AST · строки 10948–10976

```
10952 Вызывает endArray()
10953 Если ( !tcStats.stdOut.empty() )
10954   Вызывает m_objectWriters.top() .write( "captured-stdout"_sr ) .write( tcStats.stdOut )
10958 Если ( !tcStats.stdErr.empty() )
10959   Вызывает m_objectWriters.top() .write( "captured-stderr"_sr ) .write( tcStats.stdErr )
10964 Объявляет — auto totals = m_objectWriters.top().write( "totals"_sr ).writeObject();
10966 Вызывает writeCounts( totals.write( "assertions"_sr ).writeObject(), tcStats.totals.assertions )
10975 Вызывает endObject()
```

<a id="sym-1780435"></a>

## Catch::JsonReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10978 · function

```
void Catch::JsonReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 10978–10994

```
10979 Вызывает assert( isInside( Writer::Array ) && "Section should always start inside an object" )
10983 Объявляет — auto& sectionObject = startObject();
10984 Вызывает sectionObject.write( "kind"_sr ).write( "section"_sr )
10985 Вызывает sectionObject.write( "name"_sr ).write( sectionInfo.name )
10986 Вызывает writeSourceInfo( m_objectWriters.top(), sectionInfo.lineInfo )
10993 Вызывает startArray( "path"_sr )
```

<a id="sym-1780436"></a>

## Catch::JsonReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 10995 · function

```
void Catch::JsonReporter::sectionEnded(SectionStats const &)
```

AST · строки 10995–11003

```
10997 Вызывает endArray()
11002 Вызывает endObject()
```

<a id="sym-1780437"></a>

## Catch::JsonReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11005 · function

```
void Catch::JsonReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 11005–11024

```
11013 Вызывает assert( isInside( Writer::Array ) )
11014 Объявляет — auto assertionObject = m_arrayWriters.top().writeObject();
11016 Вызывает assertionObject.write( "kind"_sr ).write( "assertion"_sr )
11017 Вызывает writeSourceInfo( assertionObject, assertionStats.assertionResult.getSourceInfo() )
11019 Вызывает assertionObject.write( "status"_sr ) .write( assertionStats.assertionResult.isOk() )
```

<a id="sym-1780438"></a>

## Catch::JsonReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11027 · function

```
void Catch::JsonReporter::benchmarkPreparing(StringRef name)
```

AST · строки 11027–11027

```
11027 Операция — (void)name
```

<a id="sym-1780439"></a>

## Catch::JsonReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11028 · function

```
void Catch::JsonReporter::benchmarkStarting(BenchmarkInfo const &)
```

AST · строки 11028–11028

```
11028 Пустое тело функции.
```

<a id="sym-1780440"></a>

## Catch::JsonReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11029 · function

```
void Catch::JsonReporter::benchmarkEnded(BenchmarkStats<> const &)
```

AST · строки 11029–11029

```
11029 Пустое тело функции.
```

<a id="sym-1780441"></a>

## Catch::JsonReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11030 · function

```
void Catch::JsonReporter::benchmarkFailed(StringRef error)
```

AST · строки 11030–11030

```
11030 Операция — (void)error
```

<a id="sym-1780442"></a>

## Catch::JsonReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11032 · function

```
void Catch::JsonReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 11032–11043

```
11034 Вызывает startListing()
11036 Объявляет — auto writer = m_objectWriters.top().write( "reporters"_sr ).writeArray();
11038 Перебор — for ( auto const& desc : descriptions )
11039   Объявляет — auto desc_writer = writer.writeObject();
11040   Вызывает desc_writer.write( "name"_sr ).write( desc.name )
11041   Вызывает desc_writer.write( "description"_sr ).write( desc.description )
```

<a id="sym-1780443"></a>

## Catch::JsonReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11044 · function

```
void Catch::JsonReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 11044–11056

```
11046 Вызывает startListing()
11048 Объявляет — auto writer = m_objectWriters.top().write( "listeners"_sr ).writeArray();
11051 Перебор — for ( auto const& desc : descriptions )
11052   Объявляет — auto desc_writer = writer.writeObject();
11053   Вызывает desc_writer.write( "name"_sr ).write( desc.name )
11054   Вызывает desc_writer.write( "description"_sr ).write( desc.description )
```

<a id="sym-1780444"></a>

## Catch::JsonReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11057 · function

```
void Catch::JsonReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 11057–11076

```
11058 Вызывает startListing()
11060 Объявляет — auto writer = m_objectWriters.top().write( "tests"_sr ).writeArray();
11062 Перебор — for ( auto const& test : tests )
11063   Объявляет — auto desc_writer = writer.writeObject();
11064   Объявляет — auto const& info = test.getTestCaseInfo();
11066   Вызывает desc_writer.write( "name"_sr ).write( info.name )
11067   Вызывает desc_writer.write( "class-name"_sr ).write( info.className )
11069   Объявляет — auto tag_writer = desc_writer.write( "tags"_sr ).writeArray();
11070   Перебор — for ( auto const& tag : info.tags )
11071     Вызывает tag_writer.write( tag.original )
11074   Вызывает writeSourceInfo( desc_writer, info.lineInfo )
```

<a id="sym-1780445"></a>

## Catch::JsonReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11077 · function

```
void Catch::JsonReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 11077–11092

```
11078 Вызывает startListing()
11080 Объявляет — auto writer = m_objectWriters.top().write( "tags"_sr ).writeArray();
11081 Перебор — for ( auto const& tag : tags )
11082   Объявляет — auto tag_writer = writer.writeObject();
11084   Объявляет — auto aliases_writer = tag_writer.write( "aliases"_sr ).writeArray();
11086   Перебор — for ( auto alias : tag.spellings )
11087     Вызывает aliases_writer.write( alias )
11090   Вызывает tag_writer.write( "count"_sr ).write( tag.count )
```

<a id="sym-1780446"></a>

## Catch::__anonc48784105611::getCurrentTimestamp

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11106 · function

```
std::string Catch::__anonc48784105611::getCurrentTimestamp()
```

AST · строки 11106–11128

```
11107 Объявляет — time_t rawtime;
11108 Вызывает std::time(&rawtime)
11110 Объявляет — std::tm timeInfo = {};
11111 Ветка препроцессора — #if defined (CATCH_USE_STD_GMTIME) || defined (__IAR_SYSTEMS_ICC__)
11112   Записывает в timeInfo значение *std::gmtime(&rawtime)
11113   Ветка препроцессора — #elif defined (_MSC_VER) || defined (__MINGW32__)
11114     Вызывает gmtime_s(&timeInfo, &rawtime)
11115     Ветка препроцессора — #elif defined (CATCH_PLATFORM_PLAYSTATION)
11116       Вызывает gmtime_s(&rawtime, &timeInfo)
11117       Ветка препроцессора — #else
11118         Вызывает gmtime_r(&rawtime, &timeInfo)
11121 Объявляет — auto const timeStampSize = sizeof("2017-01-16T17:06:45Z");
11122 Объявляет — char timeStamp[timeStampSize];
11123 Объявляет — const char * const fmt = "%Y-%m-%dT%H:%M:%SZ";
11125 Вызывает std::strftime(timeStamp, timeStampSize, fmt, &timeInfo)
11127 Возвращает std::string(timeStamp, timeStampSize - 1)
```

<a id="sym-1780447"></a>

## Catch::__anonc48784105611::fileNameTag

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11130 · function

```
std::string Catch::__anonc48784105611::fileNameTag(std::vector<Tag> const & tags)
```

AST · строки 11130–11142

```
11131 Объявляет — auto it = std::find_if(begin(tags), end(tags), [] (Tag const& tag) { return tag.original.size() > 0 && tag.original[0] == '#'; });
11136 Если (it != tags.end())
11137   Возвращает static_cast<std::string>( it->original.substr(1, it->original.size() - 1) )
11141 Возвращает std::string()
```

<a id="sym-1780448"></a>

## Catch::__anonc48784105611::fileNameTag::__anonc48784105702

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11133 · function

```
Catch::__anonc48784105611::fileNameTag::__anonc48784105702(Tag const& tag)
```

Лямбда AST · строки 11133–11135

```
11133 Захват лямбды — []
11134 Возвращает tag.original.size() > 0 && tag.original[0] == '#'
```

<a id="sym-1780449"></a>

## Catch::__anonc48784105611::formatDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11148 · function

```
std::string Catch::__anonc48784105611::formatDuration(double seconds)
```

AST · строки 11148–11152

```
11149 Объявляет — ReusableStringStream rss;
11150 Операция — rss << std::fixed << std::setprecision( 3 ) << seconds
11151 Возвращает rss.str()
```

<a id="sym-1780450"></a>

## Catch::__anonc48784105611::normalizeNamespaceMarkers

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11154 · function

```
void Catch::__anonc48784105611::normalizeNamespaceMarkers(std::string & str)
```

AST · строки 11154–11161

```
11155 Объявляет — std::size_t pos = str.find( "::" );
11156 Цикл с условием — while ( pos != std::string::npos )
11157   Вызывает str.replace( pos, 2, "." )
11158   Обновляет pos операцией += с 1
11159   Записывает в pos значение str.find( "::", pos )
```

<a id="sym-1780451"></a>

## Catch::JunitReporter::JunitReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11165 · function

```
Catch::JunitReporter::JunitReporter(ReporterConfig && _config)
```

AST · строки 11165–11173

```
11166 Инициализирует — : CumulativeReporterBase( CATCH_MOVE(_config) ), xml( m_stream )
11169 Записывает в m_preferences.shouldRedirectStdOut значение true
11170 Записывает в m_preferences.shouldReportAllAssertions значение false
11171 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
11172 Записывает в m_shouldStoreSuccesfulAssertions значение false
```

<a id="sym-1780452"></a>

## Catch::JunitReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11175 · function

```
std::string Catch::JunitReporter::getDescription()
```

AST · строки 11175–11177

```
11176 Возвращает "Reports test results in an XML format that looks like Ant's junitreport target"
```

<a id="sym-1780453"></a>

## Catch::JunitReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11179 · function

```
void Catch::JunitReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 11179–11186

```
11180 Вызывает CumulativeReporterBase::testRunStarting( runInfo )
11181 Вызывает xml.startElement( "testsuites" )
11182 Вызывает suiteTimer.start()
11183 Вызывает stdOutForSuite.clear()
11184 Вызывает stdErrForSuite.clear()
11185 Записывает в unexpectedExceptions значение 0
```

<a id="sym-1780454"></a>

## Catch::JunitReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11188 · function

```
void Catch::JunitReporter::testCaseStarting(TestCaseInfo const & testCaseInfo)
```

AST · строки 11188–11190

```
11189 Записывает в m_okToFail значение testCaseInfo.okToFail()
```

<a id="sym-1780455"></a>

## Catch::JunitReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11192 · function

```
void Catch::JunitReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 11192–11196

```
11193 Если ( assertionStats.assertionResult.getResultType() == ResultWas::ThrewException && !m_okToFail )
11194   Операция — unexpectedExceptions++
11195 Вызывает CumulativeReporterBase::assertionEnded( assertionStats )
```

<a id="sym-1780456"></a>

## Catch::JunitReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11198 · function

```
void Catch::JunitReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 11198–11202

```
11199 Обновляет stdOutForSuite операцией += с testCaseStats.stdOut
11200 Обновляет stdErrForSuite операцией += с testCaseStats.stdErr
11201 Вызывает CumulativeReporterBase::testCaseEnded( testCaseStats )
```

<a id="sym-1780457"></a>

## Catch::JunitReporter::testRunEndedCumulative

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11204 · function

```
void Catch::JunitReporter::testRunEndedCumulative()
```

AST · строки 11204–11208

```
11205 Объявляет — const auto suiteTime = suiteTimer.getElapsedSeconds();
11206 Вызывает writeRun( *m_testRun, suiteTime )
11207 Вызывает xml.endElement()
```

<a id="sym-1780458"></a>

## Catch::JunitReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11210 · function

```
void Catch::JunitReporter::writeRun(TestRunNode const & testRunNode,double suiteTime)
```

AST · строки 11210–11245

```
11211 Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( "testsuite" );
11213 Объявляет — TestRunStats const& stats = testRunNode.value;
11214 Вызывает xml.writeAttribute( "name"_sr, stats.runInfo.name )
11215 Вызывает xml.writeAttribute( "errors"_sr, unexpectedExceptions )
11216 Вызывает xml.writeAttribute( "failures"_sr, stats.totals.assertions.failed-unexpectedExceptions )
11217 Вызывает xml.writeAttribute( "skipped"_sr, stats.totals.assertions.skipped )
11218 Вызывает xml.writeAttribute( "tests"_sr, stats.totals.assertions.total() )
11219 Вызывает xml.writeAttribute( "hostname"_sr, "tbd"_sr )
11220 Если ( m_config->showDurations() == ShowDurations::Never )
11221   Вызывает xml.writeAttribute( "time"_sr, ""_sr )
11222 Иначе
11223   Вызывает xml.writeAttribute( "time"_sr, formatDuration( suiteTime ) )
11224 Вызывает xml.writeAttribute( "timestamp"_sr, getCurrentTimestamp() )
11228 Объявляет — auto properties = xml.scopedElement("properties");
11229 Вызывает xml.scopedElement("property") .writeAttribute("name"_sr, "random-seed"_sr) .writeAttribute("value"_sr, m_config->rngSeed())
11232 Если (m_config->testSpec().hasFilters())
11233   Вызывает xml.scopedElement("property") .writeAttribute("name"_sr, "filters"_sr) .writeAttribute("value"_sr, m_config->testSpec())
11240 Перебор — for( auto const& child : testRunNode.children )
11241   Вызывает writeTestCase( *child )
11243 Вызывает xml.scopedElement( "system-out" ).writeText( trim( stdOutForSuite ), XmlFormatting::Newline )
11244 Вызывает xml.scopedElement( "system-err" ).writeText( trim( stdErrForSuite ), XmlFormatting::Newline )
```

<a id="sym-1780459"></a>

## Catch::JunitReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11247 · function

```
void Catch::JunitReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

AST · строки 11247–11271

```
11248 Объявляет — TestCaseStats const& stats = testCaseNode.value;
11252 Вызывает assert( testCaseNode.children.size() == 1 )
11253 Объявляет — SectionNode const& rootSection = *testCaseNode.children.front();
11255 Объявляет — std::string className = static_cast<std::string>( stats.testInfo->className );
11258 Если ( className.empty() )
11259   Записывает в className значение fileNameTag(stats.testInfo->tags)
11260   Если ( className.empty() )
11261     Записывает в className значение "global"
11265 Если ( !m_config->name().empty() )
11266   Записывает в className значение static_cast<std::string>(m_config->name()) + '.' + className
11268 Вызывает normalizeNamespaceMarkers(className)
11270 Вызывает writeSection( className, "", rootSection, stats.testInfo->okToFail() )
```

<a id="sym-1780460"></a>

## Catch::JunitReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11273 · function

```
void Catch::JunitReporter::writeSection(std::string const & className,std::string const & rootName,SectionNode const & sectionNode,bool testOkToFail)
```

AST · строки 11273–11318

```
11277 Объявляет — std::string name = trim( sectionNode.stats.sectionInfo.name );
11278 Если ( !rootName.empty() )
11279   Записывает в name значение rootName + '/' + name
11281 Если ( sectionNode.stats.assertions.total() > 0 || !sectionNode.stdOut.empty() || !sectionNode.stdErr.empty() )
11284   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( "testcase" );
11285   Если ( className.empty() )
11286     Вызывает xml.writeAttribute( "classname"_sr, name )
11287     Вызывает xml.writeAttribute( "name"_sr, "root"_sr )
11289   Иначе
11290     Вызывает xml.writeAttribute( "classname"_sr, className )
11291     Вызывает xml.writeAttribute( "name"_sr, name )
11293   Вызывает xml.writeAttribute( "time"_sr, formatDuration( sectionNode.stats.durationInSeconds ) )
11298   Вызывает xml.writeAttribute( "status"_sr, "run"_sr )
11300   Если (sectionNode.stats.assertions.failedButOk)
11301     Вызывает xml.scopedElement("skipped") .writeAttribute("message", "TEST_CASE tagged with !mayfail")
11305   Вызывает writeAssertions( sectionNode )
11308   Если ( !sectionNode.stdOut.empty() )
11309     Вызывает xml.scopedElement( "system-out" ).writeText( trim( sectionNode.stdOut ), XmlFormatting::Newline )
11310   Если ( !sectionNode.stdErr.empty() )
11311     Вызывает xml.scopedElement( "system-err" ).writeText( trim( sectionNode.stdErr ), XmlFormatting::Newline )
11313 Перебор — for( auto const& childNode : sectionNode.childSections )
11314   Если ( className.empty() )
11315     Вызывает writeSection( name, "", *childNode, testOkToFail )
11316   Иначе
11317     Вызывает writeSection( className, name, *childNode, testOkToFail )
```

<a id="sym-1780461"></a>

## Catch::JunitReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11320 · function

```
void Catch::JunitReporter::writeAssertions(SectionNode const & sectionNode)
```

AST · строки 11320–11326

```
11321 Перебор — for (auto const& assertionOrBenchmark : sectionNode.assertionsAndBenchmarks)
11322   Если (assertionOrBenchmark.isAssertion())
11323     Вызывает writeAssertion(assertionOrBenchmark.asAssertion())
```

<a id="sym-1780462"></a>

## Catch::JunitReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11328 · function

```
void Catch::JunitReporter::writeAssertion(AssertionStats const & stats)
```

AST · строки 11328–11387

```
11329 Объявляет — AssertionResult const& result = stats.assertionResult;
11330 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
11332   Объявляет — std::string elementName;
11333   Выбор ветви — switch( result.getResultType() )
11334     Ветка ResultWas::ThrewException
11335     Ветка ResultWas::FatalErrorCondition
11336       Записывает в elementName значение "error"
11337       Выходит из ближайшего цикла или switch — break;
11338     Ветка ResultWas::ExplicitFailure
11339     Ветка ResultWas::ExpressionFailed
11340     Ветка ResultWas::DidntThrowException
11341       Записывает в elementName значение "failure"
11342       Выходит из ближайшего цикла или switch — break;
11343     Ветка ResultWas::ExplicitSkip
11344       Записывает в elementName значение "skipped"
11345       Выходит из ближайшего цикла или switch — break;
11347     Ветка ResultWas::Info
11348     Ветка ResultWas::Warning
11349     Ветка ResultWas::Ok
11350     Ветка ResultWas::Unknown
11351     Ветка ResultWas::FailureBit
11352     Ветка ResultWas::Exception
11353       Записывает в elementName значение "internalError"
11354       Выходит из ближайшего цикла или switch — break;
11357   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement( elementName );
11359   Вызывает xml.writeAttribute( "message"_sr, result.getExpression() )
11360   Вызывает xml.writeAttribute( "type"_sr, result.getTestMacroName() )
11362   Объявляет — ReusableStringStream rss;
11363   Если ( result.getResultType() == ResultWas::ExplicitSkip )
11364     Операция — rss << "SKIPPED\n"
11365   Иначе
11366     Операция — rss << "FAILED" << ":\n"
11367     Если (result.hasExpression())
11368       Операция — rss << "  "
11369       Операция — rss << result.getExpressionInMacro()
11370       Операция — rss << '\n'
11372     Если (result.hasExpandedExpression())
11373       Операция — rss << "with expansion:\n"
11374       Операция — rss << TextFlow::Column(result.getExpandedExpression()).indent(2) << '\n'
11378   Если ( result.hasMessage() )
11379     Операция — rss << result.getMessage() << '\n'
11380   Перебор — for( auto const& msg : stats.infoMessages )
11381     Если ( msg.type == ResultWas::Info )
11382       Операция — rss << msg.message << '\n'
11384   Операция — rss << "at " << result.getSourceInfo()
11385   Вызывает xml.writeText( rss.str(), XmlFormatting::Newline )
```

<a id="sym-1780463"></a>

## Catch::MultiReporter::updatePreferences

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11397 · function

```
void Catch::MultiReporter::updatePreferences(IEventListener const & reporterish)
```

AST · строки 11397–11404

```
11398 Обновляет m_preferences.shouldRedirectStdOut операцией |= с reporterish.getPreferences().shouldRedirectStdOut
11400 Обновляет m_preferences.shouldReportAllAssertions операцией |= с reporterish.getPreferences().shouldReportAllAssertions
11402 Обновляет m_preferences.shouldReportAllAssertionStarts операцией |= с reporterish.getPreferences().shouldReportAllAssertionStarts
```

<a id="sym-1780464"></a>

## Catch::MultiReporter::addListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11406 · function

```
void Catch::MultiReporter::addListener(IEventListenerPtr && listener)
```

AST · строки 11406–11410

```
11407 Вызывает updatePreferences(*listener)
11408 Вызывает m_reporterLikes.insert(m_reporterLikes.begin() + m_insertedListeners, CATCH_MOVE(listener) )
11409 Операция — ++m_insertedListeners
```

<a id="sym-1780465"></a>

## Catch::MultiReporter::addReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11412 · function

```
void Catch::MultiReporter::addReporter(IEventListenerPtr && reporter)
```

AST · строки 11412–11425

```
11413 Вызывает updatePreferences(*reporter)
11420 Обновляет m_haveNoncapturingReporters операцией |= с !reporter->getPreferences().shouldRedirectStdOut
11424 Вызывает m_reporterLikes.push_back( CATCH_MOVE( reporter ) )
```

<a id="sym-1780466"></a>

## Catch::MultiReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11427 · function

```
void Catch::MultiReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 11427–11431

```
11428 Перебор — for ( auto& reporterish : m_reporterLikes )
11429   Вызывает reporterish->noMatchingTestCases( unmatchedSpec )
```

<a id="sym-1780467"></a>

## Catch::MultiReporter::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11433 · function

```
void Catch::MultiReporter::fatalErrorEncountered(StringRef error)
```

AST · строки 11433–11437

```
11434 Перебор — for ( auto& reporterish : m_reporterLikes )
11435   Вызывает reporterish->fatalErrorEncountered( error )
```

<a id="sym-1780468"></a>

## Catch::MultiReporter::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11439 · function

```
void Catch::MultiReporter::reportInvalidTestSpec(StringRef arg)
```

AST · строки 11439–11443

```
11440 Перебор — for ( auto& reporterish : m_reporterLikes )
11441   Вызывает reporterish->reportInvalidTestSpec( arg )
```

<a id="sym-1780469"></a>

## Catch::MultiReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11445 · function

```
void Catch::MultiReporter::benchmarkPreparing(StringRef name)
```

AST · строки 11445–11449

```
11446 Перебор — for (auto& reporterish : m_reporterLikes)
11447   Вызывает reporterish->benchmarkPreparing(name)
```

<a id="sym-1780470"></a>

## Catch::MultiReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11450 · function

```
void Catch::MultiReporter::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

AST · строки 11450–11454

```
11451 Перебор — for ( auto& reporterish : m_reporterLikes )
11452   Вызывает reporterish->benchmarkStarting( benchmarkInfo )
```

<a id="sym-1780471"></a>

## Catch::MultiReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11455 · function

```
void Catch::MultiReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 11455–11459

```
11456 Перебор — for ( auto& reporterish : m_reporterLikes )
11457   Вызывает reporterish->benchmarkEnded( benchmarkStats )
```

<a id="sym-1780472"></a>

## Catch::MultiReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11461 · function

```
void Catch::MultiReporter::benchmarkFailed(StringRef error)
```

AST · строки 11461–11465

```
11462 Перебор — for (auto& reporterish : m_reporterLikes)
11463   Вызывает reporterish->benchmarkFailed(error)
```

<a id="sym-1780473"></a>

## Catch::MultiReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11467 · function

```
void Catch::MultiReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

AST · строки 11467–11471

```
11468 Перебор — for ( auto& reporterish : m_reporterLikes )
11469   Вызывает reporterish->testRunStarting( testRunInfo )
```

<a id="sym-1780474"></a>

## Catch::MultiReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11473 · function

```
void Catch::MultiReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 11473–11477

```
11474 Перебор — for ( auto& reporterish : m_reporterLikes )
11475   Вызывает reporterish->testCaseStarting( testInfo )
```

<a id="sym-1780475"></a>

## Catch::MultiReporter::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11480 · function

```
void Catch::MultiReporter::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

AST · строки 11480–11485

```
11482 Перебор — for ( auto& reporterish : m_reporterLikes )
11483   Вызывает reporterish->testCasePartialStarting( testInfo, partNumber )
```

<a id="sym-1780476"></a>

## Catch::MultiReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11487 · function

```
void Catch::MultiReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 11487–11491

```
11488 Перебор — for ( auto& reporterish : m_reporterLikes )
11489   Вызывает reporterish->sectionStarting( sectionInfo )
```

<a id="sym-1780477"></a>

## Catch::MultiReporter::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11493 · function

```
void Catch::MultiReporter::assertionStarting(AssertionInfo const & assertionInfo)
```

AST · строки 11493–11497

```
11494 Перебор — for ( auto& reporterish : m_reporterLikes )
11495   Вызывает reporterish->assertionStarting( assertionInfo )
```

<a id="sym-1780478"></a>

## Catch::MultiReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11499 · function

```
void Catch::MultiReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 11499–11510

```
11500 Объявляет — const bool reportByDefault = assertionStats.assertionResult.getResultType() != ResultWas::Ok || m_config->includeSuccessfulResults();
11504 Перебор — for ( auto & reporterish : m_reporterLikes )
11505   Если ( reportByDefault || reporterish->getPreferences().shouldReportAllAssertions )
11507     Вызывает reporterish->assertionEnded( assertionStats )
```

<a id="sym-1780479"></a>

## Catch::MultiReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11512 · function

```
void Catch::MultiReporter::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 11512–11516

```
11513 Перебор — for ( auto& reporterish : m_reporterLikes )
11514   Вызывает reporterish->sectionEnded( sectionStats )
```

<a id="sym-1780480"></a>

## Catch::MultiReporter::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11518 · function

```
void Catch::MultiReporter::testCasePartialEnded(TestCaseStats const & testStats,uint64_t partNumber)
```

AST · строки 11518–11533

```
11520 Если ( m_preferences.shouldRedirectStdOut && m_haveNoncapturingReporters )
11522   Если ( !testStats.stdOut.empty() )
11523     Операция — Catch::cout() << testStats.stdOut << std::flush
11525   Если ( !testStats.stdErr.empty() )
11526     Операция — Catch::cerr() << testStats.stdErr << std::flush
11530 Перебор — for ( auto& reporterish : m_reporterLikes )
11531   Вызывает reporterish->testCasePartialEnded( testStats, partNumber )
```

<a id="sym-1780481"></a>

## Catch::MultiReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11535 · function

```
void Catch::MultiReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 11535–11539

```
11536 Перебор — for ( auto& reporterish : m_reporterLikes )
11537   Вызывает reporterish->testCaseEnded( testCaseStats )
```

<a id="sym-1780482"></a>

## Catch::MultiReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11541 · function

```
void Catch::MultiReporter::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 11541–11545

```
11542 Перебор — for ( auto& reporterish : m_reporterLikes )
11543   Вызывает reporterish->testRunEnded( testRunStats )
```

<a id="sym-1780483"></a>

## Catch::MultiReporter::skipTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11548 · function

```
void Catch::MultiReporter::skipTest(TestCaseInfo const & testInfo)
```

AST · строки 11548–11552

```
11549 Перебор — for ( auto& reporterish : m_reporterLikes )
11550   Вызывает reporterish->skipTest( testInfo )
```

<a id="sym-1780484"></a>

## Catch::MultiReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11554 · function

```
void Catch::MultiReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 11554–11558

```
11555 Перебор — for (auto& reporterish : m_reporterLikes)
11556   Вызывает reporterish->listReporters(descriptions)
```

<a id="sym-1780485"></a>

## Catch::MultiReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11560 · function

```
void Catch::MultiReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 11560–11565

```
11562 Перебор — for ( auto& reporterish : m_reporterLikes )
11563   Вызывает reporterish->listListeners( descriptions )
```

<a id="sym-1780486"></a>

## Catch::MultiReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11567 · function

```
void Catch::MultiReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 11567–11571

```
11568 Перебор — for (auto& reporterish : m_reporterLikes)
11569   Вызывает reporterish->listTests(tests)
```

<a id="sym-1780487"></a>

## Catch::MultiReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11573 · function

```
void Catch::MultiReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 11573–11577

```
11574 Перебор — for (auto& reporterish : m_reporterLikes)
11575   Вызывает reporterish->listTags(tags)
```

<a id="sym-1780488"></a>

## Catch::Detail::registerReporterImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11588 · function

```
void Catch::Detail::registerReporterImpl(std::string const & name,IReporterFactoryPtr reporterPtr)
```

AST с фрагментами · строки 11588–11599

```
11590 Операция — CATCH_TRY { getMutableRegistryHub().registerReporter( name, CATCH_MOVE( reporterPtr ) )
```

<a id="sym-1780489"></a>

## Catch::Detail::registerListenerImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11601 · function

```
void Catch::Detail::registerListenerImpl(Detail::unique_ptr<EventListenerFactory> listenerFactory)
```

AST · строки 11601–11603

```
11602 Вызывает getMutableRegistryHub().registerListener( CATCH_MOVE(listenerFactory) )
```

<a id="sym-1780490"></a>

## Catch::__anonc48784105811::createMetadataString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11617 · function

```
std::string Catch::__anonc48784105811::createMetadataString(IConfig const & config)
```

AST · строки 11617–11626

```
11618 Объявляет — ReusableStringStream sstr;
11619 Если ( config.testSpec().hasFilters() )
11620   Операция — sstr << "filters='" << config.testSpec() << "' "
11624 Операция — sstr << "rng-seed=" << config.rngSeed()
11625 Возвращает sstr.str()
```

<a id="sym-1780491"></a>

## Catch::SonarQubeReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11629 · function

```
void Catch::SonarQubeReporter::testRunStarting(TestRunInfo const & testRunInfo)
```

AST · строки 11629–11635

```
11630 Вызывает CumulativeReporterBase::testRunStarting(testRunInfo)
11632 Вызывает xml.writeComment( createMetadataString( *m_config ) )
11633 Вызывает xml.startElement("testExecutions")
11634 Вызывает xml.writeAttribute("version"_sr, '1')
```

<a id="sym-1780492"></a>

## Catch::SonarQubeReporter::writeRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11637 · function

```
void Catch::SonarQubeReporter::writeRun(TestRunNode const & runNode)
```

AST · строки 11637–11648

```
11638 Объявляет — std::map<StringRef, std::vector<TestCaseNode const*>> testsPerFile;
11640 Перебор — for ( auto const& child : runNode.children )
11641   Вызывает testsPerFile[child->value.testInfo->lineInfo.file].push_back( child.get() )
11645 Перебор — for ( auto const& kv : testsPerFile )
11646   Вызывает writeTestFile( kv.first, kv.second )
```

<a id="sym-1780493"></a>

## Catch::SonarQubeReporter::writeTestFile

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11650 · function

```
void Catch::SonarQubeReporter::writeTestFile(StringRef filename,std::vector<TestCaseNode const * > const & testCaseNodes)
```

AST · строки 11650–11656

```
11651 Объявляет — XmlWriter::ScopedElement e = xml.scopedElement("file");
11652 Вызывает xml.writeAttribute("path"_sr, filename)
11654 Перебор — for (auto const& child : testCaseNodes)
11655   Вызывает writeTestCase(*child)
```

<a id="sym-1780494"></a>

## Catch::SonarQubeReporter::writeTestCase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11658 · function

```
void Catch::SonarQubeReporter::writeTestCase(TestCaseNode const & testCaseNode)
```

AST · строки 11658–11664

```
11661 Вызывает assert(testCaseNode.children.size() == 1)
11662 Объявляет — SectionNode const& rootSection = *testCaseNode.children.front();
11663 Вызывает writeSection("", rootSection, testCaseNode.value.testInfo->okToFail())
```

<a id="sym-1780495"></a>

## Catch::SonarQubeReporter::writeSection

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11666 · function

```
void Catch::SonarQubeReporter::writeSection(std::string const & rootName,SectionNode const & sectionNode,bool okToFail)
```

AST · строки 11666–11683

```
11667 Объявляет — std::string name = trim(sectionNode.stats.sectionInfo.name);
11668 Если (!rootName.empty())
11669   Записывает в name значение rootName + '/' + name
11671 Если ( sectionNode.stats.assertions.total() > 0 || !sectionNode.stdOut.empty() || !sectionNode.stdErr.empty() )
11674   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement("testCase");
11675   Вызывает xml.writeAttribute("name"_sr, name)
11676   Вызывает xml.writeAttribute("duration"_sr, static_cast<long>(sectionNode.stats.durationInSeconds * 1000))
11678   Вызывает writeAssertions(sectionNode, okToFail)
11681 Перебор — for (auto const& childNode : sectionNode.childSections)
11682   Вызывает writeSection(name, *childNode, okToFail)
```

<a id="sym-1780496"></a>

## Catch::SonarQubeReporter::writeAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11685 · function

```
void Catch::SonarQubeReporter::writeAssertions(SectionNode const & sectionNode,bool okToFail)
```

AST · строки 11685–11691

```
11686 Перебор — for (auto const& assertionOrBenchmark : sectionNode.assertionsAndBenchmarks)
11687   Если (assertionOrBenchmark.isAssertion())
11688     Вызывает writeAssertion(assertionOrBenchmark.asAssertion(), okToFail)
```

<a id="sym-1780497"></a>

## Catch::SonarQubeReporter::writeAssertion

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11693 · function

```
void Catch::SonarQubeReporter::writeAssertion(AssertionStats const & stats,bool okToFail)
```

AST · строки 11693–11755

```
11694 Объявляет — AssertionResult const& result = stats.assertionResult;
11695 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
11697   Объявляет — std::string elementName;
11698   Если (okToFail)
11699     Записывает в elementName значение "skipped"
11700   Иначе
11701     Выбор ветви — switch (result.getResultType())
11702       Ветка ResultWas::ThrewException
11703       Ветка ResultWas::FatalErrorCondition
11704         Записывает в elementName значение "error"
11705         Выходит из ближайшего цикла или switch — break;
11706       Ветка ResultWas::ExplicitFailure
11707       Ветка ResultWas::ExpressionFailed
11708       Ветка ResultWas::DidntThrowException
11709         Записывает в elementName значение "failure"
11710         Выходит из ближайшего цикла или switch — break;
11711       Ветка ResultWas::ExplicitSkip
11712         Записывает в elementName значение "skipped"
11713         Выходит из ближайшего цикла или switch — break;
11715       Ветка ResultWas::Info
11716       Ветка ResultWas::Warning
11717       Ветка ResultWas::Ok
11718       Ветка ResultWas::Unknown
11719       Ветка ResultWas::FailureBit
11720       Ветка ResultWas::Exception
11721         Записывает в elementName значение "internalError"
11722         Выходит из ближайшего цикла или switch — break;
11726   Объявляет — XmlWriter::ScopedElement e = xml.scopedElement(elementName);
11728   Объявляет — ReusableStringStream messageRss;
11729   Операция — messageRss << result.getTestMacroName() << '(' << result.getExpression() << ')'
11730   Вызывает xml.writeAttribute("message"_sr, messageRss.str())
11732   Объявляет — ReusableStringStream textRss;
11733   Если ( result.getResultType() == ResultWas::ExplicitSkip )
11734     Операция — textRss << "SKIPPED\n"
11735   Иначе
11736     Операция — textRss << "FAILED:\n"
11737     Если (result.hasExpression())
11738       Операция — textRss << '\t' << result.getExpressionInMacro() << '\n'
11740     Если (result.hasExpandedExpression())
11741       Операция — textRss << "with expansion:\n\t" << result.getExpandedExpression() << '\n'
11745   Если (result.hasMessage())
11746     Операция — textRss << result.getMessage() << '\n'
11748   Перебор — for (auto const& msg : stats.infoMessages)
11749     Если (msg.type == ResultWas::Info)
11750       Операция — textRss << msg.message << '\n'
11752   Операция — textRss << "at " << result.getSourceInfo()
11753   Вызывает xml.writeText(textRss.str(), XmlFormatting::Newline)
```

<a id="sym-1780498"></a>

## Catch::StreamingReporterBase::~StreamingReporterBase

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11763 · prototype

```
Catch::StreamingReporterBase::~StreamingReporterBase()
```

Явное объявление · строки 11763–11763

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780499"></a>

## Catch::StreamingReporterBase::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11766 · function

```
void Catch::StreamingReporterBase::testRunStarting(TestRunInfo const & _testRunInfo)
```

Выполняет присваивание currentTestRunInfo из _testRunInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11766–11768

```
11767 Записывает в currentTestRunInfo значение _testRunInfo
```

<a id="sym-1780500"></a>

## Catch::StreamingReporterBase::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11770 · function

```
void Catch::StreamingReporterBase::testRunEnded(TestRunStats const &)
```

Выполняет присваивание currentTestCaseInfo из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11770–11772

```
11771 Записывает в currentTestCaseInfo значение nullptr
```

<a id="sym-1780501"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11792 · prototype

```
TapAssertionPrinter & Catch::__anonc48784105911::TapAssertionPrinter::operator =(TapAssertionPrinter const &)
```

Явное объявление · строки 11792–11792

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780502"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::TapAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11793 · prototype

```
Catch::__anonc48784105911::TapAssertionPrinter::TapAssertionPrinter(TapAssertionPrinter const &)
```

Явное объявление · строки 11793–11793

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780503"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::TapAssertionPrinter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11794 · function

```
Catch::__anonc48784105911::TapAssertionPrinter::TapAssertionPrinter(std::ostream & _stream,AssertionStats const & _stats,std::size_t _counter,ColourImpl * colour_)
```

AST · строки 11794–11801

```
11795 Инициализирует — : stream(_stream) , result(_stats.assertionResult) , messages(_stats.infoMessages) , itMessage(_stats.infoMessages.begin()) , printInfoMessages(true) , counter(_counter) , colourImpl( colour_ )
11801 Пустое тело функции.
```

<a id="sym-1780504"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::print

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11803 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::print()
```

AST · строки 11803–11877

```
11804 Записывает в itMessage значение messages.begin()
11806 Выбор ветви — switch (result.getResultType())
11807   Ветка ResultWas::Ok
11808     Вызывает printResultType(tapPassedString)
11809     Вызывает printOriginalExpression()
11810     Вызывает printReconstructedExpression()
11811     Если (!result.hasExpression())
11812       Вызывает printRemainingMessages(Colour::None)
11813     Иначе
11814       Вызывает printRemainingMessages()
11815     Выходит из ближайшего цикла или switch — break;
11816   Ветка ResultWas::ExpressionFailed
11817     Если (result.isOk())
11818       Вызывает printResultType(tapPassedString)
11819     Иначе
11820       Вызывает printResultType(tapFailedString)
11822     Вызывает printOriginalExpression()
11823     Вызывает printReconstructedExpression()
11824     Если (result.isOk())
11825       Вызывает printIssue(" # TODO")
11827     Вызывает printRemainingMessages()
11828     Выходит из ближайшего цикла или switch — break;
11829   Ветка ResultWas::ThrewException
11830     Вызывает printResultType(tapFailedString)
11831     Вызывает printIssue("unexpected exception with message:"_sr)
11832     Вызывает printMessage()
11833     Вызывает printExpressionWas()
11834     Вызывает printRemainingMessages()
11835     Выходит из ближайшего цикла или switch — break;
11836   Ветка ResultWas::FatalErrorCondition
11837     Вызывает printResultType(tapFailedString)
11838     Вызывает printIssue("fatal error condition with message:"_sr)
11839     Вызывает printMessage()
11840     Вызывает printExpressionWas()
11841     Вызывает printRemainingMessages()
11842     Выходит из ближайшего цикла или switch — break;
11843   Ветка ResultWas::DidntThrowException
11844     Вызывает printResultType(tapFailedString)
11845     Вызывает printIssue("expected exception, got none"_sr)
11846     Вызывает printExpressionWas()
11847     Вызывает printRemainingMessages()
11848     Выходит из ближайшего цикла или switch — break;
11849   Ветка ResultWas::Info
11850     Вызывает printResultType("info"_sr)
11851     Вызывает printMessage()
11852     Вызывает printRemainingMessages()
11853     Выходит из ближайшего цикла или switch — break;
11854   Ветка ResultWas::Warning
11855     Вызывает printResultType("warning"_sr)
11856     Вызывает printMessage()
11857     Вызывает printRemainingMessages()
11858     Выходит из ближайшего цикла или switch — break;
11859   Ветка ResultWas::ExplicitFailure
11860     Вызывает printResultType(tapFailedString)
11861     Вызывает printIssue("explicitly"_sr)
11862     Вызывает printRemainingMessages(Colour::None)
11863     Выходит из ближайшего цикла или switch — break;
11864   Ветка ResultWas::ExplicitSkip
11865     Вызывает printResultType(tapPassedString)
11866     Вызывает printIssue(" # SKIP"_sr)
11867     Вызывает printMessage()
11868     Вызывает printRemainingMessages()
11869     Выходит из ближайшего цикла или switch — break;
11871   Ветка ResultWas::Unknown
11872   Ветка ResultWas::FailureBit
11873   Ветка ResultWas::Exception
11874     Вызывает printResultType("** internal error **"_sr)
11875     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1780505"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printResultType

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11880 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printResultType(StringRef passOrFail) const
```

AST · строки 11880–11884

```
11881 Если (!passOrFail.empty())
11882   Операция — stream << passOrFail << ' ' << counter << " -"
```

<a id="sym-1780506"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printIssue

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11886 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printIssue(StringRef issue) const
```

AST · строки 11886–11888

```
11887 Операция — stream << ' ' << issue
```

<a id="sym-1780507"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printExpressionWas

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11890 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printExpressionWas()
```

AST · строки 11890–11897

```
11891 Если (result.hasExpression())
11892   Операция — stream << ';'
11893   Операция — stream << colourImpl->guardColour( tapDimColour ) << " expression was:"
11895   Вызывает printOriginalExpression()
```

<a id="sym-1780508"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printOriginalExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11899 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printOriginalExpression() const
```

AST · строки 11899–11903

```
11900 Если (result.hasExpression())
11901   Операция — stream << ' ' << result.getExpression()
```

<a id="sym-1780509"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11905 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printReconstructedExpression() const
```

AST · строки 11905–11913

```
11906 Если (result.hasExpandedExpression())
11907   Операция — stream << colourImpl->guardColour( tapDimColour ) << " for: "
11909   Объявляет — std::string expr = result.getExpandedExpression();
11910   Вызывает std::replace(expr.begin(), expr.end(), '\n', ' ')
11911   Операция — stream << expr
```

<a id="sym-1780510"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11915 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printMessage()
```

AST · строки 11915–11920

```
11916 Если (itMessage != messages.end())
11917   Операция — stream << " '" << itMessage->message << '\''
11918   Операция — ++itMessage
```

<a id="sym-1780511"></a>

## Catch::__anonc48784105911::TapAssertionPrinter::printRemainingMessages

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11922 · function

```
void Catch::__anonc48784105911::TapAssertionPrinter::printRemainingMessages(Colour::Code colour=tapDimColour)
```

AST · строки 11922–11943

```
11923 Если (itMessage == messages.end())
11924   Завершает вызов без значения
11928 Объявляет — std::vector<MessageInfo>::const_iterator itEnd = messages.end();
11929 Объявляет — const std::size_t N = static_cast<std::size_t>(itEnd - itMessage);
11931 Операция — stream << colourImpl->guardColour( colour ) << " with " << pluralise( N, "message"_sr ) << ':'
11934 Цикл — for (; itMessage != itEnd; )
11936   Если (printInfoMessages || itMessage->type != ResultWas::Info)
11937     Операция — stream << " '" << itMessage->message << '\''
11938     Если (++itMessage != itEnd)
11939       Операция — stream << colourImpl->guardColour(tapDimColour) << " and"
```

<a id="sym-1780512"></a>

## Catch::TAPReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11957 · function

```
void Catch::TAPReporter::testRunStarting(TestRunInfo const &)
```

AST · строки 11957–11963

```
11958 Если ( m_config->testSpec().hasFilters() )
11959   Операция — m_stream << "# filters: " << m_config->testSpec() << '\n'
11961 Операция — m_stream << "# rng-seed: " << m_config->rngSeed() << '\n' << std::flush
```

<a id="sym-1780513"></a>

## Catch::TAPReporter::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11965 · function

```
void Catch::TAPReporter::noMatchingTestCases(StringRef unmatchedSpec)
```

AST · строки 11965–11967

```
11966 Операция — m_stream << "# No test cases matched '" << unmatchedSpec << "'\n"
```

<a id="sym-1780514"></a>

## Catch::TAPReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11969 · function

```
void Catch::TAPReporter::assertionEnded(AssertionStats const & _assertionStats)
```

AST · строки 11969–11977

```
11970 Операция — ++counter
11972 Операция — m_stream << "# " << currentTestCaseInfo->name << '\n'
11973 Объявляет — TapAssertionPrinter printer(m_stream, _assertionStats, counter, m_colour.get());
11974 Вызывает printer.print()
11976 Операция — m_stream << '\n' << std::flush
```

<a id="sym-1780515"></a>

## Catch::TAPReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 11979 · function

```
void Catch::TAPReporter::testRunEnded(TestRunStats const & _testRunStats)
```

AST · строки 11979–11986

```
11980 Операция — m_stream << "1.." << _testRunStats.totals.assertions.total()
11981 Если (_testRunStats.totals.testCases.total() == 0)
11982   Операция — m_stream << " # Skipped: No tests ran."
11984 Операция — m_stream << "\n\n" << std::flush
11985 Вызывает StreamingReporterBase::testRunEnded(_testRunStats)
```

<a id="sym-1780516"></a>

## Catch::__anonc48784105a11::printHeaderString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12004 · function

```
void Catch::__anonc48784105a11::printHeaderString(std::ostream & os,std::string const & _string,std::size_t indent=0)
```

AST · строки 12004–12013

```
12005 Объявляет — std::size_t i = _string.find(": ");
12006 Если (i != std::string::npos)
12007   Обновляет i операцией += с 2
12008 Иначе
12009   Записывает в i значение 0
12010 Операция — os << TextFlow::Column(_string) .indent(indent + i) .initialIndent(indent) << '\n'
```

<a id="sym-1780517"></a>

## Catch::__anonc48784105a11::escape

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12015 · function

```
std::string Catch::__anonc48784105a11::escape(StringRef str)
```

AST · строки 12015–12024

```
12016 Объявляет — std::string escaped = static_cast<std::string>(str);
12017 Вызывает replaceInPlace(escaped, "|", "||")
12018 Вызывает replaceInPlace(escaped, "'", "|'")
12019 Вызывает replaceInPlace(escaped, "\n", "|n")
12020 Вызывает replaceInPlace(escaped, "\r", "|r")
12021 Вызывает replaceInPlace(escaped, "[", "|[")
12022 Вызывает replaceInPlace(escaped, "]", "|]")
12023 Возвращает escaped
```

<a id="sym-1780518"></a>

## Catch::TeamCityReporter::~TeamCityReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12028 · prototype

```
Catch::TeamCityReporter::~TeamCityReporter()
```

Явное объявление · строки 12028–12028

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780519"></a>

## Catch::TeamCityReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12030 · function

```
void Catch::TeamCityReporter::testRunStarting(TestRunInfo const & runInfo)
```

AST · строки 12030–12033

```
12031 Операция — m_stream << "##teamcity[testSuiteStarted name='" << escape( runInfo.name ) << "']\n"
```

<a id="sym-1780520"></a>

## Catch::TeamCityReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12035 · function

```
void Catch::TeamCityReporter::testRunEnded(TestRunStats const & runStats)
```

AST · строки 12035–12038

```
12036 Операция — m_stream << "##teamcity[testSuiteFinished name='" << escape( runStats.runInfo.name ) << "']\n"
```

<a id="sym-1780521"></a>

## Catch::TeamCityReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12040 · function

```
void Catch::TeamCityReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 12040–12110

```
12041 Объявляет — AssertionResult const& result = assertionStats.assertionResult;
12042 Если ( !result.isOk() || result.getResultType() == ResultWas::ExplicitSkip )
12045   Объявляет — ReusableStringStream msg;
12046   Если (!m_headerPrintedForThisSection)
12047     Вызывает printSectionHeader(msg.get())
12048   Записывает в m_headerPrintedForThisSection значение true
12050   Операция — msg << result.getSourceInfo() << '\n'
12052   Выбор ветви — switch (result.getResultType())
12053     Ветка ResultWas::ExpressionFailed
12054       Операция — msg << "expression failed"
12055       Выходит из ближайшего цикла или switch — break;
12056     Ветка ResultWas::ThrewException
12057       Операция — msg << "unexpected exception"
12058       Выходит из ближайшего цикла или switch — break;
12059     Ветка ResultWas::FatalErrorCondition
12060       Операция — msg << "fatal error condition"
12061       Выходит из ближайшего цикла или switch — break;
12062     Ветка ResultWas::DidntThrowException
12063       Операция — msg << "no exception was thrown where one was expected"
12064       Выходит из ближайшего цикла или switch — break;
12065     Ветка ResultWas::ExplicitFailure
12066       Операция — msg << "explicit failure"
12067       Выходит из ближайшего цикла или switch — break;
12068     Ветка ResultWas::ExplicitSkip
12069       Операция — msg << "explicit skip"
12070       Выходит из ближайшего цикла или switch — break;
12073     Ветка ResultWas::Ok
12074     Ветка ResultWas::Info
12075     Ветка ResultWas::Warning
12076       Вызывает CATCH_ERROR("Internal error in TeamCity reporter")
12078     Ветка ResultWas::Unknown
12079     Ветка ResultWas::FailureBit
12080     Ветка ResultWas::Exception
12081       Вызывает CATCH_ERROR("Not implemented")
12083   Если (assertionStats.infoMessages.size() == 1)
12084     Операция — msg << " with message:"
12085   Если (assertionStats.infoMessages.size() > 1)
12086     Операция — msg << " with messages:"
12087   Перебор — for (auto const& messageInfo : assertionStats.infoMessages)
12088     Операция — msg << "\n  \"" << messageInfo.message << '"'
12091   Если (result.hasExpression())
12092     Операция — msg << "\n  " << result.getExpressionInMacro() << "\n" "with expansion:\n" "  " << result.getExpandedExpression() << '\n'
12098   Если ( result.getResultType() == ResultWas::ExplicitSkip )
12099     Операция — m_stream << "##teamcity[testIgnored"
12100   Иначе
12100     Если ( currentTestCaseInfo->okToFail() )
12101       Операция — msg << "- failure ignore as test marked as 'ok to fail'\n"
12102       Операция — m_stream << "##teamcity[testIgnored"
12103     Иначе
12104       Операция — m_stream << "##teamcity[testFailed"
12106   Операция — m_stream << " name='" << escape( currentTestCaseInfo->name ) << '\'' << " message='" << escape( msg.str() ) << '\'' << "]\n"
12109 Вызывает m_stream.flush()
```

<a id="sym-1780522"></a>

## Catch::TeamCityReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12112 · function

```
void Catch::TeamCityReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 12112–12118

```
12113 Вызывает m_testTimer.start()
12114 Вызывает StreamingReporterBase::testCaseStarting(testInfo)
12115 Операция — m_stream << "##teamcity[testStarted name='" << escape(testInfo.name) << "']\n"
12117 Вызывает m_stream.flush()
```

<a id="sym-1780523"></a>

## Catch::TeamCityReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12120 · function

```
void Catch::TeamCityReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 12120–12135

```
12121 Вызывает StreamingReporterBase::testCaseEnded(testCaseStats)
12122 Объявляет — auto const& testCaseInfo = *testCaseStats.testInfo;
12123 Если (!testCaseStats.stdOut.empty())
12124   Операция — m_stream << "##teamcity[testStdOut name='" << escape(testCaseInfo.name) << "' out='" << escape(testCaseStats.stdOut) << "']\n"
12127 Если (!testCaseStats.stdErr.empty())
12128   Операция — m_stream << "##teamcity[testStdErr name='" << escape(testCaseInfo.name) << "' out='" << escape(testCaseStats.stdErr) << "']\n"
12131 Операция — m_stream << "##teamcity[testFinished name='" << escape(testCaseInfo.name) << "' duration='" << m_testTimer.getElapsedMilliseconds() << "']\n"
12134 Вызывает m_stream.flush()
```

<a id="sym-1780524"></a>

## Catch::TeamCityReporter::printSectionHeader

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12137 · function

```
void Catch::TeamCityReporter::printSectionHeader(std::ostream & os)
```

AST · строки 12137–12155

```
12138 Вызывает assert(!m_sectionStack.empty())
12140 Если (m_sectionStack.size() > 1)
12141   Операция — os << lineOfChars('-') << '\n'
12143   Объявляет — std::vector<SectionInfo>::const_iterator it = m_sectionStack.begin() + 1, // Skip first section (test case) itEnd = m_sectionStack.end();
12146   Цикл — for (; it != itEnd; ++it)
12147     Вызывает printHeaderString(os, it->name)
12148   Операция — os << lineOfChars('-') << '\n'
12151 Объявляет — SourceLineInfo lineInfo = m_sectionStack.front().lineInfo;
12153 Операция — os << lineInfo << '\n'
12154 Операция — os << lineOfChars('.') << "\n\n"
```

<a id="sym-1780525"></a>

## Catch::XmlReporter::XmlReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12170 · function

```
Catch::XmlReporter::XmlReporter(ReporterConfig && _config)
```

AST · строки 12170–12177

```
12171 Инициализирует — : StreamingReporterBase( CATCH_MOVE(_config) ), m_xml(m_stream)
12174 Записывает в m_preferences.shouldRedirectStdOut значение true
12175 Записывает в m_preferences.shouldReportAllAssertions значение true
12176 Записывает в m_preferences.shouldReportAllAssertionStarts значение false
```

<a id="sym-1780526"></a>

## Catch::XmlReporter::~XmlReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12179 · prototype

```
Catch::XmlReporter::~XmlReporter()
```

Явное объявление · строки 12179–12179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780527"></a>

## Catch::XmlReporter::getDescription

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12181 · function

```
std::string Catch::XmlReporter::getDescription()
```

AST · строки 12181–12183

```
12182 Возвращает "Reports test results as an XML document"
```

<a id="sym-1780528"></a>

## Catch::XmlReporter::getStylesheetRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12185 · function

```
std::string Catch::XmlReporter::getStylesheetRef() const
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12185–12187

```
12186 Возвращает std::string()
```

<a id="sym-1780529"></a>

## Catch::XmlReporter::writeSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12189 · function

```
void Catch::XmlReporter::writeSourceInfo(SourceLineInfo const & sourceInfo)
```

AST · строки 12189–12193

```
12190 Вызывает m_xml .writeAttribute( "filename"_sr, sourceInfo.file ) .writeAttribute( "line"_sr, sourceInfo.line )
```

<a id="sym-1780530"></a>

## Catch::XmlReporter::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12195 · function

```
void Catch::XmlReporter::testRunStarting(TestRunInfo const & testInfo)
```

AST · строки 12195–12208

```
12196 Вызывает StreamingReporterBase::testRunStarting( testInfo )
12197 Объявляет — std::string stylesheetRef = getStylesheetRef();
12198 Если ( !stylesheetRef.empty() )
12199   Вызывает m_xml.writeStylesheetRef( stylesheetRef )
12200 Вызывает m_xml.startElement("Catch2TestRun") .writeAttribute("name"_sr, m_config->name()) .writeAttribute("rng-seed"_sr, m_config->rngSeed()) .writeAttribute("xml-format-version"_sr, 3) .writeAttribute("catch2-version"_sr, libraryVersion())
12205 Если ( m_config->testSpec().hasFilters() )
12206   Вызывает m_xml.writeAttribute( "filters"_sr, m_config->testSpec() )
```

<a id="sym-1780531"></a>

## Catch::XmlReporter::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12210 · function

```
void Catch::XmlReporter::testCaseStarting(TestCaseInfo const & testInfo)
```

AST · строки 12210–12221

```
12211 Вызывает StreamingReporterBase::testCaseStarting(testInfo)
12212 Вызывает m_xml.startElement( "TestCase" ) .writeAttribute( "name"_sr, trim( StringRef(testInfo.name) ) ) .writeAttribute( "tags"_sr, testInfo.tagsAsString() )
12216 Вызывает writeSourceInfo( testInfo.lineInfo )
12218 Если ( m_config->showDurations() == ShowDurations::Always )
12219   Вызывает m_testCaseTimer.start()
12220 Вызывает m_xml.ensureTagClosed()
```

<a id="sym-1780532"></a>

## Catch::XmlReporter::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12223 · function

```
void Catch::XmlReporter::sectionStarting(SectionInfo const & sectionInfo)
```

AST · строки 12223–12231

```
12224 Вызывает StreamingReporterBase::sectionStarting( sectionInfo )
12225 Если ( m_sectionDepth++ > 0 )
12226   Вызывает m_xml.startElement( "Section" ) .writeAttribute( "name"_sr, trim( StringRef(sectionInfo.name) ) )
12228   Вызывает writeSourceInfo( sectionInfo.lineInfo )
12229   Вызывает m_xml.ensureTagClosed()
```

<a id="sym-1780533"></a>

## Catch::XmlReporter::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12233 · function

```
void Catch::XmlReporter::assertionEnded(AssertionStats const & assertionStats)
```

AST · строки 12233–12313

```
12235 Объявляет — AssertionResult const& result = assertionStats.assertionResult;
12237 Объявляет — bool includeResults = m_config->includeSuccessfulResults() || !result.isOk();
12239 Если ( includeResults || result.getResultType() == ResultWas::Warning )
12241   Перебор — for( auto const& msg : assertionStats.infoMessages )
12242     Если ( msg.type == ResultWas::Info && includeResults )
12243       Объявляет — auto t = m_xml.scopedElement( "Info" );
12244       Вызывает writeSourceInfo( msg.lineInfo )
12245       Вызывает t.writeText( msg.message )
12246     Иначе
12246       Если ( msg.type == ResultWas::Warning )
12247         Объявляет — auto t = m_xml.scopedElement( "Warning" );
12248         Вызывает writeSourceInfo( msg.lineInfo )
12249         Вызывает t.writeText( msg.message )
12255 Если ( !includeResults && result.getResultType() != ResultWas::Warning && result.getResultType() != ResultWas::ExplicitSkip )
12257   Завершает вызов без значения
12261 Если ( result.hasExpression() )
12262   Вызывает m_xml.startElement( "Expression" ) .writeAttribute( "success"_sr, result.succeeded() ) .writeAttribute( "type"_sr, result.getTestMacroName() )
12266   Вызывает writeSourceInfo( result.getSourceInfo() )
12268   Вызывает m_xml.scopedElement( "Original" ) .writeText( result.getExpression() )
12270   Вызывает m_xml.scopedElement( "Expanded" ) .writeText( result.getExpandedExpression() )
12275 Выбор ветви — switch( result.getResultType() )
12276   Ветка ResultWas::ThrewException
12277     Вызывает m_xml.startElement( "Exception" )
12278     Вызывает writeSourceInfo( result.getSourceInfo() )
12279     Вызывает m_xml.writeText( result.getMessage() )
12280     Вызывает m_xml.endElement()
12281     Выходит из ближайшего цикла или switch — break;
12282   Ветка ResultWas::FatalErrorCondition
12283     Вызывает m_xml.startElement( "FatalErrorCondition" )
12284     Вызывает writeSourceInfo( result.getSourceInfo() )
12285     Вызывает m_xml.writeText( result.getMessage() )
12286     Вызывает m_xml.endElement()
12287     Выходит из ближайшего цикла или switch — break;
12288   Ветка ResultWas::Info
12289     Вызывает m_xml.scopedElement( "Info" ) .writeText( result.getMessage() )
12291     Выходит из ближайшего цикла или switch — break;
12292   Ветка ResultWas::Warning
12294     Выходит из ближайшего цикла или switch — break;
12295   Ветка ResultWas::ExplicitFailure
12296     Вызывает m_xml.startElement( "Failure" )
12297     Вызывает writeSourceInfo( result.getSourceInfo() )
12298     Вызывает m_xml.writeText( result.getMessage() )
12299     Вызывает m_xml.endElement()
12300     Выходит из ближайшего цикла или switch — break;
12301   Ветка ResultWas::ExplicitSkip
12302     Вызывает m_xml.startElement( "Skip" )
12303     Вызывает writeSourceInfo( result.getSourceInfo() )
12304     Вызывает m_xml.writeText( result.getMessage() )
12305     Вызывает m_xml.endElement()
12306     Выходит из ближайшего цикла или switch — break;
12307   Ветка default
12308     Выходит из ближайшего цикла или switch — break;
12311 Если ( result.hasExpression() )
12312   Вызывает m_xml.endElement()
```

<a id="sym-1780534"></a>

## Catch::XmlReporter::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12315 · function

```
void Catch::XmlReporter::sectionEnded(SectionStats const & sectionStats)
```

AST · строки 12315–12331

```
12316 Вызывает StreamingReporterBase::sectionEnded( sectionStats )
12317 Если ( --m_sectionDepth > 0 )
12319   Объявляет — XmlWriter::ScopedElement e = m_xml.scopedElement( "OverallResults" );
12320   Вызывает e.writeAttribute( "successes"_sr, sectionStats.assertions.passed )
12321   Вызывает e.writeAttribute( "failures"_sr, sectionStats.assertions.failed )
12322   Вызывает e.writeAttribute( "expectedFailures"_sr, sectionStats.assertions.failedButOk )
12323   Вызывает e.writeAttribute( "skipped"_sr, sectionStats.assertions.skipped > 0 )
12325   Если ( m_config->showDurations() == ShowDurations::Always )
12326     Вызывает e.writeAttribute( "durationInSeconds"_sr, sectionStats.durationInSeconds )
12329   Вызывает m_xml.endElement()
```

<a id="sym-1780535"></a>

## Catch::XmlReporter::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12333 · function

```
void Catch::XmlReporter::testCaseEnded(TestCaseStats const & testCaseStats)
```

AST · строки 12333–12347

```
12334 Вызывает StreamingReporterBase::testCaseEnded( testCaseStats )
12335 Объявляет — XmlWriter::ScopedElement e = m_xml.scopedElement( "OverallResult" );
12336 Вызывает e.writeAttribute( "success"_sr, testCaseStats.totals.assertions.allOk() )
12337 Вызывает e.writeAttribute( "skips"_sr, testCaseStats.totals.assertions.skipped )
12339 Если ( m_config->showDurations() == ShowDurations::Always )
12340   Вызывает e.writeAttribute( "durationInSeconds"_sr, m_testCaseTimer.getElapsedSeconds() )
12341 Если ( !testCaseStats.stdOut.empty() )
12342   Вызывает m_xml.scopedElement( "StdOut" ).writeText( trim( StringRef(testCaseStats.stdOut) ), XmlFormatting::Newline )
12343 Если ( !testCaseStats.stdErr.empty() )
12344   Вызывает m_xml.scopedElement( "StdErr" ).writeText( trim( StringRef(testCaseStats.stdErr) ), XmlFormatting::Newline )
12346 Вызывает m_xml.endElement()
```

<a id="sym-1780536"></a>

## Catch::XmlReporter::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12349 · function

```
void Catch::XmlReporter::testRunEnded(TestRunStats const & testRunStats)
```

AST · строки 12349–12362

```
12350 Вызывает StreamingReporterBase::testRunEnded( testRunStats )
12351 Вызывает m_xml.scopedElement( "OverallResults" ) .writeAttribute( "successes"_sr, testRunStats.totals.assertions.passed ) .writeAttribute( "failures"_sr, testRunStats.totals.assertions.failed ) .writeAttribute( "expectedFailures"_sr, testRunStats.totals.assertions.failedButOk ) .writeAttribute( "skips"_sr, testRunStats.totals.assertions.skipped )
12356 Вызывает m_xml.scopedElement( "OverallResultsCases") .writeAttribute( "successes"_sr, testRunStats.totals.testCases.passed ) .writeAttribute( "failures"_sr, testRunStats.totals.testCases.failed ) .writeAttribute( "expectedFailures"_sr, testRunStats.totals.testCases.failedButOk ) .writeAttribute( "skips"_sr, testRunStats.totals.testCases.skipped )
12361 Вызывает m_xml.endElement()
```

<a id="sym-1780537"></a>

## Catch::XmlReporter::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12364 · function

```
void Catch::XmlReporter::benchmarkPreparing(StringRef name)
```

AST · строки 12364–12367

```
12365 Вызывает m_xml.startElement("BenchmarkResults") .writeAttribute("name"_sr, name)
```

<a id="sym-1780538"></a>

## Catch::XmlReporter::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12369 · function

```
void Catch::XmlReporter::benchmarkStarting(BenchmarkInfo const & info)
```

AST · строки 12369–12376

```
12370 Вызывает m_xml.writeAttribute("samples"_sr, info.samples) .writeAttribute("resamples"_sr, info.resamples) .writeAttribute("iterations"_sr, info.iterations) .writeAttribute("clockResolution"_sr, info.clockResolution) .writeAttribute("estimatedDuration"_sr, info.estimatedDuration) .writeComment("All values in nano seconds"_sr)
```

<a id="sym-1780539"></a>

## Catch::XmlReporter::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12378 · function

```
void Catch::XmlReporter::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

AST · строки 12378–12396

```
12379 Вызывает m_xml.scopedElement("mean") .writeAttribute("value"_sr, benchmarkStats.mean.point.count()) .writeAttribute("lowerBound"_sr, benchmarkStats.mean.lower_bound.count()) .writeAttribute("upperBound"_sr, benchmarkStats.mean.upper_bound.count()) .writeAttribute("ci"_sr, benchmarkStats.mean.confidence_interval)
12384 Вызывает m_xml.scopedElement("standardDeviation") .writeAttribute("value"_sr, benchmarkStats.standardDeviation.point.count()) .writeAttribute("lowerBound"_sr, benchmarkStats.standardDeviation.lower_bound.count()) .writeAttribute("upperBound"_sr, benchmarkStats.standardDeviation.upper_bound.count()) .writeAttribute("ci"_sr, benchmarkStats.standardDeviation.confidence_interval)
12389 Вызывает m_xml.scopedElement("outliers") .writeAttribute("variance"_sr, benchmarkStats.outlierVariance) .writeAttribute("lowMild"_sr, benchmarkStats.outliers.low_mild) .writeAttribute("lowSevere"_sr, benchmarkStats.outliers.low_severe) .writeAttribute("highMild"_sr, benchmarkStats.outliers.high_mild) .writeAttribute("highSevere"_sr, benchmarkStats.outliers.high_severe)
12395 Вызывает m_xml.endElement()
```

<a id="sym-1780540"></a>

## Catch::XmlReporter::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12398 · function

```
void Catch::XmlReporter::benchmarkFailed(StringRef error)
```

AST · строки 12398–12402

```
12399 Вызывает m_xml.scopedElement("failed"). writeAttribute("message"_sr, error)
12401 Вызывает m_xml.endElement()
```

<a id="sym-1780541"></a>

## Catch::XmlReporter::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12404 · function

```
void Catch::XmlReporter::listReporters(std::vector<ReporterDescription> const & descriptions)
```

AST · строки 12404–12415

```
12405 Объявляет — auto outerTag = m_xml.scopedElement("AvailableReporters");
12406 Перебор — for (auto const& reporter : descriptions)
12407   Объявляет — auto inner = m_xml.scopedElement("Reporter");
12408   Вызывает m_xml.startElement("Name", XmlFormatting::Indent) .writeText(reporter.name, XmlFormatting::None) .endElement(XmlFormatting::Newline)
12411   Вызывает m_xml.startElement("Description", XmlFormatting::Indent) .writeText(reporter.description, XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1780542"></a>

## Catch::XmlReporter::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12417 · function

```
void Catch::XmlReporter::listListeners(std::vector<ListenerDescription> const & descriptions)
```

AST · строки 12417–12428

```
12418 Объявляет — auto outerTag = m_xml.scopedElement( "RegisteredListeners" );
12419 Перебор — for ( auto const& listener : descriptions )
12420   Объявляет — auto inner = m_xml.scopedElement( "Listener" );
12421   Вызывает m_xml.startElement( "Name", XmlFormatting::Indent ) .writeText( listener.name, XmlFormatting::None ) .endElement( XmlFormatting::Newline )
12424   Вызывает m_xml.startElement( "Description", XmlFormatting::Indent ) .writeText( listener.description, XmlFormatting::None ) .endElement( XmlFormatting::Newline )
```

<a id="sym-1780543"></a>

## Catch::XmlReporter::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12430 · function

```
void Catch::XmlReporter::listTests(std::vector<TestCaseHandle> const & tests)
```

AST · строки 12430–12453

```
12431 Объявляет — auto outerTag = m_xml.scopedElement("MatchingTests");
12432 Перебор — for (auto const& test : tests)
12433   Объявляет — auto innerTag = m_xml.scopedElement("TestCase");
12434   Объявляет — auto const& testInfo = test.getTestCaseInfo();
12435   Вызывает m_xml.startElement("Name", XmlFormatting::Indent) .writeText(testInfo.name, XmlFormatting::None) .endElement(XmlFormatting::Newline)
12438   Вызывает m_xml.startElement("ClassName", XmlFormatting::Indent) .writeText(testInfo.className, XmlFormatting::None) .endElement(XmlFormatting::Newline)
12441   Вызывает m_xml.startElement("Tags", XmlFormatting::Indent) .writeText(testInfo.tagsAsString(), XmlFormatting::None) .endElement(XmlFormatting::Newline)
12445   Объявляет — auto sourceTag = m_xml.scopedElement("SourceInfo");
12446   Вызывает m_xml.startElement("File", XmlFormatting::Indent) .writeText(testInfo.lineInfo.file, XmlFormatting::None) .endElement(XmlFormatting::Newline)
12449   Вызывает m_xml.startElement("Line", XmlFormatting::Indent) .writeText(std::to_string(testInfo.lineInfo.line), XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1780544"></a>

## Catch::XmlReporter::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.cpp, строка 12455 · function

```
void Catch::XmlReporter::listTags(std::vector<TagInfo> const & tags)
```

AST · строки 12455–12469

```
12456 Объявляет — auto outerTag = m_xml.scopedElement("TagsFromMatchingTests");
12457 Перебор — for (auto const& tag : tags)
12458   Объявляет — auto innerTag = m_xml.scopedElement("Tag");
12459   Вызывает m_xml.startElement("Count", XmlFormatting::Indent) .writeText(std::to_string(tag.count), XmlFormatting::None) .endElement(XmlFormatting::Newline)
12462   Объявляет — auto aliasTag = m_xml.scopedElement("Aliases");
12463   Перебор — for (auto const& alias : tag.spellings)
12464     Вызывает m_xml.startElement("Alias", XmlFormatting::Indent) .writeText(alias, XmlFormatting::None) .endElement(XmlFormatting::Newline)
```

<a id="sym-1780545"></a>

## Catch::Context::getResultCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 581 · function

```
IResultCapture * Catch::Context::getResultCapture() const
```

AST · строки 581–583

```
582 Возвращает m_resultCapture
```

<a id="sym-1780546"></a>

## Catch::Context::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 584 · function

```
IRunCapture * Catch::Context::getRunCapture() const
```

AST · строки 584–586

```
585 Возвращает m_runCapture
```

<a id="sym-1780547"></a>

## Catch::Context::getConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 587 · function

```
IConfig const * Catch::Context::getConfig() const
```

AST · строки 587–587

```
587 Возвращает m_config
```

<a id="sym-1780548"></a>

## Catch::Context::setResultCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 588 · function

```
void Catch::Context::setResultCapture(IResultCapture * resultCapture)
```

Выполняет присваивание m_resultCapture из resultCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–590

```
589 Записывает в m_resultCapture значение resultCapture
```

<a id="sym-1780549"></a>

## Catch::Context::setRunCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 591 · function

```
void Catch::Context::setRunCapture(IRunCapture * runCapture)
```

Выполняет присваивание m_runCapture из runCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 591–594

```
593 Записывает в m_runCapture значение runCapture
```

<a id="sym-1780550"></a>

## Catch::Context::setConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 595 · function

```
void Catch::Context::setConfig(IConfig const * config)
```

Выполняет присваивание m_config из config. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–595

```
595 Записывает в m_config значение config
```

<a id="sym-1780551"></a>

## Catch::getCurrentMutableContext

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 598 · prototype

```
Context & Catch::getCurrentMutableContext()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779783)

<a id="sym-1780552"></a>

## Catch::getCurrentContext

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 600 · function

```
Context const & Catch::getCurrentContext()
```

Границы Ctags · строки 600–602

```
601 Возвращает Context::currentContext
```

<a id="sym-1780553"></a>

## Catch::sharedRng

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 605 · prototype

```
SimplePcg32 & Catch::sharedRng()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779784)

<a id="sym-1780554"></a>

## Catch::throw_test_failure_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 640 · prototype

```
void Catch::throw_test_failure_exception()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780113)

Комментарий исходника

```
Outlines throwing of `TestFailureException` into a single TU

Also handles `CATCH_CONFIG_DISABLE_EXCEPTIONS` for callers.
```

<a id="sym-1780555"></a>

## Catch::throw_test_skip_exception

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 647 · prototype

```
void Catch::throw_test_skip_exception()
```

[Разбор связанной реализации](symbols-1781.md#sym-1780114)

Комментарий исходника

```
Outlines throwing of `TestSkipException` into a single TU

Also handles `CATCH_CONFIG_DISABLE_EXCEPTIONS` for callers.
```

<a id="sym-1780556"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 732 · prototype

```
Catch::StringRef::StringRef()
```

Явное объявление · строки 732–732

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780557"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 734 · prototype

```
Catch::StringRef::StringRef(char const * rawChars)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780051)

<a id="sym-1780558"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 736 · function

```
Catch::StringRef::StringRef(char const * rawChars,size_type size)
```

AST · строки 736–739

```
737 Инициализирует — : m_start( rawChars ), m_size( size )
739 Пустое тело функции.
```

<a id="sym-1780559"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 741 · function

```
Catch::StringRef::StringRef(std::string const & stdString)
```

AST · строки 741–744

```
742 Инициализирует — : m_start( stdString.c_str() ), m_size( stdString.size() )
744 Пустое тело функции.
```

<a id="sym-1780560"></a>

## Catch::StringRef::operator std::string

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 746 · function

```
Catch::StringRef::operator std::string() const
```

Возвращает результат std::string с аргументами m_start, m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 746–748

```
747 Возвращает std::string(m_start, m_size)
```

<a id="sym-1780561"></a>

## Catch::StringRef::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 751 · function

```
auto Catch::StringRef::operator ==(StringRef other) const
```

AST · строки 751–754

```
752 Возвращает m_size == other.m_size && (std::memcmp( m_start, other.m_start, m_size ) == 0)
```

<a id="sym-1780562"></a>

## Catch::StringRef::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 755 · function

```
auto Catch::StringRef::operator !=(StringRef other) const
```

AST · строки 755–757

```
756 Возвращает !(*this == other)
```

<a id="sym-1780563"></a>

## Catch::StringRef::operator [] 

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 759 · function

```
auto Catch::StringRef::operator [] (size_type index) const
```

AST · строки 759–762

```
760 Вызывает assert(index < m_size)
761 Возвращает m_start[index]
```

<a id="sym-1780564"></a>

## Catch::StringRef::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 764 · prototype

```
bool Catch::StringRef::operator <(StringRef rhs) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780052)

<a id="sym-1780565"></a>

## Catch::StringRef::empty

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 767 · function

```
auto Catch::StringRef::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 767–769

```
768 Возвращает m_size == 0
```

<a id="sym-1780566"></a>

## Catch::StringRef::size

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 770 · function

```
auto Catch::StringRef::size() const
```

AST · строки 770–772

```
771 Возвращает m_size
```

<a id="sym-1780567"></a>

## Catch::StringRef::substr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 777 · function

```
StringRef Catch::StringRef::substr(size_type start,size_type length) const
```

AST · строки 777–784

```
778 Если (start < m_size)
779   Объявляет — const auto shortened_size = m_size - start;
780   Возвращает StringRef(m_start + start, (shortened_size < length) ? shortened_size : length)
781 Иначе
782   Возвращает StringRef()
```

<a id="sym-1780568"></a>

## Catch::StringRef::data

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 787 · function

```
char const * Catch::StringRef::data() const
```

AST · строки 787–789

```
788 Возвращает m_start
```

<a id="sym-1780569"></a>

## Catch::StringRef::begin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 791 · function

```
const_iterator Catch::StringRef::begin() const
```

AST · строки 791–791

```
791 Возвращает m_start
```

<a id="sym-1780570"></a>

## Catch::StringRef::end

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 792 · function

```
const_iterator Catch::StringRef::end() const
```

AST · строки 792–792

```
792 Возвращает m_start + m_size
```

<a id="sym-1780571"></a>

## Catch::StringRef::compare

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 805 · prototype

```
int Catch::StringRef::compare(StringRef rhs) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780053)

Комментарий исходника

```
Provides a three-way comparison with rhs

Returns negative number if lhs < rhs, 0 if lhs == rhs, and a positive
number if lhs > rhs
```

<a id="sym-1780572"></a>

## Catch::operator ""_sr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 809 · function

```
auto Catch::operator ""_sr(char const * rawChars,std::size_t size)
```

Возвращает результат StringRef с аргументами  rawChars, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 809–811

```
810 Возвращает StringRef( rawChars, size )
```

<a id="sym-1780573"></a>

## operator ""_catch_sr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 814 · function

```
auto operator ""_catch_sr(char const * rawChars,std::size_t size)
```

Возвращает результат Catch::StringRef с аргументами  rawChars, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 814–816

```
815 Возвращает Catch::StringRef( rawChars, size )
```

<a id="sym-1780574"></a>

## Catch::isOk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 849 · function

```
bool Catch::isOk(ResultWas::OfType resultType)
```

AST · строки 849–851

```
850 Возвращает ( resultType & ResultWas::FailureBit ) == 0
```

<a id="sym-1780575"></a>

## Catch::isJustInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 852 · function

```
bool Catch::isJustInfo(int flags)
```

Результат определяет оператор == для левого операнда flags и правого операнда ResultWas::Info.

AST · строки 852–852

```
852 Возвращает flags == ResultWas::Info
```

<a id="sym-1780576"></a>

## Catch::operator |

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 864 · function

```
ResultDisposition::Flags Catch::operator |(ResultDisposition::Flags lhs,ResultDisposition::Flags rhs)
```

AST · строки 864–868

```
866 Возвращает static_cast<ResultDisposition::Flags>( static_cast<int>( lhs ) | static_cast<int>( rhs ) )
```

<a id="sym-1780577"></a>

## Catch::isFalseTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 870 · function

```
bool Catch::isFalseTest(int flags)
```

AST · строки 870–872

```
871 Возвращает ( flags & ResultDisposition::FalseTest ) != 0
```

<a id="sym-1780578"></a>

## Catch::shouldSuppressFailure

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 873 · function

```
bool Catch::shouldSuppressFailure(int flags)
```

AST · строки 873–875

```
874 Возвращает ( flags & ResultDisposition::SuppressFail ) != 0
```

<a id="sym-1780579"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 900 · function

```
Catch::Detail::unique_ptr::unique_ptr(std::nullptr_t=nullptr)
```

AST · строки 900–902

```
900 Инициализирует — : m_ptr{}
902 Пустое тело функции.
```

<a id="sym-1780580"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 903 · function

```
Catch::Detail::unique_ptr::unique_ptr(T * ptr)
```

AST · строки 903–905

```
903 Инициализирует — : m_ptr(ptr)
905 Пустое тело функции.
```

<a id="sym-1780581"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 908 · function

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr<U> && from)
```

AST · строки 908–910

```
908 Инициализирует — : m_ptr(from.release())
910 Пустое тело функции.
```

<a id="sym-1780582"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 913 · function

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr<U> && from)
```

Границы Ctags · строки 913–917

```
914 Вызывает reset(from.release())
916 Возвращает *this
```

<a id="sym-1780583"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 919 · prototype

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr const &)
```

Явное объявление · строки 919–919

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780584"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 920 · prototype

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr const &)
```

Явное объявление · строки 920–920

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780585"></a>

## Catch::Detail::unique_ptr::unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 922 · function

```
Catch::Detail::unique_ptr::unique_ptr(unique_ptr && rhs)
```

AST · строки 922–925

```
922 Инициализирует — : m_ptr(rhs.m_ptr)
924 Записывает в rhs.m_ptr значение nullptr
```

<a id="sym-1780586"></a>

## Catch::Detail::unique_ptr::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 926 · function

```
unique_ptr & Catch::Detail::unique_ptr::operator =(unique_ptr && rhs)
```

Границы Ctags · строки 926–930

```
927 Вызывает reset(rhs.release())
929 Возвращает *this
```

<a id="sym-1780587"></a>

## Catch::Detail::unique_ptr::~unique_ptr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 932 · function

```
Catch::Detail::unique_ptr::~unique_ptr()
```

AST · строки 932–934

```
933 Операция — delete m_ptr
```

<a id="sym-1780588"></a>

## Catch::Detail::unique_ptr::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 936 · function

```
T & Catch::Detail::unique_ptr::operator *()
```

Границы Ctags · строки 936–939

```
937 Вызывает assert(m_ptr)
938 Возвращает *m_ptr
```

<a id="sym-1780589"></a>

## Catch::Detail::unique_ptr::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 940 · function

```
T const & Catch::Detail::unique_ptr::operator *() const
```

Границы Ctags · строки 940–943

```
941 Вызывает assert(m_ptr)
942 Возвращает *m_ptr
```

<a id="sym-1780590"></a>

## Catch::Detail::unique_ptr::operator ->

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 944 · function

```
T * Catch::Detail::unique_ptr::operator ->()
```

AST · строки 944–947

```
945 Вызывает assert(m_ptr)
946 Возвращает m_ptr
```

<a id="sym-1780591"></a>

## Catch::Detail::unique_ptr::operator ->

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 948 · function

```
T const * Catch::Detail::unique_ptr::operator ->() const
```

AST · строки 948–951

```
949 Вызывает assert(m_ptr)
950 Возвращает m_ptr
```

<a id="sym-1780592"></a>

## Catch::Detail::unique_ptr::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 953 · function

```
T * Catch::Detail::unique_ptr::get()
```

AST · строки 953–953

```
953 Возвращает m_ptr
```

<a id="sym-1780593"></a>

## Catch::Detail::unique_ptr::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 954 · function

```
T const * Catch::Detail::unique_ptr::get() const
```

AST · строки 954–954

```
954 Возвращает m_ptr
```

<a id="sym-1780594"></a>

## Catch::Detail::unique_ptr::reset

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 956 · function

```
void Catch::Detail::unique_ptr::reset(T * ptr=nullptr)
```

AST · строки 956–959

```
957 Операция — delete m_ptr
958 Записывает в m_ptr значение ptr
```

<a id="sym-1780595"></a>

## Catch::Detail::unique_ptr::release

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 961 · function

```
T * Catch::Detail::unique_ptr::release()
```

AST · строки 961–965

```
962 Объявляет — auto temp = m_ptr;
963 Записывает в m_ptr значение nullptr
964 Возвращает temp
```

<a id="sym-1780596"></a>

## Catch::Detail::unique_ptr::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 967 · function

```
Catch::Detail::unique_ptr::operator bool() const
```

Результат определяет оператор != для левого операнда m_ptr и правого операнда nullptr.

Границы Ctags · строки 967–969

```
968 Возвращает m_ptr != nullptr
```

<a id="sym-1780597"></a>

## Catch::Detail::swap

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 971 · function

```
void Catch::Detail::swap(unique_ptr & lhs,unique_ptr & rhs)
```

AST · строки 971–975

```
972 Объявляет — auto temp = lhs.m_ptr;
973 Записывает в lhs.m_ptr значение rhs.m_ptr
974 Записывает в rhs.m_ptr значение temp
```

<a id="sym-1780598"></a>

## Catch::Detail::make_unique

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 983 · function

```
unique_ptr<T> Catch::Detail::make_unique(Args &&...args)
```

AST · строки 983–985

```
984 Возвращает unique_ptr<T>(new T(CATCH_FORWARD(args)...))
```

<a id="sym-1780599"></a>

## Catch::IResultCapture::~IResultCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1057 · prototype

```
Catch::IResultCapture::~IResultCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780600"></a>

## Catch::IResultCapture::notifyAssertionStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1059 · prototype

```
void Catch::IResultCapture::notifyAssertionStarted(AssertionInfo const & info)
```

Явное объявление · строки 1059–1059

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780601"></a>

## Catch::IResultCapture::sectionStarted

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1060 · prototype

```
bool Catch::IResultCapture::sectionStarted(StringRef sectionName,SourceLineInfo const & sectionLineInfo,Counts & assertions)
```

Явное объявление · строки 1060–1060

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780602"></a>

## Catch::IResultCapture::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1063 · prototype

```
void Catch::IResultCapture::sectionEnded(SectionEndInfo && endInfo)
```

Явное объявление · строки 1063–1063

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780603"></a>

## Catch::IResultCapture::sectionEndedEarly

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1064 · prototype

```
void Catch::IResultCapture::sectionEndedEarly(SectionEndInfo && endInfo)
```

Явное объявление · строки 1064–1064

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780604"></a>

## Catch::IResultCapture::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1067 · prototype

```
IGeneratorTracker * Catch::IResultCapture::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

Явное объявление · строки 1067–1067

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780605"></a>

## Catch::IResultCapture::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1070 · prototype

```
IGeneratorTracker * Catch::IResultCapture::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,Generators::GeneratorBasePtr && generator)
```

Явное объявление · строки 1070–1070

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780606"></a>

## Catch::IResultCapture::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1074 · prototype

```
void Catch::IResultCapture::benchmarkPreparing(StringRef name)
```

Явное объявление · строки 1074–1074

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780607"></a>

## Catch::IResultCapture::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1075 · prototype

```
void Catch::IResultCapture::benchmarkStarting(BenchmarkInfo const & info)
```

Явное объявление · строки 1075–1075

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780608"></a>

## Catch::IResultCapture::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1076 · prototype

```
void Catch::IResultCapture::benchmarkEnded(BenchmarkStats<> const & stats)
```

Явное объявление · строки 1076–1076

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780609"></a>

## Catch::IResultCapture::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1077 · prototype

```
void Catch::IResultCapture::benchmarkFailed(StringRef error)
```

Явное объявление · строки 1077–1077

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780610"></a>

## Catch::IResultCapture::pushScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1079 · prototype

```
void Catch::IResultCapture::pushScopedMessage(MessageInfo && message)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780014)

<a id="sym-1780611"></a>

## Catch::IResultCapture::popScopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1080 · prototype

```
void Catch::IResultCapture::popScopedMessage(unsigned int messageId)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780015)

<a id="sym-1780612"></a>

## Catch::IResultCapture::emplaceUnscopedMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1081 · prototype

```
void Catch::IResultCapture::emplaceUnscopedMessage(MessageBuilder && builder)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780017)

<a id="sym-1780613"></a>

## Catch::IResultCapture::handleFatalErrorCondition

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1083 · prototype

```
void Catch::IResultCapture::handleFatalErrorCondition(StringRef message)
```

Явное объявление · строки 1083–1083

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780614"></a>

## Catch::IResultCapture::handleExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1085 · prototype

```
void Catch::IResultCapture::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

Явное объявление · строки 1085–1085

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780615"></a>

## Catch::IResultCapture::handleMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1089 · prototype

```
void Catch::IResultCapture::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

Явное объявление · строки 1089–1089

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780616"></a>

## Catch::IResultCapture::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1094 · prototype

```
void Catch::IResultCapture::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

Явное объявление · строки 1094–1094

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780617"></a>

## Catch::IResultCapture::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1097 · prototype

```
void Catch::IResultCapture::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

Явное объявление · строки 1097–1097

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780618"></a>

## Catch::IResultCapture::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1101 · prototype

```
void Catch::IResultCapture::handleIncomplete(AssertionInfo const & info)
```

Явное объявление · строки 1101–1101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780619"></a>

## Catch::IResultCapture::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1103 · prototype

```
void Catch::IResultCapture::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

Явное объявление · строки 1103–1103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780620"></a>

## Catch::IResultCapture::lastAssertionPassed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1109 · prototype

```
bool Catch::IResultCapture::lastAssertionPassed()
```

Явное объявление · строки 1109–1109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780621"></a>

## Catch::IResultCapture::getCurrentTestName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1112 · prototype

```
std::string Catch::IResultCapture::getCurrentTestName() const
```

Явное объявление · строки 1112–1112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780622"></a>

## Catch::IResultCapture::getLastResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1113 · prototype

```
const AssertionResult * Catch::IResultCapture::getLastResult() const
```

Явное объявление · строки 1113–1113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780623"></a>

## Catch::IResultCapture::exceptionEarlyReported

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1114 · prototype

```
void Catch::IResultCapture::exceptionEarlyReported()
```

Явное объявление · строки 1114–1114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780624"></a>

## Catch::Detail::missingCaptureInstance

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1119 · prototype

```
void Catch::Detail::missingCaptureInstance()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779673)

<a id="sym-1780625"></a>

## Catch::getResultCapture

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1121 · function

```
IResultCapture & Catch::getResultCapture()
```

Границы Ctags · строки 1121–1127

```
1122 Если (auto* capture = getCurrentContext().getResultCapture())
1123   Возвращает *capture
1124 Иначе
1125   Вызывает Detail::missingCaptureInstance()
```

<a id="sym-1780626"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1148 · prototype

```
Catch::Detail::NonCopyable::NonCopyable(NonCopyable const &)
```

Явное объявление · строки 1148–1148

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780627"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1149 · prototype

```
Catch::Detail::NonCopyable::NonCopyable(NonCopyable &&)
```

Явное объявление · строки 1149–1149

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780628"></a>

## Catch::Detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1150 · prototype

```
NonCopyable & Catch::Detail::NonCopyable::operator =(NonCopyable const &)
```

Явное объявление · строки 1150–1150

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780629"></a>

## Catch::Detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1151 · prototype

```
NonCopyable & Catch::Detail::NonCopyable::operator =(NonCopyable &&)
```

Явное объявление · строки 1151–1151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1780630"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1154 · prototype

```
Catch::Detail::NonCopyable::NonCopyable()
```

Явное объявление · строки 1154–1154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780631"></a>

## Catch::IConfig::~IConfig

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1214 · prototype

```
Catch::IConfig::~IConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780632"></a>

## Catch::IConfig::allowThrows

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1216 · prototype

```
bool Catch::IConfig::allowThrows() const
```

Явное объявление · строки 1216–1216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780633"></a>

## Catch::IConfig::name

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1217 · prototype

```
StringRef Catch::IConfig::name() const
```

Явное объявление · строки 1217–1217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780634"></a>

## Catch::IConfig::includeSuccessfulResults

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1218 · prototype

```
bool Catch::IConfig::includeSuccessfulResults() const
```

Явное объявление · строки 1218–1218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780635"></a>

## Catch::IConfig::shouldDebugBreak

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1219 · prototype

```
bool Catch::IConfig::shouldDebugBreak() const
```

Явное объявление · строки 1219–1219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780636"></a>

## Catch::IConfig::warnAboutMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1220 · prototype

```
bool Catch::IConfig::warnAboutMissingAssertions() const
```

Явное объявление · строки 1220–1220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780637"></a>

## Catch::IConfig::warnAboutUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1221 · prototype

```
bool Catch::IConfig::warnAboutUnmatchedTestSpecs() const
```

Явное объявление · строки 1221–1221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780638"></a>

## Catch::IConfig::zeroTestsCountAsSuccess

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1222 · prototype

```
bool Catch::IConfig::zeroTestsCountAsSuccess() const
```

Явное объявление · строки 1222–1222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780639"></a>

## Catch::IConfig::abortAfter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1223 · prototype

```
int Catch::IConfig::abortAfter() const
```

Явное объявление · строки 1223–1223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780640"></a>

## Catch::IConfig::showInvisibles

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1224 · prototype

```
bool Catch::IConfig::showInvisibles() const
```

Явное объявление · строки 1224–1224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780641"></a>

## Catch::IConfig::showDurations

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1225 · prototype

```
ShowDurations Catch::IConfig::showDurations() const
```

Явное объявление · строки 1225–1225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780642"></a>

## Catch::IConfig::minDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1226 · prototype

```
double Catch::IConfig::minDuration() const
```

Явное объявление · строки 1226–1226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780643"></a>

## Catch::IConfig::testSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1227 · prototype

```
TestSpec const & Catch::IConfig::testSpec() const
```

Явное объявление · строки 1227–1227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780644"></a>

## Catch::IConfig::hasTestFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1228 · prototype

```
bool Catch::IConfig::hasTestFilters() const
```

Явное объявление · строки 1228–1228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780645"></a>

## Catch::IConfig::getTestsOrTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1229 · prototype

```
std::vector<std::string> const & Catch::IConfig::getTestsOrTags() const
```

Явное объявление · строки 1229–1229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780646"></a>

## Catch::IConfig::runOrder

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1230 · prototype

```
TestRunOrder Catch::IConfig::runOrder() const
```

Явное объявление · строки 1230–1230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780647"></a>

## Catch::IConfig::rngSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1231 · prototype

```
uint32_t Catch::IConfig::rngSeed() const
```

Явное объявление · строки 1231–1231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780648"></a>

## Catch::IConfig::shardCount

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1232 · prototype

```
unsigned int Catch::IConfig::shardCount() const
```

Явное объявление · строки 1232–1232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780649"></a>

## Catch::IConfig::shardIndex

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1233 · prototype

```
unsigned int Catch::IConfig::shardIndex() const
```

Явное объявление · строки 1233–1233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780650"></a>

## Catch::IConfig::defaultColourMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1234 · prototype

```
ColourMode Catch::IConfig::defaultColourMode() const
```

Явное объявление · строки 1234–1234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780651"></a>

## Catch::IConfig::getSectionsToRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1235 · prototype

```
std::vector<std::string> const & Catch::IConfig::getSectionsToRun() const
```

Явное объявление · строки 1235–1235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780652"></a>

## Catch::IConfig::verbosity

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1236 · prototype

```
Verbosity Catch::IConfig::verbosity() const
```

Явное объявление · строки 1236–1236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780653"></a>

## Catch::IConfig::skipBenchmarks

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1238 · prototype

```
bool Catch::IConfig::skipBenchmarks() const
```

Явное объявление · строки 1238–1238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780654"></a>

## Catch::IConfig::benchmarkNoAnalysis

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1239 · prototype

```
bool Catch::IConfig::benchmarkNoAnalysis() const
```

Явное объявление · строки 1239–1239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780655"></a>

## Catch::IConfig::benchmarkSamples

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1240 · prototype

```
unsigned int Catch::IConfig::benchmarkSamples() const
```

Явное объявление · строки 1240–1240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780656"></a>

## Catch::IConfig::benchmarkConfidenceInterval

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1241 · prototype

```
double Catch::IConfig::benchmarkConfidenceInterval() const
```

Явное объявление · строки 1241–1241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780657"></a>

## Catch::IConfig::benchmarkResamples

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1242 · prototype

```
unsigned int Catch::IConfig::benchmarkResamples() const
```

Явное объявление · строки 1242–1242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780658"></a>

## Catch::IConfig::benchmarkWarmupTime

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1243 · prototype

```
std::chrono::milliseconds Catch::IConfig::benchmarkWarmupTime() const
```

Явное объявление · строки 1243–1243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780659"></a>

## Catch::IGroupLifecycleEventInvoker::getStage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1267 · prototype

```
GroupLifecycleStage Catch::IGroupLifecycleEventInvoker::getStage() const
```

Явное объявление · строки 1267–1267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780660"></a>

## Catch::IGroupLifecycleEventInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1268 · prototype

```
void Catch::IGroupLifecycleEventInvoker::invoke()
```

Явное объявление · строки 1268–1268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780661"></a>

## Catch::IGroupLifecycleEventInvoker::wasInvoked

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1269 · prototype

```
bool Catch::IGroupLifecycleEventInvoker::wasInvoked() const
```

Явное объявление · строки 1269–1269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780662"></a>

## Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1270 · prototype

```
Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780663"></a>

## Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1275 · prototype

```
Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780664"></a>

## Catch::IRegistryHub::~IRegistryHub

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1306 · prototype

```
Catch::IRegistryHub::~IRegistryHub()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780665"></a>

## Catch::IRegistryHub::getReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1308 · prototype

```
ReporterRegistry const & Catch::IRegistryHub::getReporterRegistry() const
```

Явное объявление · строки 1308–1308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780666"></a>

## Catch::IRegistryHub::getTestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1309 · prototype

```
ITestCaseRegistry const & Catch::IRegistryHub::getTestCaseRegistry() const
```

Явное объявление · строки 1309–1309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780667"></a>

## Catch::IRegistryHub::getTestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1310 · prototype

```
ITestGroupEventRegistry const & Catch::IRegistryHub::getTestGroupEventRegistry() const
```

Явное объявление · строки 1310–1310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780668"></a>

## Catch::IRegistryHub::getTagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1311 · prototype

```
ITagAliasRegistry const & Catch::IRegistryHub::getTagAliasRegistry() const
```

Явное объявление · строки 1311–1311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780669"></a>

## Catch::IRegistryHub::getExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1312 · prototype

```
IExceptionTranslatorRegistry const & Catch::IRegistryHub::getExceptionTranslatorRegistry() const
```

Явное объявление · строки 1312–1312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780670"></a>

## Catch::IRegistryHub::getStartupExceptionRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1315 · prototype

```
StartupExceptionRegistry const & Catch::IRegistryHub::getStartupExceptionRegistry() const
```

Явное объявление · строки 1315–1315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780671"></a>

## Catch::IMutableRegistryHub::~IMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1320 · prototype

```
Catch::IMutableRegistryHub::~IMutableRegistryHub()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780672"></a>

## Catch::IMutableRegistryHub::registerReporter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1321 · prototype

```
void Catch::IMutableRegistryHub::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

Явное объявление · строки 1321–1321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780673"></a>

## Catch::IMutableRegistryHub::registerListener

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1322 · prototype

```
void Catch::IMutableRegistryHub::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

Явное объявление · строки 1322–1322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780674"></a>

## Catch::IMutableRegistryHub::registerTest

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1323 · prototype

```
void Catch::IMutableRegistryHub::registerTest(Detail::unique_ptr<TestCaseInfo> && testInfo,Detail::unique_ptr<ITestInvoker> && invoker)
```

Явное объявление · строки 1323–1323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780675"></a>

## Catch::IMutableRegistryHub::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1324 · prototype

```
void Catch::IMutableRegistryHub::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

Явное объявление · строки 1324–1324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780676"></a>

## Catch::IMutableRegistryHub::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1325 · prototype

```
void Catch::IMutableRegistryHub::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

Явное объявление · строки 1325–1325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780677"></a>

## Catch::IMutableRegistryHub::registerTagAlias

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1326 · prototype

```
void Catch::IMutableRegistryHub::registerTagAlias(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

Явное объявление · строки 1326–1326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780678"></a>

## Catch::IMutableRegistryHub::registerStartupException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1327 · prototype

```
void Catch::IMutableRegistryHub::registerStartupException()
```

Явное объявление · строки 1327–1327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780679"></a>

## Catch::IMutableRegistryHub::getMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1328 · prototype

```
IMutableEnumValuesRegistry & Catch::IMutableRegistryHub::getMutableEnumValuesRegistry()
```

Явное объявление · строки 1328–1328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780680"></a>

## Catch::getRegistryHub

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1331 · prototype

```
IRegistryHub const & Catch::getRegistryHub()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779535)

<a id="sym-1780681"></a>

## Catch::getMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1332 · prototype

```
IMutableRegistryHub & Catch::getMutableRegistryHub()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779536)

<a id="sym-1780682"></a>

## Catch::cleanUp

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1333 · prototype

```
void Catch::cleanUp()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779537)

<a id="sym-1780683"></a>

## Catch::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1334 · prototype

```
std::string Catch::translateActiveException()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779538)

<a id="sym-1780684"></a>

## Catch::Benchmark::OutlierClassification::total

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1380 · function

```
int Catch::Benchmark::OutlierClassification::total() const
```

AST · строки 1380–1382

```
1381 Возвращает low_severe + low_mild + high_mild + high_severe
```

<a id="sym-1780685"></a>

## Catch::Benchmark::keep_memory

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1484 · function

```
void Catch::Benchmark::keep_memory(T * p)
```

AST · строки 1484–1486

```
1485 Операция — asm volatile("" : : "g"(p) : "memory")
```

<a id="sym-1780686"></a>

## Catch::Benchmark::keep_memory

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1487 · function

```
void Catch::Benchmark::keep_memory()
```

AST · строки 1487–1489

```
1488 Операция — asm volatile("" : : : "memory")
```

<a id="sym-1780687"></a>

## Catch::Benchmark::Detail::optimizer_barrier

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1492 · function

```
void Catch::Benchmark::Detail::optimizer_barrier()
```

Передаёт управление keep_memory без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1492–1492

```
1492 Вызывает keep_memory()
```

<a id="sym-1780688"></a>

## Catch::Benchmark::deoptimize_value

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1521 · function

```
void Catch::Benchmark::deoptimize_value(T && x)
```

Передаёт управление keep_memory с аргументами &x. Сам вызов записан как отдельная инструкция.

AST · строки 1521–1523

```
1522 Вызывает keep_memory(&x)
```

<a id="sym-1780689"></a>

## Catch::Benchmark::invoke_deoptimized

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1526 · function

```
std::enable_if_t<!std::is_same<void,decltype(fn (args...)) >::value> Catch::Benchmark::invoke_deoptimized(Fn && fn,Args &&...args)
```

AST · строки 1526–1528

```
1527 Вызывает deoptimize_value(CATCH_FORWARD(fn) (CATCH_FORWARD(args)...))
```

<a id="sym-1780690"></a>

## Catch::Benchmark::invoke_deoptimized

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1531 · function

```
std::enable_if_t<std::is_same<void,decltype(fn (args...)) >::value> Catch::Benchmark::invoke_deoptimized(Fn && fn,Args &&...args)
```

AST · строки 1531–1533

```
1532 Вызывает CATCH_FORWARD((fn)) (CATCH_FORWARD(args)...)
```

<a id="sym-1780691"></a>

## Catch::is_callable_tester::test

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1551 · prototype

```
true_given<decltype(std::declval<Fun> ()(std::declval<Args> ()...)) > Catch::is_callable_tester::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780692"></a>

## Catch::is_callable_tester::test

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1553 · prototype

```
std::false_type Catch::is_callable_tester::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780693"></a>

## Catch::Benchmark::Detail::ChronometerConcept::start

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1585 · prototype

```
void Catch::Benchmark::Detail::ChronometerConcept::start()
```

Явное объявление · строки 1585–1585

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780694"></a>

## Catch::Benchmark::Detail::ChronometerConcept::finish

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1586 · prototype

```
void Catch::Benchmark::Detail::ChronometerConcept::finish()
```

Явное объявление · строки 1586–1586

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780695"></a>

## Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1587 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::~ChronometerConcept()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780696"></a>

## Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1589 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept()
```

Явное объявление · строки 1589–1589

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780697"></a>

## Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1590 · prototype

```
Catch::Benchmark::Detail::ChronometerConcept::ChronometerConcept(ChronometerConcept const &)
```

Явное объявление · строки 1590–1590

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780698"></a>

## Catch::Benchmark::Detail::ChronometerConcept::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1591 · prototype

```
ChronometerConcept & Catch::Benchmark::Detail::ChronometerConcept::operator =(ChronometerConcept const &)
```

Явное объявление · строки 1591–1591

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1780699"></a>

## Catch::Benchmark::Detail::ChronometerModel::start

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1595 · function

```
void Catch::Benchmark::Detail::ChronometerModel::start()
```

AST · строки 1595–1595

```
1595 Записывает в started значение Clock::now()
```

<a id="sym-1780700"></a>

## Catch::Benchmark::Detail::ChronometerModel::finish

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1596 · function

```
void Catch::Benchmark::Detail::ChronometerModel::finish()
```

AST · строки 1596–1596

```
1596 Записывает в finished значение Clock::now()
```

<a id="sym-1780701"></a>

## Catch::Benchmark::Detail::ChronometerModel::elapsed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1598 · function

```
IDuration Catch::Benchmark::Detail::ChronometerModel::elapsed() const
```

AST · строки 1598–1601

```
1599 Возвращает std::chrono::duration_cast<std::chrono::nanoseconds>( finished - started )
```

<a id="sym-1780702"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1611 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun)
```

AST · строки 1611–1611

```
1611 Вызывает measure(CATCH_FORWARD(fun), is_callable<Fun(int)>())
```

<a id="sym-1780703"></a>

## Catch::Benchmark::Chronometer::runs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1613 · function

```
int Catch::Benchmark::Chronometer::runs() const
```

AST · строки 1613–1613

```
1613 Возвращает repeats
```

<a id="sym-1780704"></a>

## Catch::Benchmark::Chronometer::Chronometer

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1615 · function

```
Catch::Benchmark::Chronometer::Chronometer(Detail::ChronometerConcept & meter,int repeats_)
```

AST · строки 1615–1617

```
1616 Инициализирует — : impl(&meter) , repeats(repeats_)
1617 Пустое тело функции.
```

<a id="sym-1780705"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1621 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun,std::false_type)
```

AST · строки 1621–1623

```
1622 Вызывает measure([&fun](int) { return fun(); }, std::true_type())
```

<a id="sym-1780706"></a>

## Catch::Benchmark::Chronometer::measure::__anonc48799550102

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1622 · function

```
Catch::Benchmark::Chronometer::measure::__anonc48799550102(int)
```

Лямбда AST · строки 1622–1622

```
1622 Захват лямбды — [&fun]
1622 Возвращает fun()
```

<a id="sym-1780707"></a>

## Catch::Benchmark::Chronometer::measure

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1626 · function

```
void Catch::Benchmark::Chronometer::measure(Fun && fun,std::true_type)
```

AST · строки 1626–1632

```
1627 Вызывает Detail::optimizer_barrier()
1628 Вызывает impl->start()
1629 Цикл — for (int i = 0; i < repeats; ++i)
1629   Вызывает invoke_deoptimized(fun, i)
1630 Вызывает impl->finish()
1631 Вызывает Detail::optimizer_barrier()
```

<a id="sym-1780708"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::call

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1660 · prototype

```
void Catch::Benchmark::Detail::BenchmarkFunction::callable::call(Chronometer meter) const
```

Явное объявление · строки 1660–1660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780709"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1661 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::~callable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780710"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::callable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1663 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::callable()
```

Явное объявление · строки 1663–1663

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780711"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::callable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1664 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::callable::callable(callable &&)
```

Явное объявление · строки 1664–1664

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780712"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::callable::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1665 · prototype

```
callable & Catch::Benchmark::Detail::BenchmarkFunction::callable::operator =(callable &&)
```

Явное объявление · строки 1665–1665

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1780713"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::model

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1669 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::model::model(Fun && fun_)
```

AST · строки 1669–1669

```
1669 Инициализирует — : fun(CATCH_MOVE(fun_))
1669 Пустое тело функции.
```

<a id="sym-1780714"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::model

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1670 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::model::model(Fun const & fun_)
```

AST · строки 1670–1670

```
1670 Инициализирует — : fun(fun_)
1670 Пустое тело функции.
```

<a id="sym-1780715"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1672 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter) const
```

AST · строки 1672–1674

```
1673 Вызывает call(meter, is_callable<Fun(Chronometer)>())
```

<a id="sym-1780716"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1675 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter,std::true_type) const
```

Передаёт управление fun с аргументами meter. Сам вызов записан как отдельная инструкция.

AST · строки 1675–1677

```
1676 Вызывает fun(meter)
```

<a id="sym-1780717"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::model::call

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1678 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::model::call(Chronometer meter,std::false_type) const
```

Передаёт управление meter.measure с аргументами fun. Сам вызов записан как отдельная инструкция.

AST · строки 1678–1680

```
1679 Вызывает meter.measure(fun)
```

<a id="sym-1780718"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1686 · prototype

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779414)

<a id="sym-1780719"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1690 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction(Fun && fun)
```

AST · строки 1690–1691

```
1691 Инициализирует — : f(new model<std::decay_t<Fun>>(CATCH_FORWARD(fun)))
1691 Пустое тело функции.
```

<a id="sym-1780720"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1693 · function

```
Catch::Benchmark::Detail::BenchmarkFunction::BenchmarkFunction(BenchmarkFunction && that)
```

AST · строки 1693–1694

```
1693 Инициализирует — : f( CATCH_MOVE( that.f ) )
1694 Пустое тело функции.
```

<a id="sym-1780721"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1697 · function

```
BenchmarkFunction & Catch::Benchmark::Detail::BenchmarkFunction::operator =(BenchmarkFunction && that)
```

AST · строки 1697–1700

```
1698 Записывает в f значение CATCH_MOVE( that.f )
1699 Возвращает *this
```

<a id="sym-1780722"></a>

## Catch::Benchmark::Detail::BenchmarkFunction::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1702 · function

```
void Catch::Benchmark::Detail::BenchmarkFunction::operator ()(Chronometer meter) const
```

Передаёт управление f->call с аргументами meter. Сам вызов записан как отдельная инструкция.

AST · строки 1702–1702

```
1702 Вызывает f->call(meter)
```

<a id="sym-1780723"></a>

## Catch::Benchmark::Detail::repeater::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1726 · function

```
void Catch::Benchmark::Detail::repeater::operator ()(int k) const
```

AST · строки 1726–1730

```
1727 Цикл — for (int i = 0; i < k; ++i)
1728   Вызывает fun()
```

<a id="sym-1780724"></a>

## Catch::Benchmark::Detail::repeat

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1734 · function

```
repeater<std::decay_t<Fun>> Catch::Benchmark::Detail::repeat(Fun && fun)
```

AST · строки 1734–1736

```
1735 Возвращает { CATCH_FORWARD(fun) }
```

<a id="sym-1780725"></a>

## Catch::Benchmark::Detail::CompleteInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1778 · function

```
Result Catch::Benchmark::Detail::CompleteInvoker::invoke(Fun && fun,Args &&...args)
```

AST · строки 1778–1780

```
1779 Возвращает CATCH_FORWARD(fun)(CATCH_FORWARD(args)...)
```

<a id="sym-1780726"></a>

## Catch::Benchmark::Detail::CompleteInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1785 · function

```
CompleteType_t<void> Catch::Benchmark::Detail::CompleteInvoker::invoke(Fun && fun,Args &&...args)
```

AST · строки 1785–1788

```
1786 Вызывает CATCH_FORWARD(fun)(CATCH_FORWARD(args)...)
1787 Возвращает {}
```

<a id="sym-1780727"></a>

## Catch::Benchmark::Detail::complete_invoke

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1793 · function

```
CompleteType_t<FunctionReturnType<Fun,Args...>> Catch::Benchmark::Detail::complete_invoke(Fun && fun,Args &&...args)
```

AST · строки 1793–1795

```
1794 Возвращает CompleteInvoker<FunctionReturnType<Fun, Args...>>::invoke(CATCH_FORWARD(fun), CATCH_FORWARD(args)...)
```

<a id="sym-1780728"></a>

## Catch::Benchmark::user_code

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1800 · function

```
Detail::CompleteType_t<FunctionReturnType<Fun>> Catch::Benchmark::user_code(Fun && fun)
```

AST · строки 1800–1802

```
1801 Возвращает Detail::complete_invoke(CATCH_FORWARD(fun))
```

<a id="sym-1780729"></a>

## Catch::Benchmark::Detail::measure

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1834 · function

```
TimingOf<Fun,Args...> Catch::Benchmark::Detail::measure(Fun && fun,Args &&...args)
```

AST · строки 1834–1840

```
1835 Объявляет — auto start = Clock::now();
1836 Объявляет — auto&& r = Detail::complete_invoke(CATCH_FORWARD(fun), CATCH_FORWARD(args)...);
1837 Объявляет — auto end = Clock::now();
1838 Объявляет — auto delta = end - start;
1839 Возвращает { delta, CATCH_FORWARD(r), 1 }
```

<a id="sym-1780730"></a>

## Catch::Benchmark::Detail::measure_one

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1853 · function

```
TimingOf<Fun,int> Catch::Benchmark::Detail::measure_one(Fun && fun,int iters,std::false_type)
```

AST · строки 1853–1855

```
1854 Возвращает Detail::measure<Clock>(fun, iters)
```

<a id="sym-1780731"></a>

## Catch::Benchmark::Detail::measure_one

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1857 · function

```
TimingOf<Fun,Chronometer> Catch::Benchmark::Detail::measure_one(Fun && fun,int iters,std::true_type)
```

AST · строки 1857–1862

```
1858 Объявляет — Detail::ChronometerModel<Clock> meter;
1859 Объявляет — auto&& result = Detail::complete_invoke(fun, Chronometer(meter, iters));
1861 Возвращает { meter.elapsed(), CATCH_MOVE(result), iters }
```

<a id="sym-1780732"></a>

## Catch::Benchmark::Detail::throw_optimized_away_error

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1869 · prototype

```
void Catch::Benchmark::Detail::throw_optimized_away_error()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779417)

<a id="sym-1780733"></a>

## Catch::Benchmark::Detail::run_for_at_least

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1873 · function

```
TimingOf<Fun,run_for_at_least_argument_t<Clock,Fun>> Catch::Benchmark::Detail::run_for_at_least(IDuration how_long,const int initial_iterations,Fun && fun)
```

AST · строки 1873–1886

```
1876 Объявляет — auto iters = initial_iterations;
1877 Цикл с условием — while (iters < (1 << 30))
1878   Объявляет — auto&& Timing = measure_one<Clock>(fun, iters, is_callable<Fun(Chronometer)>());
1880   Если (Timing.elapsed >= how_long)
1881     Возвращает { Timing.elapsed, CATCH_MOVE(Timing.result), iters }
1883   Обновляет iters операцией *= с 2
1885 Вызывает throw_optimized_away_error()
```

<a id="sym-1780734"></a>

## Catch::Benchmark::ExecutionPlan::run

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1905 · function

```
std::vector<FDuration> Catch::Benchmark::ExecutionPlan::run(const IConfig & cfg,Environment env) const
```

AST · строки 1905–1926

```
1907 Вызывает Detail::run_for_at_least<Clock>( std::chrono::duration_cast<IDuration>( warmup_time ), warmup_iterations, Detail::repeat( []() { return Clock::now(); } ) )
1913 Объявляет — std::vector<FDuration> times;
1914 Объявляет — const auto num_samples = cfg.benchmarkSamples();
1915 Вызывает times.reserve( num_samples )
1916 Цикл — for ( size_t i = 0; i < num_samples; ++i )
1917   Объявляет — Detail::ChronometerModel<Clock> model;
1918   Вызывает this->benchmark( Chronometer( model, iterations_per_sample ) )
1919   Объявляет — auto sample_time = model.elapsed() - env.clock_cost.mean;
1920   Если ( sample_time < FDuration::zero() )
1921     Записывает в sample_time значение FDuration::zero()
1923   Вызывает times.push_back(sample_time / iterations_per_sample)
1925 Возвращает times
```

<a id="sym-1780735"></a>

## Catch::Benchmark::ExecutionPlan::run::__anonc48799550202

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1910 · function

```
Catch::Benchmark::ExecutionPlan::run::__anonc48799550202()
```

Лямбда AST · строки 1910–1910

```
1910 Захват лямбды — []
1910 Возвращает Clock::now()
```

<a id="sym-1780736"></a>

## Catch::Benchmark::Detail::weighted_average_quantile

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1954 · prototype

```
double Catch::Benchmark::Detail::weighted_average_quantile(int k,int q,double * first,double * last)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779426)

<a id="sym-1780737"></a>

## Catch::Benchmark::Detail::classify_outliers

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1960 · prototype

```
OutlierClassification Catch::Benchmark::Detail::classify_outliers(double const * first,double const * last)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779427)

<a id="sym-1780738"></a>

## Catch::Benchmark::Detail::mean

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1962 · prototype

```
double Catch::Benchmark::Detail::mean(double const * first,double const * last)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779428)

<a id="sym-1780739"></a>

## Catch::Benchmark::Detail::normal_cdf

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1964 · prototype

```
double Catch::Benchmark::Detail::normal_cdf(double x)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779429)

<a id="sym-1780740"></a>

## Catch::Benchmark::Detail::erfc_inv

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1966 · prototype

```
double Catch::Benchmark::Detail::erfc_inv(double x)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779430)

<a id="sym-1780741"></a>

## Catch::Benchmark::Detail::normal_quantile

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1968 · prototype

```
double Catch::Benchmark::Detail::normal_quantile(double p)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779431)

<a id="sym-1780742"></a>

## Catch::Benchmark::Detail::bootstrap

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1971 · prototype

```
Estimate<double> Catch::Benchmark::Detail::bootstrap(double confidence_level,double * first,double * last,sample const & resample,double (* estimator)(double const *,double const *))
```

[Разбор связанной реализации](symbols-1780.md#sym-1779432)

<a id="sym-1780743"></a>

## Catch::Benchmark::Detail::analyse_samples

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 1983 · prototype

```
bootstrap_analysis Catch::Benchmark::Detail::analyse_samples(double confidence_level,unsigned int n_resamples,double * first,double * last)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779436)

<a id="sym-1780744"></a>

## Catch::Benchmark::Detail::resolution

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2001 · function

```
std::vector<double> Catch::Benchmark::Detail::resolution(int k)
```

AST · строки 2001–2018

```
2002 Объявляет — const size_t points = static_cast<size_t>( k + 1 );
2005 Объявляет — std::vector<TimePoint<Clock>> times(points);
2006 Перебор — for ( auto& time : times )
2007   Записывает в time значение Clock::now()
2010 Объявляет — std::vector<double> deltas;
2011 Вызывает deltas.reserve(static_cast<size_t>(k))
2012 Цикл — for ( size_t idx = 1; idx < points; ++idx )
2013   Вызывает deltas.push_back( static_cast<double>( ( times[idx] - times[idx - 1] ).count() ) )
2017 Возвращает deltas
```

<a id="sym-1780745"></a>

## Catch::Benchmark::Detail::warmup

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2031 · function

```
int Catch::Benchmark::Detail::warmup()
```

AST · строки 2031–2034

```
2032 Возвращает run_for_at_least<Clock>(warmup_time, warmup_seed, &resolution<Clock>) .iterations
```

<a id="sym-1780746"></a>

## Catch::Benchmark::Detail::estimate_clock_resolution

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2036 · function

```
EnvironmentEstimate Catch::Benchmark::Detail::estimate_clock_resolution(int iterations)
```

AST · строки 2036–2043

```
2037 Объявляет — auto r = run_for_at_least<Clock>(clock_resolution_estimation_time, iterations, &resolution<Clock>) .result;
2039 Возвращает { FDuration(mean(r.data(), r.data() + r.size())), classify_outliers(r.data(), r.data() + r.size()), }
```

<a id="sym-1780747"></a>

## Catch::Benchmark::Detail::estimate_clock_cost

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2045 · function

```
EnvironmentEstimate Catch::Benchmark::Detail::estimate_clock_cost(FDuration resolution)
```

AST · строки 2045–2072

```
2046 Объявляет — auto time_limit = (std::min)( resolution * clock_cost_estimation_tick_limit, FDuration(clock_cost_estimation_time_limit));
2049 Объявляет — auto time_clock = [](int k) { return Detail::measure<Clock>([k] { for (int i = 0; i < k; ++i) { volatile auto ignored = Clock::now(); (void)ignored; } }).elapsed; };
2057 Вызывает time_clock(1)
2058 Объявляет — int iters = clock_cost_estimation_iterations;
2059 Объявляет — auto&& r = run_for_at_least<Clock>(clock_cost_estimation_time, iters, time_clock);
2060 Объявляет — std::vector<double> times;
2061 Объявляет — int nsamples = static_cast<int>(std::ceil(time_limit / r.elapsed));
2062 Вызывает times.reserve(static_cast<size_t>(nsamples))
2063 Цикл — for ( int s = 0; s < nsamples; ++s )
2064   Вызывает times.push_back( static_cast<double>( ( time_clock( r.iterations ) / r.iterations ) .count() ) )
2068 Возвращает { FDuration(mean(times.data(), times.data() + times.size())), classify_outliers(times.data(), times.data() + times.size()), }
```

<a id="sym-1780748"></a>

## Catch::Benchmark::Detail::estimate_clock_cost::__anonc48799550302

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2049 · function

```
Catch::Benchmark::Detail::estimate_clock_cost::__anonc48799550302(int k)
```

Лямбда AST · строки 2049–2056

```
2049 Захват лямбды — []
2050 Возвращает Detail::measure<Clock>([k] { for (int i = 0; i < k; ++i) { volatile auto ignored = Clock::now(); (void)ignored; } }).elapsed
```

<a id="sym-1780749"></a>

## Catch::Benchmark::Detail::estimate_clock_cost::__anonc48799550302::__anonc48799550402

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2050 · function

```
Catch::Benchmark::Detail::estimate_clock_cost::__anonc48799550302::__anonc48799550402
```

Лямбда AST · строки 2050–2055

```
2050 Захват лямбды — [k]
2051 Цикл — for (int i = 0; i < k; ++i)
2052   Объявляет — volatile auto ignored = Clock::now();
2053   Операция — (void)ignored
```

<a id="sym-1780750"></a>

## Catch::Benchmark::Detail::measure_environment

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2075 · function

```
Environment Catch::Benchmark::Detail::measure_environment()
```

AST · строки 2075–2094

```
2076 Ветка препроцессора — #if defined(__clang__)
2077   Операция — # pragma clang diagnostic push
2078   Операция — # pragma clang diagnostic ignored "-Wexit-time-destructors"
2080 Объявляет — static Catch::Detail::unique_ptr<Environment> env;
2081 Ветка препроцессора — #if defined(__clang__)
2082   Операция — # pragma clang diagnostic pop
2084 Если (env)
2085   Возвращает *env
2088 Объявляет — auto iters = Detail::warmup<Clock>();
2089 Объявляет — auto resolution = Detail::estimate_clock_resolution<Clock>(iters);
2090 Объявляет — auto cost = Detail::estimate_clock_cost<Clock>(resolution.mean);
2092 Записывает в env значение Catch::Detail::make_unique<Environment>( Environment{resolution, cost} )
2093 Возвращает *env
```

<a id="sym-1780751"></a>

## Catch::Benchmark::Detail::analyse

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2137 · prototype

```
SampleAnalysis Catch::Benchmark::Detail::analyse(const IConfig & cfg,FDuration * first,FDuration * last)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779410)

<a id="sym-1780752"></a>

## Catch::Benchmark::Benchmark::Benchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2153 · function

```
Catch::Benchmark::Benchmark::Benchmark(std::string && benchmarkName)
```

AST · строки 2153–2154

```
2154 Инициализирует — : name(CATCH_MOVE(benchmarkName))
2154 Пустое тело функции.
```

<a id="sym-1780753"></a>

## Catch::Benchmark::Benchmark::Benchmark

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2157 · function

```
Catch::Benchmark::Benchmark::Benchmark(std::string && benchmarkName,FUN && func)
```

AST · строки 2157–2158

```
2158 Инициализирует — : fun(CATCH_MOVE(func)), name(CATCH_MOVE(benchmarkName))
2158 Пустое тело функции.
```

<a id="sym-1780754"></a>

## Catch::Benchmark::Benchmark::prepare

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2161 · function

```
ExecutionPlan Catch::Benchmark::Benchmark::prepare(const IConfig & cfg,Environment env)
```

AST · строки 2161–2167

```
2162 Объявляет — auto min_time = env.clock_resolution.mean * Detail::minimum_ticks;
2163 Объявляет — auto run_time = std::max(min_time, std::chrono::duration_cast<decltype(min_time)>(cfg.benchmarkWarmupTime()));
2164 Объявляет — auto&& test = Detail::run_for_at_least<Clock>(std::chrono::duration_cast<IDuration>(run_time), 1, fun);
2165 Объявляет — int new_iters = static_cast<int>(std::ceil(min_time * test.iterations / test.elapsed));
2166 Возвращает { new_iters, test.elapsed / test.iterations * new_iters * cfg.benchmarkSamples(), CATCH_MOVE(fun), std::chrono::duration_cast<FDuration>(cfg.benchmarkWarmupTime()), Detail::warmup_iterations }
```

<a id="sym-1780755"></a>

## Catch::Benchmark::Benchmark::run

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2170 · function

```
void Catch::Benchmark::Benchmark::run()
```

AST с фрагментами · строки 2170–2208

```
2171 Операция — static_assert( Clock::is_steady, "Benchmarking clock should be steady" );
2173 Объявляет — auto const* cfg = getCurrentContext().getConfig();
2175 Объявляет — auto env = Detail::measure_environment<Clock>();
2177 Вызывает getResultCapture().benchmarkPreparing(name)
2178 Операция — CATCH_TRY{ auto plan = user_code([&] { return prepare<Clock>(*cfg, env); })
2183 Объявляет — BenchmarkInfo info { CATCH_MOVE(name), plan.estimated_duration.count(), plan.iterations_per_sample, cfg->benchmarkSamples(), cfg->benchmarkResamples(), env.clock_resolution.mean.count(), env.clock_cost.mean.count() };
2193 Вызывает getResultCapture().benchmarkStarting(info)
2195 Объявляет — auto samples = user_code([&] { return plan.template run<Clock>(*cfg, env); });
2199 Объявляет — auto analysis = Detail::analyse(*cfg, samples.data(), samples.data() + samples.size());
2200 Объявляет — BenchmarkStats<> stats{ CATCH_MOVE(info), CATCH_MOVE(analysis.samples), analysis.mean, analysis.standard_deviation, analysis.outliers, analysis.outlier_variance };
2201 Вызывает getResultCapture().benchmarkEnded(stats)
```

<a id="sym-1780756"></a>

## Catch::Benchmark::Benchmark::run::__anonc48799550502

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2179 · function

```
Catch::Benchmark::Benchmark::run::__anonc48799550502
```

Лямбда AST · строки 2179–2181

```
2179 Захват лямбды — [&]
2180 Возвращает prepare<Clock>(*cfg, env)
```

<a id="sym-1780757"></a>

## Catch::Benchmark::Benchmark::run::__anonc48799550602

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2195 · function

```
Catch::Benchmark::Benchmark::run::__anonc48799550602
```

Лямбда AST · строки 2195–2197

```
2195 Захват лямбды — [&]
2196 Возвращает plan.template run<Clock>(*cfg, env)
```

<a id="sym-1780758"></a>

## Catch::Benchmark::Benchmark::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2212 · function

```
Benchmark & Catch::Benchmark::Benchmark::operator =(Fun func)
```

Границы Ctags · строки 2212–2219

```
2213 Объявляет — auto const* cfg = getCurrentContext().getConfig();
2214 Если (!cfg->skipBenchmarks())
2215   Записывает в fun значение Detail::BenchmarkFunction(func)
2216   Вызывает run()
2218 Возвращает *this
```

<a id="sym-1780759"></a>

## Catch::Benchmark::Benchmark::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2221 · function

```
Catch::Benchmark::Benchmark::operator bool()
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 2221–2223

```
2222 Возвращает true
```

<a id="sym-1780760"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2276 · prototype

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage()
```

Явное объявление · строки 2276–2276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780761"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2278 · function

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage(const ObjectStorage & other)
```

AST · строки 2278–2281

```
2280 Операция — new(&data) T(other.stored_object())
```

<a id="sym-1780762"></a>

## Catch::Benchmark::Detail::ObjectStorage::ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2283 · function

```
Catch::Benchmark::Detail::ObjectStorage::ObjectStorage(ObjectStorage && other)
```

AST · строки 2283–2286

```
2285 Операция — new(data) T(CATCH_MOVE(other.stored_object()))
```

<a id="sym-1780763"></a>

## Catch::Benchmark::Detail::ObjectStorage::~ObjectStorage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2288 · function

```
Catch::Benchmark::Detail::ObjectStorage::~ObjectStorage()
```

AST · строки 2288–2288

```
2288 Вызывает destruct_on_exit<T>()
```

<a id="sym-1780764"></a>

## Catch::Benchmark::Detail::ObjectStorage::construct

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2291 · function

```
void Catch::Benchmark::Detail::ObjectStorage::construct(Args &&...args)
```

AST · строки 2291–2294

```
2293 Операция — new (data) T(CATCH_FORWARD(args)...)
```

<a id="sym-1780765"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2297 · function

```
std::enable_if_t<AllowManualDestruction> Catch::Benchmark::Detail::ObjectStorage::destruct()
```

AST · строки 2297–2300

```
2299 Вызывает stored_object().~T()
```

<a id="sym-1780766"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2305 · function

```
void Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit(std::enable_if_t<Destruct,U> * =nullptr)
```

Границы Ctags · строки 2305–2305

```
2305 Вызывает destruct<true>()
```

<a id="sym-1780767"></a>

## Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2308 · function

```
void Catch::Benchmark::Detail::ObjectStorage::destruct_on_exit(std::enable_if_t<!Destruct,U> * =nullptr)
```

Границы Ctags · строки 2308–2308

```
2308 Пустое тело функции.
```

<a id="sym-1780768"></a>

## Catch::Benchmark::Detail::ObjectStorage::stored_object

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2314 · function

```
T & Catch::Benchmark::Detail::ObjectStorage::stored_object()
```

Границы Ctags · строки 2314–2314

```
2314 Возвращает *reinterpret_cast<T*>( data )
```

<a id="sym-1780769"></a>

## Catch::Benchmark::Detail::ObjectStorage::stored_object

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2316 · function

```
T const & Catch::Benchmark::Detail::ObjectStorage::stored_object() const
```

Границы Ctags · строки 2316–2318

```
2317 Возвращает *reinterpret_cast<T const*>( data )
```

<a id="sym-1780770"></a>

## Catch::getActiveTestName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2346 · prototype

```
const std::string Catch::getActiveTestName()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779440)

<a id="sym-1780771"></a>

## Catch::getActiveTestTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2347 · prototype

```
const std::string Catch::getActiveTestTags()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779441)

<a id="sym-1780772"></a>

## Catch::ReusableStringStream::ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2413 · prototype

```
Catch::ReusableStringStream::ReusableStringStream()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779960)

<a id="sym-1780773"></a>

## Catch::ReusableStringStream::~ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2414 · prototype

```
Catch::ReusableStringStream::~ReusableStringStream()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779961)

<a id="sym-1780774"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2417 · prototype

```
std::string Catch::ReusableStringStream::str() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779962)

Комментарий исходника

```
! Returns the serialized state
```

<a id="sym-1780775"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2419 · prototype

```
void Catch::ReusableStringStream::str(std::string const & str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779963)

Комментарий исходника

```
! Sets internal state to `str`
```

<a id="sym-1780776"></a>

## Catch::ReusableStringStream::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2434 · function

```
ReusableStringStream & Catch::ReusableStringStream::operator <<(T const & value)
```

AST · строки 2434–2437

```
2435 Операция — *m_oss << value
2436 Возвращает *this
```

<a id="sym-1780777"></a>

## Catch::ReusableStringStream::get

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2442 · function

```
std::ostream & Catch::ReusableStringStream::get()
```

AST · строки 2442–2442

```
2442 Возвращает *m_oss
```

<a id="sym-1780778"></a>

## Catch::Detail::EnumInfo::~EnumInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2482 · prototype

```
Catch::Detail::EnumInfo::~EnumInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780779"></a>

## Catch::Detail::EnumInfo::lookup

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2484 · prototype

```
StringRef Catch::Detail::EnumInfo::lookup(int value) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779805)

<a id="sym-1780780"></a>

## Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2490 · prototype

```
Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780781"></a>

## Catch::IMutableEnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2492 · prototype

```
Detail::EnumInfo const & Catch::IMutableEnumValuesRegistry::registerEnum(StringRef enumName,StringRef allEnums,std::vector<int> const & values)
```

Явное объявление · строки 2492–2492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780782"></a>

## Catch::IMutableEnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2495 · function

```
Detail::EnumInfo const & Catch::IMutableEnumValuesRegistry::registerEnum(StringRef enumName,StringRef allEnums,std::initializer_list<E> values)
```

Границы Ctags · строки 2495–2502

```
2496 Операция — static_assert(sizeof(int) >= sizeof(E), "Cannot serialize enum to int");
2497 Объявляет — std::vector<int> intValues;
2498 Вызывает intValues.reserve( values.size() )
2499 Перебор — for( auto enumValue : values )
2500   Вызывает intValues.push_back( static_cast<int>( enumValue ) )
2501 Возвращает registerEnum( enumName, allEnums, intValues )
```

<a id="sym-1780783"></a>

## operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2520 · prototype

```
std::ostream & operator <<(std::ostream &,Catch_global_namespace_dummy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780784"></a>

## Catch::Detail::catch_strnlen

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2529 · function

```
std::size_t Catch::Detail::catch_strnlen(const char * str,std::size_t n)
```

AST · строки 2529–2535

```
2530 Объявляет — auto ret = std::char_traits<char>::find(str, n, '\0');
2531 Если (ret != nullptr)
2532   Возвращает static_cast<std::size_t>(ret - str)
2534 Возвращает n
```

<a id="sym-1780785"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2540 · prototype

```
std::string Catch::Detail::convertIntoString(StringRef string,bool escapeInvisibles)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779625)

Комментарий исходника

```
! Encases `string in quotes, and optionally escapes invisibles
```

<a id="sym-1780786"></a>

## Catch::Detail::convertIntoString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2544 · prototype

```
std::string Catch::Detail::convertIntoString(StringRef string)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779627)

Комментарий исходника

```
! Encases `string` in quotes, and escapes invisibles if user requested
! it via CLI
```

<a id="sym-1780787"></a>

## Catch::Detail::rawMemoryToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2546 · prototype

```
std::string Catch::Detail::rawMemoryToString(const void * object,std::size_t size)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779628)

<a id="sym-1780788"></a>

## Catch::Detail::rawMemoryToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2549 · function

```
std::string Catch::Detail::rawMemoryToString(const T & object)
```

AST · строки 2549–2551

```
2550 Возвращает rawMemoryToString( &object, sizeof(object) )
```

<a id="sym-1780789"></a>

## Catch::Detail::convertUnknownEnumToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2563 · prototype

```
std::string Catch::Detail::convertUnknownEnumToString(E e)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780797) · [вариант 2](symbols-1783.md#sym-1782804)

Употребления имени в той же области · [строка 2583](symbols-1781.md#sym-1780792) · [строка 97](symbols-1783.md#sym-1782799)

<a id="sym-1780790"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2568 · function

```
Catch::Detail::convertUnstreamable(T const &)
```

Возвращает результат std::string с аргументами Detail::unprintableString. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2568–2570

```
2569 Возвращает std::string(Detail::unprintableString)
```

<a id="sym-1780791"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2574 · function

```
Catch::Detail::convertUnstreamable(T const & ex)
```

Возвращает результат ex.what без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2574–2576

```
2575 Возвращает ex.what()
```

<a id="sym-1780792"></a>

## Catch::Detail::convertUnstreamable

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2582 · function

```
std::enable_if_t<std::is_enum<T>::value,std::string> Catch::Detail::convertUnstreamable(T const & value)
```

Возвращает результат convertUnknownEnumToString с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2582–2584

```
2583 Возвращает convertUnknownEnumToString( value )
```

<a id="sym-1780793"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2606 · function

```
std::enable_if_t<::Catch::Detail::IsStreamInsertable_v<Fake>,std::string> Catch::StringMaker::convert(const Fake & value)
```

AST с фрагментами · строки 2606–2612

```
2607 Объявляет — ReusableStringStream rss;
2610 Вызывает rss.operator<<(value)
2611 Возвращает rss.str()
```

<a id="sym-1780794"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2617 · function

```
std::enable_if_t<!::Catch::Detail::IsStreamInsertable_v<Fake>,std::string> Catch::StringMaker::convert(const Fake & value)
```

AST · строки 2617–2623

```
2618 Ветка препроцессора — #if !defined(CATCH_CONFIG_FALLBACK_STRINGIFIER)
2619   Возвращает Detail::convertUnstreamable(value)
2620   Ветка препроцессора — #else
2621     Возвращает CATCH_CONFIG_FALLBACK_STRINGIFIER(value)
```

<a id="sym-1780795"></a>

## Catch::Detail::makeExceptionHappenedString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2628 · prototype

```
std::string Catch::Detail::makeExceptionHappenedString()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779629)

<a id="sym-1780796"></a>

## Catch::Detail::stringify

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2633 · function

```
std::string Catch::Detail::stringify(const T & e)
```

AST с фрагментами · строки 2633–2639

```
2634 Операция — CATCH_TRY { return ::Catch::StringMaker< std::remove_cv_t<std::remove_reference_t<T>>>::convert( e )
```

<a id="sym-1780797"></a>

## Catch::Detail::convertUnknownEnumToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2642 · function

```
std::string Catch::Detail::convertUnknownEnumToString(E e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CATCH_AMALGAMATED_HPP_INCLUDED
#ifndef CATCH_ALL_HPP_INCLUDED
#ifndef CATCH_APPROX_HPP_INCLUDED
#ifndef CATCH_TOSTRING_HPP_INCLUDED
```

AST · строки 2642–2644

```
2643 Возвращает ::Catch::Detail::stringify(static_cast<std::underlying_type_t<E>>(e))
```

<a id="sym-1780798"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2659 · prototype

```
std::string Catch::StringMaker::convert(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780799"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2665 · prototype

```
std::string Catch::StringMaker::convert(std::string_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780800"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2671 · prototype

```
std::string Catch::StringMaker::convert(char const * str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779632)

<a id="sym-1780801"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2675 · prototype

```
std::string Catch::StringMaker::convert(char * str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779633)

<a id="sym-1780802"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2681 · prototype

```
std::string Catch::StringMaker::convert(const std::wstring & wstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780803"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2687 · prototype

```
std::string Catch::StringMaker::convert(std::wstring_view str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780804"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2693 · prototype

```
std::string Catch::StringMaker::convert(wchar_t const * str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779636)

<a id="sym-1780805"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2697 · prototype

```
std::string Catch::StringMaker::convert(wchar_t * str)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779637)

<a id="sym-1780806"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2703 · function

```
std::string Catch::StringMaker::convert(char const * str)
```

AST · строки 2703–2706

```
2704 Возвращает Detail::convertIntoString( StringRef( str, Detail::catch_strnlen( str, SZ ) ) )
```

<a id="sym-1780807"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2710 · function

```
std::string Catch::StringMaker::convert(signed char const * str)
```

AST · строки 2710–2714

```
2711 Объявляет — auto reinterpreted = reinterpret_cast<char const*>(str);
2712 Возвращает Detail::convertIntoString( StringRef(reinterpreted, Detail::catch_strnlen(reinterpreted, SZ)))
```

<a id="sym-1780808"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2718 · function

```
std::string Catch::StringMaker::convert(unsigned char const * str)
```

AST · строки 2718–2722

```
2719 Объявляет — auto reinterpreted = reinterpret_cast<char const*>(str);
2720 Возвращает Detail::convertIntoString( StringRef(reinterpreted, Detail::catch_strnlen(reinterpreted, SZ)))
```

<a id="sym-1780809"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2728 · prototype

```
std::string Catch::StringMaker::convert(std::byte value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780810"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2733 · prototype

```
std::string Catch::StringMaker::convert(int value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779639)

<a id="sym-1780811"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2737 · prototype

```
std::string Catch::StringMaker::convert(long value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779640)

<a id="sym-1780812"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2741 · prototype

```
std::string Catch::StringMaker::convert(long long value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779641)

<a id="sym-1780813"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2745 · prototype

```
std::string Catch::StringMaker::convert(unsigned int value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779642)

<a id="sym-1780814"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2749 · prototype

```
std::string Catch::StringMaker::convert(unsigned long value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779643)

<a id="sym-1780815"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2753 · prototype

```
std::string Catch::StringMaker::convert(unsigned long long value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779644)

<a id="sym-1780816"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2758 · function

```
std::string Catch::StringMaker::convert(bool b)
```

AST · строки 2758–2761

```
2759 Объявляет — using namespace std::string_literals;
2760 Возвращает b ? "true"s : "false"s
```

<a id="sym-1780817"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2766 · prototype

```
std::string Catch::StringMaker::convert(char c)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779646)

<a id="sym-1780818"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2770 · prototype

```
std::string Catch::StringMaker::convert(signed char value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779645)

<a id="sym-1780819"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2774 · prototype

```
std::string Catch::StringMaker::convert(unsigned char value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779647)

<a id="sym-1780820"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2779 · function

```
std::string Catch::StringMaker::convert(std::nullptr_t)
```

AST · строки 2779–2782

```
2780 Объявляет — using namespace std::string_literals;
2781 Возвращает "nullptr"s
```

<a id="sym-1780821"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2787 · prototype

```
std::string Catch::StringMaker::convert(float value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779648)

<a id="sym-1780822"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2793 · prototype

```
std::string Catch::StringMaker::convert(double value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779649)

<a id="sym-1780823"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2800 · function

```
std::string Catch::StringMaker::convert(U * p)
```

AST · строки 2800–2806

```
2801 Если (p)
2802   Возвращает ::Catch::Detail::rawMemoryToString(p)
2803 Иначе
2804   Возвращает "nullptr"
```

<a id="sym-1780824"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2811 · function

```
std::string Catch::StringMaker::convert(R C::* p)
```

AST · строки 2811–2817

```
2812 Если (p)
2813   Возвращает ::Catch::Detail::rawMemoryToString(p)
2814 Иначе
2815   Возвращает "nullptr"
```

<a id="sym-1780825"></a>

## Catch::Detail::rangeToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2831 · function

```
std::string Catch::Detail::rangeToString(InputIterator first,Sentinel last)
```

AST · строки 2831–2841

```
2832 Объявляет — ReusableStringStream rss;
2833 Операция — rss << "{ "
2834 Если (first != last)
2835   Операция — rss << ::Catch::Detail::stringify(*first)
2836   Цикл — for (++first; first != last; ++first)
2837     Операция — rss << ", " << ::Catch::Detail::stringify(*first)
2839 Операция — rss << " }"
2840 Возвращает rss.str()
```

<a id="sym-1780826"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2863 · function

```
std::string Catch::StringMaker::convert(const std::pair<T1,T2> & pair)
```

AST · строки 2863–2871

```
2864 Объявляет — ReusableStringStream rss;
2865 Операция — rss << "{ " << ::Catch::Detail::stringify(pair.first) << ", " << ::Catch::Detail::stringify(pair.second) << " }"
2870 Возвращает rss.str()
```

<a id="sym-1780827"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2881 · function

```
std::string Catch::StringMaker::convert(const std::optional<T> & optional)
```

AST · строки 2881–2887

```
2882 Если (optional.has_value())
2883   Возвращает ::Catch::Detail::stringify(*optional)
2884 Иначе
2885   Возвращает "{ }"
```

<a id="sym-1780828"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2891 · function

```
std::string Catch::StringMaker::convert(const std::nullopt_t &)
```

AST · строки 2891–2893

```
2892 Возвращает "{ }"
```

<a id="sym-1780829"></a>

## Catch::Detail::TupleElementPrinter::print

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2909 · function

```
void Catch::Detail::TupleElementPrinter::print(const Tuple & tuple,std::ostream & os)
```

AST · строки 2909–2913

```
2910 Операция — os << (N ? ", " : " ") << ::Catch::Detail::stringify(std::get<N>(tuple))
2912 Вызывает TupleElementPrinter<Tuple, N + 1>::print(tuple, os)
```

<a id="sym-1780830"></a>

## Catch::Detail::TupleElementPrinter::print

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2921 · function

```
void Catch::Detail::TupleElementPrinter::print(const Tuple &,std::ostream &)
```

AST · строки 2921–2921

```
2921 Пустое тело функции.
```

<a id="sym-1780831"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2929 · function

```
std::string Catch::StringMaker::convert(const std::tuple<Types...> & tuple)
```

AST · строки 2929–2935

```
2930 Объявляет — ReusableStringStream rss;
2931 Операция — rss << '{'
2932 Вызывает Detail::TupleElementPrinter<std::tuple<Types...>>::print(tuple, rss.get())
2933 Операция — rss << " }"
2934 Возвращает rss.str()
```

<a id="sym-1780832"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2945 · function

```
std::string Catch::StringMaker::convert(const std::monostate &)
```

AST · строки 2945–2947

```
2946 Возвращает "{ }"
```

<a id="sym-1780833"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2952 · function

```
std::string Catch::StringMaker::convert(const std::variant<Elements...> & variant)
```

AST · строки 2952–2963

```
2953 Если (variant.valueless_by_exception())
2954   Возвращает "{valueless variant}"
2955 Иначе
2956   Возвращает std::visit( [](const auto& value) { return ::Catch::Detail::stringify(value); }, variant )
```

<a id="sym-1780834"></a>

## Catch::StringMaker::convert::__anonc48799550702

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2957 · function

```
Catch::StringMaker::convert::__anonc48799550702(const auto& value)
```

Лямбда AST · строки 2957–2959

```
2957 Захват лямбды — []
2958 Возвращает ::Catch::Detail::stringify(value)
```

<a id="sym-1780835"></a>

## Catch::rangeToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2992 · function

```
std::string Catch::rangeToString(Range const & range)
```

AST · строки 2992–2994

```
2993 Возвращает ::Catch::Detail::rangeToString( begin( range ), end( range ) )
```

<a id="sym-1780836"></a>

## Catch::rangeToString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 2998 · function

```
std::string Catch::rangeToString(std::vector<bool,Allocator> const & v)
```

AST · строки 2998–3011

```
2999 Объявляет — ReusableStringStream rss;
3000 Операция — rss << "{ "
3001 Объявляет — bool first = true;
3002 Перебор — for( bool b : v )
3003   Если ( first )
3004     Записывает в first значение false
3005   Иначе
3006     Операция — rss << ", "
3007   Операция — rss << ::Catch::Detail::stringify( b )
3009 Операция — rss << " }"
3010 Возвращает rss.str()
```

<a id="sym-1780837"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3015 · function

```
std::string Catch::StringMaker::convert(R const & range)
```

Возвращает результат rangeToString с аргументами  range . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3015–3017

```
3016 Возвращает rangeToString( range )
```

<a id="sym-1780838"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3022 · function

```
std::string Catch::StringMaker::convert(T const (& arr)[SZ])
```

Возвращает результат rangeToString с аргументами arr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3022–3024

```
3023 Возвращает rangeToString(arr)
```

<a id="sym-1780839"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3040 · function

```
std::string Catch::ratio_string::symbol()
```

AST · строки 3040–3045

```
3041 Объявляет — Catch::ReusableStringStream rss;
3042 Операция — rss << '[' << Ratio::num << '/' << Ratio::den << ']'
3044 Возвращает rss.str()
```

<a id="sym-1780840"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3050 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3050–3050

```
3050 Возвращает 'a'
```

<a id="sym-1780841"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3054 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3054–3054

```
3054 Возвращает 'f'
```

<a id="sym-1780842"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3058 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3058–3058

```
3058 Возвращает 'p'
```

<a id="sym-1780843"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3062 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3062–3062

```
3062 Возвращает 'n'
```

<a id="sym-1780844"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3066 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3066–3066

```
3066 Возвращает 'u'
```

<a id="sym-1780845"></a>

## Catch::ratio_string::symbol

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3070 · function

```
char Catch::ratio_string::symbol()
```

AST · строки 3070–3070

```
3070 Возвращает 'm'
```

<a id="sym-1780846"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3077 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,Ratio> const & duration)
```

AST · строки 3077–3081

```
3078 Объявляет — ReusableStringStream rss;
3079 Операция — rss << duration.count() << ' ' << ratio_string<Ratio>::symbol() << 's'
3080 Возвращает rss.str()
```

<a id="sym-1780847"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3085 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<1>> const & duration)
```

AST · строки 3085–3089

```
3086 Объявляет — ReusableStringStream rss;
3087 Операция — rss << duration.count() << " s"
3088 Возвращает rss.str()
```

<a id="sym-1780848"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3093 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<60>> const & duration)
```

AST · строки 3093–3097

```
3094 Объявляет — ReusableStringStream rss;
3095 Операция — rss << duration.count() << " m"
3096 Возвращает rss.str()
```

<a id="sym-1780849"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3101 · function

```
std::string Catch::StringMaker::convert(std::chrono::duration<Value,std::ratio<3600>> const & duration)
```

AST · строки 3101–3105

```
3102 Объявляет — ReusableStringStream rss;
3103 Операция — rss << duration.count() << " h"
3104 Возвращает rss.str()
```

<a id="sym-1780850"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3113 · function

```
std::string Catch::StringMaker::convert(std::chrono::time_point<Clock,Duration> const & time_point)
```

AST · строки 3113–3115

```
3114 Возвращает ::Catch::Detail::stringify(time_point.time_since_epoch()) + " since epoch"
```

<a id="sym-1780851"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3120 · function

```
std::string Catch::StringMaker::convert(std::chrono::time_point<std::chrono::system_clock,Duration> const & time_point)
```

AST · строки 3120–3146

```
3121 Объявляет — const auto systemish = std::chrono::time_point_cast< std::chrono::system_clock::duration>( time_point );
3123 Объявляет — const auto as_time_t = std::chrono::system_clock::to_time_t( systemish );
3125 Ветка препроцессора — #ifdef _MSC_VER
3126   Объявляет — std::tm timeInfo = {};
3127   Объявляет — const auto err = gmtime_s( &timeInfo, &as_time_t );
3128   Если ( err )
3129     Возвращает "gmtime from provided timepoint has failed. This " "happens e.g. with pre-1970 dates using Microsoft libc"
3132   Ветка препроцессора — #else
3133     Объявляет — std::tm* timeInfo = std::gmtime( &as_time_t );
3136 Объявляет — auto const timeStampSize = sizeof("2017-01-16T17:06:45Z");
3137 Объявляет — char timeStamp[timeStampSize];
3138 Объявляет — const char * const fmt = "%Y-%m-%dT%H:%M:%SZ";
3140 Ветка препроцессора — #ifdef _MSC_VER
3141   Вызывает std::strftime(timeStamp, timeStampSize, fmt, &timeInfo)
3142   Ветка препроцессора — #else
3143     Вызывает std::strftime(timeStamp, timeStampSize, fmt, timeInfo)
3145 Возвращает std::string(timeStamp, timeStampSize - 1)
```

<a id="sym-1780852"></a>

## Catch::Approx::equalityComparisonImpl

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3175 · prototype

```
bool Catch::Approx::equalityComparisonImpl(double other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1780853"></a>

## Catch::Approx::setMargin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3177 · prototype

```
void Catch::Approx::setMargin(double margin)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779448)

Комментарий исходника

```
Sets and validates the new margin (margin >= 0)
```

<a id="sym-1780854"></a>

## Catch::Approx::setEpsilon

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3179 · prototype

```
void Catch::Approx::setEpsilon(double epsilon)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779449)

Комментарий исходника

```
Sets and validates the new epsilon (0 < epsilon < 1)
```

<a id="sym-1780855"></a>

## Catch::Approx::Approx

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3182 · prototype

```
Catch::Approx::Approx(double value)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779443)

<a id="sym-1780856"></a>

## Catch::Approx::custom

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3184 · prototype

```
Approx Catch::Approx::custom()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779444)

<a id="sym-1780857"></a>

## Catch::Approx::operator -

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3186 · prototype

```
Approx Catch::Approx::operator -() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779445)

<a id="sym-1780858"></a>

## Catch::Approx::operator ()

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3189 · function

```
Approx Catch::Approx::operator ()(T const & value) const
```

AST · строки 3189–3195

```
3190 Объявляет — Approx approx( static_cast<double>(value) );
3191 Записывает в approx.m_epsilon значение m_epsilon
3192 Записывает в approx.m_margin значение m_margin
3193 Записывает в approx.m_scale значение m_scale
3194 Возвращает approx
```

<a id="sym-1780859"></a>

## Catch::Approx::Approx

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3198 · function

```
Catch::Approx::Approx(T const & value)
```

AST · строки 3198–3199

```
3198 Инициализирует — : Approx(static_cast<double>(value))
3199 Пустое тело функции.
```

<a id="sym-1780860"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3203 · function

```
bool Catch::operator ==(const T & lhs,Approx const & rhs)
```

AST · строки 3203–3206

```
3204 Объявляет — auto lhs_v = static_cast<double>(lhs);
3205 Возвращает rhs.equalityComparisonImpl(lhs_v)
```

<a id="sym-1780861"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3209 · function

```
bool Catch::operator ==(Approx const & lhs,const T & rhs)
```

AST · строки 3209–3211

```
3210 Возвращает operator==( rhs, lhs )
```

<a id="sym-1780862"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3214 · function

```
bool Catch::operator !=(T const & lhs,Approx const & rhs)
```

AST · строки 3214–3216

```
3215 Возвращает !operator==( lhs, rhs )
```

<a id="sym-1780863"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3219 · function

```
bool Catch::operator !=(Approx const & lhs,T const & rhs)
```

AST · строки 3219–3221

```
3220 Возвращает !operator==( rhs, lhs )
```

<a id="sym-1780864"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3224 · function

```
bool Catch::operator <=(T const & lhs,Approx const & rhs)
```

AST · строки 3224–3226

```
3225 Возвращает static_cast<double>(lhs) < rhs.m_value || lhs == rhs
```

<a id="sym-1780865"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3229 · function

```
bool Catch::operator <=(Approx const & lhs,T const & rhs)
```

AST · строки 3229–3231

```
3230 Возвращает lhs.m_value < static_cast<double>(rhs) || lhs == rhs
```

<a id="sym-1780866"></a>

## Catch::operator >=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3234 · function

```
bool Catch::operator >=(T const & lhs,Approx const & rhs)
```

AST · строки 3234–3236

```
3235 Возвращает static_cast<double>(lhs) > rhs.m_value || lhs == rhs
```

<a id="sym-1780867"></a>

## Catch::operator >=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3239 · function

```
bool Catch::operator >=(Approx const & lhs,T const & rhs)
```

AST · строки 3239–3241

```
3240 Возвращает lhs.m_value > static_cast<double>(rhs) || lhs == rhs
```

<a id="sym-1780868"></a>

## Catch::Approx::epsilon

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3244 · function

```
Approx & Catch::Approx::epsilon(T const & newEpsilon)
```

Границы Ctags · строки 3244–3248

```
3245 Объявляет — const auto epsilonAsDouble = static_cast<double>(newEpsilon);
3246 Вызывает setEpsilon(epsilonAsDouble)
3247 Возвращает *this
```

<a id="sym-1780869"></a>

## Catch::Approx::margin

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3251 · function

```
Approx & Catch::Approx::margin(T const & newMargin)
```

Границы Ctags · строки 3251–3255

```
3252 Объявляет — const auto marginAsDouble = static_cast<double>(newMargin);
3253 Вызывает setMargin(marginAsDouble)
3254 Возвращает *this
```

<a id="sym-1780870"></a>

## Catch::Approx::scale

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3258 · function

```
Approx & Catch::Approx::scale(T const & newScale)
```

Границы Ctags · строки 3258–3261

```
3259 Записывает в m_scale значение static_cast<double>(newScale)
3260 Возвращает *this
```

<a id="sym-1780871"></a>

## Catch::Approx::toString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3263 · prototype

```
std::string Catch::Approx::toString() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779446)

<a id="sym-1780872"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3273 · prototype

```
Approx Catch::literals::operator ""_a(long double val)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779450)

<a id="sym-1780873"></a>

## Catch::literals::operator ""_a

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3274 · prototype

```
Approx Catch::literals::operator ""_a(unsigned long long val)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779451)

<a id="sym-1780874"></a>

## Catch::StringMaker::convert

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3279 · prototype

```
std::string Catch::StringMaker::convert(Catch::Approx const & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1780875"></a>

## Catch::SourceLineInfo::SourceLineInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3302 · prototype

```
Catch::SourceLineInfo::SourceLineInfo()
```

Явное объявление · строки 3302–3302

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780876"></a>

## Catch::SourceLineInfo::SourceLineInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3303 · function

```
Catch::SourceLineInfo::SourceLineInfo(char const * _file,std::size_t _line)
```

AST · строки 3303–3306

```
3303 Инициализирует — : file( _file ), line( _line )
3306 Пустое тело функции.
```

<a id="sym-1780877"></a>

## Catch::SourceLineInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3308 · prototype

```
bool Catch::SourceLineInfo::operator ==(SourceLineInfo const & other) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780029)

<a id="sym-1780878"></a>

## Catch::SourceLineInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3309 · prototype

```
bool Catch::SourceLineInfo::operator <(SourceLineInfo const & other) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780030)

<a id="sym-1780879"></a>

## Catch::LazyExpression::LazyExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3361 · function

```
Catch::LazyExpression::LazyExpression(bool isNegated)
```

AST · строки 3361–3363

```
3361 Инициализирует — : m_isNegated(isNegated)
3363 Пустое тело функции.
```

<a id="sym-1780880"></a>

## Catch::LazyExpression::LazyExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3364 · prototype

```
Catch::LazyExpression::LazyExpression(LazyExpression const & other)
```

Явное объявление · строки 3364–3364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780881"></a>

## Catch::LazyExpression::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3365 · prototype

```
LazyExpression & Catch::LazyExpression::operator =(LazyExpression const &)
```

Явное объявление · строки 3365–3365

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780882"></a>

## Catch::LazyExpression::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3367 · function

```
Catch::LazyExpression::operator bool() const
```

Результат определяет оператор != для левого операнда m_transientExpression и правого операнда nullptr.

Границы Ctags · строки 3367–3369

```
3368 Возвращает m_transientExpression != nullptr
```

<a id="sym-1780883"></a>

## Catch::AssertionResultData::AssertionResultData

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3384 · prototype

```
Catch::AssertionResultData::AssertionResultData()
```

Явное объявление · строки 3384–3384

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780884"></a>

## Catch::AssertionResultData::AssertionResultData

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3386 · prototype

```
Catch::AssertionResultData::AssertionResultData(ResultWas::OfType _resultType,LazyExpression const & _lazyExpression)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779453)

<a id="sym-1780885"></a>

## Catch::AssertionResultData::reconstructExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3393 · prototype

```
std::string Catch::AssertionResultData::reconstructExpression() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779454)

<a id="sym-1780886"></a>

## Catch::AssertionResult::AssertionResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3398 · prototype

```
Catch::AssertionResult::AssertionResult()
```

Явное объявление · строки 3398–3398

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1780887"></a>

## Catch::AssertionResult::AssertionResult

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3399 · prototype

```
Catch::AssertionResult::AssertionResult(AssertionInfo const & info,AssertionResultData && data)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779455)

<a id="sym-1780888"></a>

## Catch::AssertionResult::isOk

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3401 · prototype

```
bool Catch::AssertionResult::isOk() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779457)

<a id="sym-1780889"></a>

## Catch::AssertionResult::succeeded

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3402 · prototype

```
bool Catch::AssertionResult::succeeded() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779456)

<a id="sym-1780890"></a>

## Catch::AssertionResult::getResultType

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3403 · prototype

```
ResultWas::OfType Catch::AssertionResult::getResultType() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779458)

<a id="sym-1780891"></a>

## Catch::AssertionResult::hasExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3404 · prototype

```
bool Catch::AssertionResult::hasExpression() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779459)

<a id="sym-1780892"></a>

## Catch::AssertionResult::hasMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3405 · prototype

```
bool Catch::AssertionResult::hasMessage() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779460)

<a id="sym-1780893"></a>

## Catch::AssertionResult::getExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3406 · prototype

```
std::string Catch::AssertionResult::getExpression() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779461)

<a id="sym-1780894"></a>

## Catch::AssertionResult::getExpressionInMacro

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3407 · prototype

```
std::string Catch::AssertionResult::getExpressionInMacro() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779462)

<a id="sym-1780895"></a>

## Catch::AssertionResult::hasExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3408 · prototype

```
bool Catch::AssertionResult::hasExpandedExpression() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779463)

<a id="sym-1780896"></a>

## Catch::AssertionResult::getExpandedExpression

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3409 · prototype

```
std::string Catch::AssertionResult::getExpandedExpression() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779464)

<a id="sym-1780897"></a>

## Catch::AssertionResult::getMessage

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3410 · prototype

```
StringRef Catch::AssertionResult::getMessage() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779465)

<a id="sym-1780898"></a>

## Catch::AssertionResult::getSourceInfo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3411 · prototype

```
SourceLineInfo Catch::AssertionResult::getSourceInfo() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779466)

<a id="sym-1780899"></a>

## Catch::AssertionResult::getTestMacroName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3412 · prototype

```
StringRef Catch::AssertionResult::getTestMacroName() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779467)

<a id="sym-1780900"></a>

## Catch::WildcardPattern::WildcardPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3469 · prototype

```
Catch::WildcardPattern::WildcardPattern(std::string const & pattern,CaseSensitive caseSensitivity)
```

[Разбор связанной реализации](symbols-1781.md#sym-1780183)

<a id="sym-1780901"></a>

## Catch::WildcardPattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3470 · prototype

```
bool Catch::WildcardPattern::matches(std::string const & str) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780184)

<a id="sym-1780902"></a>

## Catch::WildcardPattern::normaliseString

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3473 · prototype

```
std::string Catch::WildcardPattern::normaliseString(std::string const & str) const
```

[Разбор связанной реализации](symbols-1781.md#sym-1780185)

<a id="sym-1780903"></a>

## Catch::TestSpec::Pattern::Pattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3496 · prototype

```
Catch::TestSpec::Pattern::Pattern(std::string const & name)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779596)

<a id="sym-1780904"></a>

## Catch::TestSpec::Pattern::~Pattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3497 · prototype

```
Catch::TestSpec::Pattern::~Pattern()
```

Реализация для этой записи пока не установлена.

<a id="sym-1780905"></a>

## Catch::TestSpec::Pattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3498 · prototype

```
bool Catch::TestSpec::Pattern::matches(TestCaseInfo const & testCase) const
```

Явное объявление · строки 3498–3498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780906"></a>

## Catch::TestSpec::Pattern::name

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3499 · prototype

```
std::string const & Catch::TestSpec::Pattern::name() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779598)

<a id="sym-1780907"></a>

## Catch::TestSpec::Pattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3501 · prototype

```
void Catch::TestSpec::Pattern::serializeTo(std::ostream & out) const
```

Явное объявление · строки 3501–3501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1780908"></a>

## Catch::TestSpec::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3503 · function

```
std::ostream & Catch::TestSpec::operator <<(std::ostream & out,Pattern const & pattern)
```

Границы Ctags · строки 3503–3507

```
3505 Вызывает pattern.serializeTo( out )
3506 Возвращает out
```

<a id="sym-1780909"></a>

## Catch::TestSpec::NamePattern::NamePattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3514 · prototype

```
Catch::TestSpec::NamePattern::NamePattern(std::string const & name,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779599)

<a id="sym-1780910"></a>

## Catch::TestSpec::NamePattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3515 · prototype

```
bool Catch::TestSpec::NamePattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779600)

<a id="sym-1780911"></a>

## Catch::TestSpec::NamePattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3517 · prototype

```
void Catch::TestSpec::NamePattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779601)

<a id="sym-1780912"></a>

## Catch::TestSpec::TagPattern::TagPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3524 · prototype

```
Catch::TestSpec::TagPattern::TagPattern(std::string const & tag,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779602)

<a id="sym-1780913"></a>

## Catch::TestSpec::TagPattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3525 · prototype

```
bool Catch::TestSpec::TagPattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779603)

<a id="sym-1780914"></a>

## Catch::TestSpec::TagPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3527 · prototype

```
void Catch::TestSpec::TagPattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779604)

<a id="sym-1780915"></a>

## Catch::TestSpec::GroupPattern::GroupPattern

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3534 · prototype

```
Catch::TestSpec::GroupPattern::GroupPattern(std::string const & group,std::string const & filterString)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779605)

<a id="sym-1780916"></a>

## Catch::TestSpec::GroupPattern::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3535 · prototype

```
bool Catch::TestSpec::GroupPattern::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779606)

<a id="sym-1780917"></a>

## Catch::TestSpec::GroupPattern::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3537 · prototype

```
void Catch::TestSpec::GroupPattern::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779607)

<a id="sym-1780918"></a>

## Catch::TestSpec::Filter::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3547 · prototype

```
void Catch::TestSpec::Filter::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779609)

Комментарий исходника

```
! Serializes this filter into a string that would be parsed into
! an equivalent filter
```

<a id="sym-1780919"></a>

## Catch::TestSpec::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3548 · function

```
std::ostream & Catch::TestSpec::operator <<(std::ostream & out,Filter const & f)
```

Границы Ctags · строки 3548–3551

```
3549 Вызывает f.serializeTo( out )
3550 Возвращает out
```

<a id="sym-1780920"></a>

## Catch::TestSpec::Filter::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3553 · prototype

```
bool Catch::TestSpec::Filter::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779608)

<a id="sym-1780921"></a>

## Catch::TestSpec::extractFilterName

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3556 · prototype

```
std::string Catch::TestSpec::extractFilterName(Filter const & filter)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779610)

<a id="sym-1780922"></a>

## Catch::TestSpec::hasFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3566 · prototype

```
bool Catch::TestSpec::hasFilters() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779611)

<a id="sym-1780923"></a>

## Catch::TestSpec::matches

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3567 · prototype

```
bool Catch::TestSpec::matches(TestCaseInfo const & testCase) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779612)

<a id="sym-1780924"></a>

## Catch::TestSpec::matchesByFilter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3568 · prototype

```
Matches Catch::TestSpec::matchesByFilter(std::vector<TestCaseHandle> const & testCases,IConfig const & config) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779614)

<a id="sym-1780925"></a>

## Catch::TestSpec::getInvalidSpecs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3569 · prototype

```
const vectorStrings & Catch::TestSpec::getInvalidSpecs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1780926"></a>

## Catch::TestSpec::serializeTo

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3578 · prototype

```
void Catch::TestSpec::serializeTo(std::ostream & out) const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779616)

Комментарий исходника

```
! Serializes this test spec into a string that would be parsed into
! equivalent test spec
```

<a id="sym-1780927"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3579 · function

```
std::ostream & Catch::operator <<(std::ostream & out,TestSpec const & spec)
```

Границы Ctags · строки 3579–3583

```
3581 Вызывает spec.serializeTo( out )
3582 Возвращает out
```

<a id="sym-1780928"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3606 · function

```
Catch::Optional::Optional()
```

AST · строки 3606–3606

```
3606 Инициализирует — : nullableValue( nullptr )
3606 Пустое тело функции.
```

<a id="sym-1780929"></a>

## Catch::Optional::~Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3607 · function

```
Catch::Optional::~Optional()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3607–3607

```
3607 Вызывает reset()
```

<a id="sym-1780930"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3609 · function

```
Catch::Optional::Optional(T const & _value)
```

AST · строки 3609–3610

```
3609 Инициализирует — : nullableValue( new ( storage ) T( _value ) )
3610 Пустое тело функции.
```

<a id="sym-1780931"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3611 · function

```
Catch::Optional::Optional(T && _value)
```

AST · строки 3611–3612

```
3611 Инициализирует — : nullableValue( new ( storage ) T( CATCH_MOVE( _value ) ) )
3612 Пустое тело функции.
```

<a id="sym-1780932"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3614 · function

```
Optional & Catch::Optional::operator =(T const & _value)
```

Границы Ctags · строки 3614–3618

```
3615 Вызывает reset()
3616 Записывает в nullableValue значение new ( storage ) T( _value )
3617 Возвращает *this
```

<a id="sym-1780933"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3619 · function

```
Optional & Catch::Optional::operator =(T && _value)
```

Границы Ctags · строки 3619–3623

```
3620 Вызывает reset()
3621 Записывает в nullableValue значение new ( storage ) T( CATCH_MOVE( _value ) )
3622 Возвращает *this
```

<a id="sym-1780934"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3625 · function

```
Catch::Optional::Optional(Optional const & _other)
```

AST · строки 3625–3626

```
3625 Инициализирует — : nullableValue( _other ? new ( storage ) T( *_other ) : nullptr )
3626 Пустое тело функции.
```

<a id="sym-1780935"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3627 · function

```
Catch::Optional::Optional(Optional && _other)
```

AST · строки 3627–3629

```
3627 Инициализирует — : nullableValue( _other ? new ( storage ) T( CATCH_MOVE( *_other ) ) : nullptr )
3629 Пустое тело функции.
```

<a id="sym-1780936"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3631 · function

```
Optional & Catch::Optional::operator =(Optional const & _other)
```

Границы Ctags · строки 3631–3637

```
3632 Если ( &_other != this )
3633   Вызывает reset()
3634   Если ( _other )
3634     Записывает в nullableValue значение new ( storage ) T( *_other )
3636 Возвращает *this
```

<a id="sym-1780937"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3638 · function

```
Optional & Catch::Optional::operator =(Optional && _other)
```

Границы Ctags · строки 3638–3646

```
3639 Если ( &_other != this )
3640   Вызывает reset()
3641   Если ( _other )
3642     Записывает в nullableValue значение new ( storage ) T( CATCH_MOVE( *_other ) )
3645 Возвращает *this
```

<a id="sym-1780938"></a>

## Catch::Optional::reset

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3648 · function

```
void Catch::Optional::reset()
```

AST · строки 3648–3651

```
3649 Если ( nullableValue )
3649   Вызывает nullableValue->~T()
3650 Записывает в nullableValue значение nullptr
```

<a id="sym-1780939"></a>

## Catch::Optional::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3653 · function

```
T & Catch::Optional::operator *()
```

Границы Ctags · строки 3653–3656

```
3654 Вызывает assert(nullableValue)
3655 Возвращает *nullableValue
```

<a id="sym-1780940"></a>

## Catch::Optional::operator *

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3657 · function

```
T const & Catch::Optional::operator *() const
```

Границы Ctags · строки 3657–3660

```
3658 Вызывает assert(nullableValue)
3659 Возвращает *nullableValue
```

<a id="sym-1780941"></a>

## Catch::Optional::operator ->

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3661 · function

```
T * Catch::Optional::operator ->()
```

AST · строки 3661–3664

```
3662 Вызывает assert(nullableValue)
3663 Возвращает nullableValue
```

<a id="sym-1780942"></a>

## Catch::Optional::operator ->

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3665 · function

```
const T * Catch::Optional::operator ->() const
```

AST · строки 3665–3668

```
3666 Вызывает assert(nullableValue)
3667 Возвращает nullableValue
```

<a id="sym-1780943"></a>

## Catch::Optional::valueOr

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3670 · function

```
T Catch::Optional::valueOr(T const & defaultValue) const
```

AST · строки 3670–3672

```
3671 Возвращает nullableValue ? *nullableValue : defaultValue
```

<a id="sym-1780944"></a>

## Catch::Optional::some

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3674 · function

```
bool Catch::Optional::some() const
```

Результат определяет оператор != для левого операнда nullableValue и правого операнда nullptr.

AST · строки 3674–3674

```
3674 Возвращает nullableValue != nullptr
```

<a id="sym-1780945"></a>

## Catch::Optional::none

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3675 · function

```
bool Catch::Optional::none() const
```

Результат определяет оператор == для левого операнда nullableValue и правого операнда nullptr.

AST · строки 3675–3675

```
3675 Возвращает nullableValue == nullptr
```

<a id="sym-1780946"></a>

## Catch::Optional::operator !

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3677 · function

```
bool Catch::Optional::operator !() const
```

Результат определяет оператор == для левого операнда nullableValue и правого операнда nullptr.

AST · строки 3677–3677

```
3677 Возвращает nullableValue == nullptr
```

<a id="sym-1780947"></a>

## Catch::Optional::operator bool

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3678 · function

```
Catch::Optional::operator bool() const
```

Возвращает результат some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3678–3680

```
3679 Возвращает some()
```

<a id="sym-1780948"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3682 · function

```
bool Catch::operator ==(Optional const & a,Optional const & b)
```

AST · строки 3682–3690

```
3683 Если (a.none() && b.none())
3684   Возвращает true
3685 Иначе
3685   Если (a.some() && b.some())
3686     Возвращает *a == *b
3687   Иначе
3688     Возвращает false
```

<a id="sym-1780949"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3691 · function

```
bool Catch::operator !=(Optional const & a,Optional const & b)
```

AST · строки 3691–3693

```
3692 Возвращает !( a == b )
```

<a id="sym-1780950"></a>

## Catch::generateRandomSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3719 · prototype

```
std::uint32_t Catch::generateRandomSeed(GenerateFrom from)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779943)

<a id="sym-1780951"></a>

## Catch::Detail::splitReporterSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3740 · prototype

```
std::vector<std::string> Catch::Detail::splitReporterSpec(StringRef reporterSpec)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779952)

Комментарий исходника

```
! Splits the reporter spec into reporter name and kv-pair options
```

<a id="sym-1780952"></a>

## Catch::Detail::stringToColourMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3742 · prototype

```
Optional<ColourMode> Catch::Detail::stringToColourMode(StringRef colourMode)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779954)

<a id="sym-1780953"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3761 · function

```
bool Catch::operator !=(ReporterSpec const & lhs,ReporterSpec const & rhs)
```

AST · строки 3761–3764

```
3763 Возвращает !( lhs == rhs )
```

<a id="sym-1780954"></a>

## Catch::ReporterSpec::ReporterSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3767 · prototype

```
Catch::ReporterSpec::ReporterSpec(std::string name,Optional<std::string> outputFileName,Optional<ColourMode> colourMode,std::map<std::string,std::string> customOptions)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779957)

<a id="sym-1780955"></a>

## Catch::ReporterSpec::name

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3773 · function

```
std::string const & Catch::ReporterSpec::name() const
```

Границы Ctags · строки 3773–3773

```
3773 Возвращает m_name
```

<a id="sym-1780956"></a>

## Catch::ReporterSpec::outputFile

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3775 · function

```
Optional<std::string> const & Catch::ReporterSpec::outputFile() const
```

Границы Ctags · строки 3775–3777

```
3776 Возвращает m_outputFileName
```

<a id="sym-1780957"></a>

## Catch::ReporterSpec::colourMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3779 · function

```
Optional<ColourMode> const & Catch::ReporterSpec::colourMode() const
```

Границы Ctags · строки 3779–3779

```
3779 Возвращает m_colourMode
```

<a id="sym-1780958"></a>

## Catch::ReporterSpec::customOptions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3781 · function

```
std::map<std::string,std::string> const & Catch::ReporterSpec::customOptions() const
```

Границы Ctags · строки 3781–3783

```
3782 Возвращает m_customOptions
```

<a id="sym-1780959"></a>

## Catch::parseReporterSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3796 · prototype

```
Optional<ReporterSpec> Catch::parseReporterSpec(StringRef reporterSpec)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779956)

Комментарий исходника

```
Parses provided reporter spec string into

Returns empty optional on errors, e.g.
 * field that is not first and not a key+value pair
 * duplicated keys in kv pair
 * unknown catch reporter option
 * empty key/value in an custom kv pair
 * ...
```

<a id="sym-1780960"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3823 · function

```
bool Catch::operator !=(ProcessedReporterSpec const & lhs,ProcessedReporterSpec const & rhs)
```

AST · строки 3823–3826

```
3825 Возвращает !( lhs == rhs )
```

<a id="sym-1780961"></a>

## Catch::Config::Config

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3881 · prototype

```
Catch::Config::Config()
```

Явное объявление · строки 3881–3881

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1780962"></a>

## Catch::Config::Config

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3882 · prototype

```
Catch::Config::Config(ConfigData const & data)
```

[Разбор связанной реализации](symbols-1780.md#sym-1779472)

<a id="sym-1780963"></a>

## Catch::Config::listTests

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3885 · prototype

```
bool Catch::Config::listTests() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779474)

<a id="sym-1780964"></a>

## Catch::Config::listTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3886 · prototype

```
bool Catch::Config::listTags() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779475)

<a id="sym-1780965"></a>

## Catch::Config::listReporters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3887 · prototype

```
bool Catch::Config::listReporters() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779476)

<a id="sym-1780966"></a>

## Catch::Config::listListeners

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3888 · prototype

```
bool Catch::Config::listListeners() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779477)

<a id="sym-1780967"></a>

## Catch::Config::getReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3890 · prototype

```
std::vector<ReporterSpec> const & Catch::Config::getReporterSpecs() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779480)

<a id="sym-1780968"></a>

## Catch::Config::getProcessedReporterSpecs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3892 · prototype

```
std::vector<ProcessedReporterSpec> const & Catch::Config::getProcessedReporterSpecs() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779481)

<a id="sym-1780969"></a>

## Catch::Config::getTestsOrTags

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3894 · prototype

```
std::vector<std::string> const & Catch::Config::getTestsOrTags() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779478)

<a id="sym-1780970"></a>

## Catch::Config::getSectionsToRun

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3895 · prototype

```
std::vector<std::string> const & Catch::Config::getSectionsToRun() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779479)

<a id="sym-1780971"></a>

## Catch::Config::testSpec

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3897 · prototype

```
TestSpec const & Catch::Config::testSpec() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779482)

<a id="sym-1780972"></a>

## Catch::Config::hasTestFilters

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3898 · prototype

```
bool Catch::Config::hasTestFilters() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779483)

<a id="sym-1780973"></a>

## Catch::Config::showHelp

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3900 · prototype

```
bool Catch::Config::showHelp() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779484)

<a id="sym-1780974"></a>

## Catch::Config::getExitGuardFilePath

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3902 · prototype

```
std::string const & Catch::Config::getExitGuardFilePath() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779485)

<a id="sym-1780975"></a>

## Catch::Config::allowThrows

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3905 · prototype

```
bool Catch::Config::allowThrows() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779486)

Комментарий исходника

```
IConfig interface
```

<a id="sym-1780976"></a>

## Catch::Config::name

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3906 · prototype

```
StringRef Catch::Config::name() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779487)

<a id="sym-1780977"></a>

## Catch::Config::includeSuccessfulResults

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3907 · prototype

```
bool Catch::Config::includeSuccessfulResults() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779488)

<a id="sym-1780978"></a>

## Catch::Config::warnAboutMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3908 · prototype

```
bool Catch::Config::warnAboutMissingAssertions() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779489)

<a id="sym-1780979"></a>

## Catch::Config::warnAboutUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3909 · prototype

```
bool Catch::Config::warnAboutUnmatchedTestSpecs() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779490)

<a id="sym-1780980"></a>

## Catch::Config::zeroTestsCountAsSuccess

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3910 · prototype

```
bool Catch::Config::zeroTestsCountAsSuccess() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779491)

<a id="sym-1780981"></a>

## Catch::Config::showDurations

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3911 · prototype

```
ShowDurations Catch::Config::showDurations() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779492)

<a id="sym-1780982"></a>

## Catch::Config::minDuration

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3912 · prototype

```
double Catch::Config::minDuration() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779493)

<a id="sym-1780983"></a>

## Catch::Config::runOrder

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3913 · prototype

```
TestRunOrder Catch::Config::runOrder() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779494)

<a id="sym-1780984"></a>

## Catch::Config::rngSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3914 · prototype

```
uint32_t Catch::Config::rngSeed() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779495)

<a id="sym-1780985"></a>

## Catch::Config::shardCount

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3915 · prototype

```
unsigned int Catch::Config::shardCount() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779496)

<a id="sym-1780986"></a>

## Catch::Config::shardIndex

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3916 · prototype

```
unsigned int Catch::Config::shardIndex() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779497)

<a id="sym-1780987"></a>

## Catch::Config::defaultColourMode

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3917 · prototype

```
ColourMode Catch::Config::defaultColourMode() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779498)

<a id="sym-1780988"></a>

## Catch::Config::shouldDebugBreak

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3918 · prototype

```
bool Catch::Config::shouldDebugBreak() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779499)

<a id="sym-1780989"></a>

## Catch::Config::abortAfter

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3919 · prototype

```
int Catch::Config::abortAfter() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779500)

<a id="sym-1780990"></a>

## Catch::Config::showInvisibles

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3920 · prototype

```
bool Catch::Config::showInvisibles() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779501)

<a id="sym-1780991"></a>

## Catch::Config::verbosity

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3921 · prototype

```
Verbosity Catch::Config::verbosity() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779502)

<a id="sym-1780992"></a>

## Catch::Config::skipBenchmarks

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3922 · prototype

```
bool Catch::Config::skipBenchmarks() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779503)

<a id="sym-1780993"></a>

## Catch::Config::benchmarkNoAnalysis

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3923 · prototype

```
bool Catch::Config::benchmarkNoAnalysis() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779504)

<a id="sym-1780994"></a>

## Catch::Config::benchmarkSamples

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3924 · prototype

```
unsigned int Catch::Config::benchmarkSamples() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779505)

<a id="sym-1780995"></a>

## Catch::Config::benchmarkConfidenceInterval

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3925 · prototype

```
double Catch::Config::benchmarkConfidenceInterval() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779506)

<a id="sym-1780996"></a>

## Catch::Config::benchmarkResamples

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3926 · prototype

```
unsigned int Catch::Config::benchmarkResamples() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779507)

<a id="sym-1780997"></a>

## Catch::Config::benchmarkWarmupTime

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3927 · prototype

```
std::chrono::milliseconds Catch::Config::benchmarkWarmupTime() const
```

[Разбор связанной реализации](symbols-1780.md#sym-1779508)

<a id="sym-1780998"></a>

## Catch::Config::readBazelEnvVars

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3931 · prototype

```
void Catch::Config::readBazelEnvVars()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779509)

Комментарий исходника

```
Reads Bazel env vars and applies them to the config
```

<a id="sym-1780999"></a>

## Catch::getSeed

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3950 · prototype

```
std::uint32_t Catch::getSeed()
```

[Разбор связанной реализации](symbols-1780.md#sym-1779510)

Комментарий исходника

```
! Returns Catch2's current RNG seed.
```

<a id="sym-1781000"></a>

## Catch::StreamEndStop::operator +

Source/ThirdParty/Catch2/v3.11.0/extras/catch_amalgamated.hpp, строка 3995 · function

```
StringRef Catch::StreamEndStop::operator +() const
```

Возвращает результат StringRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3995–3995

```
3995 Возвращает StringRef()
```

