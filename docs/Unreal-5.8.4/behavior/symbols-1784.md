# Записи 1783001–1784000

[По модулям](README.md) · [Предыдущий том](symbols-1783.md) · [Следующий том](symbols-1785.md)

<a id="sym-1783001"></a>

## Catch::IResultCapture::getCurrentTestName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 99 · prototype

```
std::string Catch::IResultCapture::getCurrentTestName() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783002"></a>

## Catch::IResultCapture::getLastResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 100 · prototype

```
const AssertionResult * Catch::IResultCapture::getLastResult() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783003"></a>

## Catch::IResultCapture::exceptionEarlyReported

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 101 · prototype

```
void Catch::IResultCapture::exceptionEarlyReported()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783004"></a>

## Catch::Detail::missingCaptureInstance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 106 · prototype

```
void Catch::Detail::missingCaptureInstance()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782977)

<a id="sym-1783005"></a>

## Catch::getResultCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_capture.hpp, строка 108 · function

```
IResultCapture & Catch::getResultCapture()
```

Границы Ctags · строки 108–114

```
109 Если (auto* capture = getCurrentContext().getResultCapture())
110   Возвращает *capture
111 Иначе
112   Вызывает Detail::missingCaptureInstance()
```

<a id="sym-1783006"></a>

## Catch::IConfig::~IConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.cpp, строка 12 · prototype

```
Catch::IConfig::~IConfig()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783007"></a>

## Catch::IConfig::~IConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 66 · prototype

```
Catch::IConfig::~IConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783008"></a>

## Catch::IConfig::allowThrows

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 68 · prototype

```
bool Catch::IConfig::allowThrows() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783009"></a>

## Catch::IConfig::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 69 · prototype

```
StringRef Catch::IConfig::name() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783010"></a>

## Catch::IConfig::includeSuccessfulResults

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 70 · prototype

```
bool Catch::IConfig::includeSuccessfulResults() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783011"></a>

## Catch::IConfig::shouldDebugBreak

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 71 · prototype

```
bool Catch::IConfig::shouldDebugBreak() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783012"></a>

## Catch::IConfig::warnAboutMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 72 · prototype

```
bool Catch::IConfig::warnAboutMissingAssertions() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783013"></a>

## Catch::IConfig::warnAboutUnmatchedTestSpecs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 73 · prototype

```
bool Catch::IConfig::warnAboutUnmatchedTestSpecs() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783014"></a>

## Catch::IConfig::zeroTestsCountAsSuccess

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 74 · prototype

```
bool Catch::IConfig::zeroTestsCountAsSuccess() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783015"></a>

## Catch::IConfig::abortAfter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 75 · prototype

```
int Catch::IConfig::abortAfter() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783016"></a>

## Catch::IConfig::showInvisibles

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 76 · prototype

```
bool Catch::IConfig::showInvisibles() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783017"></a>

## Catch::IConfig::showDurations

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 77 · prototype

```
ShowDurations Catch::IConfig::showDurations() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783018"></a>

## Catch::IConfig::minDuration

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 78 · prototype

```
double Catch::IConfig::minDuration() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783019"></a>

## Catch::IConfig::testSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 79 · prototype

```
TestSpec const & Catch::IConfig::testSpec() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783020"></a>

## Catch::IConfig::hasTestFilters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 80 · prototype

```
bool Catch::IConfig::hasTestFilters() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783021"></a>

## Catch::IConfig::getTestsOrTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 81 · prototype

```
std::vector<std::string> const & Catch::IConfig::getTestsOrTags() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783022"></a>

## Catch::IConfig::runOrder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 82 · prototype

```
TestRunOrder Catch::IConfig::runOrder() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783023"></a>

## Catch::IConfig::rngSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 83 · prototype

```
uint32_t Catch::IConfig::rngSeed() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783024"></a>

## Catch::IConfig::shardCount

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 84 · prototype

```
unsigned int Catch::IConfig::shardCount() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783025"></a>

## Catch::IConfig::shardIndex

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 85 · prototype

```
unsigned int Catch::IConfig::shardIndex() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783026"></a>

## Catch::IConfig::defaultColourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 86 · prototype

```
ColourMode Catch::IConfig::defaultColourMode() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783027"></a>

## Catch::IConfig::getSectionsToRun

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 87 · prototype

```
std::vector<std::string> const & Catch::IConfig::getSectionsToRun() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783028"></a>

## Catch::IConfig::verbosity

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 88 · prototype

```
Verbosity Catch::IConfig::verbosity() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783029"></a>

## Catch::IConfig::skipBenchmarks

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 90 · prototype

```
bool Catch::IConfig::skipBenchmarks() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783030"></a>

## Catch::IConfig::benchmarkNoAnalysis

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 91 · prototype

```
bool Catch::IConfig::benchmarkNoAnalysis() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783031"></a>

## Catch::IConfig::benchmarkSamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 92 · prototype

```
unsigned int Catch::IConfig::benchmarkSamples() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783032"></a>

## Catch::IConfig::benchmarkConfidenceInterval

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 93 · prototype

```
double Catch::IConfig::benchmarkConfidenceInterval() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783033"></a>

## Catch::IConfig::benchmarkResamples

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 94 · prototype

```
unsigned int Catch::IConfig::benchmarkResamples() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783034"></a>

## Catch::IConfig::benchmarkWarmupTime

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_config.hpp, строка 95 · prototype

```
std::chrono::milliseconds Catch::IConfig::benchmarkWarmupTime() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783035"></a>

## Catch::Detail::EnumInfo::~EnumInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_enum_values_registry.hpp, строка 22 · prototype

```
Catch::Detail::EnumInfo::~EnumInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783036"></a>

## Catch::Detail::EnumInfo::lookup

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_enum_values_registry.hpp, строка 24 · prototype

```
StringRef Catch::Detail::EnumInfo::lookup(int value) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779805) · [вариант 2](symbols-1784.md#sym-1783473)

<a id="sym-1783037"></a>

## Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_enum_values_registry.hpp, строка 30 · prototype

```
Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783038"></a>

## Catch::IMutableEnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_enum_values_registry.hpp, строка 32 · prototype

```
Detail::EnumInfo const & Catch::IMutableEnumValuesRegistry::registerEnum(StringRef enumName,StringRef allEnums,std::vector<int> const & values)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783039"></a>

## Catch::IMutableEnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_enum_values_registry.hpp, строка 35 · function

```
Detail::EnumInfo const & Catch::IMutableEnumValuesRegistry::registerEnum(StringRef enumName,StringRef allEnums,std::initializer_list<E> values)
```

Границы Ctags · строки 35–42

```
36 Операция — static_assert(sizeof(int) >= sizeof(E), "Cannot serialize enum to int");
37 Объявляет — std::vector<int> intValues;
38 Вызывает intValues.reserve( values.size() )
39 Перебор — for( auto enumValue : values )
40   Вызывает intValues.push_back( static_cast<int>( enumValue ) )
41 Возвращает registerEnum( enumName, allEnums, intValues )
```

<a id="sym-1783040"></a>

## Catch::IExceptionTranslator::~IExceptionTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.cpp, строка 12 · prototype

```
Catch::IExceptionTranslator::~IExceptionTranslator()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783041"></a>

## Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.cpp, строка 13 · prototype

```
Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783042"></a>

## Catch::IExceptionTranslator::~IExceptionTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.hpp, строка 24 · prototype

```
Catch::IExceptionTranslator::~IExceptionTranslator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783043"></a>

## Catch::IExceptionTranslator::translate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.hpp, строка 25 · prototype

```
std::string Catch::IExceptionTranslator::translate(ExceptionTranslators::const_iterator it,ExceptionTranslators::const_iterator itEnd) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783044"></a>

## Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.hpp, строка 30 · prototype

```
Catch::IExceptionTranslatorRegistry::~IExceptionTranslatorRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783045"></a>

## Catch::IExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_exception.hpp, строка 31 · prototype

```
std::string Catch::IExceptionTranslatorRegistry::translateActiveException() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783046"></a>

## Catch::Generators::GeneratorUntypedBase::countedNext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.cpp, строка 15 · function

```
bool Catch::Generators::GeneratorUntypedBase::countedNext()
```

AST · строки 15–22

```
16 Объявляет — auto ret = next();
17 Если ( ret )
18   Вызывает m_stringReprCache.clear()
19   Операция — ++m_currentElementIndex
21 Возвращает ret
```

<a id="sym-1783047"></a>

## Catch::Generators::GeneratorUntypedBase::currentElementAsString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.cpp, строка 24 · function

```
StringRef Catch::Generators::GeneratorUntypedBase::currentElementAsString() const
```

AST · строки 24–29

```
25 Если ( m_stringReprCache.empty() )
26   Записывает в m_stringReprCache значение stringifyImpl()
28 Возвращает m_stringReprCache
```

<a id="sym-1783048"></a>

## Catch::Generators::GeneratorUntypedBase::next

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 33 · prototype

```
bool Catch::Generators::GeneratorUntypedBase::next()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783049"></a>

## Catch::Generators::GeneratorUntypedBase::stringifyImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 36 · prototype

```
std::string Catch::Generators::GeneratorUntypedBase::stringifyImpl() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783050"></a>

## Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 39 · prototype

```
Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783051"></a>

## Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 42 · prototype

```
Catch::Generators::GeneratorUntypedBase::GeneratorUntypedBase(GeneratorUntypedBase const &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783052"></a>

## Catch::Generators::GeneratorUntypedBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 43 · prototype

```
GeneratorUntypedBase & Catch::Generators::GeneratorUntypedBase::operator =(GeneratorUntypedBase const &)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1783053"></a>

## Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 45 · prototype

```
Catch::Generators::GeneratorUntypedBase::~GeneratorUntypedBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783054"></a>

## Catch::Generators::GeneratorUntypedBase::countedNext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 57 · prototype

```
bool Catch::Generators::GeneratorUntypedBase::countedNext()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783046)

Комментарий исходника

```
Attempts to move the generator to the next element

Serves as a non-virtual interface to `next`, so that the
top level interface can provide sanity checking and shared
features.

As with `next`, returns true iff the move succeeded and
the generator has new valid element to provide.
```

<a id="sym-1783055"></a>

## Catch::Generators::GeneratorUntypedBase::currentElementIndex

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 59 · function

```
std::size_t Catch::Generators::GeneratorUntypedBase::currentElementIndex() const
```

AST · строки 59–59

```
59 Возвращает m_currentElementIndex
```

<a id="sym-1783056"></a>

## Catch::Generators::GeneratorUntypedBase::currentElementAsString

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 74 · prototype

```
StringRef Catch::Generators::GeneratorUntypedBase::currentElementAsString() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783047)

Комментарий исходника

```
Returns generator's current element as user-friendly string.

By default returns string equivalent to calling
`Catch::Detail::stringify` on the current element, but generators
can customize their implementation as needed.

Not thread-safe due to internal caching.

The returned ref is valid only until the generator instance
is destructed, or it moves onto the next element, whichever
comes first.
```

<a id="sym-1783057"></a>

## Catch::IGeneratorTracker::~IGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 82 · prototype

```
Catch::IGeneratorTracker::~IGeneratorTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783058"></a>

## Catch::IGeneratorTracker::hasGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 83 · prototype

```
bool=0 Catch::IGeneratorTracker::hasGenerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1783059"></a>

## Catch::IGeneratorTracker::getGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 84 · prototype

```
Generators::GeneratorBasePtr const &=0 Catch::IGeneratorTracker::getGenerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1783060"></a>

## Catch::IGeneratorTracker::setGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_generatortracker.hpp, строка 85 · prototype

```
void Catch::IGeneratorTracker::setGenerator(Generators::GeneratorBasePtr && generator)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783061"></a>

## Catch::IGroupLifecycleEventInvoker::getStage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_group.hpp, строка 19 · prototype

```
GroupLifecycleStage Catch::IGroupLifecycleEventInvoker::getStage() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783062"></a>

## Catch::IGroupLifecycleEventInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_group.hpp, строка 20 · prototype

```
void Catch::IGroupLifecycleEventInvoker::invoke()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783063"></a>

## Catch::IGroupLifecycleEventInvoker::wasInvoked

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_group.hpp, строка 21 · prototype

```
bool Catch::IGroupLifecycleEventInvoker::wasInvoked() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783064"></a>

## Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_group.hpp, строка 22 · prototype

```
Catch::IGroupLifecycleEventInvoker::~IGroupLifecycleEventInvoker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783065"></a>

## Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_group.hpp, строка 27 · prototype

```
Catch::ITestGroupEventRegistry::~ITestGroupEventRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783066"></a>

## Catch::IRegistryHub::~IRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.cpp, строка 12 · prototype

```
Catch::IRegistryHub::~IRegistryHub()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783067"></a>

## Catch::IMutableRegistryHub::~IMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.cpp, строка 13 · prototype

```
Catch::IMutableRegistryHub::~IMutableRegistryHub()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783068"></a>

## Catch::IRegistryHub::~IRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 40 · prototype

```
Catch::IRegistryHub::~IRegistryHub()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783069"></a>

## Catch::IRegistryHub::getReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 42 · prototype

```
ReporterRegistry const & Catch::IRegistryHub::getReporterRegistry() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783070"></a>

## Catch::IRegistryHub::getTestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 43 · prototype

```
ITestCaseRegistry const & Catch::IRegistryHub::getTestCaseRegistry() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783071"></a>

## Catch::IRegistryHub::getTestGroupEventRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 44 · prototype

```
ITestGroupEventRegistry const & Catch::IRegistryHub::getTestGroupEventRegistry() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783072"></a>

## Catch::IRegistryHub::getTagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 45 · prototype

```
ITagAliasRegistry const & Catch::IRegistryHub::getTagAliasRegistry() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783073"></a>

## Catch::IRegistryHub::getExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 46 · prototype

```
IExceptionTranslatorRegistry const & Catch::IRegistryHub::getExceptionTranslatorRegistry() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783074"></a>

## Catch::IRegistryHub::getStartupExceptionRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 49 · prototype

```
StartupExceptionRegistry const & Catch::IRegistryHub::getStartupExceptionRegistry() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783075"></a>

## Catch::IMutableRegistryHub::~IMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 54 · prototype

```
Catch::IMutableRegistryHub::~IMutableRegistryHub()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783076"></a>

## Catch::IMutableRegistryHub::registerReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 55 · prototype

```
void Catch::IMutableRegistryHub::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783077"></a>

## Catch::IMutableRegistryHub::registerListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 56 · prototype

```
void Catch::IMutableRegistryHub::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783078"></a>

## Catch::IMutableRegistryHub::registerTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 57 · prototype

```
void Catch::IMutableRegistryHub::registerTest(Detail::unique_ptr<TestCaseInfo> && testInfo,Detail::unique_ptr<ITestInvoker> && invoker)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783079"></a>

## Catch::IMutableRegistryHub::registerTestGroupEvent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 58 · prototype

```
void Catch::IMutableRegistryHub::registerTestGroupEvent(std::string const & group,GroupLifecycleStage const & stage,IGroupLifecycleEventInvoker * invoker)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783080"></a>

## Catch::IMutableRegistryHub::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 59 · prototype

```
void Catch::IMutableRegistryHub::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783081"></a>

## Catch::IMutableRegistryHub::registerTagAlias

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 60 · prototype

```
void Catch::IMutableRegistryHub::registerTagAlias(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783082"></a>

## Catch::IMutableRegistryHub::registerStartupException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 61 · prototype

```
void Catch::IMutableRegistryHub::registerStartupException()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783083"></a>

## Catch::IMutableRegistryHub::getMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 62 · prototype

```
IMutableEnumValuesRegistry & Catch::IMutableRegistryHub::getMutableEnumValuesRegistry()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783084"></a>

## Catch::getRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 65 · prototype

```
IRegistryHub const & Catch::getRegistryHub()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782595)

<a id="sym-1783085"></a>

## Catch::getMutableRegistryHub

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 66 · prototype

```
IMutableRegistryHub & Catch::getMutableRegistryHub()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782596)

<a id="sym-1783086"></a>

## Catch::cleanUp

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 67 · prototype

```
void Catch::cleanUp()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782597)

<a id="sym-1783087"></a>

## Catch::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_registry_hub.hpp, строка 68 · prototype

```
std::string Catch::translateActiveException()
```

[Разбор связанной реализации](symbols-1783.md#sym-1782598)

<a id="sym-1783088"></a>

## Catch::ReporterConfig::ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 18 · function

```
Catch::ReporterConfig::ReporterConfig(IConfig const * _fullConfig,Detail::unique_ptr<IStream> _stream,ColourMode colourMode,std::map<std::string,std::string> customOptions)
```

AST · строки 18–26

```
22 Инициализирует — : m_stream( CATCH_MOVE(_stream) ), m_fullConfig( _fullConfig ), m_colourMode( colourMode ), m_customOptions( CATCH_MOVE( customOptions ) )
26 Пустое тело функции.
```

<a id="sym-1783089"></a>

## Catch::ReporterConfig::takeStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 28 · function

```
Detail::unique_ptr<IStream> Catch::ReporterConfig::takeStream()
```

AST · строки 28–31

```
29 Вызывает assert( m_stream )
30 Возвращает CATCH_MOVE( m_stream )
```

<a id="sym-1783090"></a>

## Catch::ReporterConfig::fullConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 32 · function

```
IConfig const * Catch::ReporterConfig::fullConfig() const
```

AST · строки 32–32

```
32 Возвращает m_fullConfig
```

<a id="sym-1783091"></a>

## Catch::ReporterConfig::colourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 33 · function

```
ColourMode Catch::ReporterConfig::colourMode() const
```

AST · строки 33–33

```
33 Возвращает m_colourMode
```

<a id="sym-1783092"></a>

## Catch::ReporterConfig::customOptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 36 · function

```
std::map<std::string,std::string> const & Catch::ReporterConfig::customOptions() const
```

AST · строки 36–38

```
37 Возвращает m_customOptions
```

<a id="sym-1783093"></a>

## Catch::ReporterConfig::~ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 40 · prototype

```
Catch::ReporterConfig::~ReporterConfig()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783094"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 42 · function

```
Catch::AssertionStats::AssertionStats(AssertionResult const & _assertionResult,std::vector<MessageInfo> const & _infoMessages,Totals const & _totals)
```

AST · строки 42–57

```
45 Инициализирует — : assertionResult( _assertionResult ), infoMessages( _infoMessages ), totals( _totals )
49 Если ( assertionResult.hasMessage() )
52   Объявляет — MessageBuilder builder( assertionResult.getTestMacroName(), assertionResult.getSourceInfo(), assertionResult.getResultType() );
53   Записывает в builder.m_info.message значение static_cast<std::string>(assertionResult.getMessage())
55   Вызывает infoMessages.push_back( CATCH_MOVE(builder.m_info) )
```

<a id="sym-1783095"></a>

## Catch::SectionStats::SectionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 59 · function

```
Catch::SectionStats::SectionStats(SectionInfo && _sectionInfo,Counts const & _assertions,double _durationInSeconds,bool _missingAssertions)
```

AST · строки 59–67

```
63 Инициализирует — : sectionInfo( CATCH_MOVE(_sectionInfo) ), assertions( _assertions ), durationInSeconds( _durationInSeconds ), missingAssertions( _missingAssertions )
67 Пустое тело функции.
```

<a id="sym-1783096"></a>

## Catch::TestCaseStats::TestCaseStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 70 · function

```
Catch::TestCaseStats::TestCaseStats(TestCaseInfo const & _testInfo,Totals const & _totals,std::string && _stdOut,std::string && _stdErr,bool _aborting)
```

AST · строки 70–80

```
75 Инициализирует — : testInfo( &_testInfo ), totals( _totals ), stdOut( CATCH_MOVE(_stdOut) ), stdErr( CATCH_MOVE(_stdErr) ), aborting( _aborting )
80 Пустое тело функции.
```

<a id="sym-1783097"></a>

## Catch::TestRunStats::TestRunStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 83 · function

```
Catch::TestRunStats::TestRunStats(TestRunInfo const & _runInfo,Totals const & _totals,bool _aborting)
```

AST · строки 83–89

```
86 Инициализирует — : runInfo( _runInfo ), totals( _totals ), aborting( _aborting )
89 Пустое тело функции.
```

<a id="sym-1783098"></a>

## Catch::IEventListener::~IEventListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.cpp, строка 91 · prototype

```
Catch::IEventListener::~IEventListener()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783099"></a>

## Catch::ReporterConfig::ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 36 · prototype

```
Catch::ReporterConfig::ReporterConfig(IConfig const * _fullConfig,Detail::unique_ptr<IStream> _stream,ColourMode colourMode,std::map<std::string,std::string> customOptions)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783088)

<a id="sym-1783100"></a>

## Catch::ReporterConfig::ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 41 · prototype

```
Catch::ReporterConfig::ReporterConfig(ReporterConfig &&)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783101"></a>

## Catch::ReporterConfig::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 42 · prototype

```
ReporterConfig & Catch::ReporterConfig::operator =(ReporterConfig &&)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1783102"></a>

## Catch::ReporterConfig::~ReporterConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 43 · prototype

```
Catch::ReporterConfig::~ReporterConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783103"></a>

## Catch::ReporterConfig::takeStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 45 · prototype

```
Detail::unique_ptr<IStream> Catch::ReporterConfig::takeStream()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783089)

<a id="sym-1783104"></a>

## Catch::ReporterConfig::fullConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 46 · prototype

```
IConfig const * Catch::ReporterConfig::fullConfig() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783090)

<a id="sym-1783105"></a>

## Catch::ReporterConfig::colourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 47 · prototype

```
ColourMode Catch::ReporterConfig::colourMode() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783091)

<a id="sym-1783106"></a>

## Catch::ReporterConfig::customOptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 48 · prototype

```
std::map<std::string,std::string> const & Catch::ReporterConfig::customOptions() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783092)

<a id="sym-1783107"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 58 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionResult const & _assertionResult,std::vector<MessageInfo> const & _infoMessages,Totals const & _totals)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783094)

<a id="sym-1783108"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 62 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionStats const &)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783109"></a>

## Catch::AssertionStats::AssertionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 63 · prototype

```
Catch::AssertionStats::AssertionStats(AssertionStats &&)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783110"></a>

## Catch::AssertionStats::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 64 · prototype

```
AssertionStats & Catch::AssertionStats::operator =(AssertionStats const &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783111"></a>

## Catch::AssertionStats::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 65 · prototype

```
AssertionStats & Catch::AssertionStats::operator =(AssertionStats &&)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783112"></a>

## Catch::SectionStats::SectionStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 73 · prototype

```
Catch::SectionStats::SectionStats(SectionInfo && _sectionInfo,Counts const & _assertions,double _durationInSeconds,bool _missingAssertions)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783095)

<a id="sym-1783113"></a>

## Catch::TestCaseStats::TestCaseStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 85 · prototype

```
Catch::TestCaseStats::TestCaseStats(TestCaseInfo const & _testInfo,Totals const & _totals,std::string && _stdOut,std::string && _stdErr,bool _aborting)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783096)

<a id="sym-1783114"></a>

## Catch::TestRunStats::TestRunStats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 99 · prototype

```
Catch::TestRunStats::TestRunStats(TestRunInfo const & _runInfo,Totals const & _totals,bool _aborting)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783097)

<a id="sym-1783115"></a>

## Catch::IEventListener::IEventListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 145 · function

```
Catch::IEventListener::IEventListener(IConfig const * config)
```

AST · строки 145–145

```
145 Инициализирует — : m_config( config )
145 Пустое тело функции.
```

<a id="sym-1783116"></a>

## Catch::IEventListener::~IEventListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 147 · prototype

```
Catch::IEventListener::~IEventListener()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783117"></a>

## Catch::IEventListener::getPreferences

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 152 · function

```
ReporterPreferences const & Catch::IEventListener::getPreferences() const
```

Границы Ctags · строки 152–154

```
153 Возвращает m_preferences
```

<a id="sym-1783118"></a>

## Catch::IEventListener::noMatchingTestCases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 157 · prototype

```
void Catch::IEventListener::noMatchingTestCases(StringRef unmatchedSpec)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783119"></a>

## Catch::IEventListener::reportInvalidTestSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 159 · prototype

```
void Catch::IEventListener::reportInvalidTestSpec(StringRef invalidArgument)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783120"></a>

## Catch::IEventListener::testRunStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 166 · prototype

```
void Catch::IEventListener::testRunStarting(TestRunInfo const & testRunInfo)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783121"></a>

## Catch::IEventListener::testCaseStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 169 · prototype

```
void Catch::IEventListener::testCaseStarting(TestCaseInfo const & testInfo)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783122"></a>

## Catch::IEventListener::testCasePartialStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 171 · prototype

```
void Catch::IEventListener::testCasePartialStarting(TestCaseInfo const & testInfo,uint64_t partNumber)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783123"></a>

## Catch::IEventListener::sectionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 173 · prototype

```
void Catch::IEventListener::sectionStarting(SectionInfo const & sectionInfo)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783124"></a>

## Catch::IEventListener::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 176 · prototype

```
void Catch::IEventListener::benchmarkPreparing(StringRef benchmarkName)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783125"></a>

## Catch::IEventListener::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 178 · prototype

```
void Catch::IEventListener::benchmarkStarting(BenchmarkInfo const & benchmarkInfo)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783126"></a>

## Catch::IEventListener::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 180 · prototype

```
void Catch::IEventListener::benchmarkEnded(BenchmarkStats<> const & benchmarkStats)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783127"></a>

## Catch::IEventListener::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 182 · prototype

```
void Catch::IEventListener::benchmarkFailed(StringRef benchmarkName)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783128"></a>

## Catch::IEventListener::assertionStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 185 · prototype

```
void Catch::IEventListener::assertionStarting(AssertionInfo const & assertionInfo)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783129"></a>

## Catch::IEventListener::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 188 · prototype

```
void Catch::IEventListener::assertionEnded(AssertionStats const & assertionStats)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783130"></a>

## Catch::IEventListener::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 191 · prototype

```
void Catch::IEventListener::sectionEnded(SectionStats const & sectionStats)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783131"></a>

## Catch::IEventListener::testCasePartialEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 193 · prototype

```
void Catch::IEventListener::testCasePartialEnded(TestCaseStats const & testCaseStats,uint64_t partNumber)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783132"></a>

## Catch::IEventListener::testCaseEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 195 · prototype

```
void Catch::IEventListener::testCaseEnded(TestCaseStats const & testCaseStats)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783133"></a>

## Catch::IEventListener::testRunEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 201 · prototype

```
void Catch::IEventListener::testRunEnded(TestRunStats const & testRunStats)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783134"></a>

## Catch::IEventListener::skipTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 209 · prototype

```
void Catch::IEventListener::skipTest(TestCaseInfo const & testInfo)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783135"></a>

## Catch::IEventListener::fatalErrorEncountered

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 212 · prototype

```
void Catch::IEventListener::fatalErrorEncountered(StringRef error)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783136"></a>

## Catch::IEventListener::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 215 · prototype

```
void Catch::IEventListener::listReporters(std::vector<ReporterDescription> const & descriptions)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783137"></a>

## Catch::IEventListener::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 217 · prototype

```
void Catch::IEventListener::listListeners(std::vector<ListenerDescription> const & descriptions)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783138"></a>

## Catch::IEventListener::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 219 · prototype

```
void Catch::IEventListener::listTests(std::vector<TestCaseHandle> const & tests)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783139"></a>

## Catch::IEventListener::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter.hpp, строка 221 · prototype

```
void Catch::IEventListener::listTags(std::vector<TagInfo> const & tags)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783140"></a>

## Catch::IReporterFactory::~IReporterFactory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.cpp, строка 12 · prototype

```
Catch::IReporterFactory::~IReporterFactory()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783141"></a>

## Catch::EventListenerFactory::~EventListenerFactory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.cpp, строка 13 · prototype

```
Catch::EventListenerFactory::~EventListenerFactory()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783142"></a>

## Catch::IReporterFactory::~IReporterFactory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 26 · prototype

```
Catch::IReporterFactory::~IReporterFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783143"></a>

## Catch::IReporterFactory::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 29 · prototype

```
IEventListenerPtr Catch::IReporterFactory::create(ReporterConfig && config) const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783144"></a>

## Catch::IReporterFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 30 · prototype

```
std::string Catch::IReporterFactory::getDescription() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783145"></a>

## Catch::EventListenerFactory::~EventListenerFactory

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 36 · prototype

```
Catch::EventListenerFactory::~EventListenerFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783146"></a>

## Catch::EventListenerFactory::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 37 · prototype

```
IEventListenerPtr Catch::EventListenerFactory::create(IConfig const * config) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783147"></a>

## Catch::EventListenerFactory::getName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 39 · prototype

```
StringRef Catch::EventListenerFactory::getName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783148"></a>

## Catch::EventListenerFactory::getDescription

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_reporter_factory.hpp, строка 41 · prototype

```
std::string Catch::EventListenerFactory::getDescription() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783149"></a>

## Catch::IRunCapture::getCurrentTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_run_capture.hpp, строка 17 · prototype

```
const TestCaseInfo * Catch::IRunCapture::getCurrentTest() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783150"></a>

## Catch::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_run_capture.hpp, строка 20 · prototype

```
IRunCapture & Catch::getRunCapture()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780018) · [вариант 2](symbols-1784.md#sym-1783858)

<a id="sym-1783151"></a>

## Catch::ITagAliasRegistry::~ITagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_tag_alias_registry.hpp, строка 19 · prototype

```
Catch::ITagAliasRegistry::~ITagAliasRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783152"></a>

## Catch::ITagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_tag_alias_registry.hpp, строка 21 · prototype

```
TagAlias const * Catch::ITagAliasRegistry::find(std::string const & alias) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783153"></a>

## Catch::ITagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_tag_alias_registry.hpp, строка 22 · prototype

```
std::string Catch::ITagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783154"></a>

## Catch::ITagAliasRegistry::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_tag_alias_registry.hpp, строка 24 · prototype

```
ITagAliasRegistry const & Catch::ITagAliasRegistry::get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780062) · [вариант 2](symbols-1784.md#sym-1784000)

<a id="sym-1783155"></a>

## Catch::ITestInvoker::prepareTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_test_invoker.hpp, строка 15 · prototype

```
void Catch::ITestInvoker::prepareTestCase()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780116) · [вариант 2](symbols-1785.md#sym-1784123)

<a id="sym-1783156"></a>

## Catch::ITestInvoker::tearDownTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_test_invoker.hpp, строка 16 · prototype

```
void Catch::ITestInvoker::tearDownTestCase()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1781.md#sym-1780117) · [вариант 2](symbols-1785.md#sym-1784124)

<a id="sym-1783157"></a>

## Catch::ITestInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_test_invoker.hpp, строка 17 · prototype

```
void Catch::ITestInvoker::invoke() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783158"></a>

## Catch::ITestInvoker::~ITestInvoker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_test_invoker.hpp, строка 18 · prototype

```
Catch::ITestInvoker::~ITestInvoker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783159"></a>

## Catch::ITestCaseRegistry::~ITestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.cpp, строка 12 · prototype

```
Catch::ITestCaseRegistry::~ITestCaseRegistry()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783160"></a>

## Catch::ITestCaseRegistry::~ITestCaseRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.hpp, строка 23 · prototype

```
Catch::ITestCaseRegistry::~ITestCaseRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783161"></a>

## Catch::ITestCaseRegistry::getAllInfos

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.hpp, строка 25 · prototype

```
std::vector<TestCaseInfo * > const & Catch::ITestCaseRegistry::getAllInfos() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783162"></a>

## Catch::ITestCaseRegistry::getAllGroups

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.hpp, строка 26 · prototype

```
std::map<StringRef,std::vector<TestCaseHandle>> const & Catch::ITestCaseRegistry::getAllGroups() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783163"></a>

## Catch::ITestCaseRegistry::getAllTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.hpp, строка 27 · prototype

```
std::vector<TestCaseHandle> const & Catch::ITestCaseRegistry::getAllTests() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783164"></a>

## Catch::ITestCaseRegistry::getAllTestsSorted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/interfaces/catch_interfaces_testcase.hpp, строка 28 · prototype

```
std::vector<TestCaseHandle> const & Catch::ITestCaseRegistry::getAllTestsSorted(IConfig const & config) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783165"></a>

## Catch::AssertionHandler::AssertionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 17 · function

```
Catch::AssertionHandler::AssertionHandler(StringRef macroName,SourceLineInfo const & lineInfo,StringRef capturedExpression,ResultDisposition::Flags resultDisposition)
```

AST · строки 17–26

```
22 Инициализирует — : m_assertionInfo{ macroName, lineInfo, capturedExpression, resultDisposition }, m_resultCapture( getResultCapture() )
25 Вызывает m_resultCapture.notifyAssertionStarted( m_assertionInfo )
```

<a id="sym-1783166"></a>

## Catch::AssertionHandler::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 28 · function

```
void Catch::AssertionHandler::handleExpr(ITransientExpression const & expr)
```

Передаёт управление m_resultCapture.handleExpr с аргументами  m_assertionInfo, expr, m_reaction . Сам вызов записан как отдельная инструкция.

AST · строки 28–30

```
29 Вызывает m_resultCapture.handleExpr( m_assertionInfo, expr, m_reaction )
```

<a id="sym-1783167"></a>

## Catch::AssertionHandler::handleMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 31 · function

```
void Catch::AssertionHandler::handleMessage(ResultWas::OfType resultType,std::string && message)
```

AST · строки 31–33

```
32 Вызывает m_resultCapture.handleMessage( m_assertionInfo, resultType, CATCH_MOVE(message), m_reaction )
```

<a id="sym-1783168"></a>

## Catch::AssertionHandler::allowThrows

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 35 · function

```
bool Catch::AssertionHandler::allowThrows() const
```

AST · строки 35–37

```
36 Возвращает getCurrentContext().getConfig()->allowThrows()
```

<a id="sym-1783169"></a>

## Catch::AssertionHandler::complete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 39 · function

```
void Catch::AssertionHandler::complete()
```

AST · строки 39–55

```
40 Записывает в m_completed значение true
41 Если ( m_reaction.shouldDebugBreak )
47   Вызывает CATCH_BREAK_INTO_DEBUGGER()
49 Если (m_reaction.shouldThrow)
50   Вызывает throw_test_failure_exception()
52 Если ( m_reaction.shouldSkip )
53   Вызывает throw_test_skip_exception()
```

<a id="sym-1783170"></a>

## Catch::AssertionHandler::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 57 · function

```
void Catch::AssertionHandler::handleUnexpectedInflightException()
```

AST · строки 57–59

```
58 Вызывает m_resultCapture.handleUnexpectedInflightException( m_assertionInfo, Catch::translateActiveException(), m_reaction )
```

<a id="sym-1783171"></a>

## Catch::AssertionHandler::handleExceptionThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 61 · function

```
void Catch::AssertionHandler::handleExceptionThrownAsExpected()
```

Передаёт управление m_resultCapture.handleNonExpr с аргументами m_assertionInfo, ResultWas::Ok, m_reaction. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает m_resultCapture.handleNonExpr(m_assertionInfo, ResultWas::Ok, m_reaction)
```

<a id="sym-1783172"></a>

## Catch::AssertionHandler::handleExceptionNotThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 64 · function

```
void Catch::AssertionHandler::handleExceptionNotThrownAsExpected()
```

Передаёт управление m_resultCapture.handleNonExpr с аргументами m_assertionInfo, ResultWas::Ok, m_reaction. Сам вызов записан как отдельная инструкция.

AST · строки 64–66

```
65 Вызывает m_resultCapture.handleNonExpr(m_assertionInfo, ResultWas::Ok, m_reaction)
```

<a id="sym-1783173"></a>

## Catch::AssertionHandler::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 68 · function

```
void Catch::AssertionHandler::handleUnexpectedExceptionNotThrown()
```

Передаёт управление m_resultCapture.handleUnexpectedExceptionNotThrown с аргументами  m_assertionInfo, m_reaction . Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает m_resultCapture.handleUnexpectedExceptionNotThrown( m_assertionInfo, m_reaction )
```

<a id="sym-1783174"></a>

## Catch::AssertionHandler::handleThrowingCallSkipped

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 72 · function

```
void Catch::AssertionHandler::handleThrowingCallSkipped()
```

Передаёт управление m_resultCapture.handleNonExpr с аргументами m_assertionInfo, ResultWas::Ok, m_reaction. Сам вызов записан как отдельная инструкция.

AST · строки 72–74

```
73 Вызывает m_resultCapture.handleNonExpr(m_assertionInfo, ResultWas::Ok, m_reaction)
```

<a id="sym-1783175"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.cpp, строка 78 · function

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,std::string const & str)
```

AST · строки 78–80

```
79 Вызывает handleExceptionMatchExpr( handler, Matchers::Equals( str ) )
```

<a id="sym-1783176"></a>

## Catch::AssertionHandler::AssertionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 32 · prototype

```
Catch::AssertionHandler::AssertionHandler(StringRef macroName,SourceLineInfo const & lineInfo,StringRef capturedExpression,ResultDisposition::Flags resultDisposition)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783165)

<a id="sym-1783177"></a>

## Catch::AssertionHandler::~AssertionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 37 · function

```
Catch::AssertionHandler::~AssertionHandler()
```

AST · строки 37–41

```
38 Если ( !m_completed )
39   Вызывает m_resultCapture.handleIncomplete( m_assertionInfo )
```

<a id="sym-1783178"></a>

## Catch::AssertionHandler::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 45 · function

```
void Catch::AssertionHandler::handleExpr(ExprLhs<T> const & expr)
```

AST · строки 45–47

```
46 Вызывает handleExpr( expr.makeUnaryExpr() )
```

<a id="sym-1783179"></a>

## Catch::AssertionHandler::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 48 · prototype

```
void Catch::AssertionHandler::handleExpr(ITransientExpression const & expr)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783166)

<a id="sym-1783180"></a>

## Catch::AssertionHandler::handleMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 50 · prototype

```
void Catch::AssertionHandler::handleMessage(ResultWas::OfType resultType,std::string && message)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783167)

<a id="sym-1783181"></a>

## Catch::AssertionHandler::handleExceptionThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 52 · prototype

```
void Catch::AssertionHandler::handleExceptionThrownAsExpected()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783171)

<a id="sym-1783182"></a>

## Catch::AssertionHandler::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 53 · prototype

```
void Catch::AssertionHandler::handleUnexpectedExceptionNotThrown()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783173)

<a id="sym-1783183"></a>

## Catch::AssertionHandler::handleExceptionNotThrownAsExpected

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 54 · prototype

```
void Catch::AssertionHandler::handleExceptionNotThrownAsExpected()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783172)

<a id="sym-1783184"></a>

## Catch::AssertionHandler::handleThrowingCallSkipped

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 55 · prototype

```
void Catch::AssertionHandler::handleThrowingCallSkipped()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783174)

<a id="sym-1783185"></a>

## Catch::AssertionHandler::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 56 · prototype

```
void Catch::AssertionHandler::handleUnexpectedInflightException()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783170)

<a id="sym-1783186"></a>

## Catch::AssertionHandler::complete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 58 · prototype

```
void Catch::AssertionHandler::complete()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783169)

<a id="sym-1783187"></a>

## Catch::AssertionHandler::allowThrows

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 61 · prototype

```
bool Catch::AssertionHandler::allowThrows() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783168)

Комментарий исходника

```
query
```

<a id="sym-1783188"></a>

## Catch::handleExceptionMatchExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_assertion_handler.hpp, строка 64 · prototype

```
void Catch::handleExceptionMatchExpr(AssertionHandler & handler,std::string const & str)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783175)

<a id="sym-1783189"></a>

## Catch::Detail::CaseInsensitiveLess::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.cpp, строка 17 · function

```
bool Catch::Detail::CaseInsensitiveLess::operator ()(StringRef lhs,StringRef rhs) const
```

AST · строки 17–23

```
19 Возвращает std::lexicographical_compare( lhs.begin(), lhs.end(), rhs.begin(), rhs.end(), []( char l, char r ) { return toLower( l ) < toLower( r ); } )
```

<a id="sym-1783190"></a>

## Catch::Detail::CaseInsensitiveLess::operator ()::__anon829da0bc0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.cpp, строка 22 · function

```
Catch::Detail::CaseInsensitiveLess::operator ()::__anon829da0bc0102( char l, char r )
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — []
22 Возвращает toLower( l ) < toLower( r )
```

<a id="sym-1783191"></a>

## Catch::Detail::CaseInsensitiveEqualTo::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.cpp, строка 26 · function

```
bool Catch::Detail::CaseInsensitiveEqualTo::operator ()(StringRef lhs,StringRef rhs) const
```

AST · строки 26–32

```
28 Возвращает std::equal( lhs.begin(), lhs.end(), rhs.begin(), rhs.end(), []( char l, char r ) { return toLower( l ) == toLower( r ); } )
```

<a id="sym-1783192"></a>

## Catch::Detail::CaseInsensitiveEqualTo::operator ()::__anon829da0bc0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.cpp, строка 31 · function

```
Catch::Detail::CaseInsensitiveEqualTo::operator ()::__anon829da0bc0202( char l, char r )
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает toLower( l ) == toLower( r )
```

<a id="sym-1783193"></a>

## Catch::Detail::CaseInsensitiveLess::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.hpp, строка 17 · prototype

```
bool Catch::Detail::CaseInsensitiveLess::operator ()(StringRef lhs,StringRef rhs) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783189)

<a id="sym-1783194"></a>

## Catch::Detail::CaseInsensitiveEqualTo::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_case_insensitive_comparisons.hpp, строка 23 · prototype

```
bool Catch::Detail::CaseInsensitiveEqualTo::operator ()(StringRef lhs,StringRef rhs) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783191)

<a id="sym-1783195"></a>

## __anoned0485460111::isOptPrefix

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 20 · function

```
bool __anoned0485460111::isOptPrefix(char c)
```

AST с фрагментами · строки 20–26

```
21 Возвращает c == '-' #ifdef CATCH_PLATFORM_WINDOWS || c == '/' #endif
```

<a id="sym-1783196"></a>

## __anoned0485460111::normaliseOpt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 28 · function

```
Catch::StringRef __anoned0485460111::normaliseOpt(Catch::StringRef optName)
```

AST с фрагментами · строки 28–38

```
29 Фрагмент с неоднозначным синтаксисом — if ( optName[0] == '-'
30 Ветка препроцессора — #if defined(CATCH_PLATFORM_WINDOWS)
31   Фрагмент с неоднозначным синтаксисом — || optName[0] == '/' #endif )
34   Возвращает optName.substr( 1, optName.size() )
37   Возвращает optName
```

<a id="sym-1783197"></a>

## __anoned0485460111::find_first_separator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 40 · function

```
size_t __anoned0485460111::find_first_separator(Catch::StringRef sr)
```

AST · строки 40–51

```
41 Объявляет — auto is_separator = []( char c ) { return c == ' ' || c == ':' || c == '='; };
44 Объявляет — size_t pos = 0;
45 Цикл с условием — while (pos < sr.size())
46   Если (is_separator(sr[pos]))
46     Возвращает pos
47   Операция — ++pos
50 Возвращает Catch::StringRef::npos
```

<a id="sym-1783198"></a>

## __anoned0485460111::find_first_separator::__anoned0485460202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 41 · function

```
__anoned0485460111::find_first_separator::__anoned0485460202( char c )
```

Лямбда AST · строки 41–43

```
41 Захват лямбды — []
42 Возвращает c == ' ' || c == ':' || c == '='
```

<a id="sym-1783199"></a>

## Catch::Clara::Detail::TokenStream::loadBuffer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 59 · function

```
void Catch::Clara::Detail::TokenStream::loadBuffer()
```

AST · строки 59–96

```
60 Вызывает m_tokenBuffer.clear()
63 Цикл с условием — while ( it != itEnd && it->empty() )
64   Операция — ++it
67 Если ( it != itEnd )
68   Объявляет — StringRef next = *it;
69   Если ( isOptPrefix( next[0] ) )
70     Объявляет — auto delimiterPos = find_first_separator(next);
71     Если ( delimiterPos != StringRef::npos )
72       Вызывает m_tokenBuffer.push_back( { TokenType::Option, next.substr( 0, delimiterPos ) } )
75       Вызывает m_tokenBuffer.push_back( { TokenType::Argument, next.substr( delimiterPos + 1, next.size() ) } )
78     Иначе
79       Если ( next.size() > 1 && next[1] != '-' && next.size() > 2 )
81         Цикл — for ( size_t i = 1; i < next.size(); ++i )
82           Вызывает m_tokenBuffer.push_back( { TokenType::Option, next.substr( i, 1 ) } )
86       Иначе
87         Вызывает m_tokenBuffer.push_back( { TokenType::Option, next } )
91   Иначе
92     Вызывает m_tokenBuffer.push_back( { TokenType::Argument, next } )
```

<a id="sym-1783200"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 98 · function

```
Catch::Clara::Detail::TokenStream::TokenStream(Args const & args)
```

AST · строки 98–99

```
98 Инициализирует — : TokenStream( args.m_args.begin(), args.m_args.end() )
99 Пустое тело функции.
```

<a id="sym-1783201"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 101 · function

```
Catch::Clara::Detail::TokenStream::TokenStream(Iterator it_,Iterator itEnd_)
```

AST · строки 101–104

```
101 Инициализирует — : it( it_ ), itEnd( itEnd_ )
103 Вызывает loadBuffer()
```

<a id="sym-1783202"></a>

## Catch::Clara::Detail::TokenStream::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 106 · function

```
TokenStream & Catch::Clara::Detail::TokenStream::operator ++()
```

Границы Ctags · строки 106–115

```
107 Если ( m_tokenBuffer.size() >= 2 )
108   Вызывает m_tokenBuffer.erase( m_tokenBuffer.begin() )
109 Иначе
110   Если ( it != itEnd )
111     Операция — ++it
112   Вызывает loadBuffer()
114 Возвращает *this
```

<a id="sym-1783203"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 117 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,std::string & target)
```

AST · строки 117–121

```
119 Записывает в target значение source
120 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783204"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 123 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,bool & target)
```

AST · строки 123–139

```
125 Объявляет — std::string srcLC = toLower( source );
127 Если ( srcLC == "y" || srcLC == "1" || srcLC == "true" || srcLC == "yes" || srcLC == "on" )
129   Записывает в target значение true
130 Иначе
130   Если ( srcLC == "n" || srcLC == "0" || srcLC == "false" || srcLC == "no" || srcLC == "off" )
132     Записывает в target значение false
133   Иначе
134     Возвращает ParserResult::runtimeError( "Expected a boolean value but did not recognise: '" + source + '\'' )
138 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783205"></a>

## Catch::Clara::Detail::ParserBase::cardinality

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 141 · function

```
size_t Catch::Clara::Detail::ParserBase::cardinality() const
```

AST · строки 141–141

```
141 Возвращает 1
```

<a id="sym-1783206"></a>

## Catch::Clara::Detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 143 · function

```
InternalParseResult Catch::Clara::Detail::ParserBase::parse(Args const & args) const
```

AST · строки 143–145

```
144 Возвращает parse( static_cast<std::string>(args.exeName()), TokenStream( args ) )
```

<a id="sym-1783207"></a>

## Catch::Clara::Detail::ParseState::ParseState

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 147 · function

```
Catch::Clara::Detail::ParseState::ParseState(ParseResultType type,TokenStream remainingTokens)
```

AST · строки 147–149

```
148 Инициализирует — : m_type( type ), m_remainingTokens( CATCH_MOVE(remainingTokens) )
149 Пустое тело функции.
```

<a id="sym-1783208"></a>

## Catch::Clara::Detail::BoundFlagRef::setFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 151 · function

```
ParserResult Catch::Clara::Detail::BoundFlagRef::setFlag(bool flag)
```

AST · строки 151–154

```
152 Записывает в m_ref значение flag
153 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783209"></a>

## Catch::Clara::Detail::ResultBase::~ResultBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 156 · prototype

```
Catch::Clara::Detail::ResultBase::~ResultBase()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783210"></a>

## Catch::Clara::Detail::BoundRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 158 · function

```
bool Catch::Clara::Detail::BoundRef::isContainer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1783211"></a>

## Catch::Clara::Detail::BoundRef::isFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 160 · function

```
bool Catch::Clara::Detail::BoundRef::isFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–160

```
160 Возвращает false
```

<a id="sym-1783212"></a>

## Catch::Clara::Detail::BoundFlagRefBase::isFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 162 · function

```
bool Catch::Clara::Detail::BoundFlagRefBase::isFlag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–162

```
162 Возвращает true
```

<a id="sym-1783213"></a>

## Catch::Clara::Arg::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 166 · function

```
Detail::InternalParseResult Catch::Clara::Arg::parse(std::string const &,Detail::TokenStream tokens) const
```

AST · строки 166–188

```
168 Объявляет — auto validationResult = validate();
169 Если (!validationResult)
170   Возвращает Detail::InternalParseResult(validationResult)
172 Объявляет — auto token = *tokens;
173 Если (token.type != Detail::TokenType::Argument)
174   Возвращает Detail::InternalParseResult::ok(Detail::ParseState( ParseResultType::NoMatch, CATCH_MOVE(tokens)))
177 Вызывает assert(!m_ref->isFlag())
178 Объявляет — auto valueRef = static_cast<Detail::BoundValueRefBase*>(m_ref.get());
181 Объявляет — auto result = valueRef->setValue(static_cast<std::string>(token.token));
182 Если ( !result )
183   Возвращает Detail::InternalParseResult( result )
184 Иначе
185   Возвращает Detail::InternalParseResult::ok( Detail::ParseState( ParseResultType::Matched, CATCH_MOVE( ++tokens ) ) )
```

<a id="sym-1783214"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 190 · function

```
Catch::Clara::Opt::Opt(bool & ref)
```

AST · строки 190–191

```
190 Инициализирует — : ParserRefImpl(std::make_shared<Detail::BoundFlagRef>(ref))
191 Пустое тело функции.
```

<a id="sym-1783215"></a>

## Catch::Clara::Opt::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 193 · function

```
Detail::HelpColumns Catch::Clara::Opt::getHelpColumns() const
```

AST · строки 193–206

```
194 Объявляет — ReusableStringStream oss;
195 Объявляет — bool first = true;
196 Перебор — for (auto const& opt : m_optNames)
197   Если (first)
198     Записывает в first значение false
199   Иначе
200     Операция — oss << ", "
201   Операция — oss << opt
203 Если (!m_hint.empty())
204   Операция — oss << " <" << m_hint << '>'
205 Возвращает { oss.str(), m_description }
```

<a id="sym-1783216"></a>

## Catch::Clara::Opt::isMatch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 208 · function

```
bool Catch::Clara::Opt::isMatch(StringRef optToken) const
```

AST · строки 208–215

```
209 Объявляет — auto normalisedToken = normaliseOpt(optToken);
210 Перебор — for (auto const& name : m_optNames)
211   Если (normaliseOpt(name) == normalisedToken)
212     Возвращает true
214 Возвращает false
```

<a id="sym-1783217"></a>

## Catch::Clara::Opt::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 217 · function

```
Detail::InternalParseResult Catch::Clara::Opt::parse(std::string const &,Detail::TokenStream tokens) const
```

AST · строки 217–266

```
219 Объявляет — auto validationResult = validate();
220 Если (!validationResult)
221   Возвращает Detail::InternalParseResult(validationResult)
223 Если (tokens && tokens->type == Detail::TokenType::Option)
225   Объявляет — auto const& token = *tokens;
226   Если (isMatch(token.token))
227     Если (m_ref->isFlag())
228       Объявляет — auto flagRef = static_cast<Detail::BoundFlagRefBase*>( m_ref.get());
231       Объявляет — auto result = flagRef->setFlag(true);
232       Если (!result)
233         Возвращает Detail::InternalParseResult(result)
234       Если (result.value() == ParseResultType::ShortCircuitAll)
236         Возвращает Detail::InternalParseResult::ok(Detail::ParseState( result.value(), CATCH_MOVE(tokens)))
238     Иначе
239       Объявляет — auto valueRef = static_cast<Detail::BoundValueRefBase*>( m_ref.get());
242       Операция — ++tokens
243       Если (!tokens)
244         Возвращает Detail::InternalParseResult::runtimeError( "Expected argument following " + token.token)
247       Объявляет — auto const& argToken = *tokens;
248       Если (argToken.type != Detail::TokenType::Argument)
249         Возвращает Detail::InternalParseResult::runtimeError( "Expected argument following " + token.token)
252       Объявляет — const auto result = valueRef->setValue(static_cast<std::string>(argToken.token));
253       Если (!result)
254         Возвращает Detail::InternalParseResult(result)
255       Если (result.value() == ParseResultType::ShortCircuitAll)
257         Возвращает Detail::InternalParseResult::ok(Detail::ParseState( result.value(), CATCH_MOVE(tokens)))
260     Возвращает Detail::InternalParseResult::ok(Detail::ParseState( ParseResultType::Matched, CATCH_MOVE(++tokens)))
264 Возвращает Detail::InternalParseResult::ok( Detail::ParseState(ParseResultType::NoMatch, CATCH_MOVE(tokens)))
```

<a id="sym-1783218"></a>

## Catch::Clara::Opt::validate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 268 · function

```
Detail::Result Catch::Clara::Opt::validate() const
```

AST · строки 268–286

```
269 Если (m_optNames.empty())
270   Возвращает Detail::Result::logicError("No options supplied to Opt")
271 Перебор — for (auto const& name : m_optNames)
272   Если (name.empty())
273     Возвращает Detail::Result::logicError( "Option name cannot be empty")
275   Ветка препроцессора — #ifdef CATCH_PLATFORM_WINDOWS
276     Если (name[0] != '-' && name[0] != '/')
277       Возвращает Detail::Result::logicError( "Option name must begin with '-' or '/'")
279     Ветка препроцессора — #else
280       Если (name[0] != '-')
281         Возвращает Detail::Result::logicError( "Option name must begin with '-'")
285 Возвращает ParserRefImpl::validate()
```

<a id="sym-1783219"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 288 · function

```
Catch::Clara::ExeName::ExeName()
```

AST · строки 288–289

```
288 Инициализирует — : m_name(std::make_shared<std::string>("<executable>"))
289 Пустое тело функции.
```

<a id="sym-1783220"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 291 · function

```
Catch::Clara::ExeName::ExeName(std::string & ref)
```

AST · строки 291–293

```
291 Инициализирует — : ExeName()
292 Записывает в m_ref значение std::make_shared<Detail::BoundValueRef<std::string>>(ref)
```

<a id="sym-1783221"></a>

## Catch::Clara::ExeName::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 296 · function

```
Detail::InternalParseResult Catch::Clara::ExeName::parse(std::string const &,Detail::TokenStream tokens) const
```

AST · строки 296–300

```
298 Возвращает Detail::InternalParseResult::ok( Detail::ParseState(ParseResultType::NoMatch, CATCH_MOVE(tokens)))
```

<a id="sym-1783222"></a>

## Catch::Clara::ExeName::set

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 302 · function

```
ParserResult Catch::Clara::ExeName::set(std::string const & newName)
```

AST · строки 302–313

```
303 Объявляет — auto lastSlash = newName.find_last_of("\\/");
304 Объявляет — auto filename = (lastSlash == std::string::npos) ? newName : newName.substr(lastSlash + 1);
308 Записывает в *m_name значение filename
309 Если (m_ref)
310   Возвращает m_ref->setValue(filename)
311 Иначе
312   Возвращает ParserResult::ok(ParseResultType::Matched)
```

<a id="sym-1783223"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 318 · function

```
Parser & Catch::Clara::Parser::operator |=(Parser const & other)
```

Границы Ctags · строки 318–325

```
319 Вызывает m_options.insert( m_options.end(), other.m_options.begin(), other.m_options.end() )
322 Вызывает m_args.insert( m_args.end(), other.m_args.begin(), other.m_args.end() )
324 Возвращает *this
```

<a id="sym-1783224"></a>

## Catch::Clara::Parser::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 327 · function

```
std::vector<Detail::HelpColumns> Catch::Clara::Parser::getHelpColumns() const
```

AST · строки 327–334

```
328 Объявляет — std::vector<Detail::HelpColumns> cols;
329 Вызывает cols.reserve( m_options.size() )
330 Перебор — for ( auto const& o : m_options )
331   Вызывает cols.push_back(o.getHelpColumns())
333 Возвращает cols
```

<a id="sym-1783225"></a>

## Catch::Clara::Parser::writeToStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 336 · function

```
void Catch::Clara::Parser::writeToStream(std::ostream & os) const
```

AST · строки 336–378

```
337 Если ( !m_exeName.name().empty() )
338   Операция — os << "usage:\n" << "  " << m_exeName.name() << ' '
340   Объявляет — bool required = true, first = true;
341   Перебор — for ( auto const& arg : m_args )
342     Если ( first )
343       Записывает в first значение false
344     Иначе
345       Операция — os << ' '
346     Если ( arg.isOptional() && required )
347       Операция — os << '['
348       Записывает в required значение false
350     Операция — os << '<' << arg.hint() << '>'
351     Если ( arg.cardinality() == 0 )
352       Операция — os << " ... "
354   Если ( !required )
355     Операция — os << ']'
356   Если ( !m_options.empty() )
357     Операция — os << " options"
358   Операция — os << "\n\nwhere options are:\n"
361 Объявляет — auto rows = getHelpColumns();
362 Объявляет — size_t consoleWidth = CATCH_CONFIG_CONSOLE_WIDTH;
363 Объявляет — size_t optWidth = 0;
364 Перебор — for ( auto const& cols : rows )
365   Записывает в optWidth значение ( std::max )( optWidth, cols.left.size() + 2 )
367 Записывает в optWidth значение ( std::min )( optWidth, consoleWidth / 2 )
369 Перебор — for ( auto& cols : rows )
370   Объявляет — auto row = TextFlow::Column( CATCH_MOVE(cols.left) ) .width( optWidth ) .indent( 2 ) + TextFlow::Spacer( 4 ) + TextFlow::Column( static_cast<std::string>(cols.descriptions) ) .width( consoleWidth - 7 - optWidth );
376   Операция — os << row << '\n'
```

<a id="sym-1783226"></a>

## Catch::Clara::Parser::validate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 380 · function

```
Detail::Result Catch::Clara::Parser::validate() const
```

AST · строки 380–392

```
381 Перебор — for ( auto const& opt : m_options )
382   Объявляет — auto result = opt.validate();
383   Если ( !result )
384     Возвращает result
386 Перебор — for ( auto const& arg : m_args )
387   Объявляет — auto result = arg.validate();
388   Если ( !result )
389     Возвращает result
391 Возвращает Detail::Result::ok()
```

<a id="sym-1783227"></a>

## Catch::Clara::Parser::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 395 · function

```
Detail::InternalParseResult Catch::Clara::Parser::parse(std::string const & exeName,Detail::TokenStream tokens) const
```

AST · строки 395–443

```
398 Операция — struct ParserInfo { ParserBase const* parser = nullptr; size_t count = 0; }
402 Объявляет — std::vector<ParserInfo> parseInfos;
403 Вызывает parseInfos.reserve( m_options.size() + m_args.size() )
404 Перебор — for ( auto const& opt : m_options )
405   Вызывает parseInfos.push_back( { &opt, 0 } )
407 Перебор — for ( auto const& arg : m_args )
408   Вызывает parseInfos.push_back( { &arg, 0 } )
411 Вызывает m_exeName.set( exeName )
413 Объявляет — auto result = Detail::InternalParseResult::ok( Detail::ParseState( ParseResultType::NoMatch, CATCH_MOVE(tokens) ) );
415 Цикл с условием — while ( result.value().remainingTokens() )
416   Объявляет — bool tokenParsed = false;
418   Перебор — for ( auto& parseInfo : parseInfos )
419     Если ( parseInfo.parser->cardinality() == 0 || parseInfo.count < parseInfo.parser->cardinality() )
421       Записывает в result значение parseInfo.parser->parse( exeName, CATCH_MOVE(result).value().remainingTokens() )
423       Если ( !result )
424         Возвращает result
425       Если ( result.value().type() != ParseResultType::NoMatch )
427         Записывает в tokenParsed значение true
428         Операция — ++parseInfo.count
429         Выходит из ближайшего цикла или switch — break;
434   Если ( result.value().type() == ParseResultType::ShortCircuitAll )
435     Возвращает result
436   Если ( !tokenParsed )
437     Возвращает Detail::InternalParseResult::runtimeError( "Unrecognised token: " + result.value().remainingTokens()->token )
442 Возвращает result
```

<a id="sym-1783228"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 445 · function

```
Catch::Clara::Args::Args(int argc,char const * const * argv)
```

AST · строки 445–446

```
445 Инициализирует — : m_exeName(argv[0]), m_args(argv + 1, argv + argc)
446 Пустое тело функции.
```

<a id="sym-1783229"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 448 · function

```
Catch::Clara::Args::Args(std::initializer_list<StringRef> args)
```

AST · строки 448–450

```
448 Инициализирует — : m_exeName(*args.begin()), m_args(args.begin() + 1, args.end())
450 Пустое тело функции.
```

<a id="sym-1783230"></a>

## Catch::Clara::__anoned0485460302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 454 · function

```
Catch::Clara::__anoned0485460302( bool flag )
```

Лямбда AST · строки 454–457

```
454 Захват лямбды — [&]
455 Записывает в showHelpFlag значение flag
456 Возвращает ParserResult::ok( ParseResultType::ShortCircuitAll )
```

<a id="sym-1783231"></a>

## Catch::Clara::Help::Help

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.cpp, строка 453 · function

```
Catch::Clara::Help::Help(bool & showHelpFlag)
```

AST · строки 453–461

```
453 Инициализирует — : Opt( [&]( bool flag ) { showHelpFlag = flag; return ParserResult::ok( ParseResultType::ShortCircuitAll ); } )
458 Вызывает static_cast<Opt&> ( *this )( "display usage information" )["-?"]["-h"]["--help"] .optional()
```

<a id="sym-1783232"></a>

## Catch::Clara::Detail::fake_arg::operator T

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 65 · prototype

```
Catch::Clara::Detail::fake_arg::operator T()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783233"></a>

## Catch::Clara::Detail::TokenStream::loadBuffer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 113 · prototype

```
void Catch::Clara::Detail::TokenStream::loadBuffer()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783199)

<a id="sym-1783234"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 116 · prototype

```
Catch::Clara::Detail::TokenStream::TokenStream(Args const & args)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783200)

<a id="sym-1783235"></a>

## Catch::Clara::Detail::TokenStream::TokenStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 117 · prototype

```
Catch::Clara::Detail::TokenStream::TokenStream(Iterator it,Iterator itEnd)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783201)

<a id="sym-1783236"></a>

## Catch::Clara::Detail::TokenStream::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 119 · function

```
Catch::Clara::Detail::TokenStream::operator bool() const
```

Границы Ctags · строки 119–121

```
120 Возвращает !m_tokenBuffer.empty() || it != itEnd
```

<a id="sym-1783237"></a>

## Catch::Clara::Detail::TokenStream::count

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 123 · function

```
size_t Catch::Clara::Detail::TokenStream::count() const
```

AST · строки 123–125

```
124 Возвращает m_tokenBuffer.size() + ( itEnd - it )
```

<a id="sym-1783238"></a>

## Catch::Clara::Detail::TokenStream::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 127 · function

```
Token Catch::Clara::Detail::TokenStream::operator *() const
```

AST · строки 127–130

```
128 Вызывает assert( !m_tokenBuffer.empty() )
129 Возвращает m_tokenBuffer.front()
```

<a id="sym-1783239"></a>

## Catch::Clara::Detail::TokenStream::operator ->

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 132 · function

```
Token const * Catch::Clara::Detail::TokenStream::operator ->() const
```

AST · строки 132–135

```
133 Вызывает assert( !m_tokenBuffer.empty() )
134 Возвращает &m_tokenBuffer.front()
```

<a id="sym-1783240"></a>

## Catch::Clara::Detail::TokenStream::operator ++

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 137 · prototype

```
TokenStream & Catch::Clara::Detail::TokenStream::operator ++()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783202)

<a id="sym-1783241"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 150 · function

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultType type)
```

AST · строки 150–150

```
150 Инициализирует — : m_type( type )
150 Пустое тело функции.
```

<a id="sym-1783242"></a>

## Catch::Clara::Detail::ResultBase::~ResultBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 151 · prototype

```
Catch::Clara::Detail::ResultBase::~ResultBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783243"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 154 · prototype

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultBase const &)
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783244"></a>

## Catch::Clara::Detail::ResultBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 155 · prototype

```
ResultBase & Catch::Clara::Detail::ResultBase::operator =(ResultBase const &)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1783245"></a>

## Catch::Clara::Detail::ResultBase::ResultBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 156 · prototype

```
Catch::Clara::Detail::ResultBase::ResultBase(ResultBase &&)
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783246"></a>

## Catch::Clara::Detail::ResultBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 157 · prototype

```
ResultBase & Catch::Clara::Detail::ResultBase::operator =(ResultBase &&)
```

Явное объявление · строки 157–157

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1783247"></a>

## Catch::Clara::Detail::ResultBase::enforceOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 159 · prototype

```
void Catch::Clara::Detail::ResultBase::enforceOk() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783248"></a>

## Catch::Clara::Detail::ResultValueBase::value

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 167 · function

```
T const & Catch::Clara::Detail::ResultValueBase::value() const
```

Границы Ctags · строки 167–170

```
168 Вызывает enforceOk()
169 Возвращает m_value
```

<a id="sym-1783249"></a>

## Catch::Clara::Detail::ResultValueBase::value

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 171 · function

```
T && Catch::Clara::Detail::ResultValueBase::value()
```

Границы Ctags · строки 171–174

```
172 Вызывает enforceOk()
173 Возвращает CATCH_MOVE( m_value )
```

<a id="sym-1783250"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 177 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType type)
```

AST · строки 177–177

```
177 Инициализирует — : ResultBase( type )
177 Пустое тело функции.
```

<a id="sym-1783251"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 179 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultValueBase const & other)
```

AST · строки 179–183

```
179 Инициализирует — : ResultBase( other )
181 Если ( m_type == ResultType::Ok )
182   Операция — new ( &m_value ) T( other.m_value )
```

<a id="sym-1783252"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 184 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultValueBase && other)
```

AST · строки 184–188

```
184 Инициализирует — : ResultBase( other )
186 Если ( m_type == ResultType::Ok )
187   Операция — new ( &m_value ) T( CATCH_MOVE(other.m_value) )
```

<a id="sym-1783253"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 191 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType,T const & value)
```

AST · строки 191–194

```
191 Инициализирует — : ResultBase( ResultType::Ok )
193 Операция — new ( &m_value ) T( value )
```

<a id="sym-1783254"></a>

## Catch::Clara::Detail::ResultValueBase::ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 195 · function

```
Catch::Clara::Detail::ResultValueBase::ResultValueBase(ResultType,T && value)
```

AST · строки 195–198

```
195 Инициализирует — : ResultBase( ResultType::Ok )
197 Операция — new ( &m_value ) T( CATCH_MOVE(value) )
```

<a id="sym-1783255"></a>

## Catch::Clara::Detail::ResultValueBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 200 · function

```
ResultValueBase & Catch::Clara::Detail::ResultValueBase::operator =(ResultValueBase const & other)
```

Границы Ctags · строки 200–207

```
201 Если ( m_type == ResultType::Ok )
202   Вызывает m_value.~T()
203 Вызывает ResultBase::operator=( other )
204 Если ( m_type == ResultType::Ok )
205   Операция — new ( &m_value ) T( other.m_value )
206 Возвращает *this
```

<a id="sym-1783256"></a>

## Catch::Clara::Detail::ResultValueBase::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 208 · function

```
ResultValueBase & Catch::Clara::Detail::ResultValueBase::operator =(ResultValueBase && other)
```

Границы Ctags · строки 208–214

```
209 Если ( m_type == ResultType::Ok )
209   Вызывает m_value.~T()
210 Вызывает ResultBase::operator=( other )
211 Если ( m_type == ResultType::Ok )
212   Операция — new ( &m_value ) T( CATCH_MOVE(other.m_value) )
213 Возвращает *this
```

<a id="sym-1783257"></a>

## Catch::Clara::Detail::ResultValueBase::~ResultValueBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 217 · function

```
Catch::Clara::Detail::ResultValueBase::~ResultValueBase()
```

AST · строки 217–220

```
218 Если ( m_type == ResultType::Ok )
219   Вызывает m_value.~T()
```

<a id="sym-1783258"></a>

## Catch::Clara::Detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 236 · function

```
Catch::Clara::Detail::BasicResult::BasicResult(BasicResult<U> const & other)
```

AST · строки 236–240

```
236 Инициализирует — : ResultValueBase<T>( other.type() ), m_errorMessage( other.errorMessage() )
239 Вызывает assert( type() != ResultType::Ok )
```

<a id="sym-1783259"></a>

## Catch::Clara::Detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 243 · function

```
BasicResult Catch::Clara::Detail::BasicResult::ok(U && value)
```

AST · строки 243–245

```
244 Возвращает { ResultType::Ok, CATCH_FORWARD(value) }
```

<a id="sym-1783260"></a>

## Catch::Clara::Detail::BasicResult::ok

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 246 · function

```
BasicResult Catch::Clara::Detail::BasicResult::ok()
```

AST · строки 246–246

```
246 Возвращает { ResultType::Ok }
```

<a id="sym-1783261"></a>

## Catch::Clara::Detail::BasicResult::logicError

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 247 · function

```
BasicResult Catch::Clara::Detail::BasicResult::logicError(std::string && message)
```

AST · строки 247–250

```
249 Возвращает { ResultType::LogicError, CATCH_MOVE(message) }
```

<a id="sym-1783262"></a>

## Catch::Clara::Detail::BasicResult::runtimeError

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 251 · function

```
BasicResult Catch::Clara::Detail::BasicResult::runtimeError(std::string && message)
```

AST · строки 251–254

```
253 Возвращает { ResultType::RuntimeError, CATCH_MOVE(message) }
```

<a id="sym-1783263"></a>

## Catch::Clara::Detail::BasicResult::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 256 · function

```
Catch::Clara::Detail::BasicResult::operator bool() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда ResultType::Ok.

Границы Ctags · строки 256–258

```
257 Возвращает m_type == ResultType::Ok
```

<a id="sym-1783264"></a>

## Catch::Clara::Detail::BasicResult::type

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 259 · function

```
ResultType Catch::Clara::Detail::BasicResult::type() const
```

AST · строки 259–259

```
259 Возвращает m_type
```

<a id="sym-1783265"></a>

## Catch::Clara::Detail::BasicResult::errorMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 260 · function

```
std::string const & Catch::Clara::Detail::BasicResult::errorMessage() const
```

AST · строки 260–262

```
261 Возвращает m_errorMessage
```

<a id="sym-1783266"></a>

## Catch::Clara::Detail::BasicResult::enforceOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 265 · function

```
void Catch::Clara::Detail::BasicResult::enforceOk() const
```

AST · строки 265–273

```
269 Вызывает assert( m_type != ResultType::LogicError )
270 Вызывает assert( m_type != ResultType::RuntimeError )
271 Если ( m_type != ResultType::Ok )
272   Вызывает std::abort()
```

<a id="sym-1783267"></a>

## Catch::Clara::Detail::BasicResult::BasicResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 278 · function

```
Catch::Clara::Detail::BasicResult::BasicResult(ResultType type,std::string && message)
```

AST · строки 278–282

```
279 Инициализирует — : ResultValueBase<T>( type ), m_errorMessage( CATCH_MOVE(message) )
281 Вызывает assert( m_type != ResultType::Ok )
```

<a id="sym-1783268"></a>

## Catch::Clara::Detail::ParseState::ParseState

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 290 · prototype

```
Catch::Clara::Detail::ParseState::ParseState(ParseResultType type,TokenStream remainingTokens)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783207)

<a id="sym-1783269"></a>

## Catch::Clara::Detail::ParseState::type

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 293 · function

```
ParseResultType Catch::Clara::Detail::ParseState::type() const
```

AST · строки 293–293

```
293 Возвращает m_type
```

<a id="sym-1783270"></a>

## Catch::Clara::Detail::ParseState::remainingTokens

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 294 · function

```
TokenStream const & Catch::Clara::Detail::ParseState::remainingTokens() const
```

Границы Ctags · строки 294–296

```
295 Возвращает m_remainingTokens
```

<a id="sym-1783271"></a>

## Catch::Clara::Detail::ParseState::remainingTokens

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 297 · function

```
TokenStream && Catch::Clara::Detail::ParseState::remainingTokens()
```

Возвращает результат CATCH_MOVE с аргументами  m_remainingTokens . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 297–299

```
298 Возвращает CATCH_MOVE( m_remainingTokens )
```

<a id="sym-1783272"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 316 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,T & target)
```

AST · строки 316–326

```
317 Объявляет — std::stringstream ss( source );
318 Операция — ss >> target
319 Если ( ss.fail() )
320   Возвращает ParserResult::runtimeError( "Unable to convert '" + source + "' to destination type" )
323 Иначе
324   Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783273"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 327 · prototype

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,std::string & target)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783203)

<a id="sym-1783274"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 329 · prototype

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,bool & target)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783204)

<a id="sym-1783275"></a>

## Catch::Clara::Detail::convertInto

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 333 · function

```
ParserResult Catch::Clara::Detail::convertInto(std::string const & source,CLARA_CONFIG_OPTIONAL_TYPE<T> & target)
```

AST · строки 333–341

```
336 Объявляет — T temp;
337 Объявляет — auto result = convertInto( source, temp );
338 Если ( result )
339   Записывает в target значение CATCH_MOVE( temp )
340 Возвращает result
```

<a id="sym-1783276"></a>

## Catch::Clara::Detail::BoundRef::~BoundRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 345 · prototype

```
Catch::Clara::Detail::BoundRef::~BoundRef()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783277"></a>

## Catch::Clara::Detail::BoundRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 346 · prototype

```
bool Catch::Clara::Detail::BoundRef::isContainer() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783210)

<a id="sym-1783278"></a>

## Catch::Clara::Detail::BoundRef::isFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 347 · prototype

```
bool Catch::Clara::Detail::BoundRef::isFlag() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783211)

<a id="sym-1783279"></a>

## Catch::Clara::Detail::BoundValueRefBase::setValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 350 · prototype

```
ParserResult=0 Catch::Clara::Detail::BoundValueRefBase::setValue(std::string const & arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1783280"></a>

## Catch::Clara::Detail::BoundFlagRefBase::setFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 354 · prototype

```
ParserResult=0 Catch::Clara::Detail::BoundFlagRefBase::setFlag(bool flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1783281"></a>

## Catch::Clara::Detail::BoundFlagRefBase::isFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 355 · prototype

```
bool Catch::Clara::Detail::BoundFlagRefBase::isFlag() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783212)

<a id="sym-1783282"></a>

## Catch::Clara::Detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 361 · function

```
Catch::Clara::Detail::BoundValueRef::BoundValueRef(T & ref)
```

AST · строки 361–361

```
361 Инициализирует — : m_ref( ref )
361 Пустое тело функции.
```

<a id="sym-1783283"></a>

## Catch::Clara::Detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 363 · function

```
ParserResult Catch::Clara::Detail::BoundValueRef::setValue(std::string const & arg)
```

Возвращает результат convertInto с аргументами  arg, m_ref . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает convertInto( arg, m_ref )
```

<a id="sym-1783284"></a>

## Catch::Clara::Detail::BoundValueRef::BoundValueRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 372 · function

```
Catch::Clara::Detail::BoundValueRef::BoundValueRef(std::vector<T> & ref)
```

AST · строки 372–372

```
372 Инициализирует — : m_ref( ref )
372 Пустое тело функции.
```

<a id="sym-1783285"></a>

## Catch::Clara::Detail::BoundValueRef::isContainer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 374 · function

```
bool override Catch::Clara::Detail::BoundValueRef::isContainer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 374–374

```
374 Возвращает true
```

<a id="sym-1783286"></a>

## Catch::Clara::Detail::BoundValueRef::setValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 376 · function

```
ParserResult override Catch::Clara::Detail::BoundValueRef::setValue(std::string const & arg)
```

AST · строки 376–383

```
378 Объявляет — T temp;
379 Объявляет — auto result = convertInto( arg, temp );
380 Если ( result )
381   Вызывает m_ref.push_back( temp )
382 Возвращает result
```

<a id="sym-1783287"></a>

## Catch::Clara::Detail::BoundFlagRef::BoundFlagRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 389 · function

```
Catch::Clara::Detail::BoundFlagRef::BoundFlagRef(bool & ref)
```

AST · строки 389–389

```
389 Инициализирует — : m_ref( ref )
389 Пустое тело функции.
```

<a id="sym-1783288"></a>

## Catch::Clara::Detail::BoundFlagRef::setFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 391 · prototype

```
ParserResult Catch::Clara::Detail::BoundFlagRef::setFlag(bool flag)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783208)

<a id="sym-1783289"></a>

## Catch::Clara::Detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 400 · function

```
ParserResult Catch::Clara::Detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

Возвращает результат lambda с аргументами  arg . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает lambda( arg )
```

<a id="sym-1783290"></a>

## Catch::Clara::Detail::LambdaInvoker::invoke

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 408 · function

```
ParserResult Catch::Clara::Detail::LambdaInvoker::invoke(L const & lambda,ArgType const & arg)
```

AST · строки 408–412

```
410 Вызывает lambda( arg )
411 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783291"></a>

## Catch::Clara::Detail::invokeLambda

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 416 · function

```
ParserResult Catch::Clara::Detail::invokeLambda(L const & lambda,std::string const & arg)
```

AST · строки 416–423

```
418 Объявляет — ArgType temp{};
419 Объявляет — auto result = convertInto( arg, temp );
420 Возвращает !result ? result : LambdaInvoker<typename UnaryLambdaTraits< L>::ReturnType>::invoke( lambda, temp )
```

<a id="sym-1783292"></a>

## Catch::Clara::Detail::BoundLambda::BoundLambda

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 431 · function

```
Catch::Clara::Detail::BoundLambda::BoundLambda(L const & lambda)
```

AST · строки 431–431

```
431 Инициализирует — : m_lambda( lambda )
431 Пустое тело функции.
```

<a id="sym-1783293"></a>

## Catch::Clara::Detail::BoundLambda::setValue

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 433 · function

```
ParserResult override Catch::Clara::Detail::BoundLambda::setValue(std::string const & arg)
```

AST · строки 433–437

```
435 Возвращает invokeLambda<typename UnaryLambdaTraits<L>::ArgType>( m_lambda, arg )
```

<a id="sym-1783294"></a>

## Catch::Clara::Detail::BoundManyLambda::BoundManyLambda

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 441 · function

```
Catch::Clara::Detail::BoundManyLambda::BoundManyLambda(L const & lambda)
```

AST · строки 441–441

```
441 Инициализирует — : BoundLambda<L>( lambda )
441 Пустое тело функции.
```

<a id="sym-1783295"></a>

## Catch::Clara::Detail::BoundManyLambda::isContainer

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 442 · function

```
bool Catch::Clara::Detail::BoundManyLambda::isContainer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 442–442

```
442 Возвращает true
```

<a id="sym-1783296"></a>

## Catch::Clara::Detail::BoundFlagLambda::BoundFlagLambda

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 456 · function

```
Catch::Clara::Detail::BoundFlagLambda::BoundFlagLambda(L const & lambda)
```

AST · строки 456–457

```
456 Инициализирует — : m_lambda( lambda )
457 Пустое тело функции.
```

<a id="sym-1783297"></a>

## Catch::Clara::Detail::BoundFlagLambda::setFlag

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 459 · function

```
ParserResult override Catch::Clara::Detail::BoundFlagLambda::setFlag(bool flag)
```

AST · строки 459–462

```
460 Возвращает LambdaInvoker<typename UnaryLambdaTraits< L>::ReturnType>::invoke( m_lambda, flag )
```

<a id="sym-1783298"></a>

## Catch::Clara::Detail::ParserBase::~ParserBase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 469 · prototype

```
Catch::Clara::Detail::ParserBase::~ParserBase()
```

Явное объявление · строки 469–469

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783299"></a>

## Catch::Clara::Detail::ParserBase::validate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 470 · function

```
Result Catch::Clara::Detail::ParserBase::validate() const
```

Возвращает результат Result::ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–470

```
470 Возвращает Result::ok()
```

<a id="sym-1783300"></a>

## Catch::Clara::Detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 471 · prototype

```
InternalParseResult=0 Catch::Clara::Detail::ParserBase::parse(std::string const & exeName,TokenStream tokens) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1783301"></a>

## Catch::Clara::Detail::ParserBase::cardinality

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 474 · prototype

```
size_t Catch::Clara::Detail::ParserBase::cardinality() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783205)

<a id="sym-1783302"></a>

## Catch::Clara::Detail::ParserBase::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 476 · prototype

```
InternalParseResult Catch::Clara::Detail::ParserBase::parse(Args const & args) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783206)

<a id="sym-1783303"></a>

## Catch::Clara::Detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 483 · prototype

```
Parser Catch::Clara::Detail::ComposableParserImpl::operator |(T const & other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1782.md#sym-1781145) · [вариант 2](symbols-1784.md#sym-1783349)

<a id="sym-1783304"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 495 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(std::shared_ptr<BoundRef> const & ref)
```

AST · строки 495–496

```
495 Инициализирует — : m_ref( ref )
496 Пустое тело функции.
```

<a id="sym-1783305"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 500 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(accept_many_t,LambdaT const & ref,StringRef hint)
```

AST · строки 500–504

```
502 Инициализирует — : m_ref( std::make_shared<BoundManyLambda<LambdaT>>( ref ) ), m_hint( hint )
504 Пустое тело функции.
```

<a id="sym-1783306"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 509 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(T & ref,StringRef hint)
```

AST · строки 509–511

```
509 Инициализирует — : m_ref( std::make_shared<BoundValueRef<T>>( ref ) ), m_hint( hint )
511 Пустое тело функции.
```

<a id="sym-1783307"></a>

## Catch::Clara::Detail::ParserRefImpl::ParserRefImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 516 · function

```
Catch::Clara::Detail::ParserRefImpl::ParserRefImpl(LambdaT const & ref,StringRef hint)
```

AST · строки 516–518

```
516 Инициализирует — : m_ref( std::make_shared<BoundLambda<LambdaT>>( ref ) ), m_hint( hint )
518 Пустое тело функции.
```

<a id="sym-1783308"></a>

## Catch::Clara::Detail::ParserRefImpl::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 520 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::operator ()(StringRef description)
```

Границы Ctags · строки 520–523

```
521 Записывает в m_description значение description
522 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1783309"></a>

## Catch::Clara::Detail::ParserRefImpl::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 524 · function

```
DerivedT && Catch::Clara::Detail::ParserRefImpl::operator ()(StringRef description)
```

Границы Ctags · строки 524–527

```
525 Записывает в m_description значение description
526 Возвращает static_cast<DerivedT&&>( *this )
```

<a id="sym-1783310"></a>

## Catch::Clara::Detail::ParserRefImpl::optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 529 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::optional()
```

AST · строки 529–532

```
530 Записывает в m_optionality значение Optionality::Optional
531 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1783311"></a>

## Catch::Clara::Detail::ParserRefImpl::required

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 534 · function

```
DerivedT & Catch::Clara::Detail::ParserRefImpl::required()
```

AST · строки 534–537

```
535 Записывает в m_optionality значение Optionality::Required
536 Возвращает static_cast<DerivedT&>( *this )
```

<a id="sym-1783312"></a>

## Catch::Clara::Detail::ParserRefImpl::isOptional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 539 · function

```
bool Catch::Clara::Detail::ParserRefImpl::isOptional() const
```

Результат определяет оператор == для левого операнда m_optionality и правого операнда Optionality::Optional.

AST · строки 539–541

```
540 Возвращает m_optionality == Optionality::Optional
```

<a id="sym-1783313"></a>

## Catch::Clara::Detail::ParserRefImpl::cardinality

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 543 · function

```
size_t override Catch::Clara::Detail::ParserRefImpl::cardinality() const
```

AST · строки 543–548

```
544 Если ( m_ref->isContainer() )
545   Возвращает 0
546 Иначе
547   Возвращает 1
```

<a id="sym-1783314"></a>

## Catch::Clara::Detail::ParserRefImpl::hint

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 550 · function

```
StringRef Catch::Clara::Detail::ParserRefImpl::hint() const
```

AST · строки 550–550

```
550 Возвращает m_hint
```

<a id="sym-1783315"></a>

## Catch::Clara::Arg::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 563 · prototype

```
Detail::InternalParseResult Catch::Clara::Arg::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783213)

<a id="sym-1783316"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 574 · function

```
Catch::Clara::Opt::Opt(LambdaT const & ref)
```

AST · строки 574–576

```
574 Инициализирует — : ParserRefImpl( std::make_shared<Detail::BoundFlagLambda<LambdaT>>(ref))
576 Пустое тело функции.
```

<a id="sym-1783317"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 578 · prototype

```
Catch::Clara::Opt::Opt(bool & ref)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783214)

<a id="sym-1783318"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 583 · function

```
Catch::Clara::Opt::Opt(LambdaT const & ref,StringRef hint)
```

AST · строки 583–584

```
583 Инициализирует — : ParserRefImpl( ref, hint )
584 Пустое тело функции.
```

<a id="sym-1783319"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 587 · function

```
Catch::Clara::Opt::Opt(accept_many_t,LambdaT const & ref,StringRef hint)
```

AST · строки 587–588

```
587 Инициализирует — : ParserRefImpl( accept_many, ref, hint )
588 Пустое тело функции.
```

<a id="sym-1783320"></a>

## Catch::Clara::Opt::Opt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 593 · function

```
Catch::Clara::Opt::Opt(T & ref,StringRef hint)
```

AST · строки 593–594

```
593 Инициализирует — : ParserRefImpl( ref, hint )
594 Пустое тело функции.
```

<a id="sym-1783321"></a>

## Catch::Clara::Opt::operator []

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 596 · function

```
Opt & Catch::Clara::Opt::operator [](StringRef optName)
```

Границы Ctags · строки 596–599

```
597 Вызывает m_optNames.push_back(optName)
598 Возвращает *this
```

<a id="sym-1783322"></a>

## Catch::Clara::Opt::operator []

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 600 · function

```
Opt && Catch::Clara::Opt::operator [](StringRef optName)
```

Границы Ctags · строки 600–603

```
601 Вызывает m_optNames.push_back( optName )
602 Возвращает CATCH_MOVE(*this)
```

<a id="sym-1783323"></a>

## Catch::Clara::Opt::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 605 · prototype

```
Detail::HelpColumns Catch::Clara::Opt::getHelpColumns() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783215)

<a id="sym-1783324"></a>

## Catch::Clara::Opt::isMatch

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 607 · prototype

```
bool Catch::Clara::Opt::isMatch(StringRef optToken) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783216)

<a id="sym-1783325"></a>

## Catch::Clara::Opt::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 612 · prototype

```
Detail::InternalParseResult Catch::Clara::Opt::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783217)

<a id="sym-1783326"></a>

## Catch::Clara::Opt::validate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 615 · prototype

```
Detail::Result Catch::Clara::Opt::validate() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783218)

<a id="sym-1783327"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 624 · prototype

```
Catch::Clara::ExeName::ExeName()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783219)

<a id="sym-1783328"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 625 · prototype

```
Catch::Clara::ExeName::ExeName(std::string & ref)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783220)

<a id="sym-1783329"></a>

## Catch::Clara::ExeName::ExeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 628 · function

```
Catch::Clara::ExeName::ExeName(LambdaT const & lambda)
```

AST · строки 628–630

```
628 Инициализирует — : ExeName()
629 Записывает в m_ref значение std::make_shared<Detail::BoundLambda<LambdaT>>(lambda)
```

<a id="sym-1783330"></a>

## Catch::Clara::ExeName::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 635 · prototype

```
Detail::InternalParseResult Catch::Clara::ExeName::parse(std::string const &,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783221)

<a id="sym-1783331"></a>

## Catch::Clara::ExeName::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 638 · function

```
std::string const & Catch::Clara::ExeName::name() const
```

Границы Ctags · строки 638–638

```
638 Возвращает *m_name
```

<a id="sym-1783332"></a>

## Catch::Clara::ExeName::set

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 639 · prototype

```
Detail::ParserResult Catch::Clara::ExeName::set(std::string const & newName)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783222)

<a id="sym-1783333"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 651 · function

```
Parser & Catch::Clara::Parser::operator |=(ExeName const & exeName)
```

AST · строки 651–654

```
652 Записывает в m_exeName значение exeName
653 Возвращает *this
```

<a id="sym-1783334"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 656 · function

```
Parser & Catch::Clara::Parser::operator |=(Arg const & arg)
```

AST · строки 656–659

```
657 Вызывает m_args.push_back(arg)
658 Возвращает *this
```

<a id="sym-1783335"></a>

## Catch::Clara::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 661 · function

```
Parser & Catch::Clara::operator |=(Parser & p,Opt const & opt)
```

Границы Ctags · строки 661–664

```
662 Вызывает p.m_options.push_back( opt )
663 Возвращает p
```

<a id="sym-1783336"></a>

## Catch::Clara::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 665 · function

```
Parser & Catch::Clara::operator |=(Parser & p,Opt && opt)
```

Границы Ctags · строки 665–668

```
666 Вызывает p.m_options.push_back( CATCH_MOVE(opt) )
667 Возвращает p
```

<a id="sym-1783337"></a>

## Catch::Clara::Parser::operator |=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 670 · prototype

```
Parser & Catch::Clara::Parser::operator |=(Parser const & other)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783223)

<a id="sym-1783338"></a>

## Catch::Clara::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 673 · function

```
Parser Catch::Clara::operator |(Parser const & p,T && rhs)
```

AST · строки 673–677

```
674 Объявляет — Parser temp( p );
675 Обновляет temp операцией |= с rhs
676 Возвращает temp
```

<a id="sym-1783339"></a>

## Catch::Clara::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 680 · function

```
Parser Catch::Clara::operator |(Parser && p,T && rhs)
```

AST · строки 680–683

```
681 Обновляет p операцией |= с CATCH_FORWARD(rhs)
682 Возвращает CATCH_MOVE(p)
```

<a id="sym-1783340"></a>

## Catch::Clara::Parser::getHelpColumns

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 685 · prototype

```
std::vector<Detail::HelpColumns> Catch::Clara::Parser::getHelpColumns() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783224)

<a id="sym-1783341"></a>

## Catch::Clara::Parser::writeToStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 687 · prototype

```
void Catch::Clara::Parser::writeToStream(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783225)

<a id="sym-1783342"></a>

## Catch::Clara::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 689 · function

```
std::ostream & Catch::Clara::operator <<(std::ostream & os,Parser const & parser)
```

AST · строки 689–693

```
691 Вызывает parser.writeToStream(os)
692 Возвращает os
```

<a id="sym-1783343"></a>

## Catch::Clara::Parser::validate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 695 · prototype

```
Detail::Result Catch::Clara::Parser::validate() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783226)

<a id="sym-1783344"></a>

## Catch::Clara::Parser::parse

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 699 · prototype

```
Detail::InternalParseResult Catch::Clara::Parser::parse(std::string const & exeName,Detail::TokenStream tokens) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783227)

<a id="sym-1783345"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 712 · prototype

```
Catch::Clara::Args::Args(int argc,char const * const * argv)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783228)

<a id="sym-1783346"></a>

## Catch::Clara::Args::Args

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 714 · prototype

```
Catch::Clara::Args::Args(std::initializer_list<StringRef> args)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783229)

Комментарий исходника

```
Helper constructor for testing
```

<a id="sym-1783347"></a>

## Catch::Clara::Args::exeName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 716 · function

```
StringRef Catch::Clara::Args::exeName() const
```

AST · строки 716–716

```
716 Возвращает m_exeName
```

<a id="sym-1783348"></a>

## Catch::Clara::Help::Help

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 722 · prototype

```
Catch::Clara::Help::Help(bool & showHelpFlag)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783231)

<a id="sym-1783349"></a>

## Catch::Clara::Detail::ComposableParserImpl::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_clara.hpp, строка 732 · function

```
Parser Catch::Clara::Detail::ComposableParserImpl::operator |(T const & other) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef CATCH_CLARA_HPP_INCLUDED
```

AST · строки 732–734

```
733 Возвращает Parser() | static_cast<DerivedT const&>(*this) | other
```

<a id="sym-1783350"></a>

## Catch::makeCommandLineParser

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 24 · function

```
Clara::Parser Catch::makeCommandLineParser(ConfigData & config)
```

AST · строки 24–315

```
26 Объявляет — using namespace Clara;
28 Объявляет — auto const setWarning = [&]( std::string const& warning ) { if ( warning == "NoAssertions" ) { config.warnings = static_cast<WarnAbout::What>(config.warnings | WarnAbout::NoAssertions); return ParserResult::ok( ParseResultType::Matched ); } else if ( warning == "UnmatchedTestSpec" ) { config.warnings = static_cast<WarnAbout::What>(config.warnings | WarnAbout::UnmatchedTestSpec); return ParserResult::ok( ParseResultType::Matched ); } return ParserResult ::runtimeError( "Unrecognised warning option: '" + warning + '\'' ); };
40 Объявляет — auto const loadTestNamesFromFile = [&]( std::string const& filename ) { std::ifstream f( filename.c_str() ); if( !f.is_open() ) return ParserResult::runtimeError( "Unable to load input file: '" + filename + '\'' ); std::string line; while( std::getline( f, line ) ) { line = trim(line); if( !line.empty() && !startsWith( line, '#' ) ) { if( !startsWith( line, '"' ) ) line = '"' + CATCH_MOVE(line) + '"'; config.testsOrTags.push_back( line ); config.testsOrTags.emplace_back( "," ); } } //Remove comma in the end if(!config.testsOrTags.empty()) config.testsOrTags.erase( config.testsOrTags.end()-1 ); return ParserResult::ok( ParseResultType::Matched ); };
61 Объявляет — auto const setTestOrder = [&]( std::string const& order ) { if( startsWith( "declared", order ) ) config.runOrder = TestRunOrder::Declared; else if( startsWith( "lexical", order ) ) config.runOrder = TestRunOrder::LexicographicallySorted; else if( startsWith( "random", order ) ) config.runOrder = TestRunOrder::Randomized; else return ParserResult::runtimeError( "Unrecognised ordering: '" + order + '\'' ); return ParserResult::ok( ParseResultType::Matched ); };
72 Объявляет — auto const setRngSeed = [&]( std::string const& seed ) { if( seed == "time" ) { config.rngSeed = generateRandomSeed(GenerateFrom::Time); return ParserResult::ok(ParseResultType::Matched); } else if (seed == "random-device") { config.rngSeed = generateRandomSeed(GenerateFrom::RandomDevice); return ParserResult::ok(ParseResultType::Matched); } // TODO: ideally we should be parsing uint32_t directly // fix this later when we add new parse overload auto parsedSeed = parseUInt( seed, 0 ); if ( !parsedSeed ) { return ParserResult::runtimeError( "Could not parse '" + seed + "' as seed" ); } config.rngSeed = *parsedSeed; return ParserResult::ok( ParseResultType::Matched ); };
90 Объявляет — auto const setDefaultColourMode = [&]( std::string const& colourMode ) { Optional<ColourMode> maybeMode = Catch::Detail::stringToColourMode(toLower( colourMode )); if ( !maybeMode ) { return ParserResult::runtimeError( "colour mode must be one of: default, ansi, win32, " "or none. '" + colourMode + "' is not recognised" ); } auto mode = *maybeMode; if ( !isColourImplAvailable( mode ) ) { return ParserResult::runtimeError( "colour mode '" + colourMode + "' is not supported in this binary" ); } config.defaultColourMode = mode; return ParserResult::ok( ParseResultType::Matched ); };
107 Объявляет — auto const setWaitForKeypress = [&]( std::string const& keypress ) { auto keypressLc = toLower( keypress ); if (keypressLc == "never") config.waitForKeypress = WaitForKeypress::Never; else if( keypressLc == "start" ) config.waitForKeypress = WaitForKeypress::BeforeStart; else if( keypressLc == "exit" ) config.waitForKeypress = WaitForKeypress::BeforeExit; else if( keypressLc == "both" ) config.waitForKeypress = WaitForKeypress::BeforeStartAndExit; else return ParserResult::runtimeError( "keypress argument must be one of: never, start, exit or both. '" + keypress + "' not recognised" ); return ParserResult::ok( ParseResultType::Matched ); };
121 Объявляет — auto const setVerbosity = [&]( std::string const& verbosity ) { auto lcVerbosity = toLower( verbosity ); if( lcVerbosity == "quiet" ) config.verbosity = Verbosity::Quiet; else if( lcVerbosity == "normal" ) config.verbosity = Verbosity::Normal; else if( lcVerbosity == "high" ) config.verbosity = Verbosity::High; else return ParserResult::runtimeError( "Unrecognised verbosity, '" + verbosity + '\'' ); return ParserResult::ok( ParseResultType::Matched ); };
133 Объявляет — auto const setReporter = [&]( std::string const& userReporterSpec ) { if ( userReporterSpec.empty() ) { return ParserResult::runtimeError( "Received empty reporter spec." ); } Optional<ReporterSpec> parsed = parseReporterSpec( userReporterSpec ); if ( !parsed ) { return ParserResult::runtimeError( "Could not parse reporter spec '" + userReporterSpec + "'" ); } auto const& reporterSpec = *parsed; auto const& factories = getRegistryHub().getReporterRegistry().getFactories(); auto result = factories.find( reporterSpec.name() ); if ( result == factories.end() ) { return ParserResult::runtimeError( "Unrecognized reporter, '" + reporterSpec.name() + "'. Check available with --list-reporters" ); } const bool hadOutputFile = reporterSpec.outputFile().some(); config.reporterSpecifications.push_back( CATCH_MOVE( *parsed ) ); // It would be enough to check this only once at the very end, but // there is not a place where we could call this check, so do it // every time it could fail. For valid inputs, this is still called // at most once. if (!hadOutputFile) { int n_reporters_without_file = 0; for (auto const& spec : config.reporterSpecifications) { if (spec.outputFile().none()) { n_reporters_without_file++; } } if (n_reporters_without_file > 1) { return ParserResult::runtimeError( "Only one reporter may have unspecified output file." ); } } return ParserResult::ok( ParseResultType::Matched ); };
179 Объявляет — auto const setShardCount = [&]( std::string const& shardCount ) { auto parsedCount = parseUInt( shardCount ); if ( !parsedCount ) { return ParserResult::runtimeError( "Could not parse '" + shardCount + "' as shard count" ); } if ( *parsedCount == 0 ) { return ParserResult::runtimeError( "Shard count must be positive" ); } config.shardCount = *parsedCount; return ParserResult::ok( ParseResultType::Matched ); };
193 Объявляет — auto const setShardIndex = [&](std::string const& shardIndex) { auto parsedIndex = parseUInt( shardIndex ); if ( !parsedIndex ) { return ParserResult::runtimeError( "Could not parse '" + shardIndex + "' as shard index" ); } config.shardIndex = *parsedIndex; return ParserResult::ok( ParseResultType::Matched ); };
203 Объявляет — auto cli = ExeName( config.processName ) | Help( config.showHelp ) | Opt( config.showSuccessfulTests ) ["-s"]["--success"] ( "include successful tests in output" ) | Opt( config.shouldDebugBreak ) ["-b"]["--break"] ( "break into debugger on failure" ) | Opt( config.noThrow ) ["-e"]["--nothrow"] ( "skip exception tests" ) | Opt( config.showInvisibles ) ["-i"]["--invisibles"] ( "show invisibles (tabs, newlines)" ) | Opt( config.defaultOutputFilename, "filename" ) ["-o"]["--out"] ( "default output filename" ) | Opt( accept_many, setReporter, "name[::key=value]*" ) ["-r"]["--reporter"] ( "reporter to use (defaults to console)" ) | Opt( config.name, "name" ) ["-n"]["--name"] ( "suite name" ) | Opt( [&]( bool ){ config.abortAfter = 1; } ) ["-a"]["--abort"] ( "abort at first failure" ) | Opt( [&]( int x ){ config.abortAfter = x; }, "no. failures" ) ["-x"]["--abortx"] ( "abort after x failures" ) | Opt( accept_many, setWarning, "warning name" ) ["-w"]["--warn"] ( "enable warnings" ) | Opt( [&]( bool flag ) { config.showDurations = flag ? ShowDurations::Always : ShowDurations::Never; }, "yes|no" ) ["-d"]["--durations"] ( "show test durations" ) | Opt( config.minDuration, "seconds" ) ["-D"]["--min-duration"] ( "show test durations for tests taking at least the given number of seconds" ) | Opt( loadTestNamesFromFile, "filename" ) ["-f"]["--input-file"] ( "load test names to run from a file" ) | Opt( config.filenamesAsTags ) ["-#"]["--filenames-as-tags"] ( "adds a tag for the filename" ) | Opt( config.sectionsToRun, "section name" ) ["-c"]["--section"] ( "specify section to run" ) | Opt( setVerbosity, "quiet|normal|high" ) ["-v"]["--verbosity"] ( "set output verbosity" ) | Opt( config.listTests ) ["--list-tests"] ( "list all/matching test cases" ) | Opt( config.listTags ) ["--list-tags"] ( "list all/matching tags" ) | Opt( config.listReporters ) ["--list-reporters"] ( "list all available reporters" ) | Opt( config.listListeners ) ["--list-listeners"] ( "list all listeners" ) | Opt( setTestOrder, "decl|lex|rand" ) ["--order"] ( "test case order (defaults to decl)" ) | Opt( setRngSeed, "'time'|'random-device'|number" ) ["--rng-seed"] ( "set a specific seed for random numbers" ) | Opt( setDefaultColourMode, "ansi|win32|none|default" ) ["--colour-mode"] ( "what color mode should be used as default" ) | Opt( config.libIdentify ) ["--libidentify"] ( "report name and version according to libidentify standard" ) | Opt( setWaitForKeypress, "never|start|exit|both" ) ["--wait-for-keypress"] ( "waits for a keypress before exiting" ) | Opt( config.skipBenchmarks) ["--skip-benchmarks"] ( "disable running benchmarks") | Opt( config.benchmarkSamples, "samples" ) ["--benchmark-samples"] ( "number of samples to collect (default: 100)" ) | Opt( config.benchmarkResamples, "resamples" ) ["--benchmark-resamples"] ( "number of resamples for the bootstrap (default: 100000)" ) | Opt( config.benchmarkConfidenceInterval, "confidence interval" ) ["--benchmark-confidence-interval"] ( "confidence interval for the bootstrap (between 0 and 1, default: 0.95)" ) | Opt( config.benchmarkNoAnalysis ) ["--benchmark-no-analysis"] ( "perform only measurements; do not perform any analysis" ) | Opt( config.benchmarkWarmupTime, "benchmarkWarmupTime" ) ["--benchmark-warmup-time"] ( "amount of time in milliseconds spent on warming up each test (default: 100)" ) | Opt( setShardCount, "shard count" ) ["--shard-count"] ( "split the tests to execute into this many groups" ) | Opt( setShardIndex, "shard index" ) ["--shard-index"] ( "index of the group of tests to execute (see --shard-count)" ) | Opt( config.allowZeroTests ) ["--allow-running-no-tests"] ( "Treat 'No tests run' as a success" ) | Opt( config.prematureExitGuardFilePath, "path" ) ["--premature-exit-guard-file"] ( "create a file before running tests and delete it during clean exit" ) | Arg( config.testsOrTags, "test name|pattern|tags" ) ( "which test or tests to use" );
314 Возвращает cli
```

<a id="sym-1783351"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 28 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0102( std::string const& warning )
```

Лямбда AST · строки 28–39

```
28 Захват лямбды — [&]
29 Если ( warning == "NoAssertions" )
30   Записывает в config.warnings значение static_cast<WarnAbout::What>(config.warnings | WarnAbout::NoAssertions)
31   Возвращает ParserResult::ok( ParseResultType::Matched )
32 Иначе
32   Если ( warning == "UnmatchedTestSpec" )
33     Записывает в config.warnings значение static_cast<WarnAbout::What>(config.warnings | WarnAbout::UnmatchedTestSpec)
34     Возвращает ParserResult::ok( ParseResultType::Matched )
37 Возвращает ParserResult ::runtimeError( "Unrecognised warning option: '" + warning + '\'' )
```

<a id="sym-1783352"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 40 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0202( std::string const& filename )
```

Лямбда AST · строки 40–60

```
40 Захват лямбды — [&]
41 Объявляет — std::ifstream f( filename.c_str() );
42 Если ( !f.is_open() )
43   Возвращает ParserResult::runtimeError( "Unable to load input file: '" + filename + '\'' )
45 Объявляет — std::string line;
46 Цикл с условием — while( std::getline( f, line ) )
47   Записывает в line значение trim(line)
48   Если ( !line.empty() && !startsWith( line, '#' ) )
49     Если ( !startsWith( line, '"' ) )
50       Записывает в line значение '"' + CATCH_MOVE(line) + '"'
51     Вызывает config.testsOrTags.push_back( line )
52     Вызывает config.testsOrTags.emplace_back( "," )
56 Если (!config.testsOrTags.empty())
57   Вызывает config.testsOrTags.erase( config.testsOrTags.end()-1 )
59 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783353"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 61 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0302( std::string const& order )
```

Лямбда AST · строки 61–71

```
61 Захват лямбды — [&]
62 Если ( startsWith( "declared", order ) )
63   Записывает в config.runOrder значение TestRunOrder::Declared
64 Иначе
64   Если ( startsWith( "lexical", order ) )
65     Записывает в config.runOrder значение TestRunOrder::LexicographicallySorted
66   Иначе
66     Если ( startsWith( "random", order ) )
67       Записывает в config.runOrder значение TestRunOrder::Randomized
68     Иначе
69       Возвращает ParserResult::runtimeError( "Unrecognised ordering: '" + order + '\'' )
70 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783354"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 72 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0402( std::string const& seed )
```

Лямбда AST · строки 72–89

```
72 Захват лямбды — [&]
73 Если ( seed == "time" )
74   Записывает в config.rngSeed значение generateRandomSeed(GenerateFrom::Time)
75   Возвращает ParserResult::ok(ParseResultType::Matched)
76 Иначе
76   Если (seed == "random-device")
77     Записывает в config.rngSeed значение generateRandomSeed(GenerateFrom::RandomDevice)
78     Возвращает ParserResult::ok(ParseResultType::Matched)
83 Объявляет — auto parsedSeed = parseUInt( seed, 0 );
84 Если ( !parsedSeed )
85   Возвращает ParserResult::runtimeError( "Could not parse '" + seed + "' as seed" )
87 Записывает в config.rngSeed значение *parsedSeed
88 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783355"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0502

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 90 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0502( std::string const& colourMode )
```

Лямбда AST · строки 90–106

```
90 Захват лямбды — [&]
91 Объявляет — Optional<ColourMode> maybeMode = Catch::Detail::stringToColourMode(toLower( colourMode ));
92 Если ( !maybeMode )
93   Возвращает ParserResult::runtimeError( "colour mode must be one of: default, ansi, win32, " "or none. '" + colourMode + "' is not recognised" )
98 Объявляет — auto mode = *maybeMode;
99 Если ( !isColourImplAvailable( mode ) )
100   Возвращает ParserResult::runtimeError( "colour mode '" + colourMode + "' is not supported in this binary" )
104 Записывает в config.defaultColourMode значение mode
105 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783356"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0602

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 107 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0602( std::string const& keypress )
```

Лямбда AST · строки 107–120

```
107 Захват лямбды — [&]
108 Объявляет — auto keypressLc = toLower( keypress );
109 Если (keypressLc == "never")
110   Записывает в config.waitForKeypress значение WaitForKeypress::Never
111 Иначе
111   Если ( keypressLc == "start" )
112     Записывает в config.waitForKeypress значение WaitForKeypress::BeforeStart
113   Иначе
113     Если ( keypressLc == "exit" )
114       Записывает в config.waitForKeypress значение WaitForKeypress::BeforeExit
115     Иначе
115       Если ( keypressLc == "both" )
116         Записывает в config.waitForKeypress значение WaitForKeypress::BeforeStartAndExit
117       Иначе
118         Возвращает ParserResult::runtimeError( "keypress argument must be one of: never, start, exit or both. '" + keypress + "' not recognised" )
119 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783357"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0702

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 121 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0702( std::string const& verbosity )
```

Лямбда AST · строки 121–132

```
121 Захват лямбды — [&]
122 Объявляет — auto lcVerbosity = toLower( verbosity );
123 Если ( lcVerbosity == "quiet" )
124   Записывает в config.verbosity значение Verbosity::Quiet
125 Иначе
125   Если ( lcVerbosity == "normal" )
126     Записывает в config.verbosity значение Verbosity::Normal
127   Иначе
127     Если ( lcVerbosity == "high" )
128       Записывает в config.verbosity значение Verbosity::High
129     Иначе
130       Возвращает ParserResult::runtimeError( "Unrecognised verbosity, '" + verbosity + '\'' )
131 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783358"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0802

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 133 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0802( std::string const& userReporterSpec )
```

Лямбда AST · строки 133–178

```
133 Захват лямбды — [&]
134 Если ( userReporterSpec.empty() )
135   Возвращает ParserResult::runtimeError( "Received empty reporter spec." )
138 Объявляет — Optional<ReporterSpec> parsed = parseReporterSpec( userReporterSpec );
140 Если ( !parsed )
141   Возвращает ParserResult::runtimeError( "Could not parse reporter spec '" + userReporterSpec + "'" )
146 Объявляет — auto const& reporterSpec = *parsed;
148 Объявляет — auto const& factories = getRegistryHub().getReporterRegistry().getFactories();
150 Объявляет — auto result = factories.find( reporterSpec.name() );
152 Если ( result == factories.end() )
153   Возвращает ParserResult::runtimeError( "Unrecognized reporter, '" + reporterSpec.name() + "'. Check available with --list-reporters" )
159 Объявляет — const bool hadOutputFile = reporterSpec.outputFile().some();
160 Вызывает config.reporterSpecifications.push_back( CATCH_MOVE( *parsed ) )
165 Если (!hadOutputFile)
166   Объявляет — int n_reporters_without_file = 0;
167   Перебор — for (auto const& spec : config.reporterSpecifications)
168     Если (spec.outputFile().none())
169       Операция — n_reporters_without_file++
172   Если (n_reporters_without_file > 1)
173     Возвращает ParserResult::runtimeError( "Only one reporter may have unspecified output file." )
177 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783359"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0902

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 179 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0902( std::string const& shardCount )
```

Лямбда AST · строки 179–191

```
179 Захват лямбды — [&]
180 Объявляет — auto parsedCount = parseUInt( shardCount );
181 Если ( !parsedCount )
182   Возвращает ParserResult::runtimeError( "Could not parse '" + shardCount + "' as shard count" )
185 Если ( *parsedCount == 0 )
186   Возвращает ParserResult::runtimeError( "Shard count must be positive" )
189 Записывает в config.shardCount значение *parsedCount
190 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783360"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0a02

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 193 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0a02(std::string const& shardIndex)
```

Лямбда AST · строки 193–201

```
193 Захват лямбды — [&]
194 Объявляет — auto parsedIndex = parseUInt( shardIndex );
195 Если ( !parsedIndex )
196   Возвращает ParserResult::runtimeError( "Could not parse '" + shardIndex + "' as shard index" )
199 Записывает в config.shardIndex значение *parsedIndex
200 Возвращает ParserResult::ok( ParseResultType::Matched )
```

<a id="sym-1783361"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0b02

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 227 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0b02( bool )
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [&]
227 Записывает в config.abortAfter значение 1
```

<a id="sym-1783362"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0c02

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 230 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0c02( int x )
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — [&]
230 Записывает в config.abortAfter значение x
```

<a id="sym-1783363"></a>

## Catch::makeCommandLineParser::__anond68cf7ca0d02

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.cpp, строка 236 · function

```
Catch::makeCommandLineParser::__anond68cf7ca0d02( bool flag )
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [&]
236 Записывает в config.showDurations значение flag ? ShowDurations::Always : ShowDurations::Never
```

<a id="sym-1783364"></a>

## Catch::makeCommandLineParser

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_commandline.hpp, строка 17 · prototype

```
Clara::Parser Catch::makeCommandLineParser(ConfigData & config)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783350)

<a id="sym-1783365"></a>

## Catch::ColourImpl::~ColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 32 · prototype

```
Catch::ColourImpl::~ColourImpl()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783366"></a>

## Catch::ColourImpl::guardColour

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 34 · function

```
ColourImpl::ColourGuard Catch::ColourImpl::guardColour(Colour::Code colourCode)
```

Возвращает результат ColourGuard с аргументами colourCode, this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–36

```
35 Возвращает ColourGuard(colourCode, this )
```

<a id="sym-1783367"></a>

## Catch::ColourImpl::ColourGuard::engageImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 38 · function

```
void Catch::ColourImpl::ColourGuard::engageImpl(std::ostream & stream)
```

Границы Ctags · строки 38–46

```
39 Вызывает assert( &stream == &m_colourImpl->m_stream->stream() && "Engaging colour guard for different stream than used by the " "parent colour implementation" )
42 Вызывает static_cast<void>( stream )
44 Записывает в m_engaged значение true
45 Вызывает m_colourImpl->use( m_code )
```

<a id="sym-1783368"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 48 · function

```
Catch::ColourImpl::ColourGuard::ColourGuard(Colour::Code code,ColourImpl const * colour)
```

Границы Ctags · строки 48–51

```
50 Пустое тело функции.
```

<a id="sym-1783369"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 52 · function

```
Catch::ColourImpl::ColourGuard::ColourGuard(ColourGuard && rhs)
```

Выполняет присваивание rhs.m_engaged из false. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 52–57

```
56 Записывает в rhs.m_engaged значение false
```

<a id="sym-1783370"></a>

## Catch::ColourImpl::ColourGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 59 · function

```
ColourImpl::ColourGuard & Catch::ColourImpl::ColourGuard::operator =(ColourGuard && rhs)
```

Границы Ctags · строки 59–66

```
60 Объявляет — using std::swap;
61 Вызывает swap( m_colourImpl, rhs.m_colourImpl )
62 Вызывает swap( m_code, rhs.m_code )
63 Вызывает swap( m_engaged, rhs.m_engaged )
65 Возвращает *this
```

<a id="sym-1783371"></a>

## Catch::ColourImpl::ColourGuard::~ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 67 · function

```
Catch::ColourImpl::ColourGuard::~ColourGuard()
```

Границы Ctags · строки 67–71

```
68 Если ( m_engaged )
69   Вызывает m_colourImpl->use( Colour::None )
```

<a id="sym-1783372"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 74 · function

```
ColourImpl::ColourGuard & Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

Границы Ctags · строки 74–77

```
75 Вызывает engageImpl( stream )
76 Возвращает *this
```

<a id="sym-1783373"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 80 · function

```
ColourImpl::ColourGuard && Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

Границы Ctags · строки 80–83

```
81 Вызывает engageImpl( stream )
82 Возвращает CATCH_MOVE(*this)
```

<a id="sym-1783374"></a>

## Catch::__anond46329890111::NoColourImpl::NoColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 90 · function

```
Catch::__anond46329890111::NoColourImpl::NoColourImpl(IStream * stream)
```

AST · строки 90–90

```
90 Инициализирует — : ColourImpl( stream )
90 Пустое тело функции.
```

<a id="sym-1783375"></a>

## Catch::__anond46329890111::NoColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 93 · function

```
void Catch::__anond46329890111::NoColourImpl::use(Colour::Code) const
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1783376"></a>

## Catch::__anond46329890211::Win32ColourImpl::Win32ColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 108 · function

```
Catch::__anond46329890211::Win32ColourImpl::Win32ColourImpl(IStream * stream)
```

AST · строки 108–115

```
108 Инициализирует — : ColourImpl(stream)
110 Объявляет — CONSOLE_SCREEN_BUFFER_INFO csbiInfo;
111 Вызывает GetConsoleScreenBufferInfo( GetStdHandle( STD_OUTPUT_HANDLE ), &csbiInfo )
113 Записывает в originalForegroundAttributes значение csbiInfo.wAttributes & ~( BACKGROUND_GREEN | BACKGROUND_RED | BACKGROUND_BLUE | BACKGROUND_INTENSITY )
114 Записывает в originalBackgroundAttributes значение csbiInfo.wAttributes & ~( FOREGROUND_GREEN | FOREGROUND_RED | FOREGROUND_BLUE | FOREGROUND_INTENSITY )
```

<a id="sym-1783377"></a>

## Catch::__anond46329890211::Win32ColourImpl::useImplementationForStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 117 · function

```
bool Catch::__anond46329890211::Win32ColourImpl::useImplementationForStream(IStream const & stream)
```

Возвращает результат stream.isConsole без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–122

```
121 Возвращает stream.isConsole()
```

<a id="sym-1783378"></a>

## Catch::__anond46329890211::Win32ColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 125 · function

```
void Catch::__anond46329890211::Win32ColourImpl::use(Colour::Code _colourCode) const
```

AST · строки 125–147

```
126 Выбор ветви — switch( _colourCode )
127   Ветка Colour::None
127     Возвращает setTextAttribute( originalForegroundAttributes )
128   Ветка Colour::White
128     Возвращает setTextAttribute( FOREGROUND_GREEN | FOREGROUND_RED | FOREGROUND_BLUE )
129   Ветка Colour::Red
129     Возвращает setTextAttribute( FOREGROUND_RED )
130   Ветка Colour::Green
130     Возвращает setTextAttribute( FOREGROUND_GREEN )
131   Ветка Colour::Blue
131     Возвращает setTextAttribute( FOREGROUND_BLUE )
132   Ветка Colour::Cyan
132     Возвращает setTextAttribute( FOREGROUND_BLUE | FOREGROUND_GREEN )
133   Ветка Colour::Yellow
133     Возвращает setTextAttribute( FOREGROUND_RED | FOREGROUND_GREEN )
134   Ветка Colour::Grey
134     Возвращает setTextAttribute( 0 )
136   Ветка Colour::LightGrey
136     Возвращает setTextAttribute( FOREGROUND_INTENSITY )
137   Ветка Colour::BrightRed
137     Возвращает setTextAttribute( FOREGROUND_INTENSITY | FOREGROUND_RED )
138   Ветка Colour::BrightGreen
138     Возвращает setTextAttribute( FOREGROUND_INTENSITY | FOREGROUND_GREEN )
139   Ветка Colour::BrightWhite
139     Возвращает setTextAttribute( FOREGROUND_INTENSITY | FOREGROUND_GREEN | FOREGROUND_RED | FOREGROUND_BLUE )
140   Ветка Colour::BrightYellow
140     Возвращает setTextAttribute( FOREGROUND_INTENSITY | FOREGROUND_RED | FOREGROUND_GREEN )
142   Ветка Colour::Bright
142     Вызывает CATCH_INTERNAL_ERROR( "not a colour" )
144   Ветка default
145     Вызывает CATCH_ERROR( "Unknown colour requested" )
```

<a id="sym-1783379"></a>

## Catch::__anond46329890211::Win32ColourImpl::setTextAttribute

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 149 · function

```
void Catch::__anond46329890211::Win32ColourImpl::setTextAttribute(WORD _textAttribute) const
```

AST · строки 149–153

```
150 Вызывает SetConsoleTextAttribute( GetStdHandle( STD_OUTPUT_HANDLE ), _textAttribute | originalBackgroundAttributes )
```

<a id="sym-1783380"></a>

## Catch::__anond46329890311::ANSIColourImpl::ANSIColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 178 · function

```
Catch::__anond46329890311::ANSIColourImpl::ANSIColourImpl(IStream * stream)
```

AST · строки 178–178

```
178 Инициализирует — : ColourImpl( stream )
178 Пустое тело функции.
```

<a id="sym-1783381"></a>

## Catch::__anond46329890311::ANSIColourImpl::useImplementationForStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 180 · function

```
bool Catch::__anond46329890311::ANSIColourImpl::useImplementationForStream(IStream const & stream)
```

AST · строки 180–200

```
188 Объявляет — bool useColour = stream.isConsole();
189 Ветка препроцессора — #if defined( CATCH_INTERNAL_HAS_ISATTY ) && \
192   Объявляет — ErrnoGuard _;
193   Записывает в useColour значение useColour && isatty( STDOUT_FILENO )
195 Ветка препроцессора — # if defined( CATCH_PLATFORM_MAC ) || defined( CATCH_PLATFORM_IPHONE )
196   Записывает в useColour значение useColour && !isDebuggerActive()
199 Возвращает useColour
```

<a id="sym-1783382"></a>

## Catch::__anond46329890311::ANSIColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 203 · function

```
void Catch::__anond46329890311::ANSIColourImpl::use(Colour::Code _colourCode) const
```

AST · строки 203–230

```
204 Объявляет — auto setColour = [&out = m_stream->stream()]( char const* escapeCode ) { // The escape sequence must be flushed to console, otherwise // if stdin and stderr are intermixed, we'd get accidentally
                // coloured output.
                out << '\033' << escapeCode << std::flush; };
211 Выбор ветви — switch( _colourCode )
212   Ветка Colour::None
213   Ветка Colour::White
213     Возвращает setColour( "[0m" )
214   Ветка Colour::Red
214     Возвращает setColour( "[0;31m" )
215   Ветка Colour::Green
215     Возвращает setColour( "[0;32m" )
216   Ветка Colour::Blue
216     Возвращает setColour( "[0;34m" )
217   Ветка Colour::Cyan
217     Возвращает setColour( "[0;36m" )
218   Ветка Colour::Yellow
218     Возвращает setColour( "[0;33m" )
219   Ветка Colour::Grey
219     Возвращает setColour( "[1;30m" )
221   Ветка Colour::LightGrey
221     Возвращает setColour( "[0;37m" )
222   Ветка Colour::BrightRed
222     Возвращает setColour( "[1;31m" )
223   Ветка Colour::BrightGreen
223     Возвращает setColour( "[1;32m" )
224   Ветка Colour::BrightWhite
224     Возвращает setColour( "[1;37m" )
225   Ветка Colour::BrightYellow
225     Возвращает setColour( "[1;33m" )
227   Ветка Colour::Bright
227     Вызывает CATCH_INTERNAL_ERROR( "not a colour" )
228   Ветка default
228     Вызывает CATCH_INTERNAL_ERROR( "Unknown colour requested" )
```

<a id="sym-1783383"></a>

## Catch::__anond46329890311::ANSIColourImpl::use::__anond46329890402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 205 · function

```
Catch::__anond46329890311::ANSIColourImpl::use::__anond46329890402( char const* escapeCode )
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — [&out = m_stream->stream()]
209 Операция — out << '\033' << escapeCode << std::flush
```

<a id="sym-1783384"></a>

## Catch::makeColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 238 · function

```
Detail::unique_ptr<ColourImpl> Catch::makeColourImpl(ColourMode colourSelection,IStream * stream)
```

AST · строки 238–265

```
240 Ветка препроцессора — #if defined( CATCH_CONFIG_COLOUR_WIN32 )
241   Если ( colourSelection == ColourMode::Win32 )
242     Возвращает Detail::make_unique<Win32ColourImpl>( stream )
245 Если ( colourSelection == ColourMode::ANSI )
246   Возвращает Detail::make_unique<ANSIColourImpl>( stream )
248 Если ( colourSelection == ColourMode::None )
249   Возвращает Detail::make_unique<NoColourImpl>( stream )
252 Если ( colourSelection == ColourMode::PlatformDefault)
253   Ветка препроцессора — #if defined( CATCH_CONFIG_COLOUR_WIN32 )
254     Если ( Win32ColourImpl::useImplementationForStream( *stream ) )
255       Возвращает Detail::make_unique<Win32ColourImpl>( stream )
258   Если ( ANSIColourImpl::useImplementationForStream( *stream ) )
259     Возвращает Detail::make_unique<ANSIColourImpl>( stream )
261   Возвращает Detail::make_unique<NoColourImpl>( stream )
264 Вызывает CATCH_ERROR( "Could not create colour impl for selection " << static_cast<int>(colourSelection) )
```

<a id="sym-1783385"></a>

## Catch::isColourImplAvailable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.cpp, строка 267 · function

```
bool Catch::isColourImplAvailable(ColourMode colourSelection)
```

AST · строки 267–279

```
268 Выбор ветви — switch ( colourSelection )
269   Ветка препроцессора — #if defined( CATCH_CONFIG_COLOUR_WIN32 )
270     Ветка ColourMode::Win32
272   Ветка ColourMode::ANSI
273   Ветка ColourMode::None
274   Ветка ColourMode::PlatformDefault
275     Возвращает true
276   Ветка default
277     Возвращает false
```

<a id="sym-1783386"></a>

## Catch::ColourImpl::ColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 65 · function

```
Catch::ColourImpl::ColourImpl(IStream * stream)
```

AST · строки 65–65

```
65 Инициализирует — : m_stream( stream )
65 Пустое тело функции.
```

<a id="sym-1783387"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 76 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(Colour::Code code,ColourImpl const * colour)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783368)

Комментарий исходника

```
! Does **not** engage the guard/start the colour
```

<a id="sym-1783388"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 79 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(ColourGuard const & rhs)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783389"></a>

## Catch::ColourImpl::ColourGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 80 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::operator =(ColourGuard const & rhs)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783390"></a>

## Catch::ColourImpl::ColourGuard::ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 82 · prototype

```
Catch::ColourImpl::ColourGuard::ColourGuard(ColourGuard && rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783369)

<a id="sym-1783391"></a>

## Catch::ColourImpl::ColourGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 83 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::operator =(ColourGuard && rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783370)

<a id="sym-1783392"></a>

## Catch::ColourImpl::ColourGuard::~ColourGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 86 · prototype

```
Catch::ColourImpl::ColourGuard::~ColourGuard()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783371)

Комментарий исходника

```
! Removes colour _if_ the guard was engaged
```

<a id="sym-1783393"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 93 · prototype

```
ColourGuard & Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783372)

Комментарий исходника

```
Explicitly engages colour for given stream.

The API based on operator<< should be preferred.
```

<a id="sym-1783394"></a>

## Catch::ColourImpl::ColourGuard::engage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 99 · prototype

```
ColourGuard && Catch::ColourImpl::ColourGuard::engage(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783373)

Комментарий исходника

```
Explicitly engages colour for given stream.

The API based on operator<< should be preferred.
```

<a id="sym-1783395"></a>

## Catch::ColourImpl::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 103 · function

```
std::ostream & Catch::ColourImpl::operator <<(std::ostream & lhs,ColourGuard & guard)
```

Границы Ctags · строки 103–107

```
105 Вызывает guard.engageImpl( lhs )
106 Возвращает lhs
```

<a id="sym-1783396"></a>

## Catch::ColourImpl::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 109 · function

```
std::ostream & Catch::ColourImpl::operator <<(std::ostream & lhs,ColourGuard && guard)
```

Границы Ctags · строки 109–113

```
111 Вызывает guard.engageImpl( lhs )
112 Возвращает lhs
```

<a id="sym-1783397"></a>

## Catch::ColourImpl::ColourGuard::engageImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 115 · prototype

```
void Catch::ColourImpl::ColourGuard::engageImpl(std::ostream & stream)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783367)

<a id="sym-1783398"></a>

## Catch::ColourImpl::~ColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 119 · prototype

```
Catch::ColourImpl::~ColourImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783399"></a>

## Catch::ColourImpl::guardColour

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 126 · prototype

```
ColourGuard Catch::ColourImpl::guardColour(Colour::Code colourCode)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783366)

Комментарий исходника

```
Creates a guard object for given colour and this colour impl

**Important:**
the guard starts disengaged, and has to be engaged explicitly.
```

<a id="sym-1783400"></a>

## Catch::ColourImpl::use

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 129 · prototype

```
void Catch::ColourImpl::use(Colour::Code colourCode) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783401"></a>

## Catch::makeColourImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 133 · prototype

```
Detail::unique_ptr<ColourImpl> Catch::makeColourImpl(ColourMode colourSelection,IStream * stream)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783384)

Комментарий исходника

```
! Provides ColourImpl based on global config and target compilation platform
```

<a id="sym-1783402"></a>

## Catch::isColourImplAvailable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_console_colour.hpp, строка 137 · prototype

```
bool Catch::isColourImplAvailable(ColourMode colourSelection)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783385)

Комментарий исходника

```
! Checks if specific colour impl has been compiled into the binary
```

<a id="sym-1783403"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_container_nonmembers.hpp, строка 42 · function

```
decltype(cont.empty ()) Catch::Detail::empty(Container const & cont)
```

Возвращает результат cont.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–44

```
43 Возвращает cont.empty()
```

<a id="sym-1783404"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_container_nonmembers.hpp, строка 46 · function

```
bool Catch::Detail::empty(const T (&)[N])
```

AST · строки 46–51

```
49 Операция — (void)N
50 Возвращает false
```

<a id="sym-1783405"></a>

## Catch::Detail::empty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_container_nonmembers.hpp, строка 53 · function

```
bool Catch::Detail::empty(std::initializer_list<T> list)
```

AST · строки 53–55

```
54 Возвращает list.size() > 0
```

<a id="sym-1783406"></a>

## Catch::Detail::size

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_container_nonmembers.hpp, строка 59 · function

```
decltype(cont.size ()) Catch::Detail::size(Container const & cont)
```

Возвращает результат cont.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает cont.size()
```

<a id="sym-1783407"></a>

## Catch::Detail::size

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_container_nonmembers.hpp, строка 63 · function

```
std::size_t Catch::Detail::size(const T (&)[N])
```

AST · строки 63–65

```
64 Возвращает N
```

<a id="sym-1783408"></a>

## Catch::getCurrentMutableContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.cpp, строка 15 · function

```
Context & Catch::getCurrentMutableContext()
```

Границы Ctags · строки 15–17

```
16 Возвращает Context::currentContext
```

<a id="sym-1783409"></a>

## Catch::sharedRng

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.cpp, строка 19 · function

```
SimplePcg32 & Catch::sharedRng()
```

Границы Ctags · строки 19–22

```
20 Объявляет — static SimplePcg32 s_rng;
21 Возвращает s_rng
```

<a id="sym-1783410"></a>

## Catch::Context::getResultCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 29 · function

```
IResultCapture * Catch::Context::getResultCapture() const
```

AST · строки 29–31

```
30 Возвращает m_resultCapture
```

<a id="sym-1783411"></a>

## Catch::Context::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 32 · function

```
IRunCapture * Catch::Context::getRunCapture() const
```

AST · строки 32–34

```
33 Возвращает m_runCapture
```

<a id="sym-1783412"></a>

## Catch::Context::getConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 35 · function

```
IConfig const * Catch::Context::getConfig() const
```

AST · строки 35–35

```
35 Возвращает m_config
```

<a id="sym-1783413"></a>

## Catch::Context::setResultCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 36 · function

```
void Catch::Context::setResultCapture(IResultCapture * resultCapture)
```

Выполняет присваивание m_resultCapture из resultCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–38

```
37 Записывает в m_resultCapture значение resultCapture
```

<a id="sym-1783414"></a>

## Catch::Context::setRunCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 39 · function

```
void Catch::Context::setRunCapture(IRunCapture * runCapture)
```

Выполняет присваивание m_runCapture из runCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в m_runCapture значение runCapture
```

<a id="sym-1783415"></a>

## Catch::Context::setConfig

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 43 · function

```
void Catch::Context::setConfig(IConfig const * config)
```

Выполняет присваивание m_config из config. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в m_config значение config
```

<a id="sym-1783416"></a>

## Catch::getCurrentMutableContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 46 · prototype

```
Context & Catch::getCurrentMutableContext()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783408)

<a id="sym-1783417"></a>

## Catch::getCurrentContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 48 · function

```
Context const & Catch::getCurrentContext()
```

Границы Ctags · строки 48–50

```
49 Возвращает Context::currentContext
```

<a id="sym-1783418"></a>

## Catch::sharedRng

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_context.hpp, строка 53 · prototype

```
SimplePcg32 & Catch::sharedRng()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783409)

<a id="sym-1783419"></a>

## Catch::writeToDebugConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debug_console.cpp, строка 23 · function

```
void Catch::writeToDebugConsole(std::string const & text)
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_CONFIG_ANDROID_LOGWRITE)
```

AST · строки 23–25

```
24 Вызывает __android_log_write( ANDROID_LOG_DEBUG, "Catch", text.c_str() )
```

<a id="sym-1783420"></a>

## Catch::writeToDebugConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debug_console.cpp, строка 31 · function

```
void Catch::writeToDebugConsole(std::string const & text)
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_CONFIG_ANDROID_LOGWRITE) → #elif defined(CATCH_PLATFORM_WINDOWS)
```

AST · строки 31–33

```
32 Вызывает ::OutputDebugStringA( text.c_str() )
```

<a id="sym-1783421"></a>

## Catch::writeToDebugConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debug_console.cpp, строка 39 · function

```
void Catch::writeToDebugConsole(std::string const & text)
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_CONFIG_ANDROID_LOGWRITE) → #elif defined(CATCH_PLATFORM_WINDOWS) → #else
```

AST · строки 39–42

```
41 Операция — Catch::cout() << text
```

<a id="sym-1783422"></a>

## Catch::writeToDebugConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debug_console.hpp, строка 14 · prototype

```
void Catch::writeToDebugConsole(std::string const & text)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779785) · [вариант 2](symbols-1780.md#sym-1779786) · [вариант 3](symbols-1780.md#sym-1779787) · [вариант 4](symbols-1784.md#sym-1783419) · [вариант 5](symbols-1784.md#sym-1783420) · [вариант 6](symbols-1784.md#sym-1783421)

<a id="sym-1783423"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 34 · function

```
bool Catch::isDebuggerActive()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_PLATFORM_MAC) || defined(CATCH_PLATFORM_IPHONE)
#ifdef __apple_build_version__
```

AST · строки 34–63

```
35 Объявляет — int mib[4];
36 Объявляет — struct kinfo_proc info;
37 Объявляет — std::size_t size;
42 Записывает в info.kp_proc.p_flag значение 0
47 Записывает в mib[0] значение CTL_KERN
48 Записывает в mib[1] значение KERN_PROC
49 Записывает в mib[2] значение KERN_PROC_PID
50 Записывает в mib[3] значение getpid()
54 Записывает в size значение sizeof(info)
55 Если ( sysctl(mib, sizeof(mib) / sizeof(*mib), &info, &size, nullptr, 0) != 0 )
56   Операция — Catch::cerr() << "\n** Call to sysctl failed - unable to determine if debugger is active **\n\n" << std::flush
57   Возвращает false
62 Возвращает ( (info.kp_proc.p_flag & P_TRACED) != 0 )
```

<a id="sym-1783424"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 84 · function

```
bool Catch::isDebuggerActive()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_PLATFORM_MAC) || defined(CATCH_PLATFORM_IPHONE) → #elif defined(CATCH_PLATFORM_LINUX) || defined(CATCH_PLATFORM_QNX)
```

AST · строки 84–100

```
87 Объявляет — ErrnoGuard guard;
88 Объявляет — std::ifstream in("/proc/self/status");
89 Цикл — for( std::string line; std::getline(in, line); )
90   Объявляет — static const int PREFIX_LEN = 11;
91   Если ( line.compare(0, PREFIX_LEN, "TracerPid:\t") == 0 )
95     Возвращает line.length() > PREFIX_LEN && line[PREFIX_LEN] != '0'
99 Возвращает false
```

<a id="sym-1783425"></a>

## IsDebuggerPresent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 103 · prototype

```
int __stdcall IsDebuggerPresent()
```

AST файла · строки 103–108

```
105 Вложенное определение — bool isDebuggerActive() {
```

<a id="sym-1783426"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 105 · function

```
bool Catch::isDebuggerActive()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_PLATFORM_MAC) || defined(CATCH_PLATFORM_IPHONE) → #elif defined(CATCH_PLATFORM_LINUX) || defined(CATCH_PLATFORM_QNX) → #elif defined(_MSC_VER)
```

AST · строки 105–107

```
106 Возвращает IsDebuggerPresent() != 0
```

<a id="sym-1783427"></a>

## IsDebuggerPresent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 110 · prototype

```
int __stdcall IsDebuggerPresent()
```

AST файла · строки 110–115

```
112 Вложенное определение — bool isDebuggerActive() {
```

<a id="sym-1783428"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 112 · function

```
bool Catch::isDebuggerActive()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_PLATFORM_MAC) || defined(CATCH_PLATFORM_IPHONE) → #elif defined(CATCH_PLATFORM_LINUX) || defined(CATCH_PLATFORM_QNX) → #elif defined(_MSC_VER) → #elif defined(__MINGW32__)
```

AST · строки 112–114

```
113 Возвращает IsDebuggerPresent() != 0
```

<a id="sym-1783429"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.cpp, строка 118 · function

```
bool Catch::isDebuggerActive()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined(CATCH_PLATFORM_MAC) || defined(CATCH_PLATFORM_IPHONE) → #elif defined(CATCH_PLATFORM_LINUX) || defined(CATCH_PLATFORM_QNX) → #elif defined(_MSC_VER) → #elif defined(__MINGW32__) → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–118

```
118 Возвращает false
```

<a id="sym-1783430"></a>

## Catch::isDebuggerActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.hpp, строка 14 · prototype

```
bool Catch::isDebuggerActive()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779788) · [вариант 2](symbols-1780.md#sym-1779789) · [вариант 3](symbols-1780.md#sym-1779791) · [вариант 4](symbols-1780.md#sym-1779793) · [вариант 5](symbols-1780.md#sym-1779794) · [вариант 6](symbols-1784.md#sym-1783423) · [вариант 7](symbols-1784.md#sym-1783424) · [вариант 8](symbols-1784.md#sym-1783426) · [вариант 9](symbols-1784.md#sym-1783428) · [вариант 10](symbols-1784.md#sym-1783429)

<a id="sym-1783431"></a>

## DebugBreak

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_debugger.hpp, строка 64 · prototype

```
void __stdcall DebugBreak()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783432"></a>

## Catch::ITransientExpression::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.cpp, строка 13 · function

```
void Catch::ITransientExpression::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 13–18

```
17 Операция — os << "Some class derived from ITransientExpression without overriding streamReconstructedExpression"
```

<a id="sym-1783433"></a>

## Catch::formatReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.cpp, строка 20 · function

```
void Catch::formatReconstructedExpression(std::ostream & os,std::string const & lhs,StringRef op,std::string const & rhs)
```

AST · строки 20–27

```
21 Если ( lhs.size() + rhs.size() < 40 && lhs.find('\n') == std::string::npos && rhs.find('\n') == std::string::npos )
24   Операция — os << lhs << ' ' << op << ' ' << rhs
25 Иначе
26   Операция — os << lhs << '\n' << op << '\n' << rhs
```

<a id="sym-1783434"></a>

## Catch::ITransientExpression::~ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 171 · prototype

```
Catch::ITransientExpression::~ITransientExpression()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783435"></a>

## Catch::ITransientExpression::isBinaryExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 174 · function

```
bool Catch::ITransientExpression::isBinaryExpression() const
```

AST · строки 174–174

```
174 Возвращает m_isBinaryExpression
```

<a id="sym-1783436"></a>

## Catch::ITransientExpression::getResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 175 · function

```
bool Catch::ITransientExpression::getResult() const
```

AST · строки 175–175

```
175 Возвращает m_result
```

<a id="sym-1783437"></a>

## Catch::ITransientExpression::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 177 · prototype

```
void Catch::ITransientExpression::streamReconstructedExpression(std::ostream & os) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783432)

Комментарий исходника

```
! This function **has** to be overridden by the derived class.
```

<a id="sym-1783438"></a>

## Catch::ITransientExpression::ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 179 · function

```
Catch::ITransientExpression::ITransientExpression(bool isBinaryExpression,bool result)
```

AST · строки 179–182

```
180 Инициализирует — : m_isBinaryExpression( isBinaryExpression ), m_result( result )
182 Пустое тело функции.
```

<a id="sym-1783439"></a>

## Catch::ITransientExpression::ITransientExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 184 · prototype

```
Catch::ITransientExpression::ITransientExpression(ITransientExpression const &)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783440"></a>

## Catch::ITransientExpression::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 185 · prototype

```
ITransientExpression & Catch::ITransientExpression::operator =(ITransientExpression const &)
```

Явное объявление · строки 185–185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1783441"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 187 · function

```
std::ostream & Catch::operator <<(std::ostream & out,ITransientExpression const & expr)
```

Границы Ctags · строки 187–190

```
188 Вызывает expr.streamReconstructedExpression(out)
189 Возвращает out
```

<a id="sym-1783442"></a>

## Catch::formatReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 193 · prototype

```
void Catch::formatReconstructedExpression(std::ostream & os,std::string const & lhs,StringRef op,std::string const & rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783433)

<a id="sym-1783443"></a>

## Catch::BinaryExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 201 · function

```
void Catch::BinaryExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 201–204

```
202 Вызывает formatReconstructedExpression ( os, Catch::Detail::stringify( m_lhs ), m_op, Catch::Detail::stringify( m_rhs ) )
```

<a id="sym-1783444"></a>

## Catch::BinaryExpr::BinaryExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 207 · function

```
Catch::BinaryExpr::BinaryExpr(bool comparisonResult,LhsT lhs,StringRef op,RhsT rhs)
```

AST · строки 207–212

```
208 Инициализирует — : ITransientExpression{ true, comparisonResult }, m_lhs( lhs ), m_op( op ), m_rhs( rhs )
212 Пустое тело функции.
```

<a id="sym-1783445"></a>

## Catch::BinaryExpr::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 215 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator &&(T) const
```

AST · строки 215–219

```
216 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783446"></a>

## Catch::BinaryExpr::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 222 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator ||(T) const
```

AST · строки 222–226

```
223 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783447"></a>

## Catch::BinaryExpr::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 229 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator ==(T) const
```

AST · строки 229–233

```
230 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783448"></a>

## Catch::BinaryExpr::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 236 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator !=(T) const
```

AST · строки 236–240

```
237 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783449"></a>

## Catch::BinaryExpr::operator >

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 243 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator >(T) const
```

AST · строки 243–247

```
244 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783450"></a>

## Catch::BinaryExpr::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 250 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator <(T) const
```

AST · строки 250–254

```
251 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783451"></a>

## Catch::BinaryExpr::operator >=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 257 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator >=(T) const
```

AST · строки 257–261

```
258 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783452"></a>

## Catch::BinaryExpr::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 264 · function

```
BinaryExpr<LhsT,RhsT const &> const Catch::BinaryExpr::operator <=(T) const
```

AST · строки 264–268

```
265 Операция — static_assert(always_false<T>::value, "chained comparisons are not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783453"></a>

## Catch::UnaryExpr::streamReconstructedExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 275 · function

```
void Catch::UnaryExpr::streamReconstructedExpression(std::ostream & os) const
```

AST · строки 275–277

```
276 Операция — os << Catch::Detail::stringify( m_lhs )
```

<a id="sym-1783454"></a>

## Catch::UnaryExpr::UnaryExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 280 · function

```
Catch::UnaryExpr::UnaryExpr(LhsT lhs)
```

AST · строки 280–283

```
281 Инициализирует — : ITransientExpression{ false, static_cast<bool>(lhs) }, m_lhs( lhs )
283 Пустое тело функции.
```

<a id="sym-1783455"></a>

## Catch::ExprLhs::ExprLhs

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 291 · function

```
Catch::ExprLhs::ExprLhs(LhsT lhs)
```

AST · строки 291–291

```
291 Инициализирует — : m_lhs( lhs )
291 Пустое тело функции.
```

<a id="sym-1783456"></a>

## Catch::operator &&

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 423 · function

```
BinaryExpr<LhsT,RhsT const &> Catch::operator &&(ExprLhs &&,RhsT &&)
```

AST · строки 423–427

```
424 Операция — static_assert(always_false<RhsT>::value, "operator&& is not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783457"></a>

## Catch::operator ||

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 430 · function

```
BinaryExpr<LhsT,RhsT const &> Catch::operator ||(ExprLhs &&,RhsT &&)
```

AST · строки 430–434

```
431 Операция — static_assert(always_false<RhsT>::value, "operator|| is not supported inside assertions, " "wrap the expression inside parentheses, or decompose it");
```

<a id="sym-1783458"></a>

## Catch::ExprLhs::makeUnaryExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 436 · function

```
UnaryExpr<LhsT> Catch::ExprLhs::makeUnaryExpr() const
```

AST · строки 436–438

```
437 Возвращает UnaryExpr<LhsT>{ m_lhs }
```

<a id="sym-1783459"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 445 · function

```
ExprLhs<T const &> Catch::operator <=(Decomposer &&,T && lhs)
```

AST · строки 445–447

```
446 Возвращает ExprLhs<const T&>{ lhs }
```

<a id="sym-1783460"></a>

## Catch::operator <=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_decomposer.hpp, строка 451 · function

```
ExprLhs<T> Catch::operator <=(Decomposer &&,T value)
```

AST · строки 451–453

```
452 Возвращает ExprLhs<T>{ value }
```

<a id="sym-1783461"></a>

## Catch::throw_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.cpp, строка 17 · function

```
void Catch::throw_exception(std::exception const & e)
```

AST · строки 17–21

```
18 Операция — Catch::cerr() << "Catch will terminate because it needed to throw an exception.\n" << "The message was: " << e.what() << '\n'
20 Вызывает std::terminate()
```

<a id="sym-1783462"></a>

## Catch::throw_logic_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.cpp, строка 25 · function

```
void Catch::throw_logic_error(std::string const & msg)
```

AST · строки 25–27

```
26 Вызывает throw_exception(std::logic_error(msg))
```

<a id="sym-1783463"></a>

## Catch::throw_domain_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.cpp, строка 30 · function

```
void Catch::throw_domain_error(std::string const & msg)
```

AST · строки 30–32

```
31 Вызывает throw_exception(std::domain_error(msg))
```

<a id="sym-1783464"></a>

## Catch::throw_runtime_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.cpp, строка 35 · function

```
void Catch::throw_runtime_error(std::string const & msg)
```

AST · строки 35–37

```
36 Вызывает throw_exception(std::runtime_error(msg))
```

<a id="sym-1783465"></a>

## Catch::throw_exception

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.hpp, строка 21 · function

```
void Catch::throw_exception(Ex const & e)
```

AST · строки 21–23

```
22 Выбрасывает исключение — throw e;
```

<a id="sym-1783466"></a>

## Catch::throw_logic_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.hpp, строка 30 · prototype

```
void Catch::throw_logic_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783462)

<a id="sym-1783467"></a>

## Catch::throw_domain_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.hpp, строка 32 · prototype

```
void Catch::throw_domain_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783463)

<a id="sym-1783468"></a>

## Catch::throw_runtime_error

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enforce.hpp, строка 34 · prototype

```
void Catch::throw_runtime_error(std::string const & msg)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783464)

<a id="sym-1783469"></a>

## Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 15 · prototype

```
Catch::IMutableEnumValuesRegistry::~IMutableEnumValuesRegistry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783470"></a>

## Catch::Detail::__anon04d701ff0111::extractInstanceName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 22 · function

```
StringRef Catch::Detail::__anon04d701ff0111::extractInstanceName(StringRef enumInstance)
```

AST · строки 22–29

```
24 Объявляет — size_t name_start = enumInstance.size();
25 Цикл с условием — while (name_start > 0 && enumInstance[name_start - 1] != ':')
26   Операция — --name_start
28 Возвращает enumInstance.substr(name_start, enumInstance.size() - name_start)
```

<a id="sym-1783471"></a>

## Catch::Detail::parseEnums

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 32 · function

```
std::vector<StringRef> Catch::Detail::parseEnums(StringRef enums)
```

AST · строки 32–40

```
33 Объявляет — auto enumValues = splitStringRef( enums, ',' );
34 Объявляет — std::vector<StringRef> parsed;
35 Вызывает parsed.reserve( enumValues.size() )
36 Перебор — for( auto const& enumValue : enumValues )
37   Вызывает parsed.push_back(trim(extractInstanceName(enumValue)))
39 Возвращает parsed
```

<a id="sym-1783472"></a>

## Catch::Detail::EnumInfo::~EnumInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 42 · prototype

```
Catch::Detail::EnumInfo::~EnumInfo()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783473"></a>

## Catch::Detail::EnumInfo::lookup

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 44 · function

```
StringRef Catch::Detail::EnumInfo::lookup(int value) const
```

AST · строки 44–50

```
45 Перебор — for( auto const& valueToName : m_values )
46   Если ( valueToName.first == value )
47     Возвращает valueToName.second
49 Возвращает "{** unexpected enum value **}"_sr
```

<a id="sym-1783474"></a>

## Catch::Detail::makeEnumInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 52 · function

```
Catch::Detail::unique_ptr<EnumInfo> Catch::Detail::makeEnumInfo(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

AST · строки 52–64

```
53 Объявляет — auto enumInfo = Catch::Detail::make_unique<EnumInfo>();
54 Записывает в enumInfo->m_name значение enumName
55 Вызывает enumInfo->m_values.reserve( values.size() )
57 Объявляет — const auto valueNames = Catch::Detail::parseEnums( allValueNames );
58 Вызывает assert( valueNames.size() == values.size() )
59 Объявляет — std::size_t i = 0;
60 Перебор — for( auto value : values )
61   Вызывает enumInfo->m_values.emplace_back(value, valueNames[i++])
63 Возвращает enumInfo
```

<a id="sym-1783475"></a>

## Catch::Detail::EnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.cpp, строка 66 · function

```
EnumInfo const & Catch::Detail::EnumValuesRegistry::registerEnum(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

Границы Ctags · строки 66–69

```
67 Вызывает m_enumInfos.push_back(makeEnumInfo(enumName, allValueNames, values))
68 Возвращает *m_enumInfos.back()
```

<a id="sym-1783476"></a>

## Catch::Detail::makeEnumInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.hpp, строка 21 · prototype

```
Catch::Detail::unique_ptr<EnumInfo> Catch::Detail::makeEnumInfo(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783474)

<a id="sym-1783477"></a>

## Catch::Detail::EnumValuesRegistry::registerEnum

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.hpp, строка 27 · prototype

```
EnumInfo const & Catch::Detail::EnumValuesRegistry::registerEnum(StringRef enumName,StringRef allValueNames,std::vector<int> const & values)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783475)

<a id="sym-1783478"></a>

## Catch::Detail::parseEnums

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_enum_values_registry.hpp, строка 30 · prototype

```
std::vector<StringRef> Catch::Detail::parseEnums(StringRef enums)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783471)

<a id="sym-1783479"></a>

## Catch::ErrnoGuard::ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_errno_guard.cpp, строка 14 · function

```
Catch::ErrnoGuard::ErrnoGuard()
```

AST · строки 14–14

```
14 Инициализирует — :m_oldErrno(errno)
14 Пустое тело функции.
```

<a id="sym-1783480"></a>

## Catch::ErrnoGuard::~ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_errno_guard.cpp, строка 15 · function

```
Catch::ErrnoGuard::~ErrnoGuard()
```

Выполняет присваивание errno из m_oldErrno. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–15

```
15 Записывает в errno значение m_oldErrno
```

<a id="sym-1783481"></a>

## Catch::ErrnoGuard::ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_errno_guard.hpp, строка 19 · prototype

```
Catch::ErrnoGuard::ErrnoGuard()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783479)

<a id="sym-1783482"></a>

## Catch::ErrnoGuard::~ErrnoGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_errno_guard.hpp, строка 20 · prototype

```
Catch::ErrnoGuard::~ErrnoGuard()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783480)

<a id="sym-1783483"></a>

## Catch::__anon64578bb30111::tryTranslators

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.cpp, строка 20 · function

```
std::string Catch::__anon64578bb30111::tryTranslators(std::vector<Detail::unique_ptr<IExceptionTranslator const>> const & translators)
```

AST · строки 20–29

```
23 Если ( translators.empty() )
24   Вызывает std::rethrow_exception( std::current_exception() )
25 Иначе
26   Возвращает translators[0]->translate( translators.begin() + 1, translators.end() )
```

<a id="sym-1783484"></a>

## Catch::ExceptionTranslatorRegistry::~ExceptionTranslatorRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.cpp, строка 34 · prototype

```
Catch::ExceptionTranslatorRegistry::~ExceptionTranslatorRegistry()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783485"></a>

## Catch::ExceptionTranslatorRegistry::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.cpp, строка 36 · function

```
void Catch::ExceptionTranslatorRegistry::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

AST · строки 36–38

```
37 Вызывает m_translators.push_back( CATCH_MOVE( translator ) )
```

<a id="sym-1783486"></a>

## Catch::ExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.cpp, строка 41 · function

```
std::string Catch::ExceptionTranslatorRegistry::translateActiveException() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(CATCH_CONFIG_DISABLE_EXCEPTIONS)
```

AST · строки 41–79

```
50 Если ( std::current_exception() == nullptr )
51   Возвращает "Non C++ exception. Possibly a CLR exception."
56 Защищённый блок — try
57   Возвращает tryTranslators(m_translators)
61   Обработчик исключения — catch( TestFailureException& )
62     Возвращает "{ nested assertion failed }"
64   Обработчик исключения — catch( TestSkipException& )
65     Возвращает "{ nested SKIP() called }"
67   Обработчик исключения — catch( std::exception const& ex )
68     Возвращает ex.what()
70   Обработчик исключения — catch( std::string const& msg )
71     Возвращает msg
73   Обработчик исключения — catch( const char* msg )
74     Возвращает msg
76   Обработчик исключения — catch(...)
77     Возвращает "Unknown exception"
```

<a id="sym-1783487"></a>

## Catch::ExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.cpp, строка 82 · function

```
std::string Catch::ExceptionTranslatorRegistry::translateActiveException() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined(CATCH_CONFIG_DISABLE_EXCEPTIONS) → #else // ^^ Exceptions are enabled // Exceptions are disabled vv
```

Передаёт управление CATCH_INTERNAL_ERROR с аргументами "Attempted to translate active exception under CATCH_CONFIG_DISABLE_EXCEPTIONS!". Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает CATCH_INTERNAL_ERROR("Attempted to translate active exception under CATCH_CONFIG_DISABLE_EXCEPTIONS!")
```

<a id="sym-1783488"></a>

## Catch::ExceptionTranslatorRegistry::registerTranslator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.hpp, строка 21 · prototype

```
void Catch::ExceptionTranslatorRegistry::registerTranslator(Detail::unique_ptr<IExceptionTranslator> && translator)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783485)

<a id="sym-1783489"></a>

## Catch::ExceptionTranslatorRegistry::translateActiveException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_exception_translator_registry.hpp, строка 22 · prototype

```
std::string Catch::ExceptionTranslatorRegistry::translateActiveException() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779813) · [вариант 2](symbols-1780.md#sym-1779814) · [вариант 3](symbols-1784.md#sym-1783486) · [вариант 4](symbols-1784.md#sym-1783487)

<a id="sym-1783490"></a>

## Catch::FatalConditionHandler::engage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 44 · function

```
void Catch::FatalConditionHandler::engage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_WINDOWS_SEH ) && !defined( CATCH_CONFIG_POSIX_SIGNALS )
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1783491"></a>

## Catch::FatalConditionHandler::disengage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 45 · function

```
void Catch::FatalConditionHandler::disengage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_WINDOWS_SEH ) && !defined( CATCH_CONFIG_POSIX_SIGNALS )
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1783492"></a>

## Catch::FatalConditionHandler::FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 46 · prototype

```
Catch::FatalConditionHandler::FatalConditionHandler()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783493"></a>

## Catch::FatalConditionHandler::~FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 47 · prototype

```
Catch::FatalConditionHandler::~FatalConditionHandler()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783494"></a>

## __anon6114772e0111::reportFatal

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 61 · function

```
void __anon6114772e0111::reportFatal(char const * const message)
```

AST · строки 61–63

```
62 Вызывает Catch::getCurrentContext().getResultCapture()->handleFatalErrorCondition( message )
```

<a id="sym-1783495"></a>

## Catch::topLevelExceptionFilter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 95 · function

```
LONG CALLBACK Catch::topLevelExceptionFilter(PEXCEPTION_POINTERS ExceptionInfo)
```

AST · строки 95–108

```
96 Перебор — for (auto const& def : signalDefs)
97   Если (ExceptionInfo->ExceptionRecord->ExceptionCode == def.id)
98     Вызывает reportFatal(def.name)
102 Если (previousTopLevelExceptionFilter)
103   Возвращает previousTopLevelExceptionFilter(ExceptionInfo)
107 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1783496"></a>

## Catch::FatalConditionHandler::FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 112 · function

```
Catch::FatalConditionHandler::FatalConditionHandler()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_WINDOWS_SEH )
```

AST · строки 112–121

```
113 Объявляет — ULONG guaranteeSize = static_cast<ULONG>(minStackSizeForErrors);
114 Если (!SetThreadStackGuarantee(&guaranteeSize))
117   Операция — Catch::cerr() << "Failed to reserve piece of stack." << " Stack overflows will not be reported successfully."
```

<a id="sym-1783497"></a>

## Catch::FatalConditionHandler::~FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 125 · prototype

```
Catch::FatalConditionHandler::~FatalConditionHandler()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783498"></a>

## Catch::FatalConditionHandler::engage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 128 · function

```
void Catch::FatalConditionHandler::engage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_WINDOWS_SEH )
```

AST · строки 128–131

```
130 Записывает в previousTopLevelExceptionFilter значение SetUnhandledExceptionFilter(topLevelExceptionFilter)
```

<a id="sym-1783499"></a>

## Catch::FatalConditionHandler::disengage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 133 · function

```
void Catch::FatalConditionHandler::disengage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_WINDOWS_SEH )
```

AST · строки 133–140

```
134 Если (SetUnhandledExceptionFilter(previousTopLevelExceptionFilter) != topLevelExceptionFilter)
135   Операция — Catch::cerr() << "Unexpected SEH unhandled exception filter on disengage." << " The filter was restored, but might be rolled back unexpectedly."
139 Записывает в previousTopLevelExceptionFilter значение nullptr
```

<a id="sym-1783500"></a>

## Catch::restorePreviousSignalHandlers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 179 · function

```
void Catch::restorePreviousSignalHandlers()
```

AST · строки 179–189

```
184 Цикл — for (std::size_t i = 0; i < sizeof(signalDefs) / sizeof(SignalDefs); ++i)
185   Вызывает sigaction(signalDefs[i].id, &oldSigActions[i], nullptr)
188 Вызывает sigaltstack(&oldSigStack, nullptr)
```

<a id="sym-1783501"></a>

## Catch::handleSignal

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 191 · function

```
void Catch::handleSignal(int sig)
```

AST · строки 191–205

```
192 Объявляет — char const * name = "<unknown signal>";
193 Перебор — for (auto const& def : signalDefs)
194   Если (sig == def.id)
195     Записывает в name значение def.name
196     Выходит из ближайшего цикла или switch — break;
202 Вызывает restorePreviousSignalHandlers()
203 Вызывает reportFatal( name )
204 Вызывает raise( sig )
```

<a id="sym-1783502"></a>

## Catch::FatalConditionHandler::FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 207 · function

```
Catch::FatalConditionHandler::FatalConditionHandler()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_POSIX_SIGNALS )
```

AST · строки 207–213

```
208 Вызывает assert(!altStackMem && "Cannot initialize POSIX signal handler when one already exists")
209 Если (altStackSize == 0)
210   Записывает в altStackSize значение std::max(static_cast<size_t>(SIGSTKSZ), minStackSizeForErrors)
212 Записывает в altStackMem значение new char[altStackSize]()
```

<a id="sym-1783503"></a>

## Catch::FatalConditionHandler::~FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 215 · function

```
Catch::FatalConditionHandler::~FatalConditionHandler()
```

AST · строки 215–220

```
216 Операция — delete[] altStackMem
219 Записывает в altStackMem значение nullptr
```

<a id="sym-1783504"></a>

## Catch::FatalConditionHandler::engage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 222 · function

```
void Catch::FatalConditionHandler::engage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_POSIX_SIGNALS )
```

AST · строки 222–235

```
223 Объявляет — stack_t sigStack;
224 Записывает в sigStack.ss_sp значение altStackMem
225 Записывает в sigStack.ss_size значение altStackSize
226 Записывает в sigStack.ss_flags значение 0
227 Вызывает sigaltstack(&sigStack, &oldSigStack)
228 Объявляет — struct sigaction sa = { };
230 Записывает в sa.sa_handler значение handleSignal
231 Записывает в sa.sa_flags значение SA_ONSTACK
232 Цикл — for (std::size_t i = 0; i < sizeof(signalDefs)/sizeof(SignalDefs); ++i)
233   Вызывает sigaction(signalDefs[i].id, &sa, &oldSigActions[i])
```

<a id="sym-1783505"></a>

## Catch::FatalConditionHandler::disengage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.cpp, строка 242 · function

```
void Catch::FatalConditionHandler::disengage_platform()
```

Внешние ветви препроцессора по исходному тексту

```
#if defined( CATCH_CONFIG_POSIX_SIGNALS )
```

Передаёт управление restorePreviousSignalHandlers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–244

```
243 Вызывает restorePreviousSignalHandlers()
```

<a id="sym-1783506"></a>

## Catch::FatalConditionHandler::engage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 31 · prototype

```
void Catch::FatalConditionHandler::engage_platform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779815) · [вариант 2](symbols-1780.md#sym-1779823) · [вариант 3](symbols-1780.md#sym-1779829) · [вариант 4](symbols-1784.md#sym-1783490) · [вариант 5](symbols-1784.md#sym-1783498) · [вариант 6](symbols-1784.md#sym-1783504)

Комментарий исходника

```
Install/disengage implementation for specific platform.
Should be if-defed to work on current platform, can assume
engage-disengage 1:1 pairing.
```

<a id="sym-1783507"></a>

## Catch::FatalConditionHandler::disengage_platform

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 32 · prototype

```
void Catch::FatalConditionHandler::disengage_platform()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779816) · [вариант 2](symbols-1780.md#sym-1779824) · [вариант 3](symbols-1780.md#sym-1779830) · [вариант 4](symbols-1784.md#sym-1783491) · [вариант 5](symbols-1784.md#sym-1783499) · [вариант 6](symbols-1784.md#sym-1783505)

Употребления имени в той же области · [строка 9976](symbols-1782.md#sym-1781517) · [строка 47](symbols-1784.md#sym-1783511)

<a id="sym-1783508"></a>

## Catch::FatalConditionHandler::FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 35 · prototype

```
Catch::FatalConditionHandler::FatalConditionHandler()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779821) · [вариант 2](symbols-1780.md#sym-1779827) · [вариант 3](symbols-1784.md#sym-1783496) · [вариант 4](symbols-1784.md#sym-1783502)

Комментарий исходника

```
Should also have platform-specific implementations as needed
```

<a id="sym-1783509"></a>

## Catch::FatalConditionHandler::~FatalConditionHandler

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 36 · prototype

```
Catch::FatalConditionHandler::~FatalConditionHandler()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783503)

<a id="sym-1783510"></a>

## Catch::FatalConditionHandler::engage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 38 · function

```
void Catch::FatalConditionHandler::engage()
```

AST · строки 38–42

```
39 Вызывает assert(!m_started && "Handler cannot be installed twice.")
40 Записывает в m_started значение true
41 Вызывает engage_platform()
```

<a id="sym-1783511"></a>

## Catch::FatalConditionHandler::disengage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 44 · function

```
void Catch::FatalConditionHandler::disengage()
```

AST · строки 44–48

```
45 Вызывает assert(m_started && "Handler cannot be uninstalled without being installed first")
46 Записывает в m_started значение false
47 Вызывает disengage_platform()
```

<a id="sym-1783512"></a>

## Catch::FatalConditionHandlerGuard::FatalConditionHandlerGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 55 · function

```
Catch::FatalConditionHandlerGuard::FatalConditionHandlerGuard(FatalConditionHandler * handler)
```

AST · строки 55–58

```
55 Инициализирует — : m_handler(handler)
57 Вызывает m_handler->engage()
```

<a id="sym-1783513"></a>

## Catch::FatalConditionHandlerGuard::~FatalConditionHandlerGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_fatal_condition_handler.hpp, строка 59 · function

```
Catch::FatalConditionHandlerGuard::~FatalConditionHandlerGuard()
```

Передаёт управление m_handler->disengage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–61

```
60 Вызывает m_handler->disengage()
```

<a id="sym-1783514"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.cpp, строка 16 · function

```
uint32_t Catch::Detail::convertToBits(float f)
```

AST · строки 16–21

```
17 Операция — static_assert(sizeof(float) == sizeof(uint32_t), "Important ULP matcher assumption violated");
18 Объявляет — uint32_t i;
19 Вызывает std::memcpy(&i, &f, sizeof(f))
20 Возвращает i
```

<a id="sym-1783515"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.cpp, строка 23 · function

```
uint64_t Catch::Detail::convertToBits(double d)
```

AST · строки 23–28

```
24 Операция — static_assert(sizeof(double) == sizeof(uint64_t), "Important ULP matcher assumption violated");
25 Объявляет — uint64_t i;
26 Вызывает std::memcpy(&i, &d, sizeof(d))
27 Возвращает i
```

<a id="sym-1783516"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.cpp, строка 34 · function

```
bool Catch::Detail::directCompare(float lhs,float rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 34–34

```
34 Возвращает lhs == rhs
```

<a id="sym-1783517"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.cpp, строка 35 · function

```
bool Catch::Detail::directCompare(double lhs,double rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 35–35

```
35 Возвращает lhs == rhs
```

<a id="sym-1783518"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.hpp, строка 22 · prototype

```
uint32_t Catch::Detail::convertToBits(float f)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783514)

<a id="sym-1783519"></a>

## Catch::Detail::convertToBits

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.hpp, строка 23 · prototype

```
uint64_t Catch::Detail::convertToBits(double d)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783515)

<a id="sym-1783520"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.hpp, строка 27 · prototype

```
bool Catch::Detail::directCompare(float lhs,float rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783516)

Комментарий исходника

```
Used when we know we want == comparison of two doubles
to centralize warning suppression
```

<a id="sym-1783521"></a>

## Catch::Detail::directCompare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.hpp, строка 28 · prototype

```
bool Catch::Detail::directCompare(double lhs,double rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783517)

<a id="sym-1783522"></a>

## Catch::ulpDistance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_floating_point_helpers.hpp, строка 60 · function

```
uint64_t Catch::ulpDistance(FP lhs,FP rhs)
```

AST · строки 60–99

```
61 Вызывает assert( std::numeric_limits<FP>::is_iec559 && "ulpDistance assumes IEEE-754 format for floating point types" )
63 Вызывает assert( !Catch::isnan( lhs ) && "Distance between NaN and number is not meaningful" )
65 Вызывает assert( !Catch::isnan( rhs ) && "Distance between NaN and number is not meaningful" )
70 Если ( lhs == rhs )
70   Возвращает 0
73 Объявляет — static constexpr FP positive_zero{};
76 Если ( lhs == positive_zero )
76   Записывает в lhs значение positive_zero
77 Если ( rhs == positive_zero )
77   Записывает в rhs значение positive_zero
81 Если ( std::signbit( lhs ) != std::signbit( rhs ) )
82   Возвращает ulpDistance( std::abs( lhs ), positive_zero ) + ulpDistance( std::abs( rhs ), positive_zero )
89 Объявляет — uint64_t lc = Detail::convertToBits( lhs );
90 Объявляет — uint64_t rc = Detail::convertToBits( rhs );
94 Если ( lc < rc )
95   Вызывает std::swap( lc, rc )
98 Возвращает lc - rc
```

<a id="sym-1783523"></a>

## Catch::Detail::getEnv

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_getenv.cpp, строка 20 · function

```
char const * Catch::Detail::getEnv(char const *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 20–20

```
20 Возвращает nullptr
```

<a id="sym-1783524"></a>

## Catch::Detail::getEnv

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_getenv.hpp, строка 15 · prototype

```
char const * Catch::Detail::getEnv(char const * varName)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783523)

Комментарий исходника

```
! Wrapper over `std::getenv` that compiles on UWP (and always returns nullptr there)
```

<a id="sym-1783525"></a>

## Catch::Detail::find_sentinel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 22 · function

```
ForwardIter Catch::Detail::find_sentinel(ForwardIter start,Sentinel sentinel,T const & value,Comparator cmp)
```

AST · строки 22–31

```
26 Цикл с условием — while ( start != sentinel )
27   Если ( cmp( *start, value ) )
27     Выходит из ближайшего цикла или switch — break;
28   Операция — ++start
30 Возвращает start
```

<a id="sym-1783526"></a>

## Catch::Detail::count_sentinel

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 38 · function

```
std::ptrdiff_t Catch::Detail::count_sentinel(ForwardIter start,Sentinel sentinel,T const & value,Comparator cmp)
```

AST · строки 38–48

```
42 Объявляет — std::ptrdiff_t count = 0;
43 Цикл с условием — while ( start != sentinel )
44   Если ( cmp( *start, value ) )
44     Операция — ++count
45   Операция — ++start
47 Возвращает count
```

<a id="sym-1783527"></a>

## Catch::Detail::sentinel_distance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 54 · function

```
std::enable_if_t<!std::is_same<ForwardIter,Sentinel>::value,std::ptrdiff_t> Catch::Detail::sentinel_distance(ForwardIter iter,const Sentinel sentinel)
```

AST · строки 54–61

```
55 Объявляет — std::ptrdiff_t dist = 0;
56 Цикл с условием — while ( iter != sentinel )
57   Операция — ++iter
58   Операция — ++dist
60 Возвращает dist
```

<a id="sym-1783528"></a>

## Catch::Detail::sentinel_distance

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 64 · function

```
std::ptrdiff_t Catch::Detail::sentinel_distance(ForwardIter first,ForwardIter last)
```

Возвращает результат std::distance с аргументами  first, last . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает std::distance( first, last )
```

<a id="sym-1783529"></a>

## Catch::Detail::check_element_counts

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 74 · function

```
bool Catch::Detail::check_element_counts(ForwardIter1 first_1,const Sentinel1 end_1,ForwardIter2 first_2,const Sentinel2 end_2,Comparator cmp)
```

AST · строки 74–101

```
79 Объявляет — auto cursor = first_1;
80 Цикл с условием — while ( cursor != end_1 )
81   Если ( find_sentinel( first_1, cursor, *cursor, cmp ) == cursor )
84     Объявляет — const auto count_in_range_2 = count_sentinel( first_2, end_2, *cursor, cmp );
88     Если ( count_in_range_2 == 0 )
88       Возвращает false
90     Объявляет — const auto count_in_range_1 = count_sentinel( cursor, end_1, *cursor, cmp );
92     Если ( count_in_range_1 != count_in_range_2 )
93       Возвращает false
97   Операция — ++cursor
100 Возвращает true
```

<a id="sym-1783530"></a>

## Catch::Detail::is_permutation

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_is_permutation.hpp, строка 108 · function

```
bool Catch::Detail::is_permutation(ForwardIter1 first_1,const Sentinel1 end_1,ForwardIter2 first_2,const Sentinel2 end_2,Comparator cmp)
```

AST · строки 108–136

```
116 Цикл с условием — while (first_1 != end_1 && first_2 != end_2 && cmp(*first_1, *first_2))
117   Операция — ++first_1
118   Операция — ++first_2
122 Если (first_1 == end_1 || first_2 == end_2)
123   Возвращает first_1 == end_1 && first_2 == end_2
127 Объявляет — auto dist_1 = sentinel_distance( first_1, end_1 );
128 Объявляет — auto dist_2 = sentinel_distance( first_2, end_2 );
130 Если (dist_1 != dist_2)
130   Возвращает false
135 Возвращает check_element_counts( first_1, end_1, first_2, end_2, cmp )
```

<a id="sym-1783531"></a>

## Catch::Catch::IStream::~IStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 20 · prototype

```
Catch::Catch::IStream::~IStream()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783532"></a>

## Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::StreamBufImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 30 · function

```
Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::StreamBufImpl()
```

AST · строки 30–32

```
31 Вызывает setp( data, data + sizeof(data) )
```

<a id="sym-1783533"></a>

## Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::~StreamBufImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 34 · function

```
Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::~StreamBufImpl()
```

Передаёт управление StreamBufImpl::sync без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–36

```
35 Вызывает StreamBufImpl::sync()
```

<a id="sym-1783534"></a>

## Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::overflow

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 39 · function

```
int Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::overflow(int c)
```

AST · строки 39–49

```
40 Вызывает sync()
42 Если ( c != EOF )
43   Если ( pbase() == epptr() )
44     Вызывает m_writer( std::string( 1, static_cast<char>( c ) ) )
45   Иначе
46     Вызывает sputc( static_cast<char>( c ) )
48 Возвращает 0
```

<a id="sym-1783535"></a>

## Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::sync

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 51 · function

```
int Catch::Detail::__anoncd5e2ff80111::StreamBufImpl::sync()
```

AST · строки 51–57

```
52 Если ( pbase() != pptr() )
53   Вызывает m_writer( std::string( pbase(), static_cast<std::string::size_type>( pptr() - pbase() ) ) )
54   Вызывает setp( pbase(), epptr() )
56 Возвращает 0
```

<a id="sym-1783536"></a>

## Catch::Detail::__anoncd5e2ff80111::OutputDebugWriter::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 64 · function

```
void Catch::Detail::__anoncd5e2ff80111::OutputDebugWriter::operator ()(std::string const & str)
```

AST · строки 64–68

```
65 Если ( !str.empty() )
66   Вызывает writeToDebugConsole( str )
```

<a id="sym-1783537"></a>

## Catch::Detail::__anoncd5e2ff80111::FileStream::FileStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 76 · function

```
Catch::Detail::__anoncd5e2ff80111::FileStream::FileStream(std::string const & filename)
```

AST · строки 76–80

```
77 Вызывает m_ofs.open( filename.c_str() )
78 Вызывает CATCH_ENFORCE( !m_ofs.fail(), "Unable to open file: '" << filename << '\'' )
79 Операция — m_ofs << std::unitbuf
```

<a id="sym-1783538"></a>

## Catch::Detail::__anoncd5e2ff80111::FileStream::stream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 82 · function

```
std::ostream & Catch::Detail::__anoncd5e2ff80111::FileStream::stream()
```

Границы Ctags · строки 82–84

```
83 Возвращает m_ofs
```

<a id="sym-1783539"></a>

## Catch::Detail::__anoncd5e2ff80111::CoutStream::CoutStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 94 · function

```
Catch::Detail::__anoncd5e2ff80111::CoutStream::CoutStream()
```

AST · строки 94–94

```
94 Инициализирует — : m_os( Catch::cout().rdbuf() )
94 Пустое тело функции.
```

<a id="sym-1783540"></a>

## Catch::Detail::__anoncd5e2ff80111::CoutStream::stream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 97 · function

```
std::ostream & Catch::Detail::__anoncd5e2ff80111::CoutStream::stream()
```

Границы Ctags · строки 97–97

```
97 Возвращает m_os
```

<a id="sym-1783541"></a>

## Catch::Detail::__anoncd5e2ff80111::CoutStream::isConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 98 · function

```
bool Catch::Detail::__anoncd5e2ff80111::CoutStream::isConsole() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–98

```
98 Возвращает true
```

<a id="sym-1783542"></a>

## Catch::Detail::__anoncd5e2ff80111::CerrStream::CerrStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 107 · function

```
Catch::Detail::__anoncd5e2ff80111::CerrStream::CerrStream()
```

AST · строки 107–107

```
107 Инициализирует — : m_os( Catch::cerr().rdbuf() )
107 Пустое тело функции.
```

<a id="sym-1783543"></a>

## Catch::Detail::__anoncd5e2ff80111::CerrStream::stream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 110 · function

```
std::ostream & Catch::Detail::__anoncd5e2ff80111::CerrStream::stream()
```

Границы Ctags · строки 110–110

```
110 Возвращает m_os
```

<a id="sym-1783544"></a>

## Catch::Detail::__anoncd5e2ff80111::CerrStream::isConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 111 · function

```
bool Catch::Detail::__anoncd5e2ff80111::CerrStream::isConsole() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-1783545"></a>

## Catch::Detail::__anoncd5e2ff80111::DebugOutStream::DebugOutStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 120 · function

```
Catch::Detail::__anoncd5e2ff80111::DebugOutStream::DebugOutStream()
```

AST · строки 120–123

```
121 Инициализирует — : m_streamBuf( Detail::make_unique<StreamBufImpl<OutputDebugWriter>>() ), m_os( m_streamBuf.get() )
123 Пустое тело функции.
```

<a id="sym-1783546"></a>

## Catch::Detail::__anoncd5e2ff80111::DebugOutStream::stream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 126 · function

```
std::ostream & Catch::Detail::__anoncd5e2ff80111::DebugOutStream::stream()
```

Границы Ctags · строки 126–126

```
126 Возвращает m_os
```

<a id="sym-1783547"></a>

## Catch::makeStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.cpp, строка 134 · function

```
Detail::unique_ptr<IStream> Catch::makeStream(std::string const & filename)
```

AST · строки 134–150

```
135 Если ( filename.empty() || filename == "-" )
136   Возвращает Detail::make_unique<Detail::CoutStream>()
138 Если ( filename[0] == '%' )
139   Если ( filename == "%debug" )
140     Возвращает Detail::make_unique<Detail::DebugOutStream>()
141   Иначе
141     Если ( filename == "%stderr" )
142       Возвращает Detail::make_unique<Detail::CerrStream>()
143     Иначе
143       Если ( filename == "%stdout" )
144         Возвращает Detail::make_unique<Detail::CoutStream>()
145       Иначе
146         Вызывает CATCH_ERROR( "Unrecognised stream: '" << filename << '\'' )
149 Возвращает Detail::make_unique<Detail::FileStream>( filename )
```

<a id="sym-1783548"></a>

## Catch::IStream::~IStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.hpp, строка 21 · prototype

```
Catch::IStream::~IStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783549"></a>

## Catch::IStream::stream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.hpp, строка 22 · prototype

```
std::ostream & Catch::IStream::stream()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783550"></a>

## Catch::IStream::isConsole

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.hpp, строка 34 · function

```
bool Catch::IStream::isConsole() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1783551"></a>

## Catch::makeStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_istream.hpp, строка 48 · prototype

```
Detail::unique_ptr<IStream> Catch::makeStream(std::string const & filename)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783547)

Комментарий исходника

```
Creates a stream wrapper that writes to specific file.

Also recognizes 4 special filenames
* `-` for stdout
* `%stdout` for stdout
* `%stderr` for stderr
* `%debug` for platform specific debugging output

\throws if passed an unrecognized %-prefixed stream
```

<a id="sym-1783552"></a>

## Catch::__anone90b629a0111::needsEscape

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 15 · function

```
bool Catch::__anone90b629a0111::needsEscape(char c)
```

AST · строки 15–18

```
16 Возвращает c == '"' || c == '\\' || c == '\b' || c == '\f' || c == '\n' || c == '\r' || c == '\t'
```

<a id="sym-1783553"></a>

## Catch::__anone90b629a0111::makeEscapeStringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 20 · function

```
Catch::StringRef Catch::__anone90b629a0111::makeEscapeStringRef(char c)
```

AST · строки 20–37

```
21 Если ( c == '"' )
22   Возвращает "\\\""_sr
23 Иначе
23   Если ( c == '\\' )
24     Возвращает "\\\\"_sr
25   Иначе
25     Если ( c == '\b' )
26       Возвращает "\\b"_sr
27     Иначе
27       Если ( c == '\f' )
28         Возвращает "\\f"_sr
29       Иначе
29         Если ( c == '\n' )
30           Возвращает "\\n"_sr
31         Иначе
31           Если ( c == '\r' )
32             Возвращает "\\r"_sr
33           Иначе
33             Если ( c == '\t' )
34               Возвращает "\\t"_sr
36 Вызывает Catch::Detail::Unreachable()
```

<a id="sym-1783554"></a>

## Catch::JsonUtils::indent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 40 · function

```
void Catch::JsonUtils::indent(std::ostream & os,std::uint64_t level)
```

AST · строки 40–44

```
41 Цикл — for ( std::uint64_t i = 0; i < level; ++i )
42   Операция — os << "  "
```

<a id="sym-1783555"></a>

## Catch::JsonUtils::appendCommaNewline

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 45 · function

```
void Catch::JsonUtils::appendCommaNewline(std::ostream & os,bool & should_comma,std::uint64_t level)
```

AST · строки 45–52

```
48 Если ( should_comma )
48   Операция — os << ','
49 Записывает в should_comma значение true
50 Операция — os << '\n'
51 Вызывает indent( os, level )
```

<a id="sym-1783556"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 54 · function

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os)
```

AST · строки 54–55

```
54 Инициализирует — : JsonObjectWriter{ os, 0 }
55 Пустое тело функции.
```

<a id="sym-1783557"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 57 · function

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os,std::uint64_t indent_level)
```

AST · строки 57–61

```
58 Инициализирует — : m_os{ os }, m_indent_level{ indent_level }
60 Операция — m_os << '{'
```

<a id="sym-1783558"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 62 · function

```
Catch::JsonObjectWriter::JsonObjectWriter(JsonObjectWriter && source)
```

AST · строки 62–68

```
62 Инициализирует — : m_os{ source.m_os }, m_indent_level{ source.m_indent_level }, m_should_comma{ source.m_should_comma }, m_active{ source.m_active }
67 Записывает в source.m_active значение false
```

<a id="sym-1783559"></a>

## Catch::JsonObjectWriter::~JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 70 · function

```
Catch::JsonObjectWriter::~JsonObjectWriter()
```

AST · строки 70–76

```
71 Если ( !m_active )
71   Завершает вызов без значения
73 Операция — m_os << '\n'
74 Вызывает JsonUtils::indent( m_os, m_indent_level )
75 Операция — m_os << '}'
```

<a id="sym-1783560"></a>

## Catch::JsonObjectWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 78 · function

```
JsonValueWriter Catch::JsonObjectWriter::write(StringRef key)
```

AST · строки 78–84

```
79 Вызывает JsonUtils::appendCommaNewline( m_os, m_should_comma, m_indent_level + 1 )
82 Операция — m_os << '"' << key << "\": "
83 Возвращает JsonValueWriter{ m_os, m_indent_level + 1 }
```

<a id="sym-1783561"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 86 · function

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os)
```

AST · строки 86–87

```
86 Инициализирует — : JsonArrayWriter{ os, 0 }
87 Пустое тело функции.
```

<a id="sym-1783562"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 88 · function

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os,std::uint64_t indent_level)
```

AST · строки 88–92

```
89 Инициализирует — : m_os{ os }, m_indent_level{ indent_level }
91 Операция — m_os << '['
```

<a id="sym-1783563"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 93 · function

```
Catch::JsonArrayWriter::JsonArrayWriter(JsonArrayWriter && source)
```

AST · строки 93–99

```
93 Инициализирует — : m_os{ source.m_os }, m_indent_level{ source.m_indent_level }, m_should_comma{ source.m_should_comma }, m_active{ source.m_active }
98 Записывает в source.m_active значение false
```

<a id="sym-1783564"></a>

## Catch::JsonArrayWriter::~JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 100 · function

```
Catch::JsonArrayWriter::~JsonArrayWriter()
```

AST · строки 100–106

```
101 Если ( !m_active )
101   Завершает вызов без значения
103 Операция — m_os << '\n'
104 Вызывает JsonUtils::indent( m_os, m_indent_level )
105 Операция — m_os << ']'
```

<a id="sym-1783565"></a>

## Catch::JsonArrayWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 108 · function

```
JsonObjectWriter Catch::JsonArrayWriter::writeObject()
```

AST · строки 108–112

```
109 Вызывает JsonUtils::appendCommaNewline( m_os, m_should_comma, m_indent_level + 1 )
111 Возвращает JsonObjectWriter{ m_os, m_indent_level + 1 }
```

<a id="sym-1783566"></a>

## Catch::JsonArrayWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 114 · function

```
JsonArrayWriter Catch::JsonArrayWriter::writeArray()
```

AST · строки 114–118

```
115 Вызывает JsonUtils::appendCommaNewline( m_os, m_should_comma, m_indent_level + 1 )
117 Возвращает JsonArrayWriter{ m_os, m_indent_level + 1 }
```

<a id="sym-1783567"></a>

## Catch::JsonArrayWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 120 · function

```
JsonArrayWriter & Catch::JsonArrayWriter::write(bool value)
```

Возвращает результат writeImpl с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–122

```
121 Возвращает writeImpl( value )
```

<a id="sym-1783568"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 124 · function

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os)
```

AST · строки 124–125

```
124 Инициализирует — : JsonValueWriter{ os, 0 }
125 Пустое тело функции.
```

<a id="sym-1783569"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 127 · function

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os,std::uint64_t indent_level)
```

AST · строки 127–129

```
128 Инициализирует — : m_os{ os }, m_indent_level{ indent_level }
129 Пустое тело функции.
```

<a id="sym-1783570"></a>

## Catch::JsonValueWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 131 · function

```
JsonObjectWriter Catch::JsonValueWriter::writeObject()
```

AST · строки 131–133

```
132 Возвращает JsonObjectWriter{ m_os, m_indent_level }
```

<a id="sym-1783571"></a>

## Catch::JsonValueWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 135 · function

```
JsonArrayWriter Catch::JsonValueWriter::writeArray()
```

AST · строки 135–137

```
136 Возвращает JsonArrayWriter{ m_os, m_indent_level }
```

<a id="sym-1783572"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 139 · function

```
void Catch::JsonValueWriter::write(Catch::StringRef value)
```

Передаёт управление writeImpl с аргументами  value, true . Сам вызов записан как отдельная инструкция.

AST · строки 139–141

```
140 Вызывает writeImpl( value, true )
```

<a id="sym-1783573"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 143 · function

```
void Catch::JsonValueWriter::write(bool value)
```

Передаёт управление writeImpl с аргументами  value ? "true"_sr : "false"_sr, false . Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает writeImpl( value ? "true"_sr : "false"_sr, false )
```

<a id="sym-1783574"></a>

## Catch::JsonValueWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.cpp, строка 147 · function

```
void Catch::JsonValueWriter::writeImpl(Catch::StringRef value,bool quote)
```

AST · строки 147–163

```
148 Если ( quote )
148   Операция — m_os << '"'
149 Объявляет — size_t current_start = 0;
150 Цикл — for ( size_t i = 0; i < value.size(); ++i )
151   Если ( needsEscape( value[i] ) )
152     Если ( current_start < i )
153       Операция — m_os << value.substr( current_start, i - current_start )
155     Операция — m_os << makeEscapeStringRef( value[i] )
156     Записывает в current_start значение i + 1
159 Если ( current_start < value.size() )
160   Операция — m_os << value.substr( current_start, value.size() - current_start )
162 Если ( quote )
162   Операция — m_os << '"'
```

<a id="sym-1783575"></a>

## Catch::JsonUtils::indent

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 22 · prototype

```
void Catch::JsonUtils::indent(std::ostream & os,std::uint64_t level)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783554)

<a id="sym-1783576"></a>

## Catch::JsonUtils::appendCommaNewline

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 23 · prototype

```
void Catch::JsonUtils::appendCommaNewline(std::ostream & os,bool & should_comma,std::uint64_t level)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783555)

<a id="sym-1783577"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 30 · prototype

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783568)

<a id="sym-1783578"></a>

## Catch::JsonValueWriter::JsonValueWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 31 · prototype

```
Catch::JsonValueWriter::JsonValueWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783569)

<a id="sym-1783579"></a>

## Catch::JsonValueWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 33 · prototype

```
JsonObjectWriter Catch::JsonValueWriter::writeObject()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783570)

<a id="sym-1783580"></a>

## Catch::JsonValueWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 34 · prototype

```
JsonArrayWriter Catch::JsonValueWriter::writeArray()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783571)

<a id="sym-1783581"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 37 · function

```
void Catch::JsonValueWriter::write(T const & value)
```

Передаёт управление writeImpl с аргументами  value, !std::is_arithmetic<T>::value . Сам вызов записан как отдельная инструкция.

AST · строки 37–39

```
38 Вызывает writeImpl( value, !std::is_arithmetic<T>::value )
```

<a id="sym-1783582"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 40 · prototype

```
void Catch::JsonValueWriter::write(StringRef value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1783583"></a>

## Catch::JsonValueWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 41 · prototype

```
void Catch::JsonValueWriter::write(bool value)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783573)

<a id="sym-1783584"></a>

## Catch::JsonValueWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 44 · prototype

```
void Catch::JsonValueWriter::writeImpl(StringRef value,bool quote)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 4837](symbols-1780.md#sym-1779873) · [строка 4841](symbols-1780.md#sym-1779874) · [строка 10324](symbols-1782.md#sym-1781542) · [строка 140](symbols-1784.md#sym-1783572)

<a id="sym-1783585"></a>

## Catch::JsonValueWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 53 · function

```
void Catch::JsonValueWriter::writeImpl(T const & value,bool quote_value)
```

AST · строки 53–56

```
54 Операция — m_sstream << value
55 Вызывает writeImpl( m_sstream.str(), quote_value )
```

<a id="sym-1783586"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 65 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783556)

<a id="sym-1783587"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 66 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783557)

<a id="sym-1783588"></a>

## Catch::JsonObjectWriter::JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 68 · prototype

```
Catch::JsonObjectWriter::JsonObjectWriter(JsonObjectWriter && source)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783558)

<a id="sym-1783589"></a>

## Catch::JsonObjectWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 69 · prototype

```
JsonObjectWriter & Catch::JsonObjectWriter::operator =(JsonObjectWriter && source)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783590"></a>

## Catch::JsonObjectWriter::~JsonObjectWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 71 · prototype

```
Catch::JsonObjectWriter::~JsonObjectWriter()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783559)

<a id="sym-1783591"></a>

## Catch::JsonObjectWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 73 · prototype

```
JsonValueWriter Catch::JsonObjectWriter::write(StringRef key)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783560)

<a id="sym-1783592"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 84 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783561)

<a id="sym-1783593"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 85 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(std::ostream & os,std::uint64_t indent_level)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783562)

<a id="sym-1783594"></a>

## Catch::JsonArrayWriter::JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 87 · prototype

```
Catch::JsonArrayWriter::JsonArrayWriter(JsonArrayWriter && source)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783563)

<a id="sym-1783595"></a>

## Catch::JsonArrayWriter::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 88 · prototype

```
JsonArrayWriter & Catch::JsonArrayWriter::operator =(JsonArrayWriter && source)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783596"></a>

## Catch::JsonArrayWriter::~JsonArrayWriter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 90 · prototype

```
Catch::JsonArrayWriter::~JsonArrayWriter()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783564)

<a id="sym-1783597"></a>

## Catch::JsonArrayWriter::writeObject

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 92 · prototype

```
JsonObjectWriter Catch::JsonArrayWriter::writeObject()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783565)

<a id="sym-1783598"></a>

## Catch::JsonArrayWriter::writeArray

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 93 · prototype

```
JsonArrayWriter Catch::JsonArrayWriter::writeArray()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783566)

<a id="sym-1783599"></a>

## Catch::JsonArrayWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 96 · function

```
JsonArrayWriter & Catch::JsonArrayWriter::write(T const & value)
```

Возвращает результат writeImpl с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–98

```
97 Возвращает writeImpl( value )
```

<a id="sym-1783600"></a>

## Catch::JsonArrayWriter::write

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 100 · prototype

```
JsonArrayWriter & Catch::JsonArrayWriter::write(bool value)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783567)

<a id="sym-1783601"></a>

## Catch::JsonArrayWriter::writeImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_jsonwriter.hpp, строка 104 · function

```
JsonArrayWriter & Catch::JsonArrayWriter::writeImpl(T const & value)
```

Границы Ctags · строки 104–110

```
105 Вызывает JsonUtils::appendCommaNewline( m_os, m_should_comma, m_indent_level + 1 )
107 Вызывает JsonValueWriter{ m_os }.write( value )
109 Возвращает *this
```

<a id="sym-1783602"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_lazy_expr.cpp, строка 14 · function

```
std::ostream & Catch::operator <<(std::ostream & os,LazyExpression const & lazyExpr)
```

AST · строки 14–27

```
15 Если (lazyExpr.m_isNegated)
16   Операция — os << '!'
18 Если (lazyExpr)
19   Если (lazyExpr.m_isNegated && lazyExpr.m_transientExpression->isBinaryExpression())
20     Операция — os << '(' << *lazyExpr.m_transientExpression << ')'
21   Иначе
22     Операция — os << *lazyExpr.m_transientExpression
23 Иначе
24   Операция — os << "{** error - unchecked empty expression requested **}"
26 Возвращает os
```

<a id="sym-1783603"></a>

## Catch::LazyExpression::LazyExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_lazy_expr.hpp, строка 25 · function

```
Catch::LazyExpression::LazyExpression(bool isNegated)
```

AST · строки 25–27

```
25 Инициализирует — : m_isNegated(isNegated)
27 Пустое тело функции.
```

<a id="sym-1783604"></a>

## Catch::LazyExpression::LazyExpression

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_lazy_expr.hpp, строка 28 · prototype

```
Catch::LazyExpression::LazyExpression(LazyExpression const & other)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783605"></a>

## Catch::LazyExpression::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_lazy_expr.hpp, строка 29 · prototype

```
LazyExpression & Catch::LazyExpression::operator =(LazyExpression const &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783606"></a>

## Catch::LazyExpression::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_lazy_expr.hpp, строка 31 · function

```
Catch::LazyExpression::operator bool() const
```

Результат определяет оператор != для левого операнда m_transientExpression и правого операнда nullptr.

Границы Ctags · строки 31–33

```
32 Возвращает m_transientExpression != nullptr
```

<a id="sym-1783607"></a>

## Catch::LeakDetector::LeakDetector

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_leak_detector.cpp, строка 18 · function

```
Catch::LeakDetector::LeakDetector()
```

AST · строки 18–27

```
19 Объявляет — int flag = _CrtSetDbgFlag(_CRTDBG_REPORT_FLAG);
20 Обновляет flag операцией |= с _CRTDBG_LEAK_CHECK_DF
21 Обновляет flag операцией |= с _CRTDBG_ALLOC_MEM_DF
22 Вызывает _CrtSetDbgFlag(flag)
23 Вызывает _CrtSetReportMode(_CRT_WARN, _CRTDBG_MODE_FILE | _CRTDBG_MODE_DEBUG)
24 Вызывает _CrtSetReportFile(_CRT_WARN, _CRTDBG_FILE_STDERR)
26 Вызывает _CrtSetBreakAlloc(-1)
```

<a id="sym-1783608"></a>

## Catch::LeakDetector::LeakDetector

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_leak_detector.cpp, строка 32 · prototype

```
Catch::LeakDetector::LeakDetector()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783609"></a>

## Catch::LeakDetector::~LeakDetector

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_leak_detector.cpp, строка 36 · function

```
Catch::LeakDetector::~LeakDetector()
```

Передаёт управление Catch::cleanUp без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 36–38

```
37 Вызывает Catch::cleanUp()
```

<a id="sym-1783610"></a>

## Catch::LeakDetector::LeakDetector

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_leak_detector.hpp, строка 14 · prototype

```
Catch::LeakDetector::LeakDetector()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783607)

<a id="sym-1783611"></a>

## Catch::LeakDetector::~LeakDetector

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_leak_detector.hpp, строка 15 · prototype

```
Catch::LeakDetector::~LeakDetector()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783609)

<a id="sym-1783612"></a>

## Catch::__anoncee3ffdf0111::listTests

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 23 · function

```
void Catch::__anoncee3ffdf0111::listTests(IEventListener & reporter,IConfig const & config)
```

AST · строки 23–27

```
24 Объявляет — auto const& testSpec = config.testSpec();
25 Объявляет — auto matchedTestCases = filterTests(getAllTestCasesSorted(config), testSpec, config);
26 Вызывает reporter.listTests(matchedTestCases)
```

<a id="sym-1783613"></a>

## Catch::__anoncee3ffdf0111::listTags

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 29 · function

```
void Catch::__anoncee3ffdf0111::listTags(IEventListener & reporter,IConfig const & config)
```

AST · строки 29–49

```
30 Объявляет — auto const& testSpec = config.testSpec();
31 Объявляет — std::vector<TestCaseHandle> matchedTestCases = filterTests(getAllTestCasesSorted(config), testSpec, config);
33 Объявляет — std::map<StringRef, TagInfo, Detail::CaseInsensitiveLess> tagCounts;
34 Перебор — for (auto const& testCase : matchedTestCases)
35   Перебор — for (auto const& tagName : testCase.getTestCaseInfo().tags)
36     Объявляет — auto it = tagCounts.find(tagName.original);
37     Если (it == tagCounts.end())
38       Записывает в it значение tagCounts.insert(std::make_pair(tagName.original, TagInfo())).first
39     Вызывает it->second.add(tagName.original)
43 Объявляет — std::vector<TagInfo> infos;
43 Вызывает infos.reserve(tagCounts.size())
44 Перебор — for (auto& tagc : tagCounts)
45   Вызывает infos.push_back(CATCH_MOVE(tagc.second))
48 Вызывает reporter.listTags(infos)
```

<a id="sym-1783614"></a>

## Catch::__anoncee3ffdf0111::listReporters

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 51 · function

```
void Catch::__anoncee3ffdf0111::listReporters(IEventListener & reporter)
```

AST · строки 51–61

```
52 Объявляет — std::vector<ReporterDescription> descriptions;
54 Объявляет — auto const& factories = getRegistryHub().getReporterRegistry().getFactories();
55 Вызывает descriptions.reserve(factories.size())
56 Перебор — for (auto const& fac : factories)
57   Вызывает descriptions.push_back({ fac.first, fac.second->getDescription() })
60 Вызывает reporter.listReporters(descriptions)
```

<a id="sym-1783615"></a>

## Catch::__anoncee3ffdf0111::listListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 63 · function

```
void Catch::__anoncee3ffdf0111::listListeners(IEventListener & reporter)
```

AST · строки 63–74

```
64 Объявляет — std::vector<ListenerDescription> descriptions;
66 Объявляет — auto const& factories = getRegistryHub().getReporterRegistry().getListeners();
68 Вызывает descriptions.reserve( factories.size() )
69 Перебор — for ( auto const& fac : factories )
70   Вызывает descriptions.push_back( { fac->getName(), fac->getDescription() } )
73 Вызывает reporter.listListeners( descriptions )
```

<a id="sym-1783616"></a>

## Catch::TagInfo::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 78 · function

```
void Catch::TagInfo::add(StringRef spelling)
```

AST · строки 78–81

```
79 Операция — ++count
80 Вызывает spellings.insert( spelling )
```

<a id="sym-1783617"></a>

## Catch::TagInfo::all

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 83 · function

```
std::string Catch::TagInfo::all() const
```

AST · строки 83–97

```
85 Объявляет — size_t size = spellings.size() * 2;
86 Перебор — for (auto const& spelling : spellings)
87   Обновляет size операцией += с spelling.size()
90 Объявляет — std::string out;
90 Вызывает out.reserve(size)
91 Перебор — for (auto const& spelling : spellings)
92   Обновляет out операцией += с '['
93   Обновляет out операцией += с spelling
94   Обновляет out операцией += с ']'
96 Возвращает out
```

<a id="sym-1783618"></a>

## Catch::list

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.cpp, строка 99 · function

```
bool Catch::list(IEventListener & reporter,Config const & config)
```

AST · строки 99–118

```
100 Объявляет — bool listed = false;
101 Если (config.listTests())
102   Записывает в listed значение true
103   Вызывает listTests(reporter, config)
105 Если (config.listTags())
106   Записывает в listed значение true
107   Вызывает listTags(reporter, config)
109 Если (config.listReporters())
110   Записывает в listed значение true
111   Вызывает listReporters(reporter)
113 Если ( config.listListeners() )
114   Записывает в listed значение true
115   Вызывает listListeners( reporter )
117 Возвращает listed
```

<a id="sym-1783619"></a>

## Catch::TagInfo::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.hpp, строка 32 · prototype

```
void Catch::TagInfo::add(StringRef spelling)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783616)

<a id="sym-1783620"></a>

## Catch::TagInfo::all

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.hpp, строка 33 · prototype

```
std::string Catch::TagInfo::all() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783617)

<a id="sym-1783621"></a>

## Catch::list

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_list.hpp, строка 39 · prototype

```
bool Catch::list(IEventListener & reporter,Config const & config)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783618)

<a id="sym-1783622"></a>

## wmain

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_main.cpp, строка 26 · function

```
int __cdecl wmain(int argc,wchar_t * argv[],wchar_t * [])
```

AST с фрагментами · строки 26–37

```
27 Операция — #else
29 Вложенное определение — int main (int argc, char * argv[]) {
```

<a id="sym-1783623"></a>

## Catch::MessageInfo::MessageInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_message_info.cpp, строка 13 · function

```
Catch::MessageInfo::MessageInfo(StringRef _macroName,SourceLineInfo const & _lineInfo,ResultWas::OfType _type)
```

AST · строки 13–20

```
16 Инициализирует — : macroName( _macroName ), lineInfo( _lineInfo ), type( _type ), sequence( ++globalCount )
20 Пустое тело функции.
```

<a id="sym-1783624"></a>

## Catch::MessageInfo::MessageInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_message_info.hpp, строка 21 · prototype

```
Catch::MessageInfo::MessageInfo(StringRef _macroName,SourceLineInfo const & _lineInfo,ResultWas::OfType _type)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783623)

<a id="sym-1783625"></a>

## Catch::MessageInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_message_info.hpp, строка 33 · function

```
DEPRECATED ("Explicitly use the 'sequence' member instead")bool Catch::MessageInfo::operator ==(MessageInfo const & other) const
```

Результат определяет оператор == для левого операнда sequence и правого операнда other.sequence.

AST · строки 33–35

```
34 Возвращает sequence == other.sequence
```

<a id="sym-1783626"></a>

## Catch::MessageInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_message_info.hpp, строка 37 · function

```
DEPRECATED ("Explicitly use the 'sequence' member instead")bool Catch::MessageInfo::operator <(MessageInfo const & other) const
```

Результат определяет оператор < для левого операнда sequence и правого операнда other.sequence.

AST · строки 37–39

```
38 Возвращает sequence < other.sequence
```

<a id="sym-1783627"></a>

## Catch::is_callable_tester::test

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_meta.hpp, строка 19 · prototype

```
true_given<decltype(std::declval<Fun> ()(std::declval<Args> ()...)) > Catch::is_callable_tester::test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1783628"></a>

## Catch::is_callable_tester::test

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_meta.hpp, строка 21 · prototype

```
std::false_type Catch::is_callable_tester::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1783629"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_noncopyable.hpp, строка 17 · prototype

```
Catch::Detail::NonCopyable::NonCopyable(NonCopyable const &)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783630"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_noncopyable.hpp, строка 18 · prototype

```
Catch::Detail::NonCopyable::NonCopyable(NonCopyable &&)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783631"></a>

## Catch::Detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_noncopyable.hpp, строка 19 · prototype

```
NonCopyable & Catch::Detail::NonCopyable::operator =(NonCopyable const &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783632"></a>

## Catch::Detail::NonCopyable::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_noncopyable.hpp, строка 20 · prototype

```
NonCopyable & Catch::Detail::NonCopyable::operator =(NonCopyable &&)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783633"></a>

## Catch::Detail::NonCopyable::NonCopyable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_noncopyable.hpp, строка 23 · prototype

```
Catch::Detail::NonCopyable::NonCopyable()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783634"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 21 · function

```
Catch::Optional::Optional()
```

AST · строки 21–21

```
21 Инициализирует — : nullableValue( nullptr )
21 Пустое тело функции.
```

<a id="sym-1783635"></a>

## Catch::Optional::~Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 22 · function

```
Catch::Optional::~Optional()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает reset()
```

<a id="sym-1783636"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 24 · function

```
Catch::Optional::Optional(T const & _value)
```

AST · строки 24–25

```
24 Инициализирует — : nullableValue( new ( storage ) T( _value ) )
25 Пустое тело функции.
```

<a id="sym-1783637"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 26 · function

```
Catch::Optional::Optional(T && _value)
```

AST · строки 26–27

```
26 Инициализирует — : nullableValue( new ( storage ) T( CATCH_MOVE( _value ) ) )
27 Пустое тело функции.
```

<a id="sym-1783638"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 29 · function

```
Optional & Catch::Optional::operator =(T const & _value)
```

Границы Ctags · строки 29–33

```
30 Вызывает reset()
31 Записывает в nullableValue значение new ( storage ) T( _value )
32 Возвращает *this
```

<a id="sym-1783639"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 34 · function

```
Optional & Catch::Optional::operator =(T && _value)
```

Границы Ctags · строки 34–38

```
35 Вызывает reset()
36 Записывает в nullableValue значение new ( storage ) T( CATCH_MOVE( _value ) )
37 Возвращает *this
```

<a id="sym-1783640"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 40 · function

```
Catch::Optional::Optional(Optional const & _other)
```

AST · строки 40–41

```
40 Инициализирует — : nullableValue( _other ? new ( storage ) T( *_other ) : nullptr )
41 Пустое тело функции.
```

<a id="sym-1783641"></a>

## Catch::Optional::Optional

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 42 · function

```
Catch::Optional::Optional(Optional && _other)
```

AST · строки 42–44

```
42 Инициализирует — : nullableValue( _other ? new ( storage ) T( CATCH_MOVE( *_other ) ) : nullptr )
44 Пустое тело функции.
```

<a id="sym-1783642"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 46 · function

```
Optional & Catch::Optional::operator =(Optional const & _other)
```

Границы Ctags · строки 46–52

```
47 Если ( &_other != this )
48   Вызывает reset()
49   Если ( _other )
49     Записывает в nullableValue значение new ( storage ) T( *_other )
51 Возвращает *this
```

<a id="sym-1783643"></a>

## Catch::Optional::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 53 · function

```
Optional & Catch::Optional::operator =(Optional && _other)
```

Границы Ctags · строки 53–61

```
54 Если ( &_other != this )
55   Вызывает reset()
56   Если ( _other )
57     Записывает в nullableValue значение new ( storage ) T( CATCH_MOVE( *_other ) )
60 Возвращает *this
```

<a id="sym-1783644"></a>

## Catch::Optional::reset

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 63 · function

```
void Catch::Optional::reset()
```

AST · строки 63–66

```
64 Если ( nullableValue )
64   Вызывает nullableValue->~T()
65 Записывает в nullableValue значение nullptr
```

<a id="sym-1783645"></a>

## Catch::Optional::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 68 · function

```
T & Catch::Optional::operator *()
```

Границы Ctags · строки 68–71

```
69 Вызывает assert(nullableValue)
70 Возвращает *nullableValue
```

<a id="sym-1783646"></a>

## Catch::Optional::operator *

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 72 · function

```
T const & Catch::Optional::operator *() const
```

Границы Ctags · строки 72–75

```
73 Вызывает assert(nullableValue)
74 Возвращает *nullableValue
```

<a id="sym-1783647"></a>

## Catch::Optional::operator ->

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 76 · function

```
T * Catch::Optional::operator ->()
```

AST · строки 76–79

```
77 Вызывает assert(nullableValue)
78 Возвращает nullableValue
```

<a id="sym-1783648"></a>

## Catch::Optional::operator ->

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 80 · function

```
const T * Catch::Optional::operator ->() const
```

AST · строки 80–83

```
81 Вызывает assert(nullableValue)
82 Возвращает nullableValue
```

<a id="sym-1783649"></a>

## Catch::Optional::valueOr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 85 · function

```
T Catch::Optional::valueOr(T const & defaultValue) const
```

AST · строки 85–87

```
86 Возвращает nullableValue ? *nullableValue : defaultValue
```

<a id="sym-1783650"></a>

## Catch::Optional::some

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 89 · function

```
bool Catch::Optional::some() const
```

Результат определяет оператор != для левого операнда nullableValue и правого операнда nullptr.

AST · строки 89–89

```
89 Возвращает nullableValue != nullptr
```

<a id="sym-1783651"></a>

## Catch::Optional::none

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 90 · function

```
bool Catch::Optional::none() const
```

Результат определяет оператор == для левого операнда nullableValue и правого операнда nullptr.

AST · строки 90–90

```
90 Возвращает nullableValue == nullptr
```

<a id="sym-1783652"></a>

## Catch::Optional::operator !

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 92 · function

```
bool Catch::Optional::operator !() const
```

Результат определяет оператор == для левого операнда nullableValue и правого операнда nullptr.

AST · строки 92–92

```
92 Возвращает nullableValue == nullptr
```

<a id="sym-1783653"></a>

## Catch::Optional::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 93 · function

```
Catch::Optional::operator bool() const
```

Возвращает результат some без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–95

```
94 Возвращает some()
```

<a id="sym-1783654"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 97 · function

```
bool Catch::operator ==(Optional const & a,Optional const & b)
```

AST · строки 97–105

```
98 Если (a.none() && b.none())
99   Возвращает true
100 Иначе
100   Если (a.some() && b.some())
101     Возвращает *a == *b
102   Иначе
103     Возвращает false
```

<a id="sym-1783655"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_optional.hpp, строка 106 · function

```
bool Catch::operator !=(Optional const & a,Optional const & b)
```

AST · строки 106–108

```
107 Возвращает !( a == b )
```

<a id="sym-1783656"></a>

## Catch::__anon57537a250111::NoopRedirect::activateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 37 · function

```
void Catch::__anon57537a250111::NoopRedirect::activateImpl()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1783657"></a>

## Catch::__anon57537a250111::NoopRedirect::deactivateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 38 · function

```
void Catch::__anon57537a250111::NoopRedirect::deactivateImpl()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1783658"></a>

## Catch::__anon57537a250111::NoopRedirect::getStdout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 39 · function

```
std::string Catch::__anon57537a250111::NoopRedirect::getStdout()
```

AST · строки 39–39

```
39 Возвращает {}
```

<a id="sym-1783659"></a>

## Catch::__anon57537a250111::NoopRedirect::getStderr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 40 · function

```
std::string Catch::__anon57537a250111::NoopRedirect::getStderr()
```

AST · строки 40–40

```
40 Возвращает {}
```

<a id="sym-1783660"></a>

## Catch::__anon57537a250111::NoopRedirect::clearBuffers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 41 · function

```
void Catch::__anon57537a250111::NoopRedirect::clearBuffers()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1783661"></a>

## Catch::__anon57537a250111::RedirectedStreamNew::RedirectedStreamNew

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 57 · function

```
Catch::__anon57537a250111::RedirectedStreamNew::RedirectedStreamNew(std::ostream & originalStream,std::ostream & redirectionStream)
```

AST · строки 57–61

```
58 Инициализирует — : m_originalStream( originalStream ), m_redirectionStream( redirectionStream ), m_prevBuf( m_originalStream.rdbuf() )
61 Пустое тело функции.
```

<a id="sym-1783662"></a>

## Catch::__anon57537a250111::RedirectedStreamNew::startRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 63 · function

```
void Catch::__anon57537a250111::RedirectedStreamNew::startRedirect()
```

AST · строки 63–65

```
64 Вызывает m_originalStream.rdbuf( m_redirectionStream.rdbuf() )
```

<a id="sym-1783663"></a>

## Catch::__anon57537a250111::RedirectedStreamNew::stopRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 66 · function

```
void Catch::__anon57537a250111::RedirectedStreamNew::stopRedirect()
```

Передаёт управление m_originalStream.rdbuf с аргументами  m_prevBuf . Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает m_originalStream.rdbuf( m_prevBuf )
```

<a id="sym-1783664"></a>

## Catch::__anon57537a250111::StreamRedirect::StreamRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 78 · function

```
Catch::__anon57537a250111::StreamRedirect::StreamRedirect()
```

AST · строки 78–81

```
78 Инициализирует — : m_cout( Catch::cout(), m_redirectedOut.get() ), m_cerr( Catch::cerr(), m_redirectedErr.get() ), m_clog( Catch::clog(), m_redirectedErr.get() )
81 Пустое тело функции.
```

<a id="sym-1783665"></a>

## Catch::__anon57537a250111::StreamRedirect::activateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 83 · function

```
void Catch::__anon57537a250111::StreamRedirect::activateImpl()
```

AST · строки 83–87

```
84 Вызывает m_cout.startRedirect()
85 Вызывает m_cerr.startRedirect()
86 Вызывает m_clog.startRedirect()
```

<a id="sym-1783666"></a>

## Catch::__anon57537a250111::StreamRedirect::deactivateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 88 · function

```
void Catch::__anon57537a250111::StreamRedirect::deactivateImpl()
```

AST · строки 88–92

```
89 Вызывает m_cout.stopRedirect()
90 Вызывает m_cerr.stopRedirect()
91 Вызывает m_clog.stopRedirect()
```

<a id="sym-1783667"></a>

## Catch::__anon57537a250111::StreamRedirect::getStdout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 93 · function

```
std::string Catch::__anon57537a250111::StreamRedirect::getStdout()
```

Возвращает результат m_redirectedOut.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает m_redirectedOut.str()
```

<a id="sym-1783668"></a>

## Catch::__anon57537a250111::StreamRedirect::getStderr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 94 · function

```
std::string Catch::__anon57537a250111::StreamRedirect::getStderr()
```

Возвращает результат m_redirectedErr.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает m_redirectedErr.str()
```

<a id="sym-1783669"></a>

## Catch::__anon57537a250111::StreamRedirect::clearBuffers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 95 · function

```
void Catch::__anon57537a250111::StreamRedirect::clearBuffers()
```

AST · строки 95–98

```
96 Вызывает m_redirectedOut.str( "" )
97 Вызывает m_redirectedErr.str( "" )
```

<a id="sym-1783670"></a>

## Catch::__anon57537a250111::TempFile::TempFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 109 · prototype

```
Catch::__anon57537a250111::TempFile::TempFile(TempFile const &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783671"></a>

## Catch::__anon57537a250111::TempFile::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 110 · prototype

```
TempFile & Catch::__anon57537a250111::TempFile::operator =(TempFile const &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783672"></a>

## Catch::__anon57537a250111::TempFile::TempFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 111 · prototype

```
Catch::__anon57537a250111::TempFile::TempFile(TempFile &&)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783673"></a>

## Catch::__anon57537a250111::TempFile::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 112 · prototype

```
TempFile & Catch::__anon57537a250111::TempFile::operator =(TempFile &&)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783674"></a>

## Catch::__anon57537a250111::TempFile::TempFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 115 · function

```
Catch::__anon57537a250111::TempFile::TempFile()
```

AST · строки 115–129

```
116 Если ( tmpnam_s( m_buffer ) )
117   Вызывает CATCH_RUNTIME_ERROR( "Could not get a temp filename" )
119 Если ( fopen_s( &m_file, m_buffer, "wb+" ) )
120   Объявляет — char buffer[100];
121   Если ( strerror_s( buffer, errno ) )
122     Вызывает CATCH_RUNTIME_ERROR( "Could not translate errno to a string" )
125   Вызывает CATCH_RUNTIME_ERROR( "Could not open the temp file: '" << m_buffer << "' because: " << buffer )
```

<a id="sym-1783675"></a>

## Catch::__anon57537a250111::TempFile::TempFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 131 · function

```
Catch::__anon57537a250111::TempFile::TempFile()
```

AST · строки 131–136

```
132 Записывает в m_file значение std::tmpfile()
133 Если ( !m_file )
134   Вызывает CATCH_RUNTIME_ERROR( "Could not create a temp file." )
```

<a id="sym-1783676"></a>

## Catch::__anon57537a250111::TempFile::~TempFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 139 · function

```
Catch::__anon57537a250111::TempFile::~TempFile()
```

AST · строки 139–147

```
141 Вызывает std::fclose( m_file )
144 Ветка препроцессора — # if defined( _MSC_VER )
145   Вызывает std::remove( m_buffer )
```

<a id="sym-1783677"></a>

## Catch::__anon57537a250111::TempFile::getFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 149 · function

```
std::FILE * Catch::__anon57537a250111::TempFile::getFile()
```

AST · строки 149–149

```
149 Возвращает m_file
```

<a id="sym-1783678"></a>

## Catch::__anon57537a250111::TempFile::getContents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 150 · function

```
std::string Catch::__anon57537a250111::TempFile::getContents()
```

AST · строки 150–169

```
151 Объявляет — ReusableStringStream sstr;
152 Объявляет — constexpr long buffer_size = 100;
153 Объявляет — char buffer[buffer_size + 1] = {};
154 Объявляет — long current_pos = ftell( m_file );
155 Вызывает CATCH_ENFORCE( current_pos >= 0, "ftell failed, errno: " << errno )
157 Вызывает std::rewind( m_file )
158 Цикл с условием — while ( current_pos > 0 )
159   Объявляет — auto read_characters = std::fread( buffer, 1, std::min( buffer_size, current_pos ), m_file );
164   Записывает в buffer[read_characters] значение '\0'
165   Операция — sstr << buffer
166   Обновляет current_pos операцией -= с static_cast<long>( read_characters )
168 Возвращает sstr.str()
```

<a id="sym-1783679"></a>

## Catch::__anon57537a250111::TempFile::clear

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 171 · function

```
void Catch::__anon57537a250111::TempFile::clear()
```

Передаёт управление std::rewind с аргументами  m_file . Сам вызов записан как отдельная инструкция.

AST · строки 171–171

```
171 Вызывает std::rewind( m_file )
```

<a id="sym-1783680"></a>

## Catch::__anon57537a250111::FileRedirect::flushEverything

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 190 · function

```
void Catch::__anon57537a250111::FileRedirect::flushEverything()
```

AST · строки 190–198

```
191 Операция — Catch::cout() << std::flush
192 Вызывает fflush( stdout )
195 Операция — Catch::cerr() << std::flush
196 Операция — Catch::clog() << std::flush
197 Вызывает fflush( stderr )
```

<a id="sym-1783681"></a>

## Catch::__anon57537a250111::FileRedirect::FileRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 201 · function

```
Catch::__anon57537a250111::FileRedirect::FileRedirect()
```

AST · строки 201–206

```
201 Инициализирует — : m_originalOut( dup( fileno( stdout ) ) ), m_originalErr( dup( fileno( stderr ) ) )
204 Вызывает CATCH_ENFORCE( m_originalOut >= 0, "Could not dup stdout" )
205 Вызывает CATCH_ENFORCE( m_originalErr >= 0, "Could not dup stderr" )
```

<a id="sym-1783682"></a>

## Catch::__anon57537a250111::FileRedirect::getStdout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 208 · function

```
std::string Catch::__anon57537a250111::FileRedirect::getStdout()
```

Возвращает результат m_outFile.getContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–208

```
208 Возвращает m_outFile.getContents()
```

<a id="sym-1783683"></a>

## Catch::__anon57537a250111::FileRedirect::getStderr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 209 · function

```
std::string Catch::__anon57537a250111::FileRedirect::getStderr()
```

Возвращает результат m_errFile.getContents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает m_errFile.getContents()
```

<a id="sym-1783684"></a>

## Catch::__anon57537a250111::FileRedirect::clearBuffers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 210 · function

```
void Catch::__anon57537a250111::FileRedirect::clearBuffers()
```

AST · строки 210–213

```
211 Вызывает m_outFile.clear()
212 Вызывает m_errFile.clear()
```

<a id="sym-1783685"></a>

## Catch::__anon57537a250111::FileRedirect::activateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 215 · function

```
void Catch::__anon57537a250111::FileRedirect::activateImpl()
```

AST · строки 215–227

```
218 Вызывает flushEverything()
220 Объявляет — int ret;
221 Записывает в ret значение dup2( fileno( m_outFile.getFile() ), fileno( stdout ) )
222 Вызывает CATCH_ENFORCE( ret >= 0, "dup2 to stdout has failed, errno: " << errno )
224 Записывает в ret значение dup2( fileno( m_errFile.getFile() ), fileno( stderr ) )
225 Вызывает CATCH_ENFORCE( ret >= 0, "dup2 to stderr has failed, errno: " << errno )
```

<a id="sym-1783686"></a>

## Catch::__anon57537a250111::FileRedirect::deactivateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 228 · function

```
void Catch::__anon57537a250111::FileRedirect::deactivateImpl()
```

AST · строки 228–242

```
231 Вызывает flushEverything()
233 Объявляет — int ret;
234 Записывает в ret значение dup2( m_originalOut, fileno( stdout ) )
235 Вызывает CATCH_ENFORCE( ret >= 0, "dup2 of original stdout has failed, errno: " << errno )
238 Записывает в ret значение dup2( m_originalErr, fileno( stderr ) )
239 Вызывает CATCH_ENFORCE( ret >= 0, "dup2 of original stderr has failed, errno: " << errno )
```

<a id="sym-1783687"></a>

## Catch::isRedirectAvailable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 249 · function

```
bool Catch::isRedirectAvailable(OutputRedirect::Kind kind)
```

AST · строки 249–262

```
250 Выбор ветви — switch ( kind )
252   Ветка OutputRedirect::None
253   Ветка OutputRedirect::Streams
254     Возвращает true
255   Ветка препроцессора — #if defined( CATCH_CONFIG_NEW_CAPTURE )
256     Ветка OutputRedirect::FileDescriptors
257       Возвращает true
259   Ветка default
260     Возвращает false
```

<a id="sym-1783688"></a>

## Catch::makeOutputRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 264 · function

```
Detail::unique_ptr<OutputRedirect> Catch::makeOutputRedirect(bool actual)
```

AST · строки 264–275

```
265 Если ( actual )
267   Ветка препроцессора — #if defined( CATCH_CONFIG_NEW_CAPTURE )
268     Возвращает Detail::make_unique<FileRedirect>()
269     Ветка препроцессора — #else
270       Возвращает Detail::make_unique<StreamRedirect>()
272 Иначе
273   Возвращает Detail::make_unique<NoopRedirect>()
```

<a id="sym-1783689"></a>

## Catch::scopedActivate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 277 · function

```
RedirectGuard Catch::scopedActivate(OutputRedirect & redirectImpl)
```

Возвращает результат RedirectGuard с аргументами  true, redirectImpl . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–279

```
278 Возвращает RedirectGuard( true, redirectImpl )
```

<a id="sym-1783690"></a>

## Catch::scopedDeactivate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 281 · function

```
RedirectGuard Catch::scopedDeactivate(OutputRedirect & redirectImpl)
```

Возвращает результат RedirectGuard с аргументами  false, redirectImpl . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–283

```
282 Возвращает RedirectGuard( false, redirectImpl )
```

<a id="sym-1783691"></a>

## Catch::OutputRedirect::~OutputRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 285 · prototype

```
Catch::OutputRedirect::~OutputRedirect()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783692"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 287 · function

```
Catch::RedirectGuard::RedirectGuard(bool activate,OutputRedirect & redirectImpl)
```

AST · строки 287–300

```
287 Инициализирует — : m_redirect( &redirectImpl ), m_activate( activate ), m_previouslyActive( redirectImpl.isActive() )
293 Если ( m_activate == m_previouslyActive )
293   Завершает вызов без значения
295 Если ( m_activate )
296   Вызывает m_redirect->activate()
297 Иначе
298   Вызывает m_redirect->deactivate()
```

<a id="sym-1783693"></a>

## Catch::RedirectGuard::~RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 302 · function

```
Catch::RedirectGuard::~RedirectGuard()
```

AST · строки 302–312

```
303 Если ( m_moved )
303   Завершает вызов без значения
305 Если ( m_activate == m_previouslyActive )
305   Завершает вызов без значения
307 Если ( m_activate )
308   Вызывает m_redirect->deactivate()
309 Иначе
310   Вызывает m_redirect->activate()
```

<a id="sym-1783694"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 314 · function

```
Catch::RedirectGuard::RedirectGuard(RedirectGuard && rhs)
```

AST · строки 314–320

```
314 Инициализирует — : m_redirect( rhs.m_redirect ), m_activate( rhs.m_activate ), m_previouslyActive( rhs.m_previouslyActive ), m_moved( false )
319 Записывает в rhs.m_moved значение true
```

<a id="sym-1783695"></a>

## Catch::RedirectGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.cpp, строка 322 · function

```
RedirectGuard & Catch::RedirectGuard::operator =(RedirectGuard && rhs)
```

Границы Ctags · строки 322–329

```
323 Записывает в m_redirect значение rhs.m_redirect
324 Записывает в m_activate значение rhs.m_activate
325 Записывает в m_previouslyActive значение rhs.m_previouslyActive
326 Записывает в m_moved значение false
327 Записывает в rhs.m_moved значение true
328 Возвращает *this
```

<a id="sym-1783696"></a>

## Catch::OutputRedirect::activateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 20 · prototype

```
void Catch::OutputRedirect::activateImpl()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783697"></a>

## Catch::OutputRedirect::deactivateImpl

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 21 · prototype

```
void Catch::OutputRedirect::deactivateImpl()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783698"></a>

## Catch::OutputRedirect::~OutputRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 32 · prototype

```
Catch::OutputRedirect::~OutputRedirect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783699"></a>

## Catch::OutputRedirect::getStdout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 35 · prototype

```
std::string Catch::OutputRedirect::getStdout()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783700"></a>

## Catch::OutputRedirect::getStderr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 36 · prototype

```
std::string Catch::OutputRedirect::getStderr()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783701"></a>

## Catch::OutputRedirect::clearBuffers

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 37 · prototype

```
void Catch::OutputRedirect::clearBuffers()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1783702"></a>

## Catch::OutputRedirect::isActive

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 38 · function

```
bool Catch::OutputRedirect::isActive() const
```

AST · строки 38–38

```
38 Возвращает m_redirectActive
```

<a id="sym-1783703"></a>

## Catch::OutputRedirect::activate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 39 · function

```
void Catch::OutputRedirect::activate()
```

AST · строки 39–43

```
40 Вызывает assert( !m_redirectActive && "redirect is already active" )
41 Вызывает activateImpl()
42 Записывает в m_redirectActive значение true
```

<a id="sym-1783704"></a>

## Catch::OutputRedirect::deactivate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 44 · function

```
void Catch::OutputRedirect::deactivate()
```

AST · строки 44–48

```
45 Вызывает assert( m_redirectActive && "redirect is not active" )
46 Вызывает deactivateImpl()
47 Записывает в m_redirectActive значение false
```

<a id="sym-1783705"></a>

## Catch::isRedirectAvailable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 51 · prototype

```
bool Catch::isRedirectAvailable(OutputRedirect::Kind kind)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783687)

<a id="sym-1783706"></a>

## Catch::makeOutputRedirect

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 52 · prototype

```
Detail::unique_ptr<OutputRedirect> Catch::makeOutputRedirect(bool actual)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783688)

<a id="sym-1783707"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 61 · prototype

```
Catch::RedirectGuard::RedirectGuard(bool activate,OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783692)

<a id="sym-1783708"></a>

## Catch::RedirectGuard::~RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 62 · prototype

```
Catch::RedirectGuard::~RedirectGuard()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783693)

<a id="sym-1783709"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 64 · prototype

```
Catch::RedirectGuard::RedirectGuard(RedirectGuard const &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783710"></a>

## Catch::RedirectGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 65 · prototype

```
RedirectGuard & Catch::RedirectGuard::operator =(RedirectGuard const &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1783711"></a>

## Catch::RedirectGuard::RedirectGuard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 68 · prototype

```
Catch::RedirectGuard::RedirectGuard(RedirectGuard && rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783694)

Комментарий исходника

```
C++14 needs move-able guards to return them from functions
```

<a id="sym-1783712"></a>

## Catch::RedirectGuard::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 69 · prototype

```
RedirectGuard & Catch::RedirectGuard::operator =(RedirectGuard && rhs)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783695)

<a id="sym-1783713"></a>

## Catch::scopedActivate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 72 · prototype

```
RedirectGuard Catch::scopedActivate(OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783689)

<a id="sym-1783714"></a>

## Catch::scopedDeactivate

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_output_redirect.hpp, строка 73 · prototype

```
RedirectGuard Catch::scopedDeactivate(OutputRedirect & redirectImpl)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783690)

<a id="sym-1783715"></a>

## Catch::parseUInt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_parse_numbers.cpp, строка 18 · function

```
Optional<unsigned int> Catch::parseUInt(std::string const & input,int base)
```

AST с фрагментами · строки 18–50

```
19 Объявляет — auto trimmed = trim( input );
22 Если ( trimmed.empty() || trimmed[0] == '-' )
23   Возвращает {}
26 Операция — CATCH_TRY { size_t pos = 0
28 Объявляет — const auto ret = std::stoull( trimmed, &pos, base );
34 Если ( pos != trimmed.size() )
35   Возвращает {}
38 Если ( ret > std::numeric_limits<unsigned int>::max() )
39   Возвращает {}
41 Возвращает static_cast<unsigned int>(ret)
```

<a id="sym-1783716"></a>

## Catch::parseUInt

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_parse_numbers.hpp, строка 23 · prototype

```
Optional<unsigned int> Catch::parseUInt(std::string const & input,int base=10)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783715)

Комментарий исходника

```
Parses unsigned int from the input, using provided base

Effectively a wrapper around std::stoul but with better error checking
e.g. "-1" is rejected, instead of being parsed as UINT_MAX.
```

<a id="sym-1783717"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 18 · function

```
bool Catch::isnan(float f)
```

Возвращает результат std::isnan с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–20

```
19 Возвращает std::isnan(f)
```

<a id="sym-1783718"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 21 · function

```
bool Catch::isnan(double d)
```

Возвращает результат std::isnan с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает std::isnan(d)
```

<a id="sym-1783719"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 35 · function

```
float Catch::nextafter(float x,float y)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_GLOBAL_NEXTAFTER )
```

Возвращает результат std::nextafter с аргументами  x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает std::nextafter( x, y )
```

<a id="sym-1783720"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 36 · function

```
double Catch::nextafter(double x,double y)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_GLOBAL_NEXTAFTER )
```

Возвращает результат std::nextafter с аргументами  x, y . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает std::nextafter( x, y )
```

<a id="sym-1783721"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 38 · function

```
float Catch::nextafter(float x,float y)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_GLOBAL_NEXTAFTER ) → #else
```

AST · строки 38–38

```
38 Возвращает ::nextafterf( x, y )
```

<a id="sym-1783722"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.cpp, строка 39 · function

```
double Catch::nextafter(double x,double y)
```

Внешние ветви препроцессора по исходному тексту

```
#if !defined( CATCH_CONFIG_GLOBAL_NEXTAFTER ) → #else
```

AST · строки 39–39

```
39 Возвращает ::nextafter( x, y )
```

<a id="sym-1783723"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.hpp, строка 13 · prototype

```
bool Catch::isnan(float f)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783717)

<a id="sym-1783724"></a>

## Catch::isnan

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.hpp, строка 14 · prototype

```
bool Catch::isnan(double d)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783718)

<a id="sym-1783725"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.hpp, строка 16 · prototype

```
float Catch::nextafter(float x,float y)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779932) · [вариант 2](symbols-1780.md#sym-1779934) · [вариант 3](symbols-1784.md#sym-1783719) · [вариант 4](symbols-1784.md#sym-1783721)

<a id="sym-1783726"></a>

## Catch::nextafter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_polyfills.hpp, строка 17 · prototype

```
double Catch::nextafter(double x,double y)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1780.md#sym-1779933) · [вариант 2](symbols-1780.md#sym-1779935) · [вариант 3](symbols-1784.md#sym-1783720) · [вариант 4](symbols-1784.md#sym-1783722)

<a id="sym-1783727"></a>

## Catch::Detail::gamma

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_floating_point_helpers.hpp, строка 29 · function

```
FloatType Catch::Detail::gamma(FloatType a,FloatType b)
```

AST · строки 29–40

```
30 Операция — static_assert( std::is_floating_point<FloatType>::value, "gamma returns the largest ULP magnitude within " "floating point range [a, b]. This only makes sense " "for floating point types" );
34 Вызывает assert( a <= b )
36 Объявляет — const auto gamma_up = Catch::nextafter( a, std::numeric_limits<FloatType>::infinity() ) - a;
37 Объявляет — const auto gamma_down = b - Catch::nextafter( b, -std::numeric_limits<FloatType>::infinity() );
39 Возвращает gamma_up < gamma_down ? gamma_down : gamma_up
```

<a id="sym-1783728"></a>

## Catch::Detail::count_equidistant_floats

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_floating_point_helpers.hpp, строка 71 · function

```
DistanceType<FloatType> Catch::Detail::count_equidistant_floats(FloatType a,FloatType b,FloatType distance)
```

AST · строки 71–85

```
72 Вызывает assert( a <= b )
75 Объявляет — const auto ag = a / distance;
76 Объявляет — const auto bg = b / distance;
78 Объявляет — const auto s = bg - ag;
79 Объявляет — const auto err = ( std::fabs( a ) <= std::fabs( b ) ) ? -ag - ( s - bg ) : bg - ( s + ag );
82 Объявляет — const auto ceil_s = static_cast<DistanceType<FloatType>>( std::ceil( s ) );
84 Возвращает ( ceil_s != s ) ? ceil_s : ceil_s + ( err > 0 )
```

<a id="sym-1783729"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 56 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint8_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1783730"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 57 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint16_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1783731"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 58 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1783732"></a>

## Catch::Detail::SizedUnsignedTypeHelper

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 59 · prototype

```
Catch::Detail::SizedUnsignedTypeHelper(std::uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1852)

<a id="sym-1783733"></a>

## Catch::Detail::ExtendedMultResult::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 72 · function

```
bool Catch::Detail::ExtendedMultResult::operator ==(ExtendedMultResult const & rhs) const
```

AST · строки 72–74

```
73 Возвращает upper == rhs.upper && lower == rhs.lower
```

<a id="sym-1783734"></a>

## Catch::Detail::extendedMultPortable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 84 · function

```
ExtendedMultResult<std::uint64_t> Catch::Detail::extendedMultPortable(std::uint64_t lhs,std::uint64_t rhs)
```

AST · строки 84–104

```
85 Операция — #define CarryBits( x ) ( x >> 32 )
86 Операция — #define Digits( x ) ( x & 0xFF'FF'FF'FF )
87 Объявляет — std::uint64_t lhs_low = Digits( lhs );
88 Объявляет — std::uint64_t rhs_low = Digits( rhs );
89 Объявляет — std::uint64_t low_low = ( lhs_low * rhs_low );
90 Объявляет — std::uint64_t high_high = CarryBits( lhs ) * CarryBits( rhs );
93 Объявляет — std::uint64_t high_low = ( CarryBits( lhs ) * rhs_low ) + CarryBits( low_low );
97 Объявляет — std::uint64_t low_high = ( lhs_low * CarryBits( rhs ) ) + Digits( high_low );
100 Возвращает { high_high + CarryBits( high_low ) + CarryBits( low_high ), ( low_high << 32 ) | Digits( low_low ) }
102 Операция — #undef CarryBits
103 Операция — #undef Digits
```

<a id="sym-1783735"></a>

## Catch::Detail::extendedMult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 108 · function

```
ExtendedMultResult<std::uint64_t> Catch::Detail::extendedMult(std::uint64_t lhs,std::uint64_t rhs)
```

AST · строки 108–120

```
109 Ветка препроцессора — #if defined( CATCH_CONFIG_UINT128 )
110   Объявляет — auto result = __uint128_t( lhs ) * __uint128_t( rhs );
111   Возвращает { static_cast<std::uint64_t>( result >> 64 ), static_cast<std::uint64_t>( result ) }
113   Ветка препроцессора — #elif defined( CATCH_CONFIG_MSVC_UMUL128 )
114     Объявляет — std::uint64_t high;
115     Объявляет — std::uint64_t low = _umul128( lhs, rhs, &high );
116     Возвращает { high, low }
117     Ветка препроцессора — #else
118       Возвращает extendedMultPortable( lhs, rhs )
```

<a id="sym-1783736"></a>

## Catch::Detail::extendedMult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 124 · function

```
ExtendedMultResult<UInt> Catch::Detail::extendedMult(UInt lhs,UInt rhs)
```

AST · строки 124–136

```
125 Операция — static_assert( std::is_unsigned<UInt>::value, "extendedMult can only handle unsigned integers" );
127 Операция — static_assert( sizeof( UInt ) < sizeof( std::uint64_t ), "Generic extendedMult can only handle types smaller " "than uint64_t" );
130 Операция — using WideType = DoubleWidthUnsignedType_t<UInt>;
132 Объявляет — auto result = WideType( lhs ) * WideType( rhs );
133 Возвращает { static_cast<UInt>( result >> ( CHAR_BIT * sizeof( UInt ) ) ), static_cast<UInt>( result & UInt( -1 ) ) }
```

<a id="sym-1783737"></a>

## Catch::Detail::Generator::min

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 145 · prototype

```
static_assert (==0&& Generator::max ()==static_cast<gresult_type> (-1),"Generator must be able to output all numbers in its result type (effectively it must be a random bit generator)") Catch::Detail::Generator::min()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783738"></a>

## Catch::Detail::Generator::min

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 165 · prototype

```
static_assert (==0&& Generator::max ()==static_cast<gresult_type> (-1),"Generator must be able to output all numbers in its result type (effectively it must be a random bit generator)") Catch::Detail::Generator::min()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783739"></a>

## Catch::Detail::transposeToNaturalOrder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 192 · function

```
std::enable_if_t<std::is_signed<OriginalType>::value,UnsignedType> Catch::Detail::transposeToNaturalOrder(UnsignedType in)
```

AST · строки 192–205

```
193 Операция — static_assert( sizeof( OriginalType ) == sizeof( UnsignedType ), "reordering requires the same sized types on both sides" );
196 Операция — static_assert( std::is_unsigned<UnsignedType>::value, "Input type must be unsigned" );
202 Объявляет — constexpr auto highest_bit = UnsignedType( 1 ) << ( sizeof( UnsignedType ) * CHAR_BIT - 1 );
204 Возвращает static_cast<UnsignedType>( in ^ highest_bit )
```

<a id="sym-1783740"></a>

## Catch::Detail::transposeToNaturalOrder

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_integer_helpers.hpp, строка 213 · function

```
std::enable_if_t<std::is_unsigned<OriginalType>::value,UnsignedType> Catch::Detail::transposeToNaturalOrder(UnsignedType in)
```

AST · строки 213–220

```
214 Операция — static_assert( sizeof( OriginalType ) == sizeof( UnsignedType ), "reordering requires the same sized types on both sides" );
217 Операция — static_assert( std::is_unsigned<UnsignedType>::value, "Input type must be unsigned" );
219 Возвращает in
```

<a id="sym-1783741"></a>

## Catch::__anon768de7720111::rotate_right

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 26 · function

```
CATCH2_CLANG_NO_SANITIZE_INTEGER uint32_t Catch::__anon768de7720111::rotate_right(uint32_t val,uint32_t count)
```

AST · строки 26–30

```
27 Объявляет — const uint32_t mask = 31;
28 Обновляет count операцией &= с mask
29 Возвращает (val >> count) | (val << (-count & mask))
```

<a id="sym-1783742"></a>

## Catch::SimplePcg32::SimplePcg32

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 39 · function

```
Catch::SimplePcg32::SimplePcg32(result_type seed_)
```

Передаёт управление seed с аргументами seed_. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает seed(seed_)
```

<a id="sym-1783743"></a>

## Catch::SimplePcg32::seed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 44 · function

```
void Catch::SimplePcg32::seed(result_type seed_)
```

AST · строки 44–49

```
45 Записывает в m_state значение 0
46 Вызывает (*this)()
47 Обновляет m_state операцией += с seed_
48 Вызывает (*this)()
```

<a id="sym-1783744"></a>

## Catch::SimplePcg32::discard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 51 · function

```
void Catch::SimplePcg32::discard(uint64_t skip)
```

AST · строки 51–57

```
54 Цикл — for (uint64_t s = 0; s < skip; ++s)
55   Вызывает static_cast<void>((*this)())
```

<a id="sym-1783745"></a>

## Catch::SimplePcg32::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 60 · function

```
CATCH2_CLANG_NO_SANITIZE_INTEGER SimplePcg32::result_type Catch::SimplePcg32::operator ()()
```

AST · строки 60–69

```
62 Объявляет — const uint32_t xorshifted = static_cast<uint32_t>(((m_state >> 18u) ^ m_state) >> 27u);
63 Объявляет — const auto output = rotate_right(xorshifted, static_cast<uint32_t>(m_state >> 59u));
66 Записывает в m_state значение m_state * 6364136223846793005ULL + s_inc
68 Возвращает output
```

<a id="sym-1783746"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 71 · function

```
bool Catch::operator ==(SimplePcg32 const & lhs,SimplePcg32 const & rhs)
```

Результат определяет оператор == для левого операнда lhs.m_state и правого операнда rhs.m_state.

AST · строки 71–73

```
72 Возвращает lhs.m_state == rhs.m_state
```

<a id="sym-1783747"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.cpp, строка 75 · function

```
bool Catch::operator !=(SimplePcg32 const & lhs,SimplePcg32 const & rhs)
```

Результат определяет оператор != для левого операнда lhs.m_state и правого операнда rhs.m_state.

AST · строки 75–77

```
76 Возвращает lhs.m_state != rhs.m_state
```

<a id="sym-1783748"></a>

## Catch::SimplePcg32::result_type

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 24 · function

```
Catch::SimplePcg32::result_type(min)
```

AST · строки 24–26

```
25 Возвращает 0
```

<a id="sym-1783749"></a>

## Catch::SimplePcg32::result_type

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 27 · function

```
Catch::SimplePcg32::result_type(max)
```

AST · строки 27–29

```
28 Возвращает static_cast<result_type>(-1)
```

<a id="sym-1783750"></a>

## Catch::SimplePcg32::SimplePcg32

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 32 · function

```
Catch::SimplePcg32::SimplePcg32()
```

AST · строки 32–32

```
32 Инициализирует — :SimplePcg32(0xed743cc4U)
32 Пустое тело функции.
```

<a id="sym-1783751"></a>

## Catch::SimplePcg32::SimplePcg32

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 34 · prototype

```
Catch::SimplePcg32::SimplePcg32(result_type seed_)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783742)

<a id="sym-1783752"></a>

## Catch::SimplePcg32::seed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 36 · prototype

```
void Catch::SimplePcg32::seed(result_type seed_)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783743)

<a id="sym-1783753"></a>

## Catch::SimplePcg32::discard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 37 · prototype

```
void Catch::SimplePcg32::discard(uint64_t skip)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783744)

<a id="sym-1783754"></a>

## Catch::SimplePcg32::operator ()

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_number_generator.hpp, строка 39 · prototype

```
result_type Catch::SimplePcg32::operator ()()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783745)

<a id="sym-1783755"></a>

## Catch::generateRandomSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_seed_generation.cpp, строка 19 · function

```
std::uint32_t Catch::generateRandomSeed(GenerateFrom from)
```

AST · строки 19–33

```
20 Выбор ветви — switch ( from )
21   Ветка GenerateFrom::Time
22     Возвращает static_cast<std::uint32_t>( std::time( nullptr ) )
24   Ветка GenerateFrom::Default
25   Ветка GenerateFrom::RandomDevice
26     Объявляет — std::random_device rd;
27     Возвращает Detail::fillBitsFrom<std::uint32_t>( rd )
30   Ветка default
31     Вызывает CATCH_ERROR("Unknown generation method")
```

<a id="sym-1783756"></a>

## Catch::generateRandomSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_random_seed_generation.hpp, строка 22 · prototype

```
std::uint32_t Catch::generateRandomSeed(GenerateFrom from)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783755)

<a id="sym-1783757"></a>

## Catch::ReporterRegistry::ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 31 · function

```
Catch::ReporterRegistry::ReporterRegistry()
```

AST · строки 31–53

```
31 Инициализирует — : m_impl( Detail::make_unique<ReporterRegistryImpl>() )
35 Записывает в m_impl->factories["Automake"] значение Detail::make_unique<ReporterFactory<AutomakeReporter>>()
37 Записывает в m_impl->factories["compact"] значение Detail::make_unique<ReporterFactory<CompactReporter>>()
39 Записывает в m_impl->factories["console"] значение Detail::make_unique<ReporterFactory<ConsoleReporter>>()
41 Записывает в m_impl->factories["JUnit"] значение Detail::make_unique<ReporterFactory<JunitReporter>>()
43 Записывает в m_impl->factories["SonarQube"] значение Detail::make_unique<ReporterFactory<SonarQubeReporter>>()
45 Записывает в m_impl->factories["TAP"] значение Detail::make_unique<ReporterFactory<TAPReporter>>()
47 Записывает в m_impl->factories["TeamCity"] значение Detail::make_unique<ReporterFactory<TeamCityReporter>>()
49 Записывает в m_impl->factories["XML"] значение Detail::make_unique<ReporterFactory<XmlReporter>>()
51 Записывает в m_impl->factories["JSON"] значение Detail::make_unique<ReporterFactory<JsonReporter>>()
```

<a id="sym-1783758"></a>

## Catch::ReporterRegistry::~ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 55 · prototype

```
Catch::ReporterRegistry::~ReporterRegistry()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783759"></a>

## Catch::ReporterRegistry::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 58 · function

```
IEventListenerPtr Catch::ReporterRegistry::create(std::string const & name,ReporterConfig && config) const
```

AST · строки 58–63

```
60 Объявляет — auto it = m_impl->factories.find( name );
61 Если ( it == m_impl->factories.end() )
61   Возвращает nullptr
62 Возвращает it->second->create( CATCH_MOVE( config ) )
```

<a id="sym-1783760"></a>

## Catch::ReporterRegistry::registerReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 65 · function

```
void Catch::ReporterRegistry::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

AST · строки 65–74

```
67 Вызывает CATCH_ENFORCE( name.find( "::" ) == name.npos, "'::' is not allowed in reporter name: '" + name + '\'' )
70 Объявляет — auto ret = m_impl->factories.emplace( name, CATCH_MOVE( factory ) );
71 Вызывает CATCH_ENFORCE( ret.second, "reporter using '" + name + "' as name was already registered" )
```

<a id="sym-1783761"></a>

## Catch::ReporterRegistry::registerListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 75 · function

```
void Catch::ReporterRegistry::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

AST · строки 75–78

```
77 Вызывает m_impl->listeners.push_back( CATCH_MOVE( factory ) )
```

<a id="sym-1783762"></a>

## Catch::ReporterRegistry::getFactories

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 83 · function

```
std::map<std::string,IReporterFactoryPtr,Detail::CaseInsensitiveLess> const & Catch::ReporterRegistry::getFactories() const
```

AST · строки 83–85

```
84 Возвращает m_impl->factories
```

<a id="sym-1783763"></a>

## Catch::ReporterRegistry::getListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.cpp, строка 88 · function

```
std::vector<Detail::unique_ptr<EventListenerFactory>> const & Catch::ReporterRegistry::getListeners() const
```

AST · строки 88–90

```
89 Возвращает m_impl->listeners
```

<a id="sym-1783764"></a>

## Catch::ReporterRegistry::ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 32 · prototype

```
Catch::ReporterRegistry::ReporterRegistry()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783757)

<a id="sym-1783765"></a>

## Catch::ReporterRegistry::~ReporterRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 33 · prototype

```
Catch::ReporterRegistry::~ReporterRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783766"></a>

## Catch::ReporterRegistry::create

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 35 · prototype

```
IEventListenerPtr Catch::ReporterRegistry::create(std::string const & name,ReporterConfig && config) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783759)

<a id="sym-1783767"></a>

## Catch::ReporterRegistry::registerReporter

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 38 · prototype

```
void Catch::ReporterRegistry::registerReporter(std::string const & name,IReporterFactoryPtr factory)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783760)

<a id="sym-1783768"></a>

## Catch::ReporterRegistry::registerListener

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 42 · prototype

```
void Catch::ReporterRegistry::registerListener(Detail::unique_ptr<EventListenerFactory> factory)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783761)

<a id="sym-1783769"></a>

## Catch::ReporterRegistry::getFactories

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 47 · prototype

```
std::map<std::string,IReporterFactoryPtr,Detail::CaseInsensitiveLess> const & Catch::ReporterRegistry::getFactories() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783762)

<a id="sym-1783770"></a>

## Catch::ReporterRegistry::getListeners

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_registry.hpp, строка 50 · prototype

```
std::vector<Detail::unique_ptr<EventListenerFactory>> const & Catch::ReporterRegistry::getListeners() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783763)

<a id="sym-1783771"></a>

## Catch::__anon0602c7ac0111::splitKVPair

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 23 · function

```
kvPair Catch::__anon0602c7ac0111::splitKVPair(StringRef kvString)
```

AST · строки 23–30

```
24 Объявляет — auto splitPos = static_cast<size_t>( std::find( kvString.begin(), kvString.end(), '=' ) - kvString.begin() );
28 Возвращает { kvString.substr( 0, splitPos ), kvString.substr( splitPos + 1, kvString.size() ) }
```

<a id="sym-1783772"></a>

## Catch::Detail::splitReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 34 · function

```
std::vector<std::string> Catch::Detail::splitReporterSpec(StringRef reporterSpec)
```

AST · строки 34–81

```
35 Объявляет — static constexpr auto separator = "::";
36 Объявляет — static constexpr size_t separatorSize = 2;
38 Объявляет — size_t separatorPos = 0;
39 Объявляет — auto findNextSeparator = [&reporterSpec]( size_t startPos ) { static_assert( separatorSize == 2, "The code below currently assumes 2 char separator" ); auto currentPos = startPos; do { while ( currentPos < reporterSpec.size() && reporterSpec[currentPos] != separator[0] ) { ++currentPos; } if ( currentPos + 1 < reporterSpec.size() && reporterSpec[currentPos + 1] == separator[1] ) { return currentPos; } ++currentPos; } while ( currentPos < reporterSpec.size() ); return static_cast<size_t>( -1 ); };
60 Объявляет — std::vector<std::string> parts;
62 Цикл с условием — while ( separatorPos < reporterSpec.size() )
63   Объявляет — const auto nextSeparator = findNextSeparator( separatorPos );
64   Вызывает parts.push_back( static_cast<std::string>( reporterSpec.substr( separatorPos, nextSeparator - separatorPos ) ) )
67   Если ( nextSeparator == static_cast<size_t>( -1 ) )
68     Выходит из ближайшего цикла или switch — break;
70   Записывает в separatorPos значение nextSeparator + separatorSize
76 Если ( separatorPos == reporterSpec.size() )
77   Вызывает parts.emplace_back()
80 Возвращает parts
```

<a id="sym-1783773"></a>

## Catch::Detail::splitReporterSpec::__anon0602c7ac0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 39 · function

```
Catch::Detail::splitReporterSpec::__anon0602c7ac0202( size_t startPos )
```

Лямбда AST · строки 39–58

```
39 Захват лямбды — [&reporterSpec]
40 Операция — static_assert( separatorSize == 2, "The code below currently assumes 2 char separator" );
44 Объявляет — auto currentPos = startPos;
45 Тело цикла — do
46   Цикл с условием — while ( currentPos < reporterSpec.size() && reporterSpec[currentPos] != separator[0] )
48     Операция — ++currentPos
50   Если ( currentPos + 1 < reporterSpec.size() && reporterSpec[currentPos + 1] == separator[1] )
52     Возвращает currentPos
54   Операция — ++currentPos
45 Условие продолжения — ( currentPos < reporterSpec.size() )
57 Возвращает static_cast<size_t>( -1 )
```

<a id="sym-1783774"></a>

## Catch::Detail::stringToColourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 83 · function

```
Optional<ColourMode> Catch::Detail::stringToColourMode(StringRef colourMode)
```

AST · строки 83–95

```
84 Если ( colourMode == "default" )
85   Возвращает ColourMode::PlatformDefault
86 Иначе
86   Если ( colourMode == "ansi" )
87     Возвращает ColourMode::ANSI
88   Иначе
88     Если ( colourMode == "win32" )
89       Возвращает ColourMode::Win32
90     Иначе
90       Если ( colourMode == "none" )
91         Возвращает ColourMode::None
92       Иначе
93         Возвращает {}
```

<a id="sym-1783775"></a>

## Catch::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 99 · function

```
bool Catch::operator ==(ReporterSpec const & lhs,ReporterSpec const & rhs)
```

AST · строки 99–104

```
100 Возвращает lhs.m_name == rhs.m_name && lhs.m_outputFileName == rhs.m_outputFileName && lhs.m_colourMode == rhs.m_colourMode && lhs.m_customOptions == rhs.m_customOptions
```

<a id="sym-1783776"></a>

## Catch::parseReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 106 · function

```
Optional<ReporterSpec> Catch::parseReporterSpec(StringRef reporterSpec)
```

AST · строки 106–161

```
107 Объявляет — auto parts = Detail::splitReporterSpec( reporterSpec );
109 Вызывает assert( parts.size() > 0 && "Split should never return empty vector" )
111 Объявляет — std::map<std::string, std::string> kvPairs;
112 Объявляет — Optional<std::string> outputFileName;
113 Объявляет — Optional<ColourMode> colourMode;
116 Цикл — for ( size_t i = 1; i < parts.size(); ++i )
117   Объявляет — auto kv = splitKVPair( parts[i] );
118   Объявляет — auto key = kv.key, value = kv.value;
120   Если ( key.empty() || value.empty() )
121     Возвращает {}
122   Иначе
122     Если ( key[0] == 'X' )
125       Если ( key.size() == 1 )
126         Возвращает {}
129       Объявляет — auto ret = kvPairs.emplace( std::string(kv.key), std::string(kv.value) );
130       Если ( !ret.second )
133         Возвращает {}
135     Иначе
135       Если ( key == "out" )
137         Если ( outputFileName )
138           Возвращает {}
140         Записывает в outputFileName значение static_cast<std::string>( value )
141       Иначе
141         Если ( key == "colour-mode" )
143           Если ( colourMode )
144             Возвращает {}
146           Записывает в colourMode значение Detail::stringToColourMode( value )
148           Если ( !colourMode )
149             Возвращает {}
151         Иначе
153           Возвращает {}
157 Возвращает ReporterSpec{ CATCH_MOVE( parts[0] ), CATCH_MOVE( outputFileName ), CATCH_MOVE( colourMode ), CATCH_MOVE( kvPairs ) }
```

<a id="sym-1783777"></a>

## Catch::ReporterSpec::ReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.cpp, строка 163 · function

```
Catch::ReporterSpec::ReporterSpec(std::string name,Optional<std::string> outputFileName,Optional<ColourMode> colourMode,std::map<std::string,std::string> customOptions)
```

AST · строки 163–171

```
167 Инициализирует — : m_name( CATCH_MOVE( name ) ), m_outputFileName( CATCH_MOVE( outputFileName ) ), m_colourMode( CATCH_MOVE( colourMode ) ), m_customOptions( CATCH_MOVE( customOptions ) )
171 Пустое тело функции.
```

<a id="sym-1783778"></a>

## Catch::Detail::splitReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 25 · prototype

```
std::vector<std::string> Catch::Detail::splitReporterSpec(StringRef reporterSpec)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783772)

Комментарий исходника

```
! Splits the reporter spec into reporter name and kv-pair options
```

<a id="sym-1783779"></a>

## Catch::Detail::stringToColourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 27 · prototype

```
Optional<ColourMode> Catch::Detail::stringToColourMode(StringRef colourMode)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783774)

<a id="sym-1783780"></a>

## Catch::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 46 · function

```
bool Catch::operator !=(ReporterSpec const & lhs,ReporterSpec const & rhs)
```

AST · строки 46–49

```
48 Возвращает !( lhs == rhs )
```

<a id="sym-1783781"></a>

## Catch::ReporterSpec::ReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 52 · prototype

```
Catch::ReporterSpec::ReporterSpec(std::string name,Optional<std::string> outputFileName,Optional<ColourMode> colourMode,std::map<std::string,std::string> customOptions)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783777)

<a id="sym-1783782"></a>

## Catch::ReporterSpec::name

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 58 · function

```
std::string const & Catch::ReporterSpec::name() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_name
```

<a id="sym-1783783"></a>

## Catch::ReporterSpec::outputFile

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 60 · function

```
Optional<std::string> const & Catch::ReporterSpec::outputFile() const
```

Границы Ctags · строки 60–62

```
61 Возвращает m_outputFileName
```

<a id="sym-1783784"></a>

## Catch::ReporterSpec::colourMode

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 64 · function

```
Optional<ColourMode> const & Catch::ReporterSpec::colourMode() const
```

Границы Ctags · строки 64–64

```
64 Возвращает m_colourMode
```

<a id="sym-1783785"></a>

## Catch::ReporterSpec::customOptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 66 · function

```
std::map<std::string,std::string> const & Catch::ReporterSpec::customOptions() const
```

Границы Ctags · строки 66–68

```
67 Возвращает m_customOptions
```

<a id="sym-1783786"></a>

## Catch::parseReporterSpec

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reporter_spec_parser.hpp, строка 81 · prototype

```
Optional<ReporterSpec> Catch::parseReporterSpec(StringRef reporterSpec)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783776)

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

<a id="sym-1783787"></a>

## Catch::isOk

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_result_type.hpp, строка 36 · function

```
bool Catch::isOk(ResultWas::OfType resultType)
```

AST · строки 36–38

```
37 Возвращает ( resultType & ResultWas::FailureBit ) == 0
```

<a id="sym-1783788"></a>

## Catch::isJustInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_result_type.hpp, строка 39 · function

```
bool Catch::isJustInfo(int flags)
```

Результат определяет оператор == для левого операнда flags и правого операнда ResultWas::Info.

AST · строки 39–39

```
39 Возвращает flags == ResultWas::Info
```

<a id="sym-1783789"></a>

## Catch::operator |

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_result_type.hpp, строка 51 · function

```
ResultDisposition::Flags Catch::operator |(ResultDisposition::Flags lhs,ResultDisposition::Flags rhs)
```

AST · строки 51–55

```
53 Возвращает static_cast<ResultDisposition::Flags>( static_cast<int>( lhs ) | static_cast<int>( rhs ) )
```

<a id="sym-1783790"></a>

## Catch::isFalseTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_result_type.hpp, строка 57 · function

```
bool Catch::isFalseTest(int flags)
```

AST · строки 57–59

```
58 Возвращает ( flags & ResultDisposition::FalseTest ) != 0
```

<a id="sym-1783791"></a>

## Catch::shouldSuppressFailure

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_result_type.hpp, строка 60 · function

```
bool Catch::shouldSuppressFailure(int flags)
```

AST · строки 60–62

```
61 Возвращает ( flags & ResultDisposition::SuppressFail ) != 0
```

<a id="sym-1783792"></a>

## Catch::StringStreams::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 27 · function

```
std::pair<std::size_t,std::ostringstream * > Catch::StringStreams::add()
```

AST · строки 27–38

```
28 Объявляет — Detail::LockGuard _( m_mutex );
29 Если ( m_unused.empty() )
30   Вызывает m_streams.push_back( Detail::make_unique<std::ostringstream>() )
31   Возвращает { m_streams.size()-1, m_streams.back().get() }
33 Иначе
34   Объявляет — auto index = m_unused.back();
35   Вызывает m_unused.pop_back()
36   Возвращает { index, m_streams[index].get() }
```

<a id="sym-1783793"></a>

## Catch::StringStreams::release

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 40 · function

```
void Catch::StringStreams::release(std::size_t index,std::ostream * originalPtr)
```

AST · строки 40–47

```
41 Вызывает assert( originalPtr )
42 Вызывает originalPtr->copyfmt( m_referenceStream )
44 Объявляет — Detail::LockGuard _( m_mutex );
45 Вызывает assert( originalPtr == m_streams[index].get() && "Mismatch between release index and stream ptr" )
46 Вызывает m_unused.push_back( index )
```

<a id="sym-1783794"></a>

## Catch::ReusableStringStream::ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 50 · function

```
Catch::ReusableStringStream::ReusableStringStream()
```

AST · строки 50–53

```
51 Записывает в std::tie( m_index, m_oss ) значение Singleton<StringStreams>::getMutable().add()
```

<a id="sym-1783795"></a>

## Catch::ReusableStringStream::~ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 55 · function

```
Catch::ReusableStringStream::~ReusableStringStream()
```

AST · строки 55–59

```
56 Вызывает static_cast<std::ostringstream*>( m_oss )->str("")
57 Вызывает m_oss->clear()
58 Вызывает Singleton<StringStreams>::getMutable().release( m_index, m_oss )
```

<a id="sym-1783796"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 61 · function

```
std::string Catch::ReusableStringStream::str() const
```

AST · строки 61–63

```
62 Возвращает static_cast<std::ostringstream*>( m_oss )->str()
```

<a id="sym-1783797"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.cpp, строка 65 · function

```
void Catch::ReusableStringStream::str(std::string const & str)
```

AST · строки 65–67

```
66 Вызывает static_cast<std::ostringstream*>( m_oss )->str( str )
```

<a id="sym-1783798"></a>

## Catch::ReusableStringStream::ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 24 · prototype

```
Catch::ReusableStringStream::ReusableStringStream()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783794)

<a id="sym-1783799"></a>

## Catch::ReusableStringStream::~ReusableStringStream

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 25 · prototype

```
Catch::ReusableStringStream::~ReusableStringStream()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783795)

<a id="sym-1783800"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 28 · prototype

```
std::string Catch::ReusableStringStream::str() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783796)

Комментарий исходника

```
! Returns the serialized state
```

<a id="sym-1783801"></a>

## Catch::ReusableStringStream::str

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 30 · prototype

```
void Catch::ReusableStringStream::str(std::string const & str)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783797)

Комментарий исходника

```
! Sets internal state to `str`
```

<a id="sym-1783802"></a>

## Catch::ReusableStringStream::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 45 · function

```
ReusableStringStream & Catch::ReusableStringStream::operator <<(T const & value)
```

AST · строки 45–48

```
46 Операция — *m_oss << value
47 Возвращает *this
```

<a id="sym-1783803"></a>

## Catch::ReusableStringStream::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_reusable_string_stream.hpp, строка 53 · function

```
std::ostream & Catch::ReusableStringStream::get()
```

AST · строки 53–53

```
53 Возвращает *m_oss
```

<a id="sym-1783804"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::GeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 36 · function

```
Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::GeneratorTracker(TestCaseTracking::NameAndLocation && nameAndLocation,TrackerContext & ctx,ITracker * parent)
```

AST · строки 36–40

```
39 Инициализирует — : TrackerBase( CATCH_MOVE( nameAndLocation ), ctx, parent )
40 Пустое тело функции.
```

<a id="sym-1783805"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::acquire

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 43 · function

```
GeneratorTracker * Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::acquire(TrackerContext & ctx,TestCaseTracking::NameAndLocationRef const & nameAndLocation)
```

AST · строки 43–80

```
46 Объявляет — GeneratorTracker* tracker;
48 Объявляет — ITracker& currentTracker = ctx.currentTracker();
60 Если ( currentTracker.nameAndLocation() == nameAndLocation )
61   Объявляет — auto thisTracker = currentTracker.parent()->findChild( nameAndLocation );
63   Вызывает assert( thisTracker )
64   Вызывает assert( thisTracker->isGeneratorTracker() )
65   Записывает в tracker значение static_cast<GeneratorTracker*>( thisTracker )
66 Иначе
66   Если ( ITracker* childTracker = currentTracker.findChild( nameAndLocation ) )
69     Вызывает assert( childTracker )
70     Вызывает assert( childTracker->isGeneratorTracker() )
71     Записывает в tracker значение static_cast<GeneratorTracker*>( childTracker )
73   Иначе
74     Возвращает nullptr
77 Если ( !tracker->isComplete() )
77   Вызывает tracker->open()
79 Возвращает tracker
```

<a id="sym-1783806"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::isGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 83 · function

```
bool Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::isGeneratorTracker() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-1783807"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::hasGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 84 · function

```
bool override Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::hasGenerator() const
```

AST · строки 84–86

```
85 Возвращает !!m_generator
```

<a id="sym-1783808"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 87 · function

```
void Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close()
```

AST · строки 87–155

```
88 Вызывает TrackerBase::close()
97 Объявляет — const bool should_wait_for_child = [&]() { // No children -> nobody to wait for if ( m_children.empty() ) { return false; } // If at least one child started executing, don't wait
                        if ( std::find_if(
                                 m_children.begin(),
                                 m_children.end(),
                                 []( TestCaseTracking::ITrackerPtr const&
                                         tracker ) {
                                     return tracker->hasStarted();
                                 } ) != m_children.end() ) {
                            return false;
                        }

                        // No children have started. We need to check if they
                        // _can_ start, and thus we should wait for them, or
                        // they cannot start (due to filters), and we shouldn't // wait for them ITracker* parent = m_parent; // This is safe: there is always at least one section // tracker in a test case tracking tree while ( !parent->isSectionTracker() ) { parent = parent->parent(); } assert( parent && "Missing root (test case) level section" ); auto const& parentSection = static_cast<SectionTracker const&>( *parent ); auto const& filters = parentSection.getFilters(); // No filters -> no restrictions on running sections if ( filters.empty() ) { return true; } for ( auto const& child : m_children ) { if ( child->isSectionTracker() && std::find( filters.begin(), filters.end(), static_cast<SectionTracker const&>( *child ) .trimmedName() ) != filters.end() ) { return true; } } return false; }();
148 Вызывает assert( m_generator && "Tracker without generator" )
149 Если ( should_wait_for_child || ( m_runState == CompletedSuccessfully && m_generator->countedNext() ) )
152   Вызывает m_children.clear()
153   Записывает в m_runState значение Executing
```

<a id="sym-1783809"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close::__anon4f76cd9c0202

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 97 · function

```
Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close::__anon4f76cd9c0202()
```

Лямбда AST · строки 97–142

```
97 Захват лямбды — [&]
99 Если ( m_children.empty() )
99   Возвращает false
101 Если ( std::find_if( m_children.begin(), m_children.end(), []( TestCaseTracking::ITrackerPtr const& tracker ) { return tracker->hasStarted(); } ) != m_children.end() )
108   Возвращает false
115 Объявляет — ITracker* parent = m_parent;
118 Цикл с условием — while ( !parent->isSectionTracker() )
119   Записывает в parent значение parent->parent()
121 Вызывает assert( parent && "Missing root (test case) level section" )
124 Объявляет — auto const& parentSection = static_cast<SectionTracker const&>( *parent );
126 Объявляет — auto const& filters = parentSection.getFilters();
128 Если ( filters.empty() )
128   Возвращает true
130 Перебор — for ( auto const& child : m_children )
131   Если ( child->isSectionTracker() && std::find( filters.begin(), filters.end(), static_cast<SectionTracker const&>( *child ) .trimmedName() ) != filters.end() )
138     Возвращает true
141 Возвращает false
```

<a id="sym-1783810"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close::__anon4f76cd9c0202::__anon4f76cd9c0302

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 105 · function

```
Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::close::__anon4f76cd9c0202::__anon4f76cd9c0302( TestCaseTracking::ITrackerPtr const& tracker )
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает tracker->hasStarted()
```

<a id="sym-1783811"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::getGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 158 · function

```
GeneratorBasePtr const & override Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::getGenerator() const
```

AST · строки 158–160

```
159 Возвращает m_generator
```

<a id="sym-1783812"></a>

## Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::setGenerator

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 161 · function

```
void Catch::Generators::__anon4f76cd9c0111::GeneratorTracker::setGenerator(GeneratorBasePtr && generator)
```

AST · строки 161–163

```
162 Записывает в m_generator значение CATCH_MOVE( generator )
```

<a id="sym-1783813"></a>

## Catch::RunContext::RunContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 205 · function

```
Catch::RunContext::RunContext(IConfig const * _config,IEventListenerPtr && reporter)
```

AST · строки 205–218

```
206 Инициализирует — : m_runInfo(_config->name()), m_config(_config), m_reporter(CATCH_MOVE(reporter)), m_outputRedirect( makeOutputRedirect( m_reporter->getPreferences().shouldRedirectStdOut ) ), m_abortAfterXFailedAssertions( m_config->abortAfter() ), m_reportAssertionStarting( m_reporter->getPreferences().shouldReportAllAssertionStarts ), m_includeSuccessfulResults( m_config->includeSuccessfulResults() || m_reporter->getPreferences().shouldReportAllAssertions ), m_shouldDebugBreak( m_config->shouldDebugBreak() )
215 Вызывает getCurrentMutableContext().setResultCapture( this )
216 Вызывает getCurrentMutableContext().setRunCapture( this )
217 Вызывает m_reporter->testRunStarting(m_runInfo)
```

<a id="sym-1783814"></a>

## Catch::RunContext::~RunContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 220 · function

```
Catch::RunContext::~RunContext()
```

AST · строки 220–223

```
221 Вызывает updateTotalsFromAtomics()
222 Вызывает m_reporter->testRunEnded(TestRunStats(m_runInfo, m_totals, aborting()))
```

<a id="sym-1783815"></a>

## Catch::RunContext::runTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 225 · function

```
Totals Catch::RunContext::runTest(TestCaseHandle const & testCase)
```

AST · строки 225–319

```
226 Вызывает updateTotalsFromAtomics()
227 Объявляет — const Totals prevTotals = m_totals;
229 Объявляет — auto const& testInfo = testCase.getTestCaseInfo();
230 Вызывает m_reporter->testCaseStarting(testInfo)
231 Вызывает testCase.prepareTestCase()
232 Записывает в m_activeTestCase значение &testCase
235 Вызывает invokeGroupLevelEvents()
237 Объявляет — ITracker& rootTracker = m_trackerContext.startRun();
238 Вызывает assert(rootTracker.isSectionTracker())
239 Вызывает static_cast<SectionTracker&>(rootTracker).addInitialFilters(m_config->getSectionsToRun())
272 Вызывает seedRng( *m_config )
274 Объявляет — uint64_t testRuns = 0;
275 Объявляет — std::string redirectedCout;
276 Объявляет — std::string redirectedCerr;
277 Тело цикла — do
278   Вызывает m_trackerContext.startCycle()
279   Записывает в m_testCaseTracker значение &SectionTracker::acquire(m_trackerContext, TestCaseTracking::NameAndLocationRef(testInfo.name, testInfo.lineInfo))
281   Вызывает m_reporter->testCasePartialStarting(testInfo, testRuns)
283   Вызывает updateTotalsFromAtomics()
284   Объявляет — const auto beforeRunTotals = m_totals;
285   Вызывает runCurrentTest()
286   Объявляет — std::string oneRunCout = m_outputRedirect->getStdout();
287   Объявляет — std::string oneRunCerr = m_outputRedirect->getStderr();
288   Вызывает m_outputRedirect->clearBuffers()
289   Обновляет redirectedCout операцией += с oneRunCout
290   Обновляет redirectedCerr операцией += с oneRunCerr
292   Вызывает updateTotalsFromAtomics()
293   Объявляет — const auto singleRunTotals = m_totals.delta(beforeRunTotals);
294   Объявляет — auto statsForOneRun = TestCaseStats(testInfo, singleRunTotals, CATCH_MOVE(oneRunCout), CATCH_MOVE(oneRunCerr), aborting());
295   Вызывает m_reporter->testCasePartialEnded(statsForOneRun, testRuns)
297   Операция — ++testRuns
277 Условие продолжения — (!m_testCaseTracker->isSuccessfullyCompleted() && !aborting())
300 Объявляет — Totals deltaTotals = m_totals.delta(prevTotals);
301 Если (testInfo.expectedToFail() && deltaTotals.testCases.passed > 0)
302   Операция — deltaTotals.assertions.failed++
303   Операция — deltaTotals.testCases.passed--
304   Операция — deltaTotals.testCases.failed++
306 Обновляет m_totals.testCases операцией += с deltaTotals.testCases
307 Вызывает testCase.tearDownTestCase()
308 Вызывает m_reporter->testCaseEnded(TestCaseStats(testInfo, deltaTotals, CATCH_MOVE(redirectedCout), CATCH_MOVE(redirectedCerr), aborting()))
314 Записывает в m_previousTestCase значение m_activeTestCase
315 Записывает в m_activeTestCase значение nullptr
316 Записывает в m_testCaseTracker значение nullptr
318 Возвращает deltaTotals
```

<a id="sym-1783816"></a>

## Catch::RunContext::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 322 · function

```
void Catch::RunContext::assertionEnded(AssertionResult && result)
```

AST · строки 322–363

```
323 Записывает в Detail::g_lastKnownLineInfo значение result.m_info.lineInfo
324 Если (result.getResultType() == ResultWas::Ok)
325   Операция — m_atomicAssertionCount.passed++
326   Записывает в Detail::g_lastAssertionPassed значение true
327 Иначе
327   Если (result.getResultType() == ResultWas::ExplicitSkip)
328     Операция — m_atomicAssertionCount.skipped++
329     Записывает в Detail::g_lastAssertionPassed значение true
330   Иначе
330     Если (!result.succeeded())
331       Записывает в Detail::g_lastAssertionPassed значение false
332       Если (result.isOk())
334       Иначе
334         Если ( m_activeTestCase->getTestCaseInfo().okToFail() )
335           Операция — m_atomicAssertionCount.failedButOk++
336         Иначе
337           Операция — m_atomicAssertionCount.failed++
339     Иначе
340       Записывает в Detail::g_lastAssertionPassed значение true
343 Если ( Detail::g_clearMessageScopes )
344   Вызывает Detail::g_messageScopes.clear()
345   Записывает в Detail::g_clearMessageScopes значение false
349 Объявляет — Detail::LockGuard lock( m_assertionMutex );
351 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
352 Вызывает updateTotalsFromAtomics()
353 Вызывает m_reporter->assertionEnded( AssertionStats( result, Detail::g_messages, m_totals ) )
356 Если ( result.getResultType() != ResultWas::Warning )
357   Вызывает Detail::g_messageScopes.clear()
362 Записывает в m_lastResult значение CATCH_MOVE( result )
```

<a id="sym-1783817"></a>

## Catch::RunContext::notifyAssertionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 365 · function

```
void Catch::RunContext::notifyAssertionStarted(AssertionInfo const & info)
```

AST · строки 365–371

```
366 Если (m_reportAssertionStarting)
367   Объявляет — Detail::LockGuard lock( m_assertionMutex );
368   Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
369   Вызывает m_reporter->assertionStarting( info )
```

<a id="sym-1783818"></a>

## Catch::RunContext::sectionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 373 · function

```
bool Catch::RunContext::sectionStarted(StringRef sectionName,SourceLineInfo const & sectionLineInfo,Counts & assertions)
```

AST · строки 373–397

```
376 Объявляет — ITracker& sectionTracker = SectionTracker::acquire( m_trackerContext, TestCaseTracking::NameAndLocationRef( sectionName, sectionLineInfo ) );
381 Если (!sectionTracker.isOpen())
382   Возвращает false
383 Вызывает m_activeSections.push_back(&sectionTracker)
385 Объявляет — SectionInfo sectionInfo( sectionLineInfo, static_cast<std::string>(sectionName) );
386 Записывает в Detail::g_lastKnownLineInfo значение sectionLineInfo
389 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
390 Вызывает m_reporter->sectionStarting( sectionInfo )
393 Вызывает updateTotalsFromAtomics()
394 Записывает в assertions значение m_totals.assertions
396 Возвращает true
```

<a id="sym-1783819"></a>

## Catch::RunContext::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 399 · function

```
IGeneratorTracker * Catch::RunContext::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

AST · строки 399–407

```
401 Объявляет — auto* tracker = Generators::GeneratorTracker::acquire( m_trackerContext, TestCaseTracking::NameAndLocationRef( generatorName, lineInfo ) );
405 Записывает в Detail::g_lastKnownLineInfo значение lineInfo
406 Возвращает tracker
```

<a id="sym-1783820"></a>

## Catch::RunContext::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 409 · function

```
IGeneratorTracker * Catch::RunContext::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,Generators::GeneratorBasePtr && generator)
```

AST · строки 409–428

```
414 Объявляет — auto nameAndLoc = TestCaseTracking::NameAndLocation( static_cast<std::string>( generatorName ), lineInfo );
415 Объявляет — auto& currentTracker = m_trackerContext.currentTracker();
416 Вызывает assert( currentTracker.nameAndLocation() != nameAndLoc && "Trying to create tracker for a generator that already has one" )
420 Объявляет — auto newTracker = Catch::Detail::make_unique<Generators::GeneratorTracker>( CATCH_MOVE(nameAndLoc), m_trackerContext, &currentTracker );
422 Объявляет — auto ret = newTracker.get();
423 Вызывает currentTracker.addChild( CATCH_MOVE( newTracker ) )
425 Вызывает ret->setGenerator( CATCH_MOVE( generator ) )
426 Вызывает ret->open()
427 Возвращает ret
```

<a id="sym-1783821"></a>

## Catch::RunContext::testForMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 430 · function

```
bool Catch::RunContext::testForMissingAssertions(Counts & assertions)
```

AST · строки 430–440

```
431 Если (assertions.total() != 0)
432   Возвращает false
433 Если (!m_config->warnAboutMissingAssertions())
434   Возвращает false
435 Если (m_trackerContext.currentTracker().hasChildren())
436   Возвращает false
437 Операция — m_atomicAssertionCount.failed++
438 Операция — assertions.failed++
439 Возвращает true
```

<a id="sym-1783822"></a>

## Catch::RunContext::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 442 · function

```
void Catch::RunContext::sectionEnded(SectionEndInfo && endInfo)
```

AST · строки 442–460

```
443 Вызывает updateTotalsFromAtomics()
444 Объявляет — Counts assertions = m_totals.assertions - endInfo.prevAssertions;
445 Объявляет — bool missingAssertions = testForMissingAssertions(assertions);
447 Если (!m_activeSections.empty())
448   Вызывает m_activeSections.back()->close()
449   Вызывает m_activeSections.pop_back()
453 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
454 Вызывает m_reporter->sectionEnded( SectionStats( CATCH_MOVE( endInfo.sectionInfo ), assertions, endInfo.durationInSeconds, missingAssertions ) )
```

<a id="sym-1783823"></a>

## Catch::RunContext::sectionEndedEarly

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 462 · function

```
void Catch::RunContext::sectionEndedEarly(SectionEndInfo && endInfo)
```

AST · строки 462–471

```
463 Если ( m_unfinishedSections.empty() )
464   Вызывает m_activeSections.back()->fail()
465 Иначе
466   Вызывает m_activeSections.back()->close()
468 Вызывает m_activeSections.pop_back()
470 Вызывает m_unfinishedSections.push_back(CATCH_MOVE(endInfo))
```

<a id="sym-1783824"></a>

## Catch::RunContext::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 473 · function

```
void Catch::RunContext::benchmarkPreparing(StringRef name)
```

AST · строки 473–476

```
474 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
475 Вызывает m_reporter->benchmarkPreparing( name )
```

<a id="sym-1783825"></a>

## Catch::RunContext::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 477 · function

```
void Catch::RunContext::benchmarkStarting(BenchmarkInfo const & info)
```

AST · строки 477–480

```
478 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
479 Вызывает m_reporter->benchmarkStarting( info )
```

<a id="sym-1783826"></a>

## Catch::RunContext::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 481 · function

```
void Catch::RunContext::benchmarkEnded(BenchmarkStats<> const & stats)
```

AST · строки 481–484

```
482 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
483 Вызывает m_reporter->benchmarkEnded( stats )
```

<a id="sym-1783827"></a>

## Catch::RunContext::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 485 · function

```
void Catch::RunContext::benchmarkFailed(StringRef error)
```

AST · строки 485–488

```
486 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
487 Вызывает m_reporter->benchmarkFailed( error )
```

<a id="sym-1783828"></a>

## Catch::RunContext::getCurrentTestName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 490 · function

```
std::string Catch::RunContext::getCurrentTestName() const
```

AST · строки 490–494

```
491 Возвращает m_activeTestCase ? m_activeTestCase->getTestCaseInfo().name : std::string()
```

<a id="sym-1783829"></a>

## Catch::RunContext::getCurrentTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 497 · function

```
const TestCaseInfo * Catch::RunContext::getCurrentTest() const
```

AST · строки 497–499

```
498 Возвращает m_activeTestCase ? &(m_activeTestCase->getTestCaseInfo()) : nullptr
```

<a id="sym-1783830"></a>

## Catch::RunContext::getLastResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 501 · function

```
const AssertionResult * Catch::RunContext::getLastResult() const
```

AST · строки 501–515

```
513 Объявляет — Detail::LockGuard _( m_assertionMutex );
514 Возвращает &(*m_lastResult)
```

<a id="sym-1783831"></a>

## Catch::RunContext::exceptionEarlyReported

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 517 · function

```
void Catch::RunContext::exceptionEarlyReported()
```

Выполняет присваивание m_shouldReportUnexpected из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 517–519

```
518 Записывает в m_shouldReportUnexpected значение false
```

<a id="sym-1783832"></a>

## Catch::RunContext::handleFatalErrorCondition

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 521 · function

```
void Catch::RunContext::handleFatalErrorCondition(StringRef message)
```

AST · строки 521–586

```
529 Объявляет — Detail::LockGuard lock( m_assertionMutex );
533 Объявляет — auto _ = scopedDeactivate( *m_outputRedirect );
536 Вызывает m_reporter->fatalErrorEncountered( message )
541 Объявляет — AssertionResultData tempResult( ResultWas::FatalErrorCondition, { false } );
542 Записывает в tempResult.message значение static_cast<std::string>(message)
543 Объявляет — AssertionResult result( makeDummyAssertionInfo(), CATCH_MOVE( tempResult ) );
546 Вызывает assertionEnded(CATCH_MOVE(result) )
553 Объявляет — Detail::LockGuard lock( m_assertionMutex );
557 Цикл с условием — while (!m_activeSections.empty())
558   Объявляет — auto const& nl = m_activeSections.back()->nameAndLocation();
559   Объявляет — SectionEndInfo endInfo{ SectionInfo(nl.location, nl.name), {}, 0.0 };
560   Вызывает sectionEndedEarly(CATCH_MOVE(endInfo))
562 Вызывает handleUnfinishedSections()
565 Объявляет — auto const& testCaseInfo = m_activeTestCase->getTestCaseInfo();
566 Объявляет — SectionInfo testCaseSection(testCaseInfo.lineInfo, testCaseInfo.name);
568 Объявляет — Counts assertions;
569 Записывает в assertions.failed значение 1
570 Объявляет — SectionStats testCaseSectionStats(CATCH_MOVE(testCaseSection), assertions, 0, false);
571 Вызывает m_reporter->sectionEnded( testCaseSectionStats )
573 Объявляет — auto const& testInfo = m_activeTestCase->getTestCaseInfo();
575 Объявляет — Totals deltaTotals;
576 Записывает в deltaTotals.testCases.failed значение 1
577 Записывает в deltaTotals.assertions.failed значение 1
578 Вызывает m_reporter->testCaseEnded(TestCaseStats(testInfo, deltaTotals, std::string(), std::string(), false))
583 Операция — m_totals.testCases.failed++
584 Вызывает updateTotalsFromAtomics()
585 Вызывает m_reporter->testRunEnded(TestRunStats(m_runInfo, m_totals, false))
```

<a id="sym-1783833"></a>

## Catch::RunContext::lastAssertionPassed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 588 · function

```
bool Catch::RunContext::lastAssertionPassed()
```

AST · строки 588–590

```
589 Возвращает Detail::g_lastAssertionPassed
```

<a id="sym-1783834"></a>

## Catch::RunContext::assertionPassedFastPath

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 592 · function

```
void Catch::RunContext::assertionPassedFastPath(SourceLineInfo lineInfo)
```

AST · строки 592–598

```
594 Записывает в Detail::g_lastKnownLineInfo значение lineInfo
595 Операция — ++m_atomicAssertionCount.passed
596 Записывает в Detail::g_lastAssertionPassed значение true
597 Записывает в Detail::g_clearMessageScopes значение true
```

<a id="sym-1783835"></a>

## Catch::RunContext::updateTotalsFromAtomics

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 600 · function

```
void Catch::RunContext::updateTotalsFromAtomics()
```

AST · строки 600–607

```
601 Записывает в m_totals.assertions значение Counts{ m_atomicAssertionCount.passed, m_atomicAssertionCount.failed, m_atomicAssertionCount.failedButOk, m_atomicAssertionCount.skipped, }
```

<a id="sym-1783836"></a>

## Catch::RunContext::testsStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 609 · function

```
void Catch::RunContext::testsStarting(std::set<StringRef> filteredGroups)
```

Передаёт управление invokeAllGroupsBeforeGlobalEvents с аргументами filteredGroups. Сам вызов записан как отдельная инструкция.

AST · строки 609–611

```
610 Вызывает invokeAllGroupsBeforeGlobalEvents(filteredGroups)
```

<a id="sym-1783837"></a>

## Catch::RunContext::testsFinished

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 613 · function

```
void Catch::RunContext::testsFinished(std::set<StringRef> filteredGroups)
```

AST · строки 613–616

```
614 Вызывает invokeGroupLevelEvents()
615 Вызывает invokeAllGroupsAfterGlobalEvents(filteredGroups)
```

<a id="sym-1783838"></a>

## Catch::RunContext::aborting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 619 · function

```
bool Catch::RunContext::aborting() const
```

Результат определяет оператор >= для левого операнда m_atomicAssertionCount.failed и правого операнда m_abortAfterXFailedAssertions.

AST · строки 619–621

```
620 Возвращает m_atomicAssertionCount.failed >= m_abortAfterXFailedAssertions
```

<a id="sym-1783839"></a>

## Catch::RunContext::runCurrentTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 623 · function

```
void Catch::RunContext::runCurrentTest()
```

AST с фрагментами · строки 623–668

```
624 Объявляет — auto const& testCaseInfo = m_activeTestCase->getTestCaseInfo();
625 Объявляет — SectionInfo testCaseSection(testCaseInfo.lineInfo, testCaseInfo.name);
626 Вызывает m_reporter->sectionStarting(testCaseSection)
627 Вызывает updateTotalsFromAtomics()
628 Объявляет — Counts prevAssertions = m_totals.assertions;
629 Объявляет — double duration = 0;
630 Записывает в m_shouldReportUnexpected значение true
631 Записывает в Detail::g_lastKnownLineInfo значение testCaseInfo.lineInfo
633 Объявляет — Timer timer;
634 Операция — CATCH_TRY { { auto _ = scopedActivate( *m_outputRedirect ); timer.start(); invokeActiveTestCase(); } duration = timer.getElapsedSeconds()
```

<a id="sym-1783840"></a>

## Catch::RunContext::invokeAllGroupsBeforeGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 670 · function

```
void Catch::RunContext::invokeAllGroupsBeforeGlobalEvents(std::set<StringRef> filteredGroups)
```

AST · строки 670–679

```
671 Перебор — for (auto group : filteredGroups)
672   Объявляет — TestGroupHandle* groupHandle = TestGroupHandleFactory::getMutable().getGroupHandle(group.data());
673   Объявляет — IGroupLifecycleEventInvoker* beforeGlobalInvoker = groupHandle->getBeforeAllGlobalInvoker();
674   Если (beforeGlobalInvoker && !beforeGlobalInvoker->wasInvoked())
676     Вызывает beforeGlobalInvoker->invoke()
```

<a id="sym-1783841"></a>

## Catch::RunContext::invokeAllGroupsAfterGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 681 · function

```
void Catch::RunContext::invokeAllGroupsAfterGlobalEvents(std::set<StringRef> filteredGroups)
```

AST · строки 681–690

```
682 Перебор — for (auto group : filteredGroups)
683   Объявляет — TestGroupHandle* groupHandle = TestGroupHandleFactory::getMutable().getGroupHandle(group.data());
684   Объявляет — IGroupLifecycleEventInvoker* afterGlobalInvoker = groupHandle->getAfterAllGlobalInvoker();
685   Если (afterGlobalInvoker && !afterGlobalInvoker->wasInvoked())
687     Вызывает afterGlobalInvoker->invoke()
```

<a id="sym-1783842"></a>

## Catch::RunContext::invokeGroupLevelEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 692 · function

```
void Catch::RunContext::invokeGroupLevelEvents()
```

AST · строки 692–723

```
693 Если ( m_activeTestCase )
694   Объявляет — StringRef activeGroup = m_activeTestCase->getTestCaseInfo().group;
696   Если ( !m_previousTestCase || ( m_activeTestCase && m_previousTestCase->getTestCaseInfo().group != activeGroup ) )
697     Если ( m_previousTestCase )
698       Объявляет — TestGroupHandle* finishedGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( m_previousTestCase->getTestCaseInfo().group.data() );
701       Объявляет — IGroupLifecycleEventInvoker* afterAllInvoker = finishedGroupHandle->getAfterAllTestsInvoker();
702       Если ( afterAllInvoker && !afterAllInvoker->wasInvoked() )
703         Вызывает afterAllInvoker->invoke()
707     Объявляет — TestGroupHandle* nextGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( activeGroup.data() );
709     Объявляет — IGroupLifecycleEventInvoker* beforeAllInvoker = nextGroupHandle->getBeforeAllTestsInvoker();
710     Если ( beforeAllInvoker && !beforeAllInvoker->wasInvoked() )
711       Вызывает beforeAllInvoker->invoke()
714 Иначе
714   Если ( m_previousTestCase )
715     Объявляет — TestGroupHandle* finishedGroupHandle = TestGroupHandleFactory::getMutable() .getGroupHandle( m_previousTestCase->getTestCaseInfo().group.data() );
718     Объявляет — IGroupLifecycleEventInvoker* afterAllInvoker = finishedGroupHandle->getAfterAllTestsInvoker();
719     Если ( afterAllInvoker && !afterAllInvoker->wasInvoked() )
720       Вызывает afterAllInvoker->invoke()
```

<a id="sym-1783843"></a>

## Catch::RunContext::invokeActiveTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 725 · function

```
void Catch::RunContext::invokeActiveTestCase()
```

AST · строки 725–751

```
729 Объявляет — FatalConditionHandlerGuard _(&m_fatalConditionhandler);
733 Операция — (void)_
735 Объявляет — IGroupLifecycleEventInvoker* beforeEachInvoker = TestGroupHandleFactory::getMutable() .getGroupHandle( m_activeTestCase->getTestCaseInfo().group.data() )->getBeforeEachTestInvoker();
738 Если ( beforeEachInvoker )
739   Вызывает beforeEachInvoker->invoke()
742 Вызывает m_activeTestCase->invoke()
744 Объявляет — IGroupLifecycleEventInvoker* afterEachInvoker = TestGroupHandleFactory::getMutable() .getGroupHandle( m_activeTestCase->getTestCaseInfo().group.data() )->getAfterEachTestInvoker();
748 Если ( afterEachInvoker )
749   Вызывает afterEachInvoker->invoke()
```

<a id="sym-1783844"></a>

## Catch::RunContext::handleUnfinishedSections

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 753 · function

```
void Catch::RunContext::handleUnfinishedSections()
```

AST · строки 753–763

```
756 Цикл — for ( auto it = m_unfinishedSections.rbegin(), itEnd = m_unfinishedSections.rend(); it != itEnd; ++it )
760   Вызывает sectionEnded( CATCH_MOVE( *it ) )
762 Вызывает m_unfinishedSections.clear()
```

<a id="sym-1783845"></a>

## Catch::RunContext::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 765 · function

```
void Catch::RunContext::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

AST · строки 765–786

```
770 Объявляет — bool negated = isFalseTest( info.resultDisposition );
771 Объявляет — bool result = expr.getResult() != negated;
773 Если ( result )
774   Если (!m_includeSuccessfulResults)
775     Вызывает assertionPassedFastPath(info.lineInfo)
777   Иначе
778     Вызывает reportExpr(info, ResultWas::Ok, &expr, negated)
781 Иначе
782   Вызывает reportExpr(info, ResultWas::ExpressionFailed, &expr, negated )
783   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1783846"></a>

## Catch::RunContext::reportExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 787 · function

```
void Catch::RunContext::reportExpr(AssertionInfo const & info,ResultWas::OfType resultType,ITransientExpression const * expr,bool negated)
```

AST · строки 787–800

```
793 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
794 Объявляет — AssertionResultData data( resultType, LazyExpression( negated ) );
796 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
797 Записывает в assertionResult.m_resultData.lazyExpression.m_transientExpression значение expr
799 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
```

<a id="sym-1783847"></a>

## Catch::RunContext::handleMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 802 · function

```
void Catch::RunContext::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

AST · строки 802–825

```
808 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
810 Объявляет — AssertionResultData data( resultType, LazyExpression( false ) );
811 Записывает в data.message значение CATCH_MOVE( message )
812 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
815 Объявляет — const auto isOk = assertionResult.isOk();
816 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
817 Если ( !isOk )
818   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
820 Иначе
820   Если ( resultType == ResultWas::ExplicitSkip )
823     Записывает в reaction.shouldSkip значение true
```

<a id="sym-1783848"></a>

## Catch::RunContext::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 827 · function

```
void Catch::RunContext::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

Передаёт управление handleNonExpr с аргументами info, Catch::ResultWas::DidntThrowException, reaction. Сам вызов записан как отдельная инструкция.

AST · строки 827–832

```
831 Вызывает handleNonExpr(info, Catch::ResultWas::DidntThrowException, reaction)
```

<a id="sym-1783849"></a>

## Catch::RunContext::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 834 · function

```
void Catch::RunContext::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

AST · строки 834–847

```
839 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
841 Объявляет — AssertionResultData data( ResultWas::ThrewException, LazyExpression( false ) );
842 Записывает в data.message значение CATCH_MOVE(message)
843 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE(data) };
844 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
845 Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1783850"></a>

## Catch::RunContext::populateReaction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 849 · function

```
void Catch::RunContext::populateReaction(AssertionReaction & reaction,bool has_normal_disposition)
```

AST · строки 849–853

```
851 Записывает в reaction.shouldDebugBreak значение m_shouldDebugBreak
852 Записывает в reaction.shouldThrow значение aborting() || has_normal_disposition
```

<a id="sym-1783851"></a>

## Catch::RunContext::makeDummyAssertionInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 855 · function

```
AssertionInfo Catch::RunContext::makeDummyAssertionInfo()
```

AST · строки 855–866

```
856 Объявляет — const bool testCaseJustStarted = Detail::g_lastKnownLineInfo == m_activeTestCase->getTestCaseInfo().lineInfo;
860 Возвращает AssertionInfo{ testCaseJustStarted ? "TEST_CASE"_sr : StringRef(), Detail::g_lastKnownLineInfo, testCaseJustStarted ? StringRef() : "{Unknown expression after the reported line}"_sr, ResultDisposition::Normal }
```

<a id="sym-1783852"></a>

## Catch::RunContext::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 868 · function

```
void Catch::RunContext::handleIncomplete(AssertionInfo const & info)
```

AST · строки 868–878

```
871 Объявляет — using namespace std::string_literals;
872 Записывает в Detail::g_lastKnownLineInfo значение info.lineInfo
874 Объявляет — AssertionResultData data( ResultWas::ThrewException, LazyExpression( false ) );
875 Записывает в data.message значение "Exception translation was disabled by CATCH_CONFIG_FAST_COMPILE"s
876 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
877 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
```

<a id="sym-1783853"></a>

## Catch::RunContext::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 880 · function

```
void Catch::RunContext::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

AST · строки 880–899

```
885 Объявляет — AssertionResultData data( resultType, LazyExpression( false ) );
886 Объявляет — AssertionResult assertionResult{ info, CATCH_MOVE( data ) };
888 Объявляет — const auto isOk = assertionResult.isOk();
889 Если ( isOk && !m_includeSuccessfulResults )
890   Вызывает assertionPassedFastPath( info.lineInfo )
891   Завершает вызов без значения
894 Вызывает assertionEnded( CATCH_MOVE(assertionResult) )
895 Если ( !isOk )
896   Вызывает populateReaction( reaction, info.resultDisposition & ResultDisposition::Normal )
```

<a id="sym-1783854"></a>

## Catch::IResultCapture::pushScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 901 · function

```
void Catch::IResultCapture::pushScopedMessage(MessageInfo && message)
```

AST · строки 901–903

```
902 Вызывает Detail::g_messages.push_back( CATCH_MOVE( message ) )
```

<a id="sym-1783855"></a>

## Catch::IResultCapture::popScopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 905 · function

```
void Catch::IResultCapture::popScopedMessage(unsigned int messageId)
```

AST · строки 905–917

```
911 Вызывает Detail::g_messages.erase( std::find_if( Detail::g_messages.begin(), Detail::g_messages.end(), [=]( MessageInfo const& msg ) { return msg.sequence == messageId; } ) )
```

<a id="sym-1783856"></a>

## Catch::IResultCapture::popScopedMessage::__anon4f76cd9c0402

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 913 · function

```
Catch::IResultCapture::popScopedMessage::__anon4f76cd9c0402( MessageInfo const& msg )
```

Лямбда AST · строки 913–916

```
913 Захват лямбды — [=]
914 Возвращает msg.sequence == messageId
```

<a id="sym-1783857"></a>

## Catch::IResultCapture::emplaceUnscopedMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 919 · function

```
void Catch::IResultCapture::emplaceUnscopedMessage(MessageBuilder && builder)
```

AST · строки 919–921

```
920 Вызывает Detail::g_messageScopes.emplace_back( CATCH_MOVE( builder ) )
```

<a id="sym-1783858"></a>

## Catch::getRunCapture

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 923 · function

```
IRunCapture & Catch::getRunCapture()
```

Границы Ctags · строки 923–928

```
924 Если ( auto* capture = getCurrentContext().getRunCapture() )
925   Возвращает *capture
926 Иначе
927   Вызывает CATCH_INTERNAL_ERROR( "No run capture instance" )
```

<a id="sym-1783859"></a>

## Catch::seedRng

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 931 · function

```
void Catch::seedRng(IConfig const & config)
```

AST · строки 931–933

```
932 Вызывает sharedRng().seed(config.rngSeed())
```

<a id="sym-1783860"></a>

## Catch::rngSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.cpp, строка 935 · function

```
unsigned int Catch::rngSeed()
```

AST · строки 935–937

```
936 Возвращает getCurrentContext().getConfig()->rngSeed()
```

<a id="sym-1783861"></a>

## Catch::RunContext::RunContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 43 · prototype

```
Catch::RunContext::RunContext(RunContext const &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783862"></a>

## Catch::RunContext::operator =

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 44 · prototype

```
RunContext & Catch::RunContext::operator =(RunContext const &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783863"></a>

## Catch::RunContext::RunContext

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 46 · prototype

```
Catch::RunContext::RunContext(IConfig const * _config,IEventListenerPtr && reporter)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783813)

<a id="sym-1783864"></a>

## Catch::RunContext::runTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 50 · prototype

```
Totals Catch::RunContext::runTest(TestCaseHandle const & testCase)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783815)

<a id="sym-1783865"></a>

## Catch::RunContext::handleExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 55 · prototype

```
void Catch::RunContext::handleExpr(AssertionInfo const & info,ITransientExpression const & expr,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783845)

Комментарий исходника

```
Assertion handlers
```

<a id="sym-1783866"></a>

## Catch::RunContext::handleMessage

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 59 · prototype

```
void Catch::RunContext::handleMessage(AssertionInfo const & info,ResultWas::OfType resultType,std::string && message,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783847)

<a id="sym-1783867"></a>

## Catch::RunContext::handleUnexpectedExceptionNotThrown

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 64 · prototype

```
void Catch::RunContext::handleUnexpectedExceptionNotThrown(AssertionInfo const & info,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783848)

<a id="sym-1783868"></a>

## Catch::RunContext::handleUnexpectedInflightException

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 67 · prototype

```
void Catch::RunContext::handleUnexpectedInflightException(AssertionInfo const & info,std::string && message,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783849)

<a id="sym-1783869"></a>

## Catch::RunContext::handleIncomplete

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 71 · prototype

```
void Catch::RunContext::handleIncomplete(AssertionInfo const & info)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783852)

<a id="sym-1783870"></a>

## Catch::RunContext::handleNonExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 73 · prototype

```
void Catch::RunContext::handleNonExpr(AssertionInfo const & info,ResultWas::OfType resultType,AssertionReaction & reaction)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783853)

<a id="sym-1783871"></a>

## Catch::RunContext::notifyAssertionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 78 · prototype

```
void Catch::RunContext::notifyAssertionStarted(AssertionInfo const & info)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783817)

<a id="sym-1783872"></a>

## Catch::RunContext::sectionStarted

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 79 · prototype

```
bool Catch::RunContext::sectionStarted(StringRef sectionName,SourceLineInfo const & sectionLineInfo,Counts & assertions)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783818)

<a id="sym-1783873"></a>

## Catch::RunContext::sectionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 83 · prototype

```
void Catch::RunContext::sectionEnded(SectionEndInfo && endInfo)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783822)

<a id="sym-1783874"></a>

## Catch::RunContext::sectionEndedEarly

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 84 · prototype

```
void Catch::RunContext::sectionEndedEarly(SectionEndInfo && endInfo)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783823)

<a id="sym-1783875"></a>

## Catch::RunContext::acquireGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 87 · prototype

```
IGeneratorTracker * Catch::RunContext::acquireGeneratorTracker(StringRef generatorName,SourceLineInfo const & lineInfo)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783819)

<a id="sym-1783876"></a>

## Catch::RunContext::createGeneratorTracker

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 89 · prototype

```
IGeneratorTracker * Catch::RunContext::createGeneratorTracker(StringRef generatorName,SourceLineInfo lineInfo,Generators::GeneratorBasePtr && generator)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783820)

<a id="sym-1783877"></a>

## Catch::RunContext::benchmarkPreparing

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 95 · prototype

```
void Catch::RunContext::benchmarkPreparing(StringRef name)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783824)

<a id="sym-1783878"></a>

## Catch::RunContext::benchmarkStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 96 · prototype

```
void Catch::RunContext::benchmarkStarting(BenchmarkInfo const & info)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783825)

<a id="sym-1783879"></a>

## Catch::RunContext::benchmarkEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 97 · prototype

```
void Catch::RunContext::benchmarkEnded(BenchmarkStats<> const & stats)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783826)

<a id="sym-1783880"></a>

## Catch::RunContext::benchmarkFailed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 98 · prototype

```
void Catch::RunContext::benchmarkFailed(StringRef error)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783827)

<a id="sym-1783881"></a>

## Catch::RunContext::getCurrentTestName

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 100 · prototype

```
std::string Catch::RunContext::getCurrentTestName() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783828)

<a id="sym-1783882"></a>

## Catch::RunContext::getLastResult

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 102 · prototype

```
const AssertionResult * Catch::RunContext::getLastResult() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783830)

<a id="sym-1783883"></a>

## Catch::RunContext::exceptionEarlyReported

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 104 · prototype

```
void Catch::RunContext::exceptionEarlyReported()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783831)

<a id="sym-1783884"></a>

## Catch::RunContext::handleFatalErrorCondition

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 106 · prototype

```
void Catch::RunContext::handleFatalErrorCondition(StringRef message)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783832)

<a id="sym-1783885"></a>

## Catch::RunContext::lastAssertionPassed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 108 · prototype

```
bool Catch::RunContext::lastAssertionPassed()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783833)

<a id="sym-1783886"></a>

## Catch::RunContext::testsStarting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 110 · prototype

```
void Catch::RunContext::testsStarting(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783836)

<a id="sym-1783887"></a>

## Catch::RunContext::testsFinished

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 111 · prototype

```
void Catch::RunContext::testsFinished(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783837)

<a id="sym-1783888"></a>

## Catch::RunContext::getCurrentTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 114 · prototype

```
const TestCaseInfo * Catch::RunContext::getCurrentTest() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783829)

<a id="sym-1783889"></a>

## Catch::RunContext::aborting

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 117 · prototype

```
bool Catch::RunContext::aborting() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783838)

Комментарий исходника

```
!TBD We need to do this another way!
```

<a id="sym-1783890"></a>

## Catch::RunContext::assertionPassedFastPath

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 120 · prototype

```
void Catch::RunContext::assertionPassedFastPath(SourceLineInfo lineInfo)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783834)

<a id="sym-1783891"></a>

## Catch::RunContext::updateTotalsFromAtomics

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 122 · prototype

```
void Catch::RunContext::updateTotalsFromAtomics()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783835)

Комментарий исходника

```
Update the non-thread-safe m_totals from the atomic assertion counts.
```

<a id="sym-1783892"></a>

## Catch::RunContext::runCurrentTest

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 124 · prototype

```
void Catch::RunContext::runCurrentTest()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783839)

<a id="sym-1783893"></a>

## Catch::RunContext::invokeActiveTestCase

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 125 · prototype

```
void Catch::RunContext::invokeActiveTestCase()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783843)

<a id="sym-1783894"></a>

## Catch::RunContext::invokeGroupLevelEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 126 · prototype

```
void Catch::RunContext::invokeGroupLevelEvents()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783842)

<a id="sym-1783895"></a>

## Catch::RunContext::invokeAllGroupsBeforeGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 128 · prototype

```
void Catch::RunContext::invokeAllGroupsBeforeGlobalEvents(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783840)

<a id="sym-1783896"></a>

## Catch::RunContext::invokeAllGroupsAfterGlobalEvents

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 129 · prototype

```
void Catch::RunContext::invokeAllGroupsAfterGlobalEvents(std::set<StringRef> filteredGroups)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783841)

<a id="sym-1783897"></a>

## Catch::RunContext::testForMissingAssertions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 130 · prototype

```
bool Catch::RunContext::testForMissingAssertions(Counts & assertions)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783821)

<a id="sym-1783898"></a>

## Catch::RunContext::assertionEnded

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 132 · prototype

```
void Catch::RunContext::assertionEnded(AssertionResult && result)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783816)

<a id="sym-1783899"></a>

## Catch::RunContext::reportExpr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 133 · prototype

```
void Catch::RunContext::reportExpr(AssertionInfo const & info,ResultWas::OfType resultType,ITransientExpression const * expr,bool negated)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783846)

<a id="sym-1783900"></a>

## Catch::RunContext::populateReaction

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 139 · prototype

```
void Catch::RunContext::populateReaction(AssertionReaction & reaction,bool has_normal_disposition)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783850)

<a id="sym-1783901"></a>

## Catch::RunContext::makeDummyAssertionInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 144 · prototype

```
AssertionInfo Catch::RunContext::makeDummyAssertionInfo()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783851)

Комментарий исходника

```
Creates dummy info for unexpected exceptions/fatal errors,
where we do not have the access to one, but we still need
to send one to the reporters.
```

<a id="sym-1783902"></a>

## Catch::RunContext::handleUnfinishedSections

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 148 · prototype

```
void Catch::RunContext::handleUnfinishedSections()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783844)

<a id="sym-1783903"></a>

## Catch::seedRng

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 175 · prototype

```
void Catch::seedRng(IConfig const & config)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783859)

<a id="sym-1783904"></a>

## Catch::rngSeed

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_run_context.hpp, строка 176 · prototype

```
unsigned int Catch::rngSeed()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783860)

<a id="sym-1783905"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.cpp, строка 15 · function

```
Catch::Section::Section(SectionInfo && info)
```

AST · строки 15–24

```
15 Инициализирует — : m_info( CATCH_MOVE( info ) ), m_sectionIncluded( getResultCapture().sectionStarted( m_info.name, m_info.lineInfo, m_assertions ) )
21 Если (m_sectionIncluded)
22   Вызывает m_timer.start()
```

<a id="sym-1783906"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.cpp, строка 26 · function

```
Catch::Section::Section(SourceLineInfo const & _lineInfo,StringRef _name,const char * const)
```

AST · строки 26–41

```
28 Инициализирует — : m_info( { "invalid", static_cast<std::size_t>( -1 ) }, std::string{} ), m_sectionIncluded( getResultCapture().sectionStarted( _name, _lineInfo, m_assertions ) )
36 Если ( m_sectionIncluded )
37   Записывает в m_info.name значение static_cast<std::string>( _name )
38   Записывает в m_info.lineInfo значение _lineInfo
39   Вызывает m_timer.start()
```

<a id="sym-1783907"></a>

## Catch::Section::~Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.cpp, строка 43 · function

```
Catch::Section::~Section()
```

AST · строки 43–52

```
44 Если ( m_sectionIncluded )
45   Объявляет — SectionEndInfo endInfo{ CATCH_MOVE(m_info), m_assertions, m_timer.getElapsedSeconds() };
46   Если ( uncaught_exceptions() )
47     Вызывает getResultCapture().sectionEndedEarly( CATCH_MOVE(endInfo) )
48   Иначе
49     Вызывает getResultCapture().sectionEnded( CATCH_MOVE( endInfo ) )
```

<a id="sym-1783908"></a>

## Catch::Section::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.cpp, строка 55 · function

```
Catch::Section::operator bool() const
```

Границы Ctags · строки 55–57

```
56 Возвращает m_sectionIncluded
```

<a id="sym-1783909"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.hpp, строка 23 · prototype

```
Catch::Section::Section(SectionInfo && info)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783905)

<a id="sym-1783910"></a>

## Catch::Section::Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.hpp, строка 24 · prototype

```
Catch::Section::Section(SourceLineInfo const & _lineInfo,StringRef _name,const char * const=nullptr)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783906)

<a id="sym-1783911"></a>

## Catch::Section::~Section

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.hpp, строка 27 · prototype

```
Catch::Section::~Section()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783907)

<a id="sym-1783912"></a>

## Catch::Section::operator bool

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.hpp, строка 30 · prototype

```
Catch::Section::operator bool() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783908)

Комментарий исходника

```
This indicates whether the section should be executed or not
```

<a id="sym-1783913"></a>

## Catch::Detail::GetNewSectionHint

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_section.hpp, строка 74 · prototype

```
int Catch::Detail::GetNewSectionHint(StringRef,const char * const=nullptr)
```

Комментарий исходника

```
Intentionally without linkage, as it should only be used as a dummy
symbol for static analysis.
The arguments are used as a dummy for checking warnings in the passed
expressions.
```

<a id="sym-1783914"></a>

## Catch::createShard

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_sharding.hpp, строка 17 · function

```
Container Catch::createShard(Container const & container,std::size_t const shardCount,std::size_t const shardIndex)
```

AST · строки 17–36

```
18 Вызывает assert(shardCount > shardIndex)
20 Если (shardCount == 1)
21   Возвращает container
24 Объявляет — const std::size_t totalTestCount = container.size();
26 Объявляет — const std::size_t shardSize = totalTestCount / shardCount;
27 Объявляет — const std::size_t leftoverTests = totalTestCount % shardCount;
29 Объявляет — const std::size_t startIndex = shardIndex * shardSize + (std::min)(shardIndex, leftoverTests);
30 Объявляет — const std::size_t endIndex = (shardIndex + 1) * shardSize + (std::min)(shardIndex + 1, leftoverTests);
32 Объявляет — auto startIterator = std::next(container.begin(), static_cast<std::ptrdiff_t>(startIndex));
33 Объявляет — auto endIterator = std::next(container.begin(), static_cast<std::ptrdiff_t>(endIndex));
35 Возвращает Container(startIterator, endIterator)
```

<a id="sym-1783915"></a>

## Catch::__anonb2563aa90111::getSingletons

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.cpp, строка 15 · function

```
std::vector<ISingleton * > * & Catch::__anonb2563aa90111::getSingletons()
```

AST · строки 15–20

```
16 Объявляет — static std::vector<ISingleton*>* g_singletons = nullptr;
17 Если ( !g_singletons )
18   Записывает в g_singletons значение new std::vector<ISingleton*>()
19 Возвращает g_singletons
```

<a id="sym-1783916"></a>

## Catch::ISingleton::~ISingleton

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.cpp, строка 23 · prototype

```
Catch::ISingleton::~ISingleton()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783917"></a>

## Catch::addSingleton

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.cpp, строка 25 · function

```
void Catch::addSingleton(ISingleton * singleton)
```

AST · строки 25–27

```
26 Вызывает getSingletons()->push_back( singleton )
```

<a id="sym-1783918"></a>

## Catch::cleanupSingletons

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.cpp, строка 28 · function

```
void Catch::cleanupSingletons()
```

AST · строки 28–34

```
29 Объявляет — auto& singletons = getSingletons();
30 Перебор — for( auto singleton : *singletons )
31   Операция — delete singleton
32 Операция — delete singletons
33 Записывает в singletons значение nullptr
```

<a id="sym-1783919"></a>

## Catch::ISingleton::~ISingleton

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 14 · prototype

```
Catch::ISingleton::~ISingleton()
```

Реализация для этой записи пока не установлена.

<a id="sym-1783920"></a>

## Catch::addSingleton

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 18 · prototype

```
void Catch::addSingleton(ISingleton * singleton)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783917)

<a id="sym-1783921"></a>

## Catch::cleanupSingletons

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 19 · prototype

```
void Catch::cleanupSingletons()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783918)

<a id="sym-1783922"></a>

## Catch::Singleton::getInternal

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 25 · function

```
Singleton * Catch::Singleton::getInternal()
```

AST · строки 25–32

```
26 Объявляет — static Singleton* s_instance = nullptr;
27 Если ( !s_instance )
28   Записывает в s_instance значение new Singleton
29   Вызывает addSingleton( s_instance )
31 Возвращает s_instance
```

<a id="sym-1783923"></a>

## Catch::Singleton::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 35 · function

```
InterfaceT const & Catch::Singleton::get()
```

AST · строки 35–37

```
36 Возвращает *getInternal()
```

<a id="sym-1783924"></a>

## Catch::Singleton::getMutable

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_singletons.hpp, строка 38 · function

```
MutableInterfaceT & Catch::Singleton::getMutable()
```

AST · строки 38–40

```
39 Возвращает *getInternal()
```

<a id="sym-1783925"></a>

## Catch::SourceLineInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.cpp, строка 15 · function

```
bool Catch::SourceLineInfo::operator ==(SourceLineInfo const & other) const
```

AST · строки 15–17

```
16 Возвращает line == other.line && (file == other.file || std::strcmp(file, other.file) == 0)
```

<a id="sym-1783926"></a>

## Catch::SourceLineInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.cpp, строка 18 · function

```
bool Catch::SourceLineInfo::operator <(SourceLineInfo const & other) const
```

AST · строки 18–22

```
21 Возвращает line < other.line || ( line == other.line && file != other.file && (std::strcmp(file, other.file) < 0))
```

<a id="sym-1783927"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.cpp, строка 24 · function

```
std::ostream & Catch::operator <<(std::ostream & os,SourceLineInfo const & info)
```

Границы Ctags · строки 24–31

```
25 Ветка препроцессора — #ifndef __GNUG__
26   Операция — os << info.file << '(' << info.line << ')'
27   Ветка препроцессора — #else
28     Операция — os << info.file << ':' << info.line
30 Возвращает os
```

<a id="sym-1783928"></a>

## Catch::SourceLineInfo::SourceLineInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.hpp, строка 18 · prototype

```
Catch::SourceLineInfo::SourceLineInfo()
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1783929"></a>

## Catch::SourceLineInfo::SourceLineInfo

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.hpp, строка 19 · function

```
Catch::SourceLineInfo::SourceLineInfo(char const * _file,std::size_t _line)
```

AST · строки 19–22

```
19 Инициализирует — : file( _file ), line( _line )
22 Пустое тело функции.
```

<a id="sym-1783930"></a>

## Catch::SourceLineInfo::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.hpp, строка 24 · prototype

```
bool Catch::SourceLineInfo::operator ==(SourceLineInfo const & other) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783925)

<a id="sym-1783931"></a>

## Catch::SourceLineInfo::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_source_line_info.hpp, строка 25 · prototype

```
bool Catch::SourceLineInfo::operator <(SourceLineInfo const & other) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783926)

<a id="sym-1783932"></a>

## Catch::StartupExceptionRegistry::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_startup_exception_registry.cpp, строка 15 · function

```
void Catch::StartupExceptionRegistry::add(std::exception_ptr const & exception)
```

AST с фрагментами · строки 15–22

```
16 Операция — CATCH_TRY { m_exceptions.push_back(exception)
```

<a id="sym-1783933"></a>

## Catch::StartupExceptionRegistry::getExceptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_startup_exception_registry.cpp, строка 24 · function

```
std::vector<std::exception_ptr> const & Catch::StartupExceptionRegistry::getExceptions() const
```

Границы Ctags · строки 24–26

```
25 Возвращает m_exceptions
```

<a id="sym-1783934"></a>

## Catch::StartupExceptionRegistry::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_startup_exception_registry.hpp, строка 20 · prototype

```
void Catch::StartupExceptionRegistry::add(std::exception_ptr const & exception)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783932)

<a id="sym-1783935"></a>

## Catch::StartupExceptionRegistry::getExceptions

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_startup_exception_registry.hpp, строка 21 · prototype

```
std::vector<std::exception_ptr> const & Catch::StartupExceptionRegistry::getExceptions() const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783933)

<a id="sym-1783936"></a>

## Catch::cout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.cpp, строка 19 · function

```
std::ostream & Catch::cout()
```

Границы Ctags · строки 19–19

```
19 Возвращает std::cout
```

<a id="sym-1783937"></a>

## Catch::cerr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.cpp, строка 20 · function

```
std::ostream & Catch::cerr()
```

Границы Ctags · строки 20–20

```
20 Возвращает std::cerr
```

<a id="sym-1783938"></a>

## Catch::clog

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.cpp, строка 21 · function

```
std::ostream & Catch::clog()
```

Границы Ctags · строки 21–21

```
21 Возвращает std::clog
```

<a id="sym-1783939"></a>

## Catch::cout

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.hpp, строка 16 · prototype

```
std::ostream & Catch::cout()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783936)

<a id="sym-1783940"></a>

## Catch::cerr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.hpp, строка 17 · prototype

```
std::ostream & Catch::cerr()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783937)

<a id="sym-1783941"></a>

## Catch::clog

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stdstreams.hpp, строка 18 · prototype

```
std::ostream & Catch::clog()
```

[Разбор связанной реализации](symbols-1784.md#sym-1783938)

<a id="sym-1783942"></a>

## Catch::StreamEndStop::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stream_end_stop.hpp, строка 20 · function

```
StringRef Catch::StreamEndStop::operator +() const
```

Возвращает результат StringRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает StringRef()
```

<a id="sym-1783943"></a>

## Catch::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stream_end_stop.hpp, строка 23 · function

```
T const & Catch::operator +(T const & value,StreamEndStop)
```

Границы Ctags · строки 23–25

```
24 Возвращает value
```

<a id="sym-1783944"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 19 · function

```
bool Catch::startsWith(std::string const & s,std::string const & prefix)
```

AST · строки 19–21

```
20 Возвращает s.size() >= prefix.size() && std::equal(prefix.begin(), prefix.end(), s.begin())
```

<a id="sym-1783945"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 22 · function

```
bool Catch::startsWith(StringRef s,char prefix)
```

AST · строки 22–24

```
23 Возвращает !s.empty() && s[0] == prefix
```

<a id="sym-1783946"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 25 · function

```
bool Catch::endsWith(std::string const & s,std::string const & suffix)
```

AST · строки 25–27

```
26 Возвращает s.size() >= suffix.size() && std::equal(suffix.rbegin(), suffix.rend(), s.rbegin())
```

<a id="sym-1783947"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 28 · function

```
bool Catch::endsWith(std::string const & s,char suffix)
```

AST · строки 28–30

```
29 Возвращает !s.empty() && s[s.size()-1] == suffix
```

<a id="sym-1783948"></a>

## Catch::contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 31 · function

```
bool Catch::contains(std::string const & s,std::string const & infix)
```

AST · строки 31–33

```
32 Возвращает s.find( infix ) != std::string::npos
```

<a id="sym-1783949"></a>

## Catch::toLowerInPlace

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 34 · function

```
void Catch::toLowerInPlace(std::string & s)
```

AST · строки 34–38

```
35 Перебор — for ( char& c : s )
36   Записывает в c значение toLower( c )
```

<a id="sym-1783950"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 39 · function

```
std::string Catch::toLower(std::string const & s)
```

AST · строки 39–43

```
40 Объявляет — std::string lc = s;
41 Вызывает toLowerInPlace( lc )
42 Возвращает lc
```

<a id="sym-1783951"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 44 · function

```
char Catch::toLower(char c)
```

AST · строки 44–46

```
45 Возвращает static_cast<char>(std::tolower(static_cast<unsigned char>(c)))
```

<a id="sym-1783952"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 48 · function

```
std::string Catch::trim(std::string const & str)
```

AST · строки 48–54

```
49 Объявляет — static char const* whitespaceChars = "\n\r\t ";
50 Объявляет — std::string::size_type start = str.find_first_not_of( whitespaceChars );
51 Объявляет — std::string::size_type end = str.find_last_not_of( whitespaceChars );
53 Возвращает start != std::string::npos ? str.substr( start, 1+end-start ) : std::string()
```

<a id="sym-1783953"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 56 · function

```
StringRef Catch::trim(StringRef ref)
```

AST · строки 56–66

```
57 Объявляет — const auto is_ws = [](char c) { return c == ' ' || c == '\t' || c == '\n' || c == '\r'; };
60 Объявляет — size_t real_begin = 0;
61 Цикл с условием — while (real_begin < ref.size() && is_ws(ref[real_begin]))
61   Операция — ++real_begin
62 Объявляет — size_t real_end = ref.size();
63 Цикл с условием — while (real_end > real_begin && is_ws(ref[real_end - 1]))
63   Операция — --real_end
65 Возвращает ref.substr(real_begin, real_end - real_begin)
```

<a id="sym-1783954"></a>

## Catch::trim::__anon6995d84e0102

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 57 · function

```
Catch::trim::__anon6995d84e0102(char c)
```

Лямбда AST · строки 57–59

```
57 Захват лямбды — []
58 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\r'
```

<a id="sym-1783955"></a>

## Catch::replaceInPlace

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 68 · function

```
bool Catch::replaceInPlace(std::string & str,std::string const & replaceThis,std::string const & withThis)
```

AST · строки 68–92

```
69 Объявляет — std::size_t i = str.find( replaceThis );
70 Если (i == std::string::npos)
71   Возвращает false
73 Объявляет — std::size_t copyBegin = 0;
74 Объявляет — std::string origStr = CATCH_MOVE(str);
75 Вызывает str.clear()
78 Вызывает str.reserve(origStr.size() - replaceThis.size() + withThis.size())
79 Тело цикла — do
80   Вызывает str.append(origStr, copyBegin, i-copyBegin )
81   Обновляет str операцией += с withThis
82   Записывает в copyBegin значение i + replaceThis.size()
83   Если ( copyBegin < origStr.size() )
84     Записывает в i значение origStr.find( replaceThis, copyBegin )
85   Иначе
86     Записывает в i значение std::string::npos
79 Условие продолжения — ( i != std::string::npos )
88 Если ( copyBegin < origStr.size() )
89   Вызывает str.append(origStr, copyBegin, origStr.size() )
91 Возвращает true
```

<a id="sym-1783956"></a>

## Catch::splitStringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 94 · function

```
std::vector<StringRef> Catch::splitStringRef(StringRef str,char delimiter)
```

AST · строки 94–107

```
95 Объявляет — std::vector<StringRef> subStrings;
96 Объявляет — std::size_t start = 0;
97 Цикл — for(std::size_t pos = 0; pos < str.size(); ++pos )
98   Если ( str[pos] == delimiter )
99     Если ( pos - start > 1 )
100       Вызывает subStrings.push_back( str.substr( start, pos-start ) )
101     Записывает в start значение pos+1
104 Если ( start < str.size() )
105   Вызывает subStrings.push_back( str.substr( start, str.size()-start ) )
106 Возвращает subStrings
```

<a id="sym-1783957"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.cpp, строка 109 · function

```
std::ostream & Catch::operator <<(std::ostream & os,pluralise const & pluraliser)
```

Границы Ctags · строки 109–114

```
110 Операция — os << pluraliser.m_count << ' ' << pluraliser.m_label
111 Если ( pluraliser.m_count != 1 )
112   Операция — os << 's'
113 Возвращает os
```

<a id="sym-1783958"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 20 · prototype

```
bool Catch::startsWith(std::string const & s,std::string const & prefix)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783944)

<a id="sym-1783959"></a>

## Catch::startsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 21 · prototype

```
bool Catch::startsWith(StringRef s,char prefix)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783945)

<a id="sym-1783960"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 22 · prototype

```
bool Catch::endsWith(std::string const & s,std::string const & suffix)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783946)

<a id="sym-1783961"></a>

## Catch::endsWith

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 23 · prototype

```
bool Catch::endsWith(std::string const & s,char suffix)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783947)

<a id="sym-1783962"></a>

## Catch::contains

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 24 · prototype

```
bool Catch::contains(std::string const & s,std::string const & infix)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783948)

<a id="sym-1783963"></a>

## Catch::toLowerInPlace

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 25 · prototype

```
void Catch::toLowerInPlace(std::string & s)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783949)

<a id="sym-1783964"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 26 · prototype

```
std::string Catch::toLower(std::string const & s)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783950)

<a id="sym-1783965"></a>

## Catch::toLower

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 27 · prototype

```
char Catch::toLower(char c)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783951)

<a id="sym-1783966"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 29 · prototype

```
std::string Catch::trim(std::string const & str)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783952)

Комментарий исходника

```
! Returns a new string without whitespace at the start/end
```

<a id="sym-1783967"></a>

## Catch::trim

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 31 · prototype

```
StringRef Catch::trim(StringRef ref)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783953)

Комментарий исходника

```
! Returns a substring of the original ref without whitespace. Beware lifetimes!
```

<a id="sym-1783968"></a>

## Catch::splitStringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 34 · prototype

```
std::vector<StringRef> Catch::splitStringRef(StringRef str,char delimiter)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783956)

Комментарий исходника

```
!!! Be aware, returns refs into original string - make sure original string outlives them
```

<a id="sym-1783969"></a>

## Catch::replaceInPlace

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 35 · prototype

```
bool Catch::replaceInPlace(std::string & str,std::string const & replaceThis,std::string const & withThis)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783955)

<a id="sym-1783970"></a>

## Catch::pluralise::pluralise

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_string_manip.hpp, строка 52 · function

```
Catch::pluralise::pluralise(std::uint64_t count,StringRef label)
```

AST · строки 52–55

```
52 Инициализирует — : m_count(count), m_label(label)
55 Пустое тело функции.
```

<a id="sym-1783971"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 15 · function

```
Catch::StringRef::StringRef(char const * rawChars)
```

AST · строки 15–17

```
16 Инициализирует — : StringRef( rawChars, std::strlen(rawChars) )
17 Пустое тело функции.
```

<a id="sym-1783972"></a>

## Catch::StringRef::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 20 · function

```
bool Catch::StringRef::operator <(StringRef rhs) const
```

AST · строки 20–25

```
21 Если (m_size < rhs.m_size)
22   Возвращает strncmp(m_start, rhs.m_start, m_size) <= 0
24 Возвращает strncmp(m_start, rhs.m_start, rhs.m_size) < 0
```

<a id="sym-1783973"></a>

## Catch::StringRef::compare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 27 · function

```
int Catch::StringRef::compare(StringRef rhs) const
```

AST · строки 27–46

```
28 Объявляет — auto cmpResult = strncmp( m_start, rhs.m_start, std::min( m_size, rhs.m_size ) );
33 Если ( cmpResult != 0 )
34   Возвращает cmpResult
39 Если ( m_size < rhs.m_size )
40   Возвращает -1
41 Иначе
41   Если ( m_size > rhs.m_size )
42     Возвращает 1
43   Иначе
44     Возвращает 0
```

<a id="sym-1783974"></a>

## Catch::operator <<

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 48 · function

```
std::ostream & Catch::operator <<(std::ostream & os,StringRef str)
```

AST · строки 48–50

```
49 Возвращает os.write(str.data(), static_cast<std::streamsize>(str.size()))
```

<a id="sym-1783975"></a>

## Catch::operator +

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 52 · function

```
std::string Catch::operator +(StringRef lhs,StringRef rhs)
```

AST · строки 52–58

```
53 Объявляет — std::string ret;
54 Вызывает ret.reserve(lhs.size() + rhs.size())
55 Обновляет ret операцией += с lhs
56 Обновляет ret операцией += с rhs
57 Возвращает ret
```

<a id="sym-1783976"></a>

## Catch::operator +=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.cpp, строка 60 · function

```
std::string & Catch::operator +=(std::string & lhs,StringRef rhs)
```

AST · строки 60–63

```
61 Вызывает lhs.append(rhs.data(), rhs.size())
62 Возвращает lhs
```

<a id="sym-1783977"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 37 · prototype

```
Catch::StringRef::StringRef()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783978"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 39 · prototype

```
Catch::StringRef::StringRef(char const * rawChars)
```

[Разбор связанной реализации](symbols-1784.md#sym-1783971)

<a id="sym-1783979"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 41 · function

```
Catch::StringRef::StringRef(char const * rawChars,size_type size)
```

AST · строки 41–44

```
42 Инициализирует — : m_start( rawChars ), m_size( size )
44 Пустое тело функции.
```

<a id="sym-1783980"></a>

## Catch::StringRef::StringRef

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 46 · function

```
Catch::StringRef::StringRef(std::string const & stdString)
```

AST · строки 46–49

```
47 Инициализирует — : m_start( stdString.c_str() ), m_size( stdString.size() )
49 Пустое тело функции.
```

<a id="sym-1783981"></a>

## Catch::StringRef::operator std::string

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 51 · function

```
Catch::StringRef::operator std::string() const
```

Возвращает результат std::string с аргументами m_start, m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–53

```
52 Возвращает std::string(m_start, m_size)
```

<a id="sym-1783982"></a>

## Catch::StringRef::operator ==

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 56 · function

```
auto Catch::StringRef::operator ==(StringRef other) const
```

AST · строки 56–59

```
57 Возвращает m_size == other.m_size && (std::memcmp( m_start, other.m_start, m_size ) == 0)
```

<a id="sym-1783983"></a>

## Catch::StringRef::operator !=

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 60 · function

```
auto Catch::StringRef::operator !=(StringRef other) const
```

AST · строки 60–62

```
61 Возвращает !(*this == other)
```

<a id="sym-1783984"></a>

## Catch::StringRef::operator [] 

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 64 · function

```
auto Catch::StringRef::operator [] (size_type index) const
```

AST · строки 64–67

```
65 Вызывает assert(index < m_size)
66 Возвращает m_start[index]
```

<a id="sym-1783985"></a>

## Catch::StringRef::operator <

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 69 · prototype

```
bool Catch::StringRef::operator <(StringRef rhs) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783972)

<a id="sym-1783986"></a>

## Catch::StringRef::empty

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 72 · function

```
auto Catch::StringRef::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 72–74

```
73 Возвращает m_size == 0
```

<a id="sym-1783987"></a>

## Catch::StringRef::size

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 75 · function

```
auto Catch::StringRef::size() const
```

AST · строки 75–77

```
76 Возвращает m_size
```

<a id="sym-1783988"></a>

## Catch::StringRef::substr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 82 · function

```
StringRef Catch::StringRef::substr(size_type start,size_type length) const
```

AST · строки 82–89

```
83 Если (start < m_size)
84   Объявляет — const auto shortened_size = m_size - start;
85   Возвращает StringRef(m_start + start, (shortened_size < length) ? shortened_size : length)
86 Иначе
87   Возвращает StringRef()
```

<a id="sym-1783989"></a>

## Catch::StringRef::data

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 92 · function

```
char const * Catch::StringRef::data() const
```

AST · строки 92–94

```
93 Возвращает m_start
```

<a id="sym-1783990"></a>

## Catch::StringRef::begin

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 96 · function

```
const_iterator Catch::StringRef::begin() const
```

AST · строки 96–96

```
96 Возвращает m_start
```

<a id="sym-1783991"></a>

## Catch::StringRef::end

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 97 · function

```
const_iterator Catch::StringRef::end() const
```

AST · строки 97–97

```
97 Возвращает m_start + m_size
```

<a id="sym-1783992"></a>

## Catch::StringRef::compare

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 110 · prototype

```
int Catch::StringRef::compare(StringRef rhs) const
```

[Разбор связанной реализации](symbols-1784.md#sym-1783973)

Комментарий исходника

```
Provides a three-way comparison with rhs

Returns negative number if lhs < rhs, 0 if lhs == rhs, and a positive
number if lhs > rhs
```

<a id="sym-1783993"></a>

## Catch::operator ""_sr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 114 · function

```
auto Catch::operator ""_sr(char const * rawChars,std::size_t size)
```

Возвращает результат StringRef с аргументами  rawChars, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает StringRef( rawChars, size )
```

<a id="sym-1783994"></a>

## operator ""_catch_sr

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_stringref.hpp, строка 119 · function

```
auto operator ""_catch_sr(char const * rawChars,std::size_t size)
```

Возвращает результат Catch::StringRef с аргументами  rawChars, size . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–121

```
120 Возвращает Catch::StringRef( rawChars, size )
```

<a id="sym-1783995"></a>

## Catch::TagAliasRegistry::~TagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 15 · prototype

```
Catch::TagAliasRegistry::~TagAliasRegistry()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1783996"></a>

## Catch::TagAliasRegistry::find

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 17 · function

```
TagAlias const * Catch::TagAliasRegistry::find(std::string const & alias) const
```

AST · строки 17–23

```
18 Объявляет — auto it = m_registry.find( alias );
19 Если ( it != m_registry.end() )
20   Возвращает &(it->second)
21 Иначе
22   Возвращает nullptr
```

<a id="sym-1783997"></a>

## Catch::TagAliasRegistry::expandAliases

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 25 · function

```
std::string Catch::TagAliasRegistry::expandAliases(std::string const & unexpandedTestSpec) const
```

AST · строки 25–36

```
26 Объявляет — std::string expandedTestSpec = unexpandedTestSpec;
27 Перебор — for( auto const& registryKvp : m_registry )
28   Объявляет — std::size_t pos = expandedTestSpec.find( registryKvp.first );
29   Если ( pos != std::string::npos )
30     Записывает в expandedTestSpec значение expandedTestSpec.substr( 0, pos ) + registryKvp.second.tag + expandedTestSpec.substr( pos + registryKvp.first.size() )
35 Возвращает expandedTestSpec
```

<a id="sym-1783998"></a>

## Catch::TagAliasRegistry::add

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 38 · function

```
void Catch::TagAliasRegistry::add(std::string const & alias,std::string const & tag,SourceLineInfo const & lineInfo)
```

AST · строки 38–46

```
39 Вызывает CATCH_ENFORCE( startsWith(alias, "[@") && endsWith(alias, ']'), "error: tag alias, '" << alias << "' is not of the form [@alias name].\n" << lineInfo )
42 Вызывает CATCH_ENFORCE( m_registry.insert(std::make_pair(alias, TagAlias(tag, lineInfo))).second, "error: tag alias, '" << alias << "' already registered.\n" << "\tFirst seen at: " << find(alias)->lineInfo << "\n" << "\tRedefined at: " << lineInfo )
```

<a id="sym-1783999"></a>

## Catch::ITagAliasRegistry::~ITagAliasRegistry

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 48 · prototype

```
Catch::ITagAliasRegistry::~ITagAliasRegistry()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1784000"></a>

## Catch::ITagAliasRegistry::get

Source/ThirdParty/Catch2/v3.11.0/src/catch2/internal/catch_tag_alias_registry.cpp, строка 50 · function

```
ITagAliasRegistry const & Catch::ITagAliasRegistry::get()
```

Границы Ctags · строки 50–52

```
51 Возвращает getRegistryHub().getTagAliasRegistry()
```

